//! 简历审核用例编排（管理端 + 教师端）。
//!
//! 权限：列表 / 详情 / 统计 / 审核仅管理员或教师；
//! 审核结论只允许 `approved` / `needs_revision`，且只对 `pending` 生效。

use std::sync::Arc;

use serde_json::Value;
use uuid::Uuid;

use crate::domain::ports::RepoError;
use crate::domain::resume::{
    RESUME_STATUSES, ResumeFilter, ResumeRecord, ResumeRepo, ResumeStats, ReviewEntry,
    ReviewVerdict,
};
use crate::domain::user::CurrentUser;
use crate::error::AppError;

/// 审核备注长度上限（超出直接拒绝，避免往库里塞长文本）。
const MAX_COMMENT_CHARS: usize = 500;

pub struct ResumeService {
    repo: Arc<dyn ResumeRepo>,
    /// AI 服务客户端：上传解析与诊断建议共用，未配置时优雅降级。
    ai: Arc<crate::infrastructure::ai_service::AiServiceClient>,
    /// 原件存储（files 表 + storage 卷），教师下载简历原件时回源。
    storage: Arc<dyn crate::domain::ports::DocumentStorage>,
}

impl ResumeService {
    pub fn new(
        repo: Arc<dyn ResumeRepo>,
        ai: Arc<crate::infrastructure::ai_service::AiServiceClient>,
        storage: Arc<dyn crate::domain::ports::DocumentStorage>,
    ) -> Self {
        Self { repo, ai, storage }
    }

    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: ResumeFilter,
    ) -> Result<(Vec<ResumeRecord>, i64), AppError> {
        require_admin_or_teacher(actor)?;
        if let Some(status) = filter.status.as_deref()
            && !RESUME_STATUSES.contains(&status)
        {
            return Err(AppError::validation(
                "简历状态只允许 draft / pending / approved / needs_revision",
            ));
        }
        let items = self.repo.list(&filter).await.map_err(map_repo_error)?;
        let total = self.repo.count(&filter).await.map_err(map_repo_error)?;
        Ok((items, total))
    }

    pub async fn get(&self, actor: &CurrentUser, id: Uuid) -> Result<ResumeRecord, AppError> {
        require_admin_or_teacher(actor)?;
        self.repo
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("简历不存在"))
    }

    /// 审核记录（按轮次升序），详情页展示审核链。
    pub async fn reviews(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<Vec<ReviewEntry>, AppError> {
        require_admin_or_teacher(actor)?;
        self.repo.reviews_of(id).await.map_err(map_repo_error)
    }

    /// 审核：通过 / 退回。只有 `pending` 可审，重复审核返回 409。
    pub async fn review(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        verdict: &str,
        comment: &str,
    ) -> Result<(), AppError> {
        require_admin_or_teacher(actor)?;
        let verdict = ReviewVerdict::parse(verdict)
            .ok_or_else(|| AppError::validation("审核结论只允许 approved / needs_revision"))?;
        let comment = comment.trim();
        if comment.chars().count() > MAX_COMMENT_CHARS {
            return Err(AppError::validation(format!(
                "审核意见不能超过 {MAX_COMMENT_CHARS} 字"
            )));
        }
        // 退回必须说明原因，否则学生无从修改。
        if verdict == ReviewVerdict::NeedsRevision && comment.is_empty() {
            return Err(AppError::validation("退回简历时必须填写修改意见"));
        }
        self.repo
            .review(id, actor.user_id, verdict, comment)
            .await
            .map_err(map_review_error)
    }

    pub async fn stats(&self, actor: &CurrentUser) -> Result<ResumeStats, AppError> {
        require_admin_or_teacher(actor)?;
        self.repo.stats().await.map_err(map_repo_error)
    }

    // ---- 学生端：查看自己的简历 ----

    pub async fn list_mine(&self, actor: &CurrentUser) -> Result<Vec<ResumeRecord>, AppError> {
        require_student(actor)?;
        self.repo
            .list_by_student(actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    pub async fn get_mine(&self, actor: &CurrentUser, id: Uuid) -> Result<ResumeRecord, AppError> {
        require_student(actor)?;
        self.repo
            .find_owned(id, actor.user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("简历不存在"))
    }

    /// 学生上传简历文件，创建 source='upload' 的简历记录。
    ///
    /// 当前版本仅校验文件并创建简历记录，content 为占位结构。
    /// AI 解析可在后续迭代中接入：提取 PDF/Word 文本 → 调用 LLM → 生成结构化 content。
    /// 学生上传简历文件：抽取文本 → AI 结构化解析 + 诊断建议，落库为草稿。
    ///
    /// AI 不可用时优雅降级：仅保存文件名占位并在 `content.ai.parse_failed` 标记，
    /// 上传本身不失败（文件已经传上来了，不能让用户白传）。
    pub async fn upload_mine(
        &self,
        actor: &CurrentUser,
        file_name: &str,
        file_bytes: &[u8],
    ) -> Result<ResumeRecord, AppError> {
        require_student(actor)?;

        let ext = file_name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "pdf" | "doc" | "docx") {
            return Err(AppError::validation("仅支持 PDF / Word 文件"));
        }
        if file_bytes.is_empty() {
            return Err(AppError::validation("文件为空"));
        }
        if file_bytes.len() > 10 * 1024 * 1024 {
            return Err(AppError::validation("文件不能超过 10MB"));
        }

        let title = file_name
            .rsplit_once('.')
            .map(|(name, _)| name)
            .unwrap_or(file_name);

        // 真实 AI 解析：抽取文本 →（扫描件走视觉 OCR）→ LLM 结构化 + 诊断建议。
        let content = match self.ai.parse_resume(file_name, file_bytes).await {
            Ok(parsed) => {
                let sections = parsed
                    .get("sections")
                    .cloned()
                    .unwrap_or(Value::Array(vec![]));
                if !sections.is_array() {
                    return Err(AppError::service_unavailable(
                        "AI 解析返回结构异常，请稍后重试",
                    ));
                }
                let mut ai = parsed.get("ai").cloned().unwrap_or(Value::Null);
                if let Some(obj) = ai.as_object_mut() {
                    // 扫描件走了视觉识别：前端显示"已识别扫描件"，让用户知道结果来源
                    if parsed.get("ocr").and_then(Value::as_bool) == Some(true) {
                        obj.insert("ocr".into(), Value::Bool(true));
                    }
                }
                tracing::info!(student_id = %actor.user_id, file = %file_name, "resume ai parse ok");
                serde_json::json!({ "sections": sections, "ai": ai })
            }
            Err(err) => {
                tracing::warn!(
                    student_id = %actor.user_id,
                    file = %file_name,
                    code = %err.code,
                    error = %err.message,
                    "resume ai parse failed"
                );
                // error_code 供前端给针对性引导（换格式 / 粘贴文本 / 稍后重试）
                serde_json::json!({
                    "sections": [ { "title": "上传文件", "items": [file_name] } ],
                    "ai": {
                        "parse_failed": true,
                        "error_code": err.code,
                        "detail": err.message,
                    }
                })
            }
        };

        // 原件存档（B2）：sha256 去重落 files + storage，教师审核可下载原件。
        // 存档失败不阻断上传主链路，file_id 置空并记录日志。
        let file_id = match store_original(
            self.repo.as_ref(),
            self.storage.as_ref(),
            actor.user_id,
            file_name,
            file_bytes,
        )
        .await
        {
            Ok(id) => id,
            Err(err) => {
                tracing::warn!(
                    student_id = %actor.user_id,
                    file = %file_name,
                    error = %err,
                    "resume original store failed, continue without archive"
                );
                None
            }
        };

        self.repo
            .create_uploaded(actor.user_id, title, file_id, content)
            .await
            .map_err(map_repo_error)
    }

    /// 下载上传简历的原件（学生本人 / 教师审核）；未存档的简历返回 None。
    pub async fn download_original(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<Option<(String, String, Vec<u8>)>, AppError> {
        // 学生只能下自己的，教师/管理员可下任意（审核场景）。
        if actor.is_student() {
            self.repo
                .find_owned(id, actor.user_id)
                .await
                .map_err(map_repo_error)?
                .ok_or_else(|| AppError::not_found("简历不存在"))?;
        } else {
            require_admin_or_teacher(actor)?;
            self.repo
                .find(id)
                .await
                .map_err(map_repo_error)?
                .ok_or_else(|| AppError::not_found("简历不存在"))?;
        }
        let Some(file) = self
            .repo
            .find_resume_file(id)
            .await
            .map_err(map_repo_error)?
        else {
            return Ok(None);
        };
        let bytes = self
            .storage
            .read(&file.storage_key)
            .await
            .map_err(|_| AppError::not_found("原件文件缺失或已清理"))?;
        Ok(Some((file.original_name, file.mime_type, bytes)))
    }

    /// 对已有简历生成 / 刷新 AI 诊断建议与优化稿。
    ///
    /// 结果写回 `content.ai`（含 `optimized_sections`），返回更新后的记录；
    /// 前端「应用优化」走既有 PATCH 更新接口，不需要单独落库端点。
    pub async fn advise_mine(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<ResumeRecord, AppError> {
        require_student(actor)?;

        let record = self
            .repo
            .find_owned(id, actor.user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("简历不存在"))?;
        if !matches!(record.status.as_str(), "draft" | "needs_revision") {
            return Err(AppError::validation(
                "仅草稿或需修改状态的简历可以生成 AI 建议",
            ));
        }

        let sections = record
            .content
            .get("sections")
            .cloned()
            .unwrap_or(Value::Array(vec![]));
        if sections.as_array().is_none_or(|arr| arr.is_empty()) {
            return Err(AppError::validation(
                "简历内容为空，请先编辑后再生成 AI 建议",
            ));
        }

        let advice = self
            .ai
            .advise_resume(&sections)
            .await
            .map_err(AppError::service_unavailable)?;

        let mut content = record.content.clone();
        content["ai"] = serde_json::json!({
            "score": advice.get("score"),
            "summary": advice.get("summary"),
            "dimensions": advice.get("dimensions").cloned().unwrap_or(Value::Null),
            "highlights": advice.get("highlights").cloned().unwrap_or(Value::Array(vec![])),
            "missing_keywords": advice.get("missing_keywords").cloned().unwrap_or(Value::Array(vec![])),
            "suggestions": advice.get("suggestions").cloned().unwrap_or(Value::Array(vec![])),
            "optimized_sections": advice.get("optimized_sections").cloned().unwrap_or(Value::Null),
            "advised_at": chrono::Utc::now().to_rfc3339(),
        });

        self.repo
            .update_content(id, actor.user_id, &record.title, content)
            .await
            .map_err(map_repo_error)
    }

    /// 学生创建在线简历（draft 状态）。
    pub async fn create_mine(
        &self,
        actor: &CurrentUser,
        title: &str,
    ) -> Result<ResumeRecord, AppError> {
        require_student(actor)?;
        let title = title.trim();
        if title.is_empty() {
            return Err(AppError::validation("简历标题不能为空"));
        }
        if title.chars().count() > 100 {
            return Err(AppError::validation("简历标题不能超过 100 字"));
        }
        let content = serde_json::json!({"sections":[]});
        self.repo
            .create_online(actor.user_id, title, content)
            .await
            .map_err(map_repo_error)
    }

    /// 学生更新简历标题和正文。
    pub async fn update_mine(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        title: &str,
        content: Value,
    ) -> Result<ResumeRecord, AppError> {
        require_student(actor)?;
        let title = title.trim();
        if title.is_empty() {
            return Err(AppError::validation("简历标题不能为空"));
        }
        self.repo
            .update_content(id, actor.user_id, title, content)
            .await
            .map_err(map_repo_error)
    }

    /// 学生设默认简历。
    pub async fn set_primary_mine(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_student(actor)?;
        self.repo
            .set_primary(id, actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 学生删除自己的简历。
    pub async fn delete_mine(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_student(actor)?;
        self.repo
            .delete_owned(id, actor.user_id)
            .await
            .map_err(map_repo_error)
    }

    /// 学生提交审核（draft → pending）。
    pub async fn submit_mine(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<ResumeRecord, AppError> {
        require_student(actor)?;
        self.repo
            .submit(id, actor.user_id)
            .await
            .map_err(map_repo_error)
    }
}

fn require_admin_or_teacher(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() || actor.is_teacher() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "resume operation denied");
        Err(AppError::forbidden("仅管理员或教师可审核简历"))
    }
}

fn require_student(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_student() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "student resume access denied");
        Err(AppError::forbidden("仅学生可查看自己的简历"))
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        // 通用冲突：不能再套用「审核状态」文案，否则会把设默认等操作误导成审核失败。
        RepoError::Conflict => AppError::business_rule_violation("操作冲突，请刷新后重试"),
        RepoError::NotFound => AppError::not_found("简历不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "resume database query failed");
            AppError::internal("服务内部错误")
        }
    }
}

/// 审核专用：仓储用 `Conflict` 表达「状态已不是 pending」。
fn map_review_error(err: RepoError) -> AppError {
    match err {
        RepoError::Conflict => {
            AppError::business_rule_violation("该简历当前状态不可审核，请刷新列表")
        }
        other => map_repo_error(other),
    }
}

/// 原件存档：sha256 内容寻址 key + files 元数据去重；返回 file_id。
async fn store_original(
    repo: &dyn ResumeRepo,
    storage: &dyn crate::domain::ports::DocumentStorage,
    uploader: Uuid,
    file_name: &str,
    bytes: &[u8],
) -> Result<Option<Uuid>, String> {
    use sha2::{Digest, Sha256};

    let digest = Sha256::digest(bytes);
    let sha_hex = digest
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    // key 带 sha256 目录防重名覆盖；文件名段由 LocalDocumentStorage 字符集校验兜底
    let safe_name = file_name.replace(['/', '\\'], "_");
    let storage_key = format!("resumes/{sha_hex}/{safe_name}");

    // 已有同一内容（去重命中）时 storage 已有同名 key，put 幂等覆盖同一内容无害
    storage
        .put(&storage_key, bytes)
        .await
        .map_err(|e| format!("storage put failed: {e:?}"))?;

    let mime = match safe_name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "pdf" => "application/pdf",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        _ => "application/octet-stream",
    };
    let id = repo
        .store_file_meta(
            &sha_hex,
            "resume",
            &safe_name,
            mime,
            i64::try_from(bytes.len()).unwrap_or(i64::MAX),
            &storage_key,
            uploader,
        )
        .await
        .map_err(|e| format!("store file meta failed: {e:?}"))?;
    Ok(Some(id))
}
