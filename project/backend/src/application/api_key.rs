//! API Key 管理用例编排（仅管理员）。
//!
//! 权限：所有操作仅管理员；密钥明文只存不暴露，对外只返回脱敏值。

use std::sync::Arc;

use uuid::Uuid;

use crate::config::AppConfig;
use crate::domain::api_key::{
    ApiKeyPatch, ApiKeyRecord, ApiKeyRepo, BalanceLogRecord, NewApiKey, API_KEY_STATUSES,
};
use crate::domain::ports::RepoError;
use crate::domain::user::CurrentUser;
use crate::error::AppError;

const MAX_PROVIDER_LEN: usize = 50;
const MAX_KEY_LEN: usize = 200;
const MAX_REMARK_LEN: usize = 200;

pub struct ApiKeyService {
    repo: Arc<dyn ApiKeyRepo>,
}

impl ApiKeyService {
    pub fn new(repo: Arc<dyn ApiKeyRepo>) -> Self {
        Self { repo }
    }

    pub async fn list(&self, actor: &CurrentUser) -> Result<Vec<ApiKeyRecord>, AppError> {
        require_admin(actor)?;
        self.repo.list().await.map_err(map_repo_error)
    }

    pub async fn create(
        &self,
        actor: &CurrentUser,
        cmd: NewApiKey,
    ) -> Result<ApiKeyRecord, AppError> {
        require_admin(actor)?;
        let provider = cmd.provider.trim();
        if provider.is_empty() || provider.chars().count() > MAX_PROVIDER_LEN {
            return Err(AppError::validation("供应商名称不能为空且不超过 50 字"));
        }
        let full_key = cmd.full_key.trim();
        if full_key.is_empty() || full_key.chars().count() > MAX_KEY_LEN {
            return Err(AppError::validation("密钥不能为空且不超过 200 字"));
        }
        let remark = cmd
            .remark
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        if let Some(r) = remark
            && r.chars().count() > MAX_REMARK_LEN
        {
            return Err(AppError::validation(format!(
                "备注不能超过 {MAX_REMARK_LEN} 字"
            )));
        }
        let cmd = NewApiKey {
            provider: provider.to_string(),
            full_key: full_key.to_string(),
            remark: remark.map(|s| s.to_string()),
        };
        self.repo.create(&cmd).await.map_err(map_repo_error)
    }

    pub async fn update(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        patch: ApiKeyPatch,
    ) -> Result<ApiKeyRecord, AppError> {
        require_admin(actor)?;
        if let Some(status) = patch.status.as_deref()
            && !API_KEY_STATUSES.contains(&status)
        {
            return Err(AppError::validation(
                "状态只允许 active / error / exhausted",
            ));
        }
        let patch = ApiKeyPatch {
            provider: patch
                .provider
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty()),
            full_key: patch
                .full_key
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty()),
            status: patch.status.filter(|s| !s.is_empty()),
            remark: patch.remark.map(|r| r.trim().to_string()),
        };
        self.repo
            .update(id, &patch)
            .await
            .map_err(map_repo_error)
    }

    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_admin(actor)?;
        let deleted = self.repo.delete(id).await.map_err(map_repo_error)?;
        if !deleted {
            return Err(AppError::not_found("API Key 不存在"));
        }
        Ok(())
    }

    /// 刷新余额：调用外部供应商 API 查询真实余额（当前为占位，返回当前值）。
    ///
    /// TODO: 接入供应商余额查询接口后，在此发起 HTTP 请求并写入 balance_log。
    pub async fn refresh_balance(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<ApiKeyRecord, AppError> {
        require_admin(actor)?;
        self.repo
            .find(id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("API Key 不存在"))
    }

    pub async fn balance_logs(
        &self,
        actor: &CurrentUser,
    ) -> Result<Vec<BalanceLogRecord>, AppError> {
        require_admin(actor)?;
        self.repo.balance_logs(100).await.map_err(map_repo_error)
    }

    /// 启动时从环境变量自动导入已有的 API Key（仅表为空时执行）。
    ///
    /// 首次部署零配置：把 `AI_API_KEY`（硅基流动向量化）和 `LLM_API_KEY`（DeepSeek 对话）
    /// 导入数据库，之后以数据库为准，管理界面可增删改。
    /// 返回导入的条数（0 表示表已有数据或环境变量未配置）。
    pub async fn sync_from_env(&self, config: &AppConfig) -> Result<usize, AppError> {
        let count = self.repo.count().await.map_err(map_repo_error)?;
        if count > 0 {
            return Ok(0);
        }
        let mut imported = 0;
        // 硅基流动（向量化，AI_API_KEY）
        let ai_key = config.ai_api_key.trim();
        if !ai_key.is_empty() {
            let provider = crate::config::provider_label(&config.ai_base_url);
            let cmd = NewApiKey {
                provider,
                full_key: ai_key.to_string(),
                remark: Some("启动时从 AI_API_KEY 自动导入".to_string()),
            };
            self.repo.create(&cmd).await.map_err(map_repo_error)?;
            imported += 1;
        }
        // DeepSeek（对话，LLM_API_KEY）
        let llm_key = config.llm_api_key.trim();
        if !llm_key.is_empty() {
            let provider = crate::config::provider_label(&config.llm_base_url);
            let cmd = NewApiKey {
                provider,
                full_key: llm_key.to_string(),
                remark: Some("启动时从 LLM_API_KEY 自动导入".to_string()),
            };
            self.repo.create(&cmd).await.map_err(map_repo_error)?;
            imported += 1;
        }
        Ok(imported)
    }
}

fn require_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.is_admin() {
        Ok(())
    } else {
        tracing::warn!(user_id = %actor.user_id, "api key operation denied");
        Err(AppError::forbidden("仅管理员可管理 API Key"))
    }
}

fn map_repo_error(err: RepoError) -> AppError {
    match err {
        RepoError::Unavailable => AppError::service_unavailable("数据库不可用"),
        RepoError::Conflict => AppError::business_rule_violation("API Key 冲突"),
        RepoError::NotFound => AppError::not_found("API Key 不存在"),
        RepoError::Database(detail) => {
            tracing::error!(error = %detail, "api key database query failed");
            AppError::internal("服务内部错误")
        }
    }
}