# CampusLife 知识库文档入库与 AI Provider（B6）实现方案设计

> **特性标识：** knowledge_ingestion
> **任务编号：** B6（对应 `project/docs/plans/任务看板与开发路线.md` 的 BE27–BE34）
> **文档类型：** 技术设计（Design，"怎么做"；架构、接口、数据模型与业务规则，不含逐行实现）
> **需求基线：** `.codeartsdoer/specs/knowledge_ingestion/spec.md`（V1.0，1071 行，已完整读取）
> **契约基线（以当前仓库为准）：** `project/docs/plans/API接口契约.md`（§1.2 成功包络含 202、§1.4 错误码、§1.5 角色与范围、§6 规章文档与知识库、§12 文件上传约定）、`project/docs/plans/数据库设计.md`（§3.5 知识库表、§7 文档版本与知识片段、§8 一致性、§9 索引建议、§10 迁移规范）、`project/docs/plans/AI与Agent详细设计.md`（§2 RAG 知识处理链路、§7.3–7.5 模型异常与安全）、`project/docs/plans/开发规范.md`（§5 迁移、§8 API、§9 数据库、§10 安全）
> **存量代码基线（实测，2026-11-04）：** `backend_foundation`（包络/错误/路由/`request_id`/迁移机制 + `0001`）、`auth_and_permission`（认证、角色、范围 + `0002`）、`schedule_query`（`0003`）、`repair_ticket`（`0004` + 报修用例）、`repair_workflow_p1`、`dashboard_summary`、`infra_hardening`、`docker_configuration`
> **本轮结论（V1.0）：** 落地 B6——模型接入抽象与可配置调用（BE27/BE28）、`0005` 迁移与 1024 维向量列（BE29）、管理端文档上传/列表/详情/重处理/发布/归档（BE32/BE34）、进程内入库 Worker（解析→切分→Embedding→入库，BE30/BE31/BE33）。**不实现 B7 检索、`/assistant/chat`、引用校验、Agent 与对话持久化。**
> **真实性声明（必须随实现汇报保留）：** 截至本文生成时，仓库内**没有任何真实模型调用记录**；`project/backend/.env` 的 `AI_*` 全部为注释状态，**真实 key 未提供、未验证**；D-04/D-05/D-07 仍为「暂定」。真实 Chat、真实 Embedding、真实 PDF 解析、干净库 `0001`→`0005`、端到端上传→发布**全部未执行**，本文只给出可执行的验证方案与门槛，不预设通过。
> **约束：** 本文只做设计，**不修改任何代码或 `project/docs/plans/` 契约文档**。spec §7 的 KI-D1–KI-D24 一律按"设计默认方案 + 影响 + 需用户裁定"呈现（见 §2.9），不得视为已定稿。

---

# 一、需求与存量功能关系分析

本章以 `project/backend` 的**真实代码现状**为准（不以 spec 描述为据），逐条比对需求与存量实现，作为增量设计的基础。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 判定依据：语义与存量代码完全或高度重合，可**直接复用**，无需改造。匹配度四档：100%（直接可用）/ 75%（主体可用，需小幅适配）/ 50%（机制在、语义待补）/ 25%（仅骨架）。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 统一成功包络 `{code(HTTP整数), message, data, request_id}`（无 `success`/`error_code`） | `ApiResponse<T>` + `ok`/`created` | `src/error.rs:123-155` | 100% |
| 统一错误包络 `{code, error_code, message, data:null, [details], request_id}` | `ApiErrorBody` + `impl IntoResponse for ApiError` | `src/error.rs:158-167,332-345` | 100% |
| `request_id` 生成（`req_` 前缀）、合法沿用、响应回显 | `RequestId::generate/parse_or_generate/is_valid` + 中间件 | `src/error.rs:92-120`、`src/api/middleware.rs` | 100% |
| 上传/存储相关的既有错误码 | `ErrorCode::FileTooLarge(413)`、`UnsupportedFileType(415)` | `src/error.rs:17-40,69-89` | 100%（直接复用） |
| 模型调用相关的既有错误码 | `ModelProviderError(502)`、`UpstreamTimeout(504)`、`RateLimited(429)`、`ServiceUnavailable(503)` | `src/error.rs:17-40,69-89` | 100%（直接复用） |
| 业务规则不满足（422）与非法状态迁移（409） | `BusinessRuleViolation`、`InvalidStateTransition` | `src/error.rs:17-40` | 100%（复用，避免码膨胀） |
| 受保护路由分组 + 鉴权中间件 | `protected`/`schedule_routes`/`repair_routes`/`dashboard_routes` 子 Router + `route_layer(auth_guard)` | `src/api/router.rs:25-132` | 100%（新增分组，复用模式） |
| 可信认证上下文注入（`user_id`/角色/范围，不信任请求体） | `auth_guard` → `AuthContext{user, profile}`；`AuthContext: FromRequestParts`（缺失即 401） | `src/api/auth_middleware.rs:16-78` | 100% |
| 受控角色枚举与范围覆盖判定 | `Role{Student,ServiceAdmin,KnowledgeAdmin,SystemAdmin}` + `Scope::covers` + `CurrentUser::can_manage_scope` | `src/domain/user.rs:6-58,91-100` | 100%（`knowledge_admin` 与 `system_admin` 判定直接可用） |
| 授权范围集合推导（global / school） | `managed_school_ids`（`None` 表示全局） | `src/domain/repair.rs:486-502` | 75%（可达语义复用，需为知识库补 `campus` scope 与"校级文档"规则，见 1.1.2） |
| 分页模型（`page` 从 1、`page_size` 默认 20、上限 100） | `Page`/`PageResult` + `normalize_page` | `src/domain/repair.rs:421-440`、`src/api/repair.rs:243-254` | 100%（复用） |
| 端口 trait + 统一仓储错误 | `#[async_trait]` 端口 + `RepoError{Unavailable,Conflict,Database}` + `RepoResult` | `src/domain/ports.rs:48-66,68-176` | 100%（新端口沿用同一错误枚举） |
| 事务内"写数据 + 写事件"、按影响行数判冲突 | `SqlxRepairTicketRepo::create/apply_transition` | `src/infrastructure/repair_repo.rs:6-8,170-180` | 100%（事务范式直接复用） |
| 惰性连接池（DB 不可用仍可启动）+ 连接层错误映射 | `create_lazy_pool` + `pool_or_unavailable` + `map_db_error` | `src/infrastructure/database.rs:11-24`、`src/infrastructure/repair_repo.rs:22-39` | 100% |
| 仓储错误 → HTTP 语义（503/409/500 脱敏） | `map_repo_error` | `src/application/repair.rs:379-389` | 100%（新用例复用） |
| HTTP 层薄 Handler + DTO 分离（不直出 SQLx 实体） | `repair` 的 11 个 Handler + 独立 DTO | `src/api/repair.rs:118-195` | 100%（模式复用） |
| 自定义 JSON 提取器（拒绝体统一 400 包络） | `ApiJson<T>` | `src/api/repair.rs:27-51` | 100%（上传用 multipart，非 JSON，但其它端点复用） |
| 查询串/路径段前置校验（非法参数在鉴权前 400） | `validate_repair_parts` + `validate_repair_request` | `src/api/repair.rs:256-333` | 75%（需按文档路径与筛选参数扩展） |
| 模型调用所需依赖 | `reqwest`(json,rustls)、`async-trait` | `Cargo.toml` | 100%（依赖已存在，无需新增 HTTP 栈） |
| 向量类型与 SQLx 映射 | `pgvector`(sqlx feature) | `Cargo.toml` | 100%（可读写 `vector` 列） |
| pgvector 扩展可用性（沙箱） | `CREATE EXTENSION vector SCHEMA vector` + 库级 `search_path`；镜像 `pgvector/pgvector:pg16` | `database/initdb/01_extensions.sql:4-6` | 100%（沙箱层面具备；迁移仍需自建扩展，见 G5 未执行） |
| 文件存储配置 | `STORAGE_ROOT`（默认 `./storage`）、`MAX_DOCUMENT_SIZE_MB`（20）、`MAX_IMAGE_SIZE_MB`（5） | `src/config.rs:20-22,122-124` | 100%（配置已解析，**尚无任何使用方**） |
| multipart 请求体支持 | `axum` features 含 `multipart` | `Cargo.toml` | 100% |
| 迁移机制（编译期嵌入、启动时执行） | `sqlx::migrate!("./migrations").run` | `src/infrastructure/database.rs:19-24` | 100%（新增 `0005` 即自动生效） |
| 知识库管理员种子与范围基线 | `demoknowledgeadmin` → `knowledge_admin` + `global`；`DEMO`/`MAIN` | `src/bin/seed_demo.rs:105-109,15-22` | 100%（`global` 范围可管理所有学校，见 KI-D10） |
| HTTP 集成测试范式（无库降级 + 真实库 `#[ignore]`） | `test_state()`（死端口）+ `spawn_server()` + `#[ignore]` 全链路用例 | `tests/repair_api.rs:18-44` | 100%（新增 `tests/knowledge_api.rs` 复用） |
| 失败降级语义（DB 不可用不 panic、返回可读 503） | `health_database` 超时/失败 → `ServiceUnavailable` | `src/api/health.rs:36-66` | 100%（口径复用） |

**结论：** B6 所需的**横切底座（包络 / 错误码 / `request_id` / 路由与鉴权 / 角色与范围 / 分页 / 端口与事务范式 / 惰性池 / 测试范式）已全部就绪**；HTTP 与向量依赖亦已具备。本轮缺口集中在**知识库领域与用例、AI 端口与适配、文件存储与解析、Worker、`0005` 迁移、配置扩展**六处，不需要重构既有底座。

### 1.1.2 需要扩展的功能

> 判定依据：存量已有机制主体，但需求语义未覆盖；扩展须不破坏既有契约、中间件顺序与响应格式。

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---|---|---|---|
| AI 配置化（供应商/地址/模型/维度/超时） | `AppConfig` 仅解析 `STORAGE_ROOT` 等；`ai_*` 字段完全缺失（`src/config.rs:12-38,95-166`）；`.env.example:37-43` 全部注释 | **输入差异**：无法从环境变量注入任何模型参数；`Debug` 未覆盖密钥脱敏 | 在 `AppConfig` 追加 `ai_*`/`ingestion_*`/`chunk_*` 字段；`Debug` 对 `ai_api_key` 输出 `<redacted>`；**缺失时不在启动期 fail-fast**（因当前 `.env` 无值），而在首次入库前校验并失败为 `MODEL_NOT_CONFIGURED`（对齐 spec §5.1.1-2） |
| 异步受理 202 | `ApiResponse` 仅 `ok(200)`/`created(201)`（`src/error.rs:131-155`） | **出参差异**：无 202 构造，契约 §1.2/§1.4 已允许 202 | 新增 `ApiResponse::accepted`（`code=202`、成功包络、无 `error_code`）；不改既有构造 |
| 文档领域错误码 | `ErrorCode` 无任何文档/任务领域码（`src/error.rs:34-40`） | **语义差异**：文档重复、任务忙碌、解析失败、模型未配置、维度不符无法区分 | 新增 5 个领域码（`DOCUMENT_DUPLICATE`/`INGESTION_JOB_BUSY`/`DOCUMENT_PARSE_FAILED`/`MODEL_NOT_CONFIGURED`/`EMBEDDING_DIMENSION_MISMATCH`）；不存在/非法迁移**复用** `NOT_FOUND`/`INVALID_STATE_TRANSITION`（见 §2.9 KI-D7 附注） |
| 管理端文档路由 | `router.rs` 无 `/admin/documents` 分组 | **路径差异**：需新增分组且复用 `auth_guard` + 前置校验 | 新增 `document_routes` 子 Router，独立 `merge`；**不改**既有分组与层序（`src/api/router.rs:128-142`） |
| 上传请求体上限 | 全局 `RequestBodyLimitLayer = max_document_size_mb`（20 MB）（`src/api/router.rs:23,140`） | **边界差异**：multipart 编码开销必然超过文件本体，20 MB 文件会被中间件提前 413；且 tower-http 的 413 不是统一包络 | 全局上限改为 `MAX_DOCUMENT_SIZE_MB + 5`（可经 `MAX_REQUEST_BODY_MB` 覆盖）；在最外层增加 413 → 统一包络的响应改写（见 §2.9 KI-D24） |
| 应用状态装配 | `AppState` 仅 auth/schedule/repair/dashboard/captcha（`src/state.rs:32-42,47-121`） | **装配差异**：无知识库用例、AI 端口、存储端口、Worker | 追加 `knowledge: Arc<KnowledgeService>`、`ingestion: Arc<IngestionService>`、`storage: Arc<dyn DocumentStorage>`、`embedding: Arc<dyn EmbeddingProvider>`；装配顺序与既有保持一致（全部在 `AppState::with_captcha_issuer` 内构造） |
| 进程内 Worker | `src/worker/mod.rs` 仅 1 行空内容 | **完全缺失**：无任务框架、无轮询、无优雅停机 | 新增 `IngestionWorker`（轮询/领取/心跳/回收/停机）；`main.rs` 在 `axum::serve` 前 `tokio::spawn`，并补优雅停机信号 |
| 进程优雅停机 | `main.rs:54-57` 直接 `axum::serve(...).await`，无 `with_graceful_shutdown` | **生命周期差异**：进程退出时处理中任务无收尾 | 新增 `shutdown_signal()`（`SIGINT`/`SIGTERM`）+ `watch` 通道通知 Worker；不改既有启动顺序与迁移逻辑 |
| 文件内容类型判定 | 无 MIME 魔数检测；仅 `axum` multipart | **能力缺失**：无法满足"扩展名 + 声明 MIME + 实际内容"三重校验 | 新增纯函数 `inspect_file()`（标准库实现 PDF/TXT/MD 魔数与可执行文件拒绝），**不新增依赖** |
| 幂等与并发唯一约束 | `repair` 有 `client_request_id` 部分唯一索引范式（`migrations/0004:62-64`） | **约束缺失**：文档"进行中任务唯一"需要新的部分唯一索引 | `0005` 建 `uq_ingestion_jobs_active ON ingestion_jobs(document_id) WHERE status IN ('queued','processing')`；重处理以条件更新 + 冲突 409 |
| 文档列表/详情筛选与分页校验 | `normalize_page` 可复用；筛选参数解析无文档版本 | **参数差异**：`status` 六值、`school_id/campus_id/keyword/effective_date` 需白名单校验 | 新增 `validate_document_request` 前置中间件 + `DocumentFilter`；未知参数忽略（KI-D9 默认） |
| 测试范式 | `tests/repair_api.rs` 提供无库/真实库范式 | **覆盖差异**：无知识点用例、无受控 AI 替身、无迁移回归 | 新增 `tests/knowledge_api.rs`、`tests/support/fake_ai.rs`（受控替身）、`tests/migration_smoke.rs`（`#[ignore]`） |

### 1.1.3 需要新增的功能或接口

> 存量代码**完全没有**对应实现。按模块分组，标注输入/输出/核心逻辑与依赖关系；物理表结构与字段类型见 §2.3.2。

**（A）领域层 `domain/knowledge.rs`（纯规则，不依赖 sqlx/reqwest/axum）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 处理状态与发布状态枚举 | 字符串 | `ProcessingStatus::{Uploaded,Processing,Succeeded,Failed}`、`PublishStatus::{PendingReview,Published,Archived}` | 受控 `from_str`/`as_str`；未知值返回 `None` | 无 |
| 对外聚合状态映射 | 双状态 + 任务是否存在 | `DocumentStatus` 六值（`uploaded/processing/pending_review/published/failed/archived`） | 判定顺序：`failed` → `processing` → `uploaded` → 由 `publish_status` 映射（见 §2.7） | 无 |
| 任务状态机 | 当前 `JobStatus` + 事件 | 目标状态或具名错误 | `queued→processing→succeeded/failed`；失败可按策略回 `queued`；非法迁移返回 `INVALID_STATE_TRANSITION` | 无 |
| 任务阶段枚举 | 字符串 | `JobStage::{Parsing,Chunking,Embedding,Finalizing}` | 与契约示例 `embedding` 对齐，并补 `finalizing`（KI-D23） | 无 |
| 发布/归档前置规则 | 处理状态、片段数、发布状态 | `Ok(())` 或具名错误 | 仅 `succeeded` 且 `chunk_count > 0` 可发布；仅 `published` 可归档；已发布文档重处理须先归档（KI-D20 默认） | 无 |
| 文档字段纯校验 | 标题/发布单位/文号/版本/日期 | `KnowledgeFieldError{field, reason}` | 必填非空白、按字符数计上限、`effective_from ≤ effective_to`、`campus_id` 必须属 `school_id`（由用例校验） | 无 |
| 切分纯函数 | `Vec<ParsedBlock>` + 切分配置 | `Vec<ChunkDraft>` | 标题/条款边界优先；超长按 `max_chars` 切、`overlap_chars` 重叠；序号从 0 递增；不丢正文 | 无 |
| 条款/标题识别 | 文本行 | `Option<article_no>` / 标题路径 | 中文条款正则（`第X章/第X条/（一）`）与 Markdown 标题；识别不到返回 `None`，**不伪造** | 无 |
| 文件类型判定 | 扩展名 + 声明 MIME + 首字节 | `DetectedFileType` 或错误 | PDF 魔数 `%PDF-`；TXT/MD 需 UTF-8；拒绝 PE/ELF/Mach-O/shebang；三重一致性校验 | 无（标准库） |

**（B）领域端口 `domain/ports.rs`（trait 追加，infrastructure 实现）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| Embedding 端口 | 文本批次 | 向量列表 | 失败返回 `ProviderError`（受控分类，不透传上游报文） | `async-trait` |
| Chat 端口（能力预留，本轮不做问答编排） | 消息列表 | 文本结果 | 同上；仅用于 BE28 配置与错误映射验证 | `async-trait` |
| 文档存储端口 | key + 字节 / key | `()` / 字节 | `put/read/delete`；**不返回绝对路径** | `async-trait` |
| 文档解析端口 | 字节 + 类型 | `ParsedDocument{blocks, page_count}` | TXT/MD/PDF 由实现分派；不支持类型返回具名错误 | `async-trait` |
| 文档仓储端口 | 上传命令 / 过滤 / 分页 | 文档实体、分页结果 | 事务内"建文档 + 建任务"；条件更新状态；片段替换 | `RepoResult` |
| 任务仓储端口 | 领取/心跳/完成/失败 | 任务实体或影响行数 | 条件更新 + `FOR UPDATE SKIP LOCKED`；进行中唯一 | `RepoResult` |
| 审计端口（默认方案 A） | 操作者/动作/资源/元数据 | `()` | 仅落非敏感元数据；失败不阻断主流程（记录告警） | `async-trait` |

**（C）基础设施 `infrastructure/`**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| OpenAI 兼容客户端 | 配置 + 请求 | 向量/文本或 `ProviderError` | 连接/请求超时、有限重试与退避、错误分类、响应维度校验；日志脱敏 | `reqwest` |
| 本地文件存储 | `STORAGE_ROOT` + key | 落盘/读取 | 随机 key、分片写入、目录权限、禁止路径穿越 | `tokio::fs` |
| 文本/PDF 解析器 | 文件字节 | 结构化块 | UTF-8 严格解码；PDF 文本层与页码（PDF 依赖待授权） | 标准库 / 可选 crate |
| 知识库仓储 | SQL 参数 | 领域实体 | 运行时 SQL、参数绑定、事务边界在仓储内 | `sqlx` |
| 文件哈希 | 字节流 | SHA-256 hex | 增量计算（上传落盘时同步计算） | `sha2`（新增） |

**（D）应用层 `application/knowledge.rs` + `application/ingestion.rs`**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 上传受理 | 文件 + 元数据 + `CurrentUser` | `UploadAccepted{document_id, job_id, job_status}` | 角色/范围校验 → 字段校验 → 文件安全检查 → 落盘 → 事务建文档+任务 → 审计 | 端口 |
| 列表/详情/片段 | 过滤 + 分页 + `CurrentUser` | 摘要/详情/片段摘要 | **范围过滤来自角色授权**，不信任请求 `school_id`；跨范围不可见 | 端口 |
| 重新处理 | `document_id` + `CurrentUser` | 新任务或冲突 | 状态前置 → 条件创建新任务（进行中唯一）→ 审计 | 端口 |
| 发布/归档 | `document_id` + `CurrentUser` | 状态视图 | 前置规则 → 条件更新（含幂等）→ 审计 | 端口 |
| 单任务执行 | `job_id` | 成功/失败 | 解析 → 切分 → 批量 Embedding（**事务外**）→ 事务内替换片段 + 置成功；任一步失败置 failed 并保存脱敏原因 | 端口 |

**（E）HTTP 层 `api/knowledge.rs` + `api/router.rs`**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 7 个 Handler | HTTP + `AuthContext` | 统一包络 | 参数解析、调用用例、DTO 转换；无业务计算 | `KnowledgeService` |
| 请求/响应 DTO | — | 显式结构体 | 上传响应、列表、详情、片段、状态视图；**不含向量、存储路径** | `serde` |
| 前置校验中间件 | URI 路径/查询串 | `Ok` 或 400 | 路径 UUID、`status` 枚举、分页边界、日期格式 | `api/knowledge.rs` |
| 路由分组 | 子 Router | 7 条受保护路由 | `route_layer(auth_guard)` + 校验中间件；`DELETE` 不注册（404） | `build_router` |

**（F）Worker `worker/ingestion.rs`**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 轮询循环 | 配置 + 停机信号 | 持续运行 | 并发上限（默认 1）、无任务退避、领取即置 `processing` | `IngestionService` |
| 心跳 | `job_id` | 更新时间 | 处理期间按间隔刷新 `heartbeat_at`，供超时回收判定 | 任务仓储 |
| 超时回收 | 阈值 | 回收数量 | `processing` 且心跳过期 → 失败或重排队（KI-D18） | 任务仓储 |
| 优雅停机 | `watch` 信号 | 已释放 | 停止领取，等待当前任务至多一个请求超时 + 余量 | `tokio` |

**（G）迁移与配置**

| 功能点 | 内容 | 说明 |
|---|---|---|
| `0005_knowledge_base.sql` | `documents`、`document_chunks`、`ingestion_jobs`（默认另含 `audit_logs`，待 KI-D8 裁定） | 编号待 KI-D1 裁定；不写任何种子数据 |
| `AppConfig` 扩展 | `ai_*`、`ingestion_*`、`chunk_*`、`max_request_body_mb` | 全部带安全默认；密钥脱敏 |
| `.env.example` 更新 | 解除 `AI_*` 注释并补默认说明（不含真实值） | 文档变更，需评审 |

## 1.2 存量功能详细分析

> 本节只分析对本特性构成**硬约束**或可直接复用的既有能力，不做逐行代码解读。

### 1.2.1 统一响应包络（`src/error.rs`）

- **接口契约**：成功 `code` 为 HTTP 整数（2xx），无 `error_code`；错误 `code` 与 HTTP 一致，`error_code` 为字符串业务码，`data` 恒为 `null`，`details` 仅参数校验出现。
- **扩展点**：`ApiResponse::with_code` 是私有构造，新增 `accepted` 只需在同类内添加（`src/error.rs:142-154`）；`AppError::Coded` 允许携带任意 `ErrorCode` 并按业务码推导 HTTP 状态，新增领域码无需改动错误分支逻辑。
- **约束**：`ErrorCode::status_code` 是"业务码 → HTTP"的唯一映射点（`src/error.rs:69-89`）；新增码必须同时补 `as_str` 与 `status_code`，否则编译期即失败（`match` 穷尽），这天然阻止"只加枚举不加映射"。
- **安全约束**：`AppError::details()` 仅对 `BadRequest`/`Validation` 返回，领域码不携带 `details`，避免泄露资源存在性（`src/error.rs:306-314`）。

### 1.2.2 鉴权上下文与范围判定（`src/api/auth_middleware.rs`、`src/domain/user.rs`）

- **接口契约**：`AuthContext` 由中间件注入，缺失即 401；`CurrentUser.school_id/campus_id` 来自**学生资料**，知识库管理员没有 `student_profiles` 记录，因此这两个字段通常为 `None`。
- **关键约束（决定设计）**：知识库管理员的可见范围**只能从 `user_roles.scope_type/scope_id` 推导**，不能依赖 `CurrentUser.school_id`。既有 `managed_school_ids` 正是这一口径（`src/domain/repair.rs:486-502`），本特性复用并扩展 `campus` scope。
- **扩展点**：`Scope::covers(school_id, campus_id)` 已支持 `global/school/campus` 三种（`src/domain/user.rs:50-57`），新增知识库范围判定可直接调用，无需修改既有类型。
- **约束**：`system_admin` 在 `can_manage_scope` 中恒为 `true`（`src/domain/user.rs:92-100`），与 KI-D11 "是否允许系统管理员管理文档"直接相关，需显式裁定。

### 1.2.3 仓储与事务范式（`src/domain/ports.rs`、`src/infrastructure/repair_repo.rs`）

- **接口契约**：端口统一返回 `RepoResult<T>`，错误三分类 `Unavailable/Conflict/Database`；`application` 统一 `map_repo_error` 映射为 503/409/500 脱敏（`src/application/repair.rs:379-389`）。
- **事务范式**：写路径在仓储内开启事务，"改数据 + 写事件/子记录"同事务提交，按影响行数判定 `Applied/Conflict/NotFound`（`src/domain/repair.rs:452-459`）。本特性的"建文档 + 建任务""替换片段 + 置任务成功"复用该范式。
- **约束**：**禁止在事务内调用外部模型**（spec §1.4 禁止项 4）。因此"Embedding 调用"必须在事务外完成，事务只负责最终一致写入。
- **约束**：仓储实现使用 SQLx **运行时** API（非编译期 `query!` 宏），因此无 `.sqlx` 离线缓存负担，但 SQL 与列名需人工与迁移保持一致。

### 1.2.4 请求体限制与 multipart（`src/api/router.rs`）

- **现状**：`RequestBodyLimitLayer::new(max_document_size_mb * 1024 * 1024)` 为**全局**层，位于最外层（`src/api/router.rs:23,140`）。
- **约束（KI-D24）**：multipart 边界、字段头会额外占用字节，20 MB 文件本体必然使总请求体 > 20 MB，被中间件提前拒绝；且 tower-http 的 413 响应体不是统一包络。
- **影响**：若只改文件上限而不改请求体上限，AC-KB-01（≤20 MB 上传成功）与 AC-KB-03（超限 413 统一包络）无法同时满足。

### 1.2.5 向量与 pgvector（`database/initdb/01_extensions.sql`、`Cargo.toml`）

- **现状**：沙箱将扩展装入独立 schema `vector` 并修改库级 `search_path`；`pgvector` crate 已启用 `sqlx` feature。
- **约束**：迁移若在**未经 initdb 初始化**的干净库执行，必须自行 `CREATE EXTENSION IF NOT EXISTS vector`（G5 未执行，需实测）。若目标库未授权建扩展，迁移会失败——这属于**部署期显式失败**，优于运行时静默失败。
- **约束**：向量列维度在迁移时固定；运行期配置维度若不一致，必须在写入前失败（`EMBEDDING_DIMENSION_MISMATCH`），不得依赖数据库报错。

### 1.2.6 存储与配置现状

- **现状**：`STORAGE_ROOT` 已解析但**无任何使用方**；仓库无 `storage/` 目录；`.env.example` 注明"本轮未使用"（`.env.example:29-32`）。
- **约束**：本特性是该配置的**首个使用方**，需同时定义目录创建、权限、临时文件、失败清理与"不静态暴露"边界（§2.5）。
- **约束**：`.env` 中 `AI_*` 全部注释（`.env.example:37-43`），因此**任何依赖"启动时必填"的 fail-fast 设计都会导致当前仓库无法启动**；设计采用"惰性校验 + 任务级失败"。

### 1.2.7 进程生命周期（`src/main.rs`）

- **现状**：启动 → 迁移 → `build_router` → `axum::serve`（无优雅停机）；`worker` 模块为空。
- **约束**：Worker 与 API 同进程（KI-D17 默认）时，必须在 `axum::serve` 前启动，并共享同一个 `PgPool` 与停机信号；否则进程退出会留下永久 `processing` 任务。

---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
skinparam componentStyle rectangle

actor "知识库管理员\n(knowledge_admin)" as KBAdmin
actor "系统管理员\n(system_admin，权限待确认)" as SysAdmin
actor "运维/部署人员" as Ops

rectangle "CampusLife 知识库入库组件（B6）" as KB {
  component "管理端文档 API\n/admin/documents*" as API
  component "入库 Worker\n(进程内轮询)" as WK
}

cloud "AI 模型服务\n(OpenAI 兼容 Chat/Embedding)" as AI
database "PostgreSQL + pgvector" as DB
folder "受控本地目录\nSTORAGE_ROOT" as FS
rectangle "B7 检索与问答\n(本轮不实现)" as RAG

KBAdmin --> API : HTTPS + Bearer\n上传/查询/重处理/发布/归档\n(低频，管理操作)
SysAdmin --> API : 同上（是否允许待裁定）
Ops --> KB : 环境变量 + 迁移\n观察任务与日志
API --> DB : 文档/任务/片段/审计\n(每次请求 1–3 次查询)
API --> FS : 写入原文件\n(仅上传，随机 key)
WK --> DB : 领取/心跳/写入\n(每 2s 轮询 + 批量写)
WK --> FS : 读取原文件\n(每任务一次)
WK --> AI : Embedding 批量请求\n(每批 ≤16 片段；Chat 仅能力预留)
KB --> RAG : 已发布片段 + 向量 + 范围\n(B7 消费，非本特性接口)
@enduml
```

**通信与频率说明：**

| 边 | 协议 | 频率/规模 | 约束 |
|---|---|---|---|
| 管理员 → API | HTTPS/JSON + multipart | 低频管理操作 | 一律经 `auth_guard`；上传单文件 ≤20 MB |
| API → PostgreSQL | SQLx 连接池 | 每请求 1–3 次 | 外部模型调用不在事务内 |
| API → 本地存储 | 文件系统 | 仅上传写一次 | 不静态暴露、不返回路径 |
| Worker → AI | HTTPS（OpenAI 兼容） | 每任务 ⌈N/16⌉ 批 | 连接 5s / 请求 30s；有限重试 |
| Worker → PostgreSQL | SQLx 连接池 | 每任务 3–10 次 | 领取用 `FOR UPDATE SKIP LOCKED`；最终写入单事务 |

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "api（HTTP 层）" {
  [knowledge handlers\n7 个] as H
  [validate_document_request\n前置校验] as V
  [router: document_routes] as R
}
package "application（用例层）" {
  [KnowledgeService] as KS
  [IngestionService] as IS
}
package "domain（纯规则/端口）" {
  [knowledge: 状态/切分/校验] as D
  [ports: AI/存储/解析/仓储/审计] as P
}
package "infrastructure（适配）" {
  [OpenAiCompatibleClient\nEmbedding + Chat] as AIA
  [LocalDocumentStorage] as ST
  [TextParser / PdfParser] as PA
  [SqlxKnowledgeRepo / SqlxJobRepo] as RP
  [SqlxAuditRepo] as AU
}
package "worker（后台）" {
  [IngestionWorker] as W
}
database "PostgreSQL+pgvector" as DB
folder "STORAGE_ROOT" as FS
cloud "AI Provider" as AI

R --> V
V --> H
H --> KS
W --> IS
KS --> P
IS --> P
KS --> D
IS --> D
P ..> AIA : 实现
P ..> ST : 实现
P ..> PA : 实现
P ..> RP : 实现
P ..> AU : 实现
AIA --> AI
ST --> FS
RP --> DB
AU --> DB
@enduml
```

**模块职责与依赖方向：**

| 模块 | 职责 | 允许依赖 | 禁止依赖 |
|---|---|---|---|
| `domain/knowledge.rs` | 状态枚举、映射、状态机、切分、字段与文件类型规则 | `uuid`/`chrono` | `sqlx`/`reqwest`/`axum`/`argon2` |
| `domain/ports.rs`（追加） | AI/存储/解析/仓储/审计 trait 与错误类型 | `async-trait`/`uuid`/`chrono` | 任何具体实现 |
| `application/knowledge.rs` | 上传/查询/重处理/发布/归档编排、范围隔离 | `domain` | `sqlx`/`reqwest`/`axum` |
| `application/ingestion.rs` | 单任务执行编排（解析→切分→向量→写入） | `domain` | `sqlx`/`reqwest`/`axum` |
| `infrastructure/*` | 端口实现（HTTP、文件、SQL、解析） | `domain::ports` + 第三方 crate | `api`/`worker` |
| `api/knowledge.rs` | 薄 Handler、DTO、参数校验 | `application`/`domain`/`error` | 直接访问 `sqlx` |
| `worker/ingestion.rs` | 轮询、并发、心跳、回收、停机 | `application` | 直接写 SQL |

### 2.1.3 实现设计

#### 2.1.3.1 上传与任务创建（活动图）

```plantuml
@startuml
start
:接收 multipart 请求;
:校验 Content-Type 与全局请求体上限;
:逐字段读取（字段顺序无关）;
note right
  `file` 可能出现在元数据之后：
  先缓存元数据，文件流写入临时文件
end note
:校验必填字段与日期区间;
:角色 + 学校/校区范围校验;
if (无权限?) then (是)
  :403 / 404（不泄露存在性）;
  stop
endif
:文件安全检查（扩展名 + 声明 MIME + 魔数）;
if (不支持 / 可执行?) then (是)
  :415 UNSUPPORTED_FILE_TYPE;
  :删除临时文件;
  stop
endif
:增量计算 SHA-256 并限制字节数;
if (超过 MAX_DOCUMENT_SIZE_MB?) then (是)
  :413 FILE_TOO_LARGE;
  :删除临时文件;
  stop
endif
if (重复 file_hash + version_label?) then (是)
  :409 DOCUMENT_DUPLICATE（KI-D12 默认）;
  :删除临时文件;
  stop
endif
:临时文件 rename 至最终随机 key;
:事务内插入 documents + ingestion_jobs(queued);
if (事务失败?) then (是)
  :删除已落盘文件;
  :503 / 500（脱敏）;
  stop
endif
:写审计（document.upload）;
:返回 202 {document_id, ingestion_job_id, status:"queued"};
stop
@enduml
```

**关键设计点与理由：**

1. **先落盘后建库**：文件写入使用临时文件 `tmp/{uuid}.part`，全部校验通过后 `rename` 到最终 key，再执行数据库事务。事务失败时删除最终文件，避免"有文件无文档"。与 spec §5.2.1-10 的失败原子性一致。
2. **流式写入与增量哈希**：不把 20 MB 一次性读入内存；读取时累计字节数，超限立即中止（不依赖 `Content-Length`，兼容 chunked）。
3. **事务只包含数据库操作**：文件 IO 在事务外，模型调用完全不在上传路径（上传只建任务）。
4. **字段顺序无关**：multipart 字段顺序不可控，先收集元数据到临时结构，遇到 `file` 即开始流式写入，最后统一校验。

#### 2.1.3.2 入库任务状态机

```plantuml
@startuml
[*] --> queued : 上传成功 / 重处理
queued --> processing : Worker 条件领取\n(SKIP LOCKED, attempts+1)
processing --> succeeded : 片段+向量写入成功\n(单事务)
processing --> failed : 解析/切分/向量失败\n(错误分类落库)
processing --> queued : 失败且 attempts < max\n且错误可重试\n(退避后)
processing --> failed : 心跳超时回收\n(stale > 阈值)
failed --> queued : 管理员 reprocess\n(新任务，旧任务保留)
succeeded --> queued : 管理员 reprocess\n(须先归档，KI-D20)
@enduml
```

- **状态值域**：`queued/processing/succeeded/failed`，数据库 `CHECK` 与领域枚举双层一致。
- **阶段 `stage`**：`parsing → chunking → embedding → finalizing`，每次阶段推进写库（便于详情查询）；`stage` 仅是**当前阶段**，不表示进度百分比。
- **`progress`**：默认**不返回**（`null` 省略）；理由是无法准确测量，spec §5.3.1-4 明令禁止伪造（KI-D23）。
- **非法迁移**：非 `reprocess` 路径直接改状态 → 409 `INVALID_STATE_TRANSITION`（复用既有码）。
- **重试约束**：单次执行内的模型重试（`AI_MAX_RETRIES`）与任务级重试（`attempts`）分开计数；任务级重试仅对可重试错误开放，且需 `next_attempt_at` 到期。

#### 2.1.3.3 单任务执行时序（事务边界）

```plantuml
@startuml
participant "Worker" as W
participant "Parser" as P
participant "Chunker(domain)" as C
participant "EmbeddingProvider" as E
database "PostgreSQL" as DB

W -> DB : 领取：queued→processing（事务1）
W -> DB : stage=parsing（事务2）
W -> P : 读取 storage_key → 解析
P --> W : blocks（正文/页码/标题路径）
W -> DB : stage=chunking + 心跳
W -> C : split(blocks, 配置)
C --> W : chunk drafts（含序号/条款/页码）
loop 每批 ≤ batch_size
  W -> E : embed(texts)（**事务外**，带超时/重试）
  E --> W : vectors 或 ProviderError
  alt 维度不符或错误
    W -> DB : stage=embedding→failed + error_code/message（事务3）
    note right: 不写入任何片段；无伪成功
    stop
  end
end
W -> DB : 事务4：标记旧片段 superseded_at\n+ 插入新片段(向量/模型/维度)\n+ job=succeeded + stage=finalizing + finished_at
note right
  任一步失败 → 整个事务回滚，
  job 置 failed（不回滚已提交的阶段字段）
end note
@enduml
```

- **为什么模型调用必须在事务外**：LLM/Embedding 调用耗时可达秒级，事务持有连接与行锁会拖垮连接池并增加死锁风险；spec §1.4 明令禁止。
- **为什么"插入片段 + 任务成功"必须同事务**：避免"片段已写但任务 failed"或"任务 succeeded 但片段缺失"两种不一致（AC-KB-09/10）。
- **旧片段处理**：重处理时旧片段 `superseded_at = now()`（软失效），不物理删除，保证历史可追溯；默认查询仅取 `superseded_at IS NULL`。

#### 2.1.3.4 发布与归档

```plantuml
@startuml
[*] --> pending_review : 入库成功（succeeded）
pending_review --> published : publish\n(校验 succeeded + chunk_count>0)
published --> archived : archive
pending_review --> archived : archive（允许场景待裁定）
archived --> pending_review : reprocess 后重新入库\n(须先归档 → 默认禁止原地重处理)
@enduml
```

- 发布前置：`processing_status = succeeded` 且 `chunk_count > 0` 且所有片段均有向量（以任务成功为充分条件）；否则 422 `BUSINESS_RULE_VIOLATION`（spec 允许 422/409，设计统一取 422）。
- 幂等：重复 `publish` 已 `published` → 200 且状态不变（默认）；重复 `archive` 已 `archived` → 200。
- 归档不删片段、不删文件；仅改变 `publish_status` 与审计记录。
- 默认可检索条件（供 B7 消费）：`publish_status='published'` + `effective_from <= today`（或空）+ `effective_to >= today`（或空）+ 学校/校区匹配；本特性只保证字段可判定，不做检索实现。

## 2.2 接口设计

### 2.2.1 总体设计

**接口分类与稳定性：**

| 分组 | 端点 | 稳定性 | 说明 |
|---|---|---|---|
| 文档管理（本轮实现） | `GET/POST /api/v1/admin/documents` | 稳定 | 列表 / 上传 |
| 文档管理（本轮实现） | `GET /api/v1/admin/documents/{id}` | 稳定 | 详情 + 最新任务 |
| 文档管理（本轮实现） | `POST .../{id}/reprocess` | 稳定 | 重新处理 |
| 文档管理（本轮实现） | `POST .../{id}/publish` | 稳定 | 审核发布 |
| 文档管理（本轮实现） | `POST .../{id}/archive` | 稳定 | 归档（BE34 明确要求，纳入本轮） |
| 片段只读（P1） | `GET .../{id}/chunks` | 实验 | 默认本轮实现只读；不返回向量（KI-D19） |
| 软删除（P1） | `DELETE .../{id}` | 实验 | **本轮不实现**（不注册路由 → 404） |
| 检索测试（B7） | `POST /api/v1/admin/knowledge/search-test` | 实验 | **本轮不实现**（B7 BE35） |

**路由装配与中间件顺序（新增 `document_routes`）：**

```text
请求
 → RequestBodyLimitLayer（全局：MAX_REQUEST_BODY_MB）
 → CORS / TraceLayer / request_id
 → 413 包络改写（最外层，仅对中间件产生的 413）
 → document_routes
     → validate_document_request（路径 UUID / status / 分页 / 日期；非法 → 400）
     → auth_guard（无 token/会话失效 → 401）
     → Handler（角色 + 范围 → 403/404；业务 → 4xx）
```

- 校验中间件**先于**鉴权，保持与 `repair_routes`/`schedule_routes` 一致的"非法参数不触达数据库、不被 401 掩盖"语义（`src/api/router.rs:57-65,111-115`）。
- `multipart` 的 `Content-Type` 不是 `multipart/form-data` 时返回 400 `VALIDATION_ERROR`（不进入业务层）。

**接口变更策略：** 新增端点走 `/api/v1`，不改变既有端点语义；枚举新增值域只在文档状态/任务状态/阶段上扩展，B7 复用同一枚举，不得复用字面量或改变含义。

**应用层接口签名（不含实现）：**

```rust
impl KnowledgeService {
    pub async fn upload(&self, input: UploadDocumentInput, actor: &CurrentUser)
        -> Result<UploadAccepted, AppError>;
    pub async fn list(&self, filter: DocumentFilter, actor: &CurrentUser, page: Page)
        -> Result<PageResult<DocumentSummary>, AppError>;
    pub async fn detail(&self, document_id: Uuid, actor: &CurrentUser)
        -> Result<DocumentDetail, AppError>;
    pub async fn list_chunks(&self, document_id: Uuid, actor: &CurrentUser)
        -> Result<Vec<ChunkSummary>, AppError>;
    pub async fn reprocess(&self, document_id: Uuid, actor: &CurrentUser)
        -> Result<UploadAccepted, AppError>;
    pub async fn publish(&self, document_id: Uuid, actor: &CurrentUser)
        -> Result<DocumentStatusView, AppError>;
    pub async fn archive(&self, document_id: Uuid, actor: &CurrentUser)
        -> Result<DocumentStatusView, AppError>;
}

impl IngestionService {
    pub async fn process_job(&self, job_id: Uuid) -> Result<(), AppError>;
    pub async fn reclaim_stale(&self) -> Result<usize, AppError>;
}
```

**领域端口签名（不含实现）：**

```rust
#[async_trait]
pub trait EmbeddingProvider: Send + Sync {
    fn model_id(&self) -> &str;
    fn dimensions(&self) -> usize;
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, ProviderError>;
}

#[async_trait]
pub trait ChatProvider: Send + Sync {
    async fn complete(&self, messages: &[ChatMessage]) -> Result<String, ProviderError>;
}

#[async_trait]
pub trait DocumentStorage: Send + Sync {
    async fn put(&self, key: &str, bytes: &[u8]) -> Result<(), StorageError>;
    async fn read(&self, key: &str) -> Result<Vec<u8>, StorageError>;
    async fn delete(&self, key: &str) -> Result<(), StorageError>;
}

#[async_trait]
pub trait DocumentParser: Send + Sync {
    async fn parse(&self, bytes: &[u8], kind: DetectedFileType)
        -> Result<ParsedDocument, ParseError>;
}
```

> `ProviderError`/`StorageError`/`ParseError` 均定义在 `domain/ports.rs`，只含受控分类（`NotConfigured`/`Unauthorized`/`RateLimited`/`Timeout`/`Upstream`/`InvalidResponse`/`DimensionMismatch`/`Unsupported`/`Corrupt`/`Io`），**不携带上游报文、URL、密钥**。

### 2.2.2 接口清单

#### （1）`POST /api/v1/admin/documents` 上传文档

- **业务说明**：接收规章文件与元数据，完成安全检查与落盘，创建 `documents` 与 `ingestion_jobs(queued)`，异步返回。
- **请求**：`multipart/form-data`，字段见下表。
- **前置条件**：已认证；具备 `knowledge_admin`（默认含 `system_admin`，KI-D11）；`school_id` 在其授权范围内；`campus_id`（若给）属于 `school_id`。
- **后置条件**：文件已落盘（随机 key）；`documents` 一行、`ingestion_jobs` 一行（`queued`）；审计一条；响应 `202`。
- **异常映射**：必填/日期非法 → 400 `VALIDATION_ERROR`；越权 → 403 `FORBIDDEN`；超限 → 413 `FILE_TOO_LARGE`；类型/魔数不符 → 415 `UNSUPPORTED_FILE_TYPE`；重复 → 409 `DOCUMENT_DUPLICATE`；存储不可写/DB 不可用 → 503 `SERVICE_UNAVAILABLE`。

| 字段 | 类型 | 必填 | 校验 |
|---|---|:---:|---|
| `file` | file | 是 | 扩展名 ∈ {txt, md, pdf}；声明 MIME 与魔数一致；≤ `MAX_DOCUMENT_SIZE_MB`；非可执行 |
| `title` | string | 是 | 去空白后 1–200 字符 |
| `issuing_authority` | string | 是 | 去空白后 1–200 字符 |
| `school_id` | UUID | 是 | 存在且在授权范围 |
| `campus_id` | UUID/null | 否 | 属于 `school_id` |
| `document_no` | string/null | 否 | ≤100 字符 |
| `effective_from` | date/null | 否 | `YYYY-MM-DD` |
| `effective_to` | date/null | 否 | `YYYY-MM-DD`；与 `effective_from` 同时存在时 `from ≤ to` |
| `version_label` | string/null | 否 | ≤50 字符 |

**调用示例（真实 HTTP 请求/响应，非伪代码）：**

```http
POST /api/v1/admin/documents HTTP/1.1
Authorization: Bearer <access_token>
Content-Type: multipart/form-data; boundary=----demo

------demo
Content-Disposition: form-data; name="title"

学生手册（2026 版）
------demo
Content-Disposition: form-data; name="issuing_authority"

教务处
------demo
Content-Disposition: form-data; name="school_id"

<school_uuid>
------demo
Content-Disposition: form-data; name="file"; filename="handbook.md"
Content-Type: text/markdown

<文件字节>
------demo--
```

```json
{
  "code": 202,
  "message": "已受理，后台处理中",
  "data": {
    "document_id": "<uuid>",
    "ingestion_job_id": "<uuid>",
    "status": "queued"
  },
  "request_id": "req_<uuid>"
}
```

> **`status` 语义待裁定（KI-D5 附注）**：该值是**入库任务状态**，不是文档状态。设计默认保留契约字段名 `status` 以兼容前端，同时在 DTO 内增加 `document_status`（值为 `uploaded`）消除歧义；是否在契约中改名为 `job_status` 需评审（§2.9 KI-D5）。

#### （2）`GET /api/v1/admin/documents` 列表

- **业务说明**：分页返回授权范围内文档及最新任务摘要。
- **前置条件**：已认证 + 知识库管理角色。
- **后置条件**：仅返回范围内数据；跨校不可见。
- **异常映射**：非法分页/枚举/日期 → 400 `VALIDATION_ERROR`；DB 不可用 → 503。

| 参数 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `status` | string | 空 | 六值之一；未知值 → 400 |
| `school_id` | UUID | 空 | 必须是授权范围；显式越权 → 403 |
| `campus_id` | UUID | 空 | 与 `school_id` 组合过滤 |
| `keyword` | string | 空 | 仅匹配 `title` / `document_no`（不检索片段正文） |
| `effective_date` | date | 空 | 命中 `[effective_from, effective_to]`（空端视为无界） |
| `page` | int | 1 | ≥1，否则 400 |
| `page_size` | int | 20 | 1–100，否则 400 |

```json
{
  "code": 200,
  "message": "请求成功",
  "data": {
    "items": [
      {
        "id": "<uuid>",
        "title": "学生手册（2026 版）",
        "document_no": null,
        "issuing_authority": "教务处",
        "school_id": "<uuid>",
        "campus_id": null,
        "version_label": "2026",
        "status": "pending_review",
        "job": { "id": "<uuid>", "status": "succeeded", "stage": "finalizing", "error_message": null },
        "chunk_count": 42,
        "effective_from": "2026-09-01",
        "effective_to": null,
        "created_at": "2026-11-04T12:00:00Z"
      }
    ],
    "page": 1,
    "page_size": 20,
    "total": 1
  },
  "request_id": "req_<uuid>"
}
```

#### （3）`GET /api/v1/admin/documents/{document_id}` 详情

- **业务说明**：文档元数据 + 最新任务状态（阶段、尝试次数、脱敏错误、片段数）。
- **前置条件**：已认证 + 角色 + 文档在授权范围。
- **后置条件**：不返回 `storage_key`、绝对路径、向量。
- **异常映射**：不存在/不可见 → 404 `NOT_FOUND`；DB 不可用 → 503。

```json
{
  "code": 200,
  "message": "请求成功",
  "data": {
    "document": {
      "id": "<uuid>", "title": "学生手册（2026 版）",
      "document_no": null, "issuing_authority": "教务处",
      "school_id": "<uuid>", "campus_id": null, "version_label": "2026",
      "status": "processing", "chunk_count": 0,
      "file_type": "md", "file_size": 20480,
      "effective_from": "2026-09-01", "effective_to": null,
      "created_at": "2026-11-04T12:00:00Z", "published_at": null
    },
    "job": {
      "id": "<uuid>", "status": "processing", "stage": "embedding",
      "attempts": 1, "max_attempts": 3,
      "error_code": null, "error_message": null,
      "started_at": "2026-11-04T12:00:05Z", "finished_at": null
    }
  },
  "request_id": "req_<uuid>"
}
```

> `progress` 默认**不出现**（KI-D23）；若将来引入真实估算再补，且必须标注估算口径。

#### （4）`GET /api/v1/admin/documents/{document_id}/chunks` 片段只读（P1）

- **业务说明**：返回片段正文摘要与来源元数据，供管理员核对切分质量。
- **前置条件**：同上。
- **后置条件**：不返回 `embedding` 原始向量。
- **异常映射**：404/503 同上。

```json
{
  "code": 200,
  "message": "请求成功",
  "data": {
    "items": [
      {
        "id": "<uuid>", "chunk_index": 0,
        "heading_path": "第三章 > 第十二条", "article_no": "第十二条",
        "page_no": 3, "excerpt": "学生申请缓考须在考前提交……",
        "embedding_model": "BAAI/bge-m3", "embedding_dimensions": 1024
      }
    ],
    "total": 42
  },
  "request_id": "req_<uuid>"
}
```

#### （5）`POST /api/v1/admin/documents/{document_id}/reprocess` 重新处理

- **业务说明**：为失败/内容有误的文档创建新任务，重跑解析→切分→向量化。
- **前置条件**：已认证 + 角色 + 范围；文档无进行中任务；已发布文档须先归档（KI-D20 默认）。
- **后置条件**：新 `ingestion_jobs` 行（`queued`），旧任务保留；旧片段在成功后软失效；审计一条。
- **异常映射**：有进行中任务 → 409 `INGESTION_JOB_BUSY`；状态不允许（如 archived→直接重处理）→ 409 `INVALID_STATE_TRANSITION`；404/503 同上。

```json
{
  "code": 202,
  "message": "已受理，后台处理中",
  "data": { "document_id": "<uuid>", "ingestion_job_id": "<new_uuid>", "status": "queued" },
  "request_id": "req_<uuid>"
}
```

#### （6）`POST /api/v1/admin/documents/{document_id}/publish` 发布

- **业务说明**：审核通过后进入默认可检索集合。
- **前置条件**：`processing_status = succeeded` 且片段数 > 0；角色 + 范围。
- **后置条件**：`publish_status = published`，记录 `published_by/published_at`；审计一条；幂等。
- **异常映射**：未完成入库 → 422 `BUSINESS_RULE_VIOLATION`；非法迁移 → 409 `INVALID_STATE_TRANSITION`；403/404/503。

```json
{
  "code": 200,
  "message": "发布成功",
  "data": { "id": "<uuid>", "status": "published", "published_at": "2026-11-04T12:30:00Z" },
  "request_id": "req_<uuid>"
}
```

#### （7）`POST /api/v1/admin/documents/{document_id}/archive` 归档

- **业务说明**：退出默认可检索集合，保留片段与历史。
- **前置条件**：`publish_status = published`（是否允许 `pending_review` 归档见 KI-D19）。
- **后置条件**：`publish_status = archived`；不删片段/文件；审计一条；幂等。
- **异常映射**：非法迁移 → 409 `INVALID_STATE_TRANSITION`；403/404/503。

```json
{
  "code": 200,
  "message": "归档成功",
  "data": { "id": "<uuid>", "status": "archived", "archived_at": "2026-11-04T13:00:00Z" },
  "request_id": "req_<uuid>"
}
```

#### （8）`DELETE /api/v1/admin/documents/{document_id}`（P1，本轮不实现）

不注册路由，返回统一 404 `NOT_FOUND`。理由：历史引用保护策略（软删除 vs 物理删除）未裁定，且 BE34 未要求。

## 2.3 数据模型

### 2.3.1 设计目标

1. **可追溯**：每个片段可回溯到文档、版本标识、学校/校区、发布单位、标题路径、条款、页码与序号；重处理不物理删除旧片段。
2. **可判定**：为 B7 提供"是否可进入默认检索"的全部字段（发布状态 + 有效期 + 范围），不依赖运行时推断。
3. **模型隔离**：向量与 `embedding_model`/`embedding_dimensions` 强绑定；不同模型/维度不得混入同一比较空间。
4. **一致性**：片段与任务状态在最终写入中同事务；进行中任务唯一；重复上传/重处理不产生重复片段。
5. **兼容性**：只新增 `0005`，不改 `0001`–`0004`；不写种子数据；字段类型与既有 `uuid/text/timestamptz` 风格一致。
6. **容量目标**：文档 ≤1 万、片段 ≤100 万量级（初赛规模）；不做向量索引调优（KI-D15）。

### 2.3.2 模型实现

```plantuml
@startuml
class Document {
  id : Uuid
  school_id : Uuid
  campus_id : Option<Uuid>
  title : String
  document_no : Option<String>
  issuing_authority : String
  version_label : Option<String>
  original_file_name : String
  storage_key : String
  file_hash : String
  mime_type : String
  file_ext : String
  size_bytes : i64
  processing_status : ProcessingStatus
  publish_status : PublishStatus
  effective_from : Option<NaiveDate>
  effective_to : Option<NaiveDate>
  uploaded_by : Uuid
  published_by : Option<Uuid>
  published_at : Option<DateTime<Utc>>
  archived_at : Option<DateTime<Utc>>
  created_at : DateTime<Utc>
  updated_at : DateTime<Utc>
  + display_status(job: Option<IngestionJob>) : DocumentStatus
}

class DocumentChunk {
  id : Uuid
  document_id : Uuid
  document_version : Option<String>
  chunk_index : i32
  content : String
  heading_path : Option<String>
  article_no : Option<String>
  page_no : Option<i32>
  embedding : Option<Vec<f32>>
  embedding_model : Option<String>
  embedding_dimensions : Option<i32>
  superseded_at : Option<DateTime<Utc>>
  created_at : DateTime<Utc>
}

class IngestionJob {
  id : Uuid
  document_id : Uuid
  status : JobStatus
  stage : Option<JobStage>
  attempts : i32
  max_attempts : i32
  error_code : Option<String>
  error_message : Option<String>
  next_attempt_at : Option<DateTime<Utc>>
  heartbeat_at : Option<DateTime<Utc>>
  started_at : Option<DateTime<Utc>>
  finished_at : Option<DateTime<Utc>>
  created_at : DateTime<Utc>
  updated_at : DateTime<Utc>
}

class ChunkDraft {
  chunk_index : i32
  content : String
  heading_path : Option<String>
  article_no : Option<String>
  page_no : Option<i32>
}

class ParsedBlock {
  text : String
  heading_level : Option<u8>
  heading_text : Option<String>
  article_no : Option<String>
  page_no : Option<i32>
}

Document "1" --> "0..*" DocumentChunk : 拥有（软失效保留）
Document "1" --> "1..*" IngestionJob : 处理历史（保留）
DocumentChunk ..> ChunkDraft : 由切分生成
ParsedBlock ..> ChunkDraft : 构成来源
@enduml
```

> 类图仅表达领域对象与关系，不含映射细节；技术字段（如 `id`）按模板要求在持久化层说明，但其生命周期（创建/软失效）在此表达。

**新增迁移 `0005_knowledge_base.sql`（编号待 KI-D1 裁定）表清单：**

| 表 | 列（类型/约束） | 索引/唯一约束 |
|---|---|---|
| `documents` | `id uuid PK`；`school_id uuid NOT NULL → schools(id) ON DELETE RESTRICT`；`campus_id uuid NULL → campuses(id) RESTRICT`；`title text`（1–200 字符）；`document_no text NULL`（≤100）；`issuing_authority text`（1–200）；`version_label text NULL`（≤50）；`original_file_name text`（≤255）；`storage_key text NOT NULL`；`file_hash text NOT NULL`（64 hex）；`mime_type text NOT NULL`；`file_ext text NOT NULL`（`txt/md/pdf`）；`size_bytes bigint NOT NULL`（>0）；`processing_status text`（`uploaded/processing/succeeded/failed`）；`publish_status text DEFAULT 'pending_review'`（`pending_review/published/archived`）；`effective_from/effective_to date NULL`；`uploaded_by uuid NOT NULL → users(id) RESTRICT`；`published_by uuid NULL → users(id) SET NULL`；`published_at/archived_at timestamptz NULL`；`created_at/updated_at timestamptz` | `UNIQUE(storage_key)`；`UNIQUE(school_id, file_hash, coalesce(version_label,''))`；`INDEX(school_id, publish_status, created_at DESC)`；`INDEX(school_id, campus_id, effective_from, effective_to)`；`CHECK(effective_from IS NULL OR effective_to IS NULL OR effective_from <= effective_to)` |
| `document_chunks` | `id uuid PK`；`document_id uuid NOT NULL → documents(id) RESTRICT`；`document_version text NULL`；`chunk_index integer NOT NULL ≥0`；`content text NOT NULL`；`heading_path text NULL`；`article_no text NULL`；`page_no integer NULL ≥1`；`embedding vector(1024) NULL`；`embedding_model text NULL`；`embedding_dimensions integer NULL`；`superseded_at timestamptz NULL`；`created_at timestamptz` | `UNIQUE(document_id, chunk_index) WHERE superseded_at IS NULL`（部分唯一）；`INDEX(document_id, superseded_at, chunk_index)`；`CHECK(embedding/embedding_model/embedding_dimensions 同为 NULL 或同为非 NULL)`；**不建** HNSW/IVFFlat（KI-D15） |
| `ingestion_jobs` | `id uuid PK`；`document_id uuid NOT NULL → documents(id) RESTRICT`；`status text`（`queued/processing/succeeded/failed`）；`stage text NULL`（`parsing/chunking/embedding/finalizing`）；`attempts int DEFAULT 0`；`max_attempts int DEFAULT 3`；`error_code text NULL`；`error_message text NULL`；`next_attempt_at timestamptz NULL`；`heartbeat_at timestamptz NULL`；`started_at/finished_at timestamptz NULL`；`created_at/updated_at timestamptz` | `UNIQUE(document_id) WHERE status IN ('queued','processing')`（进行中唯一）；`INDEX(status, next_attempt_at, created_at)` |
| `audit_logs`（默认方案 A，待 KI-D8） | `id uuid PK`；`actor_id uuid NOT NULL → users(id) RESTRICT`；`action text NOT NULL`；`resource_type text NOT NULL`；`resource_id uuid NOT NULL`；`metadata jsonb NULL`；`request_id text NULL`；`created_at timestamptz` | `INDEX(resource_type, resource_id, created_at DESC)`；`INDEX(actor_id, created_at DESC)` |

**向量列与配置维度的关系（必须显式失败）：**

- 迁移把列固定为 `vector(1024)`（对应 BAAI/bge-m3，D-05 暂定）。
- 运行期 `AI_EMBEDDING_DIMENSIONS` 与列宽不一致时：**入库前**返回 `EMBEDDING_DIMENSION_MISMATCH`，任务 failed，且**不写任何片段**。
- 切换模型/维度需新增迁移（新列或新表），禁止在同一列混合不同维度。

**迁移安全与幂等：**

- 所有建表使用 `CREATE TABLE IF NOT EXISTS`，索引使用 `CREATE INDEX IF NOT EXISTS`，与 `0004` 风格一致。
- 迁移首部执行 `CREATE EXTENSION IF NOT EXISTS vector`；若目标库无权限，迁移显式失败并给出可执行提示（AC-KB-18），不允许运行时静默失败。
- 不写入任何业务数据/种子（对齐《数据库设计》§10）。

**旧片段软失效语义（关键决策）：**

- `superseded_at IS NULL` 表示"当前有效片段"；重处理成功后旧片段被置为 `superseded_at = now()`。
- 好处：满足"禁止物理删除仍被引用的片段"（spec §5.7.1-10），且重处理不叠加重复片段（AC-KB-15）。
- 代价：片段表随重处理次数增长；需在 KI-D6/KI-D20 裁定后确定保留期限与清理策略（默认不清理）。

**持久化策略（不写表结构细节）：**

- 文档与任务的写入在同一事务（上传）；片段替换与任务成功在同一事务（入库完成）。
- 任务领取使用 `SELECT ... FOR UPDATE SKIP LOCKED` + 条件更新，保证多实例/并发不重复领取。
- `storage_key` 只存相对 key（如 `documents/2026/11/{uuid}.md`），绝不存绝对路径。
## 2.4 配置、依赖与环境变量

### 2.4.1 `AppConfig` 新增字段

> **重要取舍**：当前 `.env` 的 `AI_*` 全部为注释（实测），因此**不在启动期对 AI 配置 fail-fast**，否则仓库无法启动。改为"配置解析允许缺失 + 首次入库前校验"，缺失时任务失败为 `MODEL_NOT_CONFIGURED`，且**不发起任何外部请求**（对齐 spec §5.1.1-2）。这与既有 `AUTH_*`/`CAPTCHA_*` 的"默认值 + 边界校验"风格一致。

| 环境变量 | 类型 | 默认 | 约束 | 用途 |
|---|---|---:|---|---|
| `AI_PROVIDER` | string | `openai_compatible` | 受控值；未知值启动告警并回退默认 | 供应商标识（仅诊断，不进入业务分支） |
| `AI_BASE_URL` | string | 空 | 必须以 `http://`/`https://` 开头 | 模型服务基础地址 |
| `AI_API_KEY` | string | 空 | **只在内存**；`Debug` 输出 `<redacted>` | 鉴权 |
| `AI_CHAT_MODEL` | string | 空 | 仅 Chat 调用时必填 | 对话模型（本轮能力预留） |
| `AI_EMBEDDING_MODEL` | string | 空 | 入库必填 | 向量模型标识（写入片段） |
| `AI_EMBEDDING_DIMENSIONS` | u32 | `1024` | 必须等于列宽 1024，否则入库前失败 | 与迁移向量列一致 |
| `AI_CONNECT_TIMEOUT_SECONDS` | u64 | `5` | ≥1 | TCP/TLS 连接超时 |
| `AI_REQUEST_TIMEOUT_SECONDS` | u64 | `30` | ≥5 | 单次请求总超时 |
| `AI_MAX_RETRIES` | u32 | `2` | 0–5 | 单次执行内可重试错误的最大重试次数 |
| `AI_EMBEDDING_BATCH_SIZE` | usize | `16` | 1–64 | 每批片段数（受请求体与上下文限制） |
| `INGESTION_WORKER_ENABLED` | bool | `true` | `true/false` | 是否随 API 启动 Worker |
| `INGESTION_WORKER_CONCURRENCY` | usize | `1` | 1–2；超配启动失败 | 同时处理任务数 |
| `INGESTION_POLL_INTERVAL_MS` | u64 | `2000` | ≥500 | 空队列轮询间隔（含退避上限） |
| `INGESTION_MAX_ATTEMPTS` | i32 | `3` | 1–10 | 任务级最大尝试次数 |
| `INGESTION_STALE_SECONDS` | u64 | `900` | ≥120 | 心跳过期回收阈值 |
| `INGESTION_HEARTBEAT_SECONDS` | u64 | `30` | ≥5，且 < stale/3 | 心跳间隔 |
| `CHUNK_MAX_CHARS` | usize | `1000` | 300–2000 | 片段最大字符数（KI-D13） |
| `CHUNK_OVERLAP_CHARS` | usize | `150` | 0–`max/2` | 重叠字符数 |
| `CHUNK_MIN_CHARS` | usize | `50` | ≥1 | 低于该值的碎片并入相邻片段 |
| `MAX_REQUEST_BODY_MB` | u64 | `MAX_DOCUMENT_SIZE_MB + 5` | ≥`MAX_DOCUMENT_SIZE_MB` | 全局请求体上限（KI-D24） |

**`Debug` 脱敏要求**：`AppConfig` 的手写 `Debug`（`src/config.rs:40-66`）必须新增 `ai_api_key: "<redacted>"`、`ai_base_url` 原样（不含凭据）、其余数值原样；禁止 `derive(Debug)` 直接输出。

**校验失败语义**：数值越界/类型非法 → `ConfigError::InvalidValue`（沿用既有 `parse_bounded`/`parse_ranged`，`src/config.rs:210-261`）；`CONCURRENCY > 2`、`overlap > max/2`、`dimensions != 1024` 属于"配置非法"，在**首次入库前**返回可读错误并置任务失败，不在启动期阻断。

### 2.4.2 新增依赖

| 依赖 | 用途 | 是否必须 | 授权状态 | 备注 |
|---|---|---|---|---|
| `sha2`（`0.10`） | 上传文件 SHA-256（`file_hash` 去重） | 必须 | **需用户确认新增** | 纯 Rust、无 C 依赖；替代方案（自实现哈希）不可接受 |
| `pdf-extract`（或等价文本层解析 crate） | 文字型 PDF 正文与页码 | 条件必须 | **缺失授权（KI-D4）** | 未授权时首版仅 TXT/MD；PDF 上传返回 415 或任务失败"PDF 解析未启用" |
| `reqwest` 增加 `multipart` feature | 集成测试构造上传请求 | 测试用 | 需确认 feature 变更 | 若不允许，测试可手工构造 multipart body，但可读性差 |
| `tokio`（已启用 `full`） | 文件 IO、信号、`watch` | 已有 | — | 无需变更 |
| `axum`（已启用 `multipart`） | 服务端上传解析 | 已有 | — | 无需变更 |
| `pgvector` + `sqlx` | 向量读写 | 已有 | — | 无需变更 |

> **不引入**：异步任务队列（Redis/Celery 类）、对象存储 SDK、独立调度框架；理由是本轮为单体进程内 Worker（KI-D17），引入外部中间件会扩大部署面且无需求。

### 2.4.3 `.env.example` 变更（文档变更，需评审）

- 解除 `AI_*` 注释，写入**安全默认与说明**，`AI_API_KEY` 保持空值并注明"本地填写，禁止提交"。
- 新增 `INGESTION_*`、`CHUNK_*`、`MAX_REQUEST_BODY_MB` 注释示例。
- 保持 `STORAGE_ROOT`/`MAX_DOCUMENT_SIZE_MB` 不变；更新"本轮未使用"为"知识库入库使用"。

## 2.5 存储路径与安全边界

**目录布局（相对 `STORAGE_ROOT`）：**

```text
STORAGE_ROOT/
  documents/<yyyy>/<mm>/<uuid>.{txt|md|pdf}   # 最终文件，key 即相对路径
  tmp/<uuid>.part                              # 上传临时文件（成功后 rename，失败即删）
```

**设计规则：**

1. **文件名不可控**：最终名由服务端生成 UUID + **检测出的**扩展名；原始文件名只存 `original_file_name` 元数据，永不参与路径拼接。
2. **扩展名由检测结果决定**：`DetectedFileType` → `md/txt/pdf`，避免用用户扩展名写入（防 `.php`/`.exe` 落地）。
3. **路径穿越防护**：读取/写入前校验 key 只含 `[a-zA-Z0-9/_.-]` 且不含 `..`、不以 `/` 开头；解析后的绝对路径必须位于 `STORAGE_ROOT` 规范化路径之下（`canonicalize` + 前缀比较）。
4. **不静态暴露**：`build_router` 不注册 `ServeDir`/`ServeFile`；响应与日志不返回绝对路径、不返回 `storage_key`。
5. **权限**：启动时 `create_dir_all`，Unix 下设置目录 `0700`、文件 `0600`（`std::os::unix::fs::PermissionsExt`）；Windows 依赖部署目录 ACL（明确标注"未在 Windows 做 ACL 硬化"，KI-D16）。
6. **可写性检查**：启动时仅告警（不阻断启动）；上传/读取时失败返回 `STORAGE_UNAVAILABLE` → 503（`SERVICE_UNAVAILABLE`）。
7. **失败清理**：任何校验/事务失败都删除临时文件与已 rename 的文件；孤儿文件（DB 无记录）由后续运维脚本依据 `documents.storage_key` 反查清理（脚本不在本轮范围，KI-D16）。
8. **不删除业务文件**：归档、重处理、软失效均不删除原文件；删除策略待 KI-D16 裁定。

**上传安全检查（三重校验，缺一不可）：**

| 检查 | 依据 | 拒绝条件 |
|---|---|---|
| 扩展名白名单 | 文件名后缀（仅作初筛） | 不在 `txt/md/pdf` |
| 声明 MIME | `Content-Type`（不可信） | 不在允许集合，或与检测类型冲突 |
| 内容魔数/结构 | 首 1 KB 字节 | PDF 非 `%PDF-`；文本非合法 UTF-8；命中 `MZ`/`\x7fELF`/Mach-O/`#!` |
| 大小 | 实际读取字节数 | `size_bytes == 0` 或 `> MAX_DOCUMENT_SIZE_MB` |

> 错误响应统一为"不支持的文件类型"，**不返回检测细节**（避免探测绕过），但审计日志记录内部分类（不含正文）。

## 2.6 Worker 并发与重试策略

| 项 | 默认 | 说明 |
|---|---|---|
| 运行方式 | **进程内**（`main.rs` spawn） | KI-D17；预留独立 bin 复用同一 `IngestionService` |
| 并发度 | 1（可配 1–2） | 每个并发槽独立轮询；同一文档由"进行中唯一约束"保证不重复处理 |
| 领取 | `SELECT id ... WHERE status='queued' AND (next_attempt_at IS NULL OR next_attempt_at <= now()) ORDER BY created_at LIMIT 1 FOR UPDATE SKIP LOCKED` + 条件更新 | 多实例/多槽安全；0 行即跳过 |
| 轮询退避 | 有任务立即继续；无任务 2s → 4s → 5s 上限 | 避免空转与数据库压力 |
| 单次调用重试 | `AI_MAX_RETRIES=2`，指数退避 200ms/800ms + 抖动 | 仅 `RateLimited`/`Upstream5xx`/`Timeout`；401/403/400 **不重试** |
| 任务级重试 | 失败且 `attempts < max_attempts` 且错误可重试 → `queued` + `next_attempt_at = now() + backoff(30s × attempts)` | 达到上限 → `failed`，不再自动领取 |
| 心跳 | 每 30s 更新 `heartbeat_at`；阶段切换时也更新 | 供 stale 回收判定 |
| 超时回收 | 每轮附带执行：`processing` 且 `heartbeat_at < now() - 900s` → 按 attempts 决定 `queued` 或 `failed`（`error_code=INGESTION_TIMEOUT`） | 进程崩溃/卡死不永久占用 |
| 优雅停机 | `watch` 通道；停止领取；当前任务最多等待 `AI_REQUEST_TIMEOUT + 30s`；超时则由 stale 机制回收 | 与 `axum` 优雅停机共用同一信号 |
| 数据库不可用 | 轮询失败退避（5s 起，上限 60s），不丢任务、不退出进程 | 状态查询仍返回 503 |
| 失败可见 | `error_code` + 脱敏 `error_message`；不写堆栈/路径/密钥/正文 | AC-ERR-06/09 |

**任务执行内的错误分类（写库值）：**

| `error_code` | 触发 | 可重试 |
|---|---|---|
| `MODEL_NOT_CONFIGURED` | 缺少 base_url/key/model/dimensions | 否（需补配置后手动重处理） |
| `MODEL_PROVIDER_ERROR` | 401/403、非法 JSON、缺字段、上游 5xx 超限 | 401/403 否；5xx 是 |
| `RATE_LIMITED` | 429 超限 | 是 |
| `UPSTREAM_TIMEOUT` | 连接/请求超时 | 是 |
| `EMBEDDING_DIMENSION_MISMATCH` | 返回维度 ≠ 配置/列宽 | 否 |
| `DOCUMENT_PARSE_FAILED` | 编码非法、损坏/加密 PDF、空正文 | 否（重处理无意义，需重传） |
| `UNSUPPORTED_FILE_TYPE` | 扫描件/无文字层/DOCX | 否 |
| `STORAGE_UNAVAILABLE` | 文件缺失或不可读 | 是（有限） |
| `INTERNAL_ERROR` | 未分类异常（不写详情） | 是（有限） |

## 2.7 错误码与对外状态映射

### 2.7.1 状态映射（对外单一 `status`）

> 内部为**处理状态 + 发布状态双字段**（《数据库设计》§7 建议），对外为**单一六值**（契约 §6.3）。映射必须唯一、可判定、无歧义。

| 优先级 | 内部条件 | 对外 `status` |
|---:|---|---|
| 1 | `processing_status = failed` | `failed` |
| 2 | `processing_status = processing` | `processing` |
| 3 | `processing_status = uploaded`（含 `queued` 任务） | `uploaded` |
| 4 | `processing_status = succeeded` 且 `publish_status = pending_review` | `pending_review` |
| 5 | `processing_status = succeeded` 且 `publish_status = published` | `published` |
| 6 | `processing_status = succeeded` 且 `publish_status = archived` | `archived` |

- 该顺序保证"处理中优先于历史发布态"，避免已归档文档重处理时对外显示 `archived` 而实际正在处理。
- `uploaded` 仅在上传后、Worker 尚未领取时出现；`queued` **不是**文档状态，只出现在上传响应的任务字段中。

### 2.7.2 错误码新增与复用

| `error_code` | HTTP | 触发 | 新增/复用 |
|---|---:|---|---|
| `DOCUMENT_DUPLICATE` | 409 | 同 `school_id + file_hash + version_label` 已存在 | **新增** |
| `INGESTION_JOB_BUSY` | 409 | 同文档已有 `queued/processing` 任务 | **新增** |
| `DOCUMENT_PARSE_FAILED` | 422 | 解析/切分失败（空正文、损坏、编码） | **新增**（任务 `error_code` 同时使用） |
| `MODEL_NOT_CONFIGURED` | 503 | 缺少模型配置即触发入库 | **新增** |
| `EMBEDDING_DIMENSION_MISMATCH` | 422 | 向量维度与配置/列宽不符 | **新增** |
| `NOT_FOUND` | 404 | 文档/任务不存在或不可见 | 复用 |
| `INVALID_STATE_TRANSITION` | 409 | 发布/归档/重处理的前置状态不满足 | 复用 |
| `FILE_TOO_LARGE` | 413 | 文件超限 / 全局请求体超限 | 复用 |
| `UNSUPPORTED_FILE_TYPE` | 415 | 类型/魔数/可执行文件 | 复用 |
| `MODEL_PROVIDER_ERROR` / `RATE_LIMITED` / `UPSTREAM_TIMEOUT` | 502/429/504 | 模型上游异常 | 复用（主要作为任务 `error_code`，接口一般不直接返回） |
| `SERVICE_UNAVAILABLE` | 503 | 数据库/存储不可用 | 复用 |
| `VALIDATION_ERROR` | 400 | 字段/分页/日期/枚举非法 | 复用 |

> **评审建议（减少码膨胀）**：`DOCUMENT_NOT_FOUND`/`INGESTION_JOB_NOT_FOUND` 与 `NOT_FOUND` 语义重合、`DOCUMENT_INVALID_STATE` 与 `INVALID_STATE_TRANSITION` 重合，因此**默认不新增这 3 个码**；若前端需要按资源类型分支，再在契约评审中追加（KI-D7 附注）。

## 2.8 测试与验证策略

### 2.8.1 四层测试（必须分开汇报，不得合并为"通过"）

| 层 | 范围 | 位置 | 运行条件 | 当前状态 |
|---|---|---|---|---|
| L1 纯规则单测 | 状态映射、任务状态机、切分（标题/条款/重叠/序号）、字段校验、文件类型判定、配置解析与脱敏 | `src/domain/knowledge.rs`、`src/config.rs`、`src/api/knowledge.rs` 的 `#[cfg(test)]` | `cargo test --lib` | 待实现 |
| L2 受控替身链路 | 上传→Worker→片段→发布→归档；429/401/超时/维度不符注入；无"伪成功" | `tests/support/`（`FakeEmbeddingProvider`、`FakeStorage`、可选内存仓储）+ `tests/knowledge_api.rs` | `cargo test` | 待实现（**不代表真实模型可用**） |
| L3 真实数据库 | 同上全链路 + 并发重处理/并发发布 + 迁移回归 | `tests/knowledge_api.rs`（`#[ignore]`）、`tests/migration_smoke.rs`（`#[ignore]`） | `DATABASE_URL=... cargo test -- --ignored` | **未执行**（需沙箱库） |
| L4 真实外部服务 | G1–G6 | 手工验证脚本/运维记录 | 真实 key + 真实 PDF + 干净库 | **全部未执行（阻塞）** |

### 2.8.2 验收项 → 测试映射（节选）

| 验收 | 验证方式 | 层 |
|---|---|---|
| AC-KB-01 合法 MD/TXT 上传 202 | 真实库 + 无库（401/503 前置） | L2/L3 |
| AC-KB-02 必填缺失 400 且无残留 | 单测（字段校验）+ 真实库（无文件/无记录） | L1/L3 |
| AC-KB-03 超限/伪造类型/可执行 | 单测（`inspect_file`）+ 集成（413/415 包络） | L1/L2 |
| AC-KB-05 扫描件/DOCX 明确不支持 | 单测 + 受控解析器替身 | L1/L2 |
| AC-KB-06 标题/条款/序号元数据 | 切分纯函数单测（含"第三章第十二条"样例） | L1 |
| AC-KB-08 失败原因与重处理 attempts 递增 | 受控替身 + 真实库 | L2/L3 |
| AC-KB-09/10 向量入库与维度失败 | 受控替身（正常/错误/维度不符） | L2 |
| AC-KB-11/12/13 发布/未完成发布/归档 | 状态机单测 + 真实库 | L1/L3 |
| AC-KB-15/16 重复上传、并发重处理 | 唯一索引 + 条件更新（真实库） | L3 |
| AC-KB-17 重启恢复 | stale 回收单测 + 真实库模拟 | L1/L3 |
| AC-KB-18 无扩展干净库迁移 | `migration_smoke` | L3（**未执行**） |
| AC-SEC-01～06 | 无库 401/400 + 真实库 403/404 + 日志扫描脚本 | L2/L3 |
| AC-SEC-07 审计可追溯 | 默认建 `audit_logs`（方案 A）；若裁定 B 则降级为日志断言 | L3 |

### 2.8.3 安全与脱敏测试要求

1. **密钥扫描**：测试结束后对响应体、日志输出（`tracing` 捕获或文件）做断言，禁止出现 `AI_API_KEY` 值、连接串、绝对路径。
2. **越权矩阵**：`student`/`service_admin` 访问全部端点 → 403；`knowledge_admin(global)` 访问任意学校 → 允许；`knowledge_admin(school)` 访问他校 → 403/404（不泄露标题）。
3. **请求体伪造**：`multipart` 中额外注入 `user_id`/`roles`/`storage_key` 字段 → 被忽略，身份仍取 `AuthContext`。
4. **存储隔离**：直接 HTTP GET 存储 key（如 `/documents/2026/11/x.md`）→ 404（不存在静态路由）。

### 2.8.4 真实外部服务门槛（当前全部未执行）

| 门槛 | 内容 | 当前状态 | 判定规则 |
|---|---|---|---|
| G1 | 真实 Chat 调用一次（记录模型/耗时/请求标识） | **未执行（无 key）** | 未执行 → D-04 保持暂定 |
| G2 | 真实 Embedding 调用一次（维度 = 1024） | **未执行（无 key）** | 未执行 → D-05 保持暂定，BE28 只能标注"受控替身验证" |
| G3 | 真实错误行为（401/429/超时） | **未执行** | 未触发则用替身并显式标注 |
| G4 | 真实文档端到端（MD/TXT + 文字型 PDF） | **未执行** | PDF 未授权则只验证 MD/TXT 并标注 |
| G5 | 干净库 `0001`→`0005` 迁移 | **未执行** | 未通过不得宣称"迁移可用" |
| G6 | 演示数据（自编、标注 demo） | **未执行** | 真实资料需 D-02 授权 |

## 2.9 设计默认方案与待裁定事项（KI-D1–KI-D24）

> 强制说明：下表"设计默认方案"仅用于**推进设计与编码准备**，**不等于已裁定**。标记"阻塞"的项在用户确认前，对应验收只能标注"未执行/阻塞"，实现方不得自行宣称已定稿。

| 编号 | 事项 | 设计默认方案 | 影响（若按默认执行） | 需用户裁定 | 阻塞 |
|---|---|---|---|---|---|
| **KI-D1** | 新迁移编号与文件名 | `0005_knowledge_base.sql` | 迁移内容与编号绑定；若并行分支已占 `0005`，需整体改名并重跑干净库验证 | **是（编号由负责人统一分配）** | **是** |
| **KI-D2** | 真实 AI key | 不写入仓库；由用户本地写入 `.env`（`AI_API_KEY`） | 无 key 则 G1/G2 无法执行，D-04/D-05/D-07 保持暂定 | **是（提供/授权）** | 阻塞真实验收，不阻塞编码 |
| **KI-D3** | D-04/D-05/D-07 最终状态 | 保持「暂定」；真实调用通过后再改「已决定」 | 供应商/模型/维度变更仅允许配置级切换（维度变更需新迁移） | 是 | 否（但不得宣称已定） |
| **KI-D4** | 新增 PDF/内容检测依赖授权 | 新增 `sha2`（必需）+ `pdf-extract`（PDF 必需）；魔数检测用标准库 | 未授权 PDF → 首版仅 TXT/MD，PDF 上传 415/任务失败"未启用"；未授权 `sha2` 则无法去重 | **是（依赖授权）** | 阻塞 PDF 验收 |
| **KI-D5** | 单字段 vs 双状态 | 内部双字段（`processing_status`/`publish_status`），对外单一 `status` 按 §2.7.1 映射 | 迁移多一列；契约需补映射规则；前端只处理六值 | **是（后端+前端）** | 阻塞迁移设计 |
| **KI-D6** | 是否独立 `document_versions` 表 | **首版不建表**；用 `documents.version_label` + `document_chunks.document_version` 快照 + 软失效 | 同一文档多版本无法并列查询；旧片段保留但无独立版本行；后续可新增 `0006` | 是 | 否（需在设计明确） |
| **KI-D7** | 202 响应构造 | 新增 `ApiResponse::accepted`（`code=202`） | 需同步契约测试；上传响应保留 `status:"queued"` 并新增 `document_status:"uploaded"` 消歧 | 否（实现层） | 否 |
| **KI-D8** | `audit_logs` 是否本轮建表 | **方案 A：同 `0005` 建最小表**（用户/动作/资源/元数据/request_id） | 多一张表与一个端口；若拒绝则降级为结构化日志，AC-SEC-07 需标注"日志降级" | **是（用户/负责人）** | 否（但审计验收需降级标注） |
| **KI-D9** | 列表筛选与分页边界 | `status/school_id/campus_id/keyword/effective_date/page/page_size`；非法 → 400；未知参数忽略 | 需补契约；`keyword` 仅匹配标题/文号（不检索正文），前端不得期望全文检索 | 是（后端+前端） | 否 |
| **KI-D10** | `knowledge_admin` 范围 | 沿用种子 `global` = 可管理所有学校；显式 `school` scope 仅本校；`campus` scope 仅该校区（**校级文档不可见**） | 跨校测试按此断言；后续收窄需数据迁移 | **是（项目负责人）** | 否（需写死规则） |
| **KI-D11** | `system_admin` 是否可管理文档 | **允许**（与前端菜单一致），按 `global` 范围处理 | 权限测试需覆盖；若拒绝，前端需同步隐藏菜单 | **是（项目负责人）** | 否 |
| **KI-D12** | 重复上传/同版本策略 | 同 `school_id + file_hash + version_label` → 409 `DOCUMENT_DUPLICATE`；不同 `version_label` 新建文档记录 | 需唯一索引（含 `coalesce`）；旧版本片段保留可追溯；不静默覆盖 | **是（用户/负责人）** | 阻塞重复上传验收 |
| **KI-D13** | 切分参数与条款识别 | `max=1000`、`overlap=150`、`min=50`（可配）；中文条款正则 + Markdown 标题；识别不到不伪造 | 片段质量受参数影响；需真实文档调优（G4 未执行） | 否（需给默认） | 否 |
| **KI-D14** | Embedding 批量/超时/重试/部分失败 | 批量 16、请求超时 30s、单次重试 2 次；**任一批失败 → 任务 failed，整批重处理**，不静默丢片段 | 大文档处理时间随批次线性增长；失败整单重跑成本较高 | 否（需给默认） | 否 |
| **KI-D15** | 向量索引类型与参数 | **只建列与普通索引**，不建 HNSW/IVFFlat | B7 检索需全表扫描（初赛数据量可接受）；后续 `0006` 加索引 | 是（明确延后） | 否 |
| **KI-D16** | 存储根目录/清理/备份 | 本地 `STORAGE_ROOT`，`documents/<yyyy>/<mm>/<uuid>.<ext>`；归档/重处理不删文件；孤儿清理脚本延后 | 磁盘随上传增长；Windows ACL 未硬化；备份策略需运维补 | **是（用户/运维）** | 否（需部署说明） |
| **KI-D17** | Worker 运行方式 | **进程内**轮询，预留独立 bin 复用 `IngestionService`；多实例依赖条件领取 | API 与 Worker 共享连接池；高负载时需拆分进程 | **是（后端）** | 否（需定稿） |
| **KI-D18** | `processing` 超时回收 | `heartbeat_at` 超 900s → 可重试则回 `queued`，否则 `failed(INGESTION_TIMEOUT)` | 需要在迁移中增加 `heartbeat_at`/`next_attempt_at`（已纳入） | 否（需阈值） | 否 |
| **KI-D19** | 归档/删除/片段查看优先级 | **归档纳入本轮 P0**；`chunks` 本轮实现只读；`DELETE` 不实现（404） | 契约中 P1 标记需更新为"archive=P0"；删除能力缺失 | **是（用户）** | 否（需确认范围） |
| **KI-D20** | 已发布文档重处理语义 | **必须先归档再重处理**；否则 409 `INVALID_STATE_TRANSITION`；禁止原地覆盖已发布片段 | 管理员多一步操作；旧片段软失效保留 | **是（项目负责人）** | 否（需写死） |
| **KI-D21** | 真实规章资料 | 使用团队自编 MD/TXT 并标注 `demo`；真实 PDF 需授权与来源标注 | G4/G6 无法完成，演示只能用自编资料 | **是（文档负责人）** | 阻塞真实资料验收 |
| **KI-D22** | 前端 `api/documents.ts` 契约冲突 | 后端只提供 `/api/v1/admin/documents*`；前端管理端切换；学生端文档库另立 B7/B8 契约 | 前端必须同步改路径/枚举/字段；不一致将导致联调失败 | **是（前端+后端）** | 否（联调前必须解决） |
| **KI-D23** | 进度百分比 | **不返回 `progress`**，只返回 `status` + `stage` + `attempts` | 前端进度条改为阶段展示；契约示例中的 `progress: 65` 不得照搬 | 是（前端+后端） | 否 |
| **KI-D24** | 全局请求体上限 vs 20 MB 文件 | `MAX_REQUEST_BODY_MB = MAX_DOCUMENT_SIZE_MB + 5`（默认 25）；并新增 413 统一包络改写 | 需改 `router.rs` 全局层参数；413 改写中间件增加少量复杂度 | **是（后端）** | 否（需在设计中处理） |

**裁定优先级建议：** KI-D1（编号）→ KI-D5（状态模型）→ KI-D8（审计表）→ KI-D4（依赖授权）→ KI-D12/KI-D20（重复与重处理）→ 其余。前四项决定迁移与依赖，未定则无法开始编码。

## 2.10 契约变更点（拟，需评审，不擅自修改文档）

1. **202 响应**：契约 §1.2/§1.4 已允许；实现新增 `accepted` 构造，无需改字段。
2. **上传响应 `status` 语义**（KI-D5 附注）：建议在契约中注明它是任务状态，或改名 `job_status`；实现默认保留 `status` 并新增 `document_status`。
3. **列表查询参数**（KI-D9）：补 `status/school_id/campus_id/keyword/effective_date/page/page_size` 与边界行为。
4. **任务阶段枚举**（KI-D23）：补 `parsing/chunking/embedding/finalizing`；明确 `progress` 可选且不得伪造。
5. **详情响应字段**：补 `document_no/issuing_authority/school_id/campus_id/version_label/created_at/published_at/file_type/file_size`；**不返回** `storage_key`、绝对路径、向量。
6. **错误码**：新增 5 个（§2.7.2），其余复用；需评审是否继续压缩。
7. **归档优先级**（KI-D19）：契约 §6.1 的 `archive` 标记由 P1 调整为 P0。
8. **上传请求体上限**（KI-D24）：部署文档补 `MAX_REQUEST_BODY_MB` 与文件上限的关系说明。

**不修改项：** `0001`–`0004` 迁移、既有端点路径/包络/认证头/`request_id` 规则、`project/docs/plans/` 实际文件、B7 范围。

## 2.11 范围外与后续衔接

1. **B7 检索**：本特性交付的 `documents`/`document_chunks`/向量/发布态/范围字段即为检索输入；HNSW/IVFFlat 待 B7 真实数据量测试后以新迁移补齐（KI-D15）。
2. **B7 问答与 Agent**：Prompt、引用校验、`message_sources`、工具注册均不在本轮；本轮只提供 Chat 端口与配置能力（BE28 能力预留）。
3. **D-06/D-15 解除后**：再评估 OCR/扫描件/DOCX；当前必须保留"明确不支持"的失败语义，避免后续误判为成功。
4. **D-12 解除后**：`DocumentStorage` 端口可替换为对象存储实现，业务层不改。
5. **性能与索引**：上传 P95 ≤2s、详情 P95 ≤500ms、单文档 ≤5min 均为**目标/未验证**，需在 L3/L4 实测后填写真实数据。