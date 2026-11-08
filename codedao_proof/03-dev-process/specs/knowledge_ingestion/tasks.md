# CampusLife 知识库文档入库与 AI Provider（B6）编码任务规划

> **特性标识：** knowledge_ingestion
> **任务编号：** B6（对应 `project/docs/plans/任务看板与开发路线.md` 的 BE27–BE34）
> **文档类型：** 编码任务清单（Tasks，"按依赖顺序的可执行工作项"，不含实现代码）
> **需求基线：** `.codeartsdoer/specs/knowledge_ingestion/spec.md`（1071 行，已完整读取）
> **设计基线：** `.codeartsdoer/specs/knowledge_ingestion/design.md`（1142 行，已完整读取）
> **契约基线（只读，不在本轮修改）：** `project/docs/plans/` 下 `API接口契约.md`、`数据库设计.md`、`开发规范.md`、`任务看板与开发路线.md`、`AI与Agent详细设计.md`、`待确认事项与决策记录.md`
> **状态声明：** 本文只做任务规划。**截至 2026-11-04，本清单内所有任务均未执行**；仓库内无任何真实模型调用记录，`.env` 的 `AI_*` 全部为注释，真实 key 未提供、未验证。

---

## 0. 现状复核与执行门禁

> 复核方式：完整读取 `spec.md` 与 `design.md`；实测 `project/backend` 的 `Cargo.toml`、`migrations/`、`src/{api,application,domain,infrastructure,worker}`、`src/{config,error,state,main}.rs`、`tests/`、`.env.example`。以下为规划依据。

| 项 | 实测现状（2026-11-04） | 对任务的影响 |
|---|---|---|
| 迁移 | `migrations/` 仅 `0001_core_entities.sql`–`0004_repair_entities.sql`；全库检索无 `documents`/`document_chunks`/`ingestion_jobs`/`audit_logs` 表，无 `vector` 列 | 必须新增 `0005`；`0001`–`0004` 禁止改写 |
| Worker | `src/worker/mod.rs` 仅 1 行模块注释，无任何实现 | 轮询/心跳/回收/停机全部新建 |
| 依赖 | 已有 `reqwest`(json,rustls)、`async-trait`、`pgvector`(sqlx)、`axum`(multipart)、`tokio`(full)；**无 `sha2`、无 PDF 解析 crate** | `sha2` 必需但待授权；`pdf-extract` 待 KI-D4 |
| 配置 | `AppConfig` 仅有 `storage_root`/`max_document_size_mb`/`max_image_size_mb` 等；**无任何 `AI_*`/`INGESTION_*`/`CHUNK_*` 解析** | 需追加字段并同步手写 `Debug` 脱敏 |
| 错误与包络 | `ErrorCode` 无文档领域码；`ApiResponse` 仅 `ok`/`created`，无 `accepted` | 新增 5 个领域码 + 202 构造 |
| 路由 | 无 `/admin/documents` 分组；全局 `RequestBodyLimitLayer = max_document_size_mb`（20 MB） | 新增分组；请求体上限与 413 包络需处理（KI-D24） |
| 状态装配 | `AppState` 仅 auth/schedule/repair/dashboard/captcha | 追加 knowledge/ingestion/storage/embedding/audit |
| 进程生命周期 | `main.rs` 直接 `axum::serve(...).await`，无优雅停机 | Worker 启动与停机信号需新增 |
| 存储 | `STORAGE_ROOT` 已解析但**无任何使用方**，仓库无 `storage/` 目录 | 本特性为首个使用方，需定义目录/权限/清理 |
| 种子 | `seed_demo` 已有 `demoknowledgeadmin` → `knowledge_admin` + `global`，学校 `DEMO`、校区 `MAIN` | 权限测试复用它，不新增种子迁移 |

### 0.1 验证门禁图例（每个子任务必须带标签）

| 标签 | 含义 |
|---|---|
| `【可执行验证】` | 本机可完成，无需真实数据库或真实外部服务（编译、纯规则单测、无库 HTTP 降级用例） |
| `【需真实库】` | 需要 `DATABASE_URL` 指向沙箱 PostgreSQL + pgvector；本轮**未执行** |
| `【需真实外部服务】` | 需要真实 AI key / 真实文档；本轮**阻塞、未执行** |

### 0.2 全局执行门禁

- [ ] 在执行任何任务前确认 `.codeartsdoer/specs/knowledge_ingestion/spec.md` 与 `design.md` 未被改写，且本文所列白名单外无文件改动。【可执行验证：`git status --short` 核对改动路径】
- [ ] 确认仓库内不出现真实 `AI_API_KEY`：检查 `.env` 是否被忽略、代码/测试/日志中无明文 key。【可执行验证：全仓检索 `AI_API_KEY=` 与候选 key 值，仅允许空值/占位】
- [ ] 确认所有新增代码不使用 `todo!()`/`unimplemented!()`/`panic!()` 作为未完成占位。【可执行验证：`grep` 排除测试断言后无命中】
- [ ] 确认 `domain` 层新增代码不引入 `sqlx`/`reqwest`/`axum`/`argon2` 依赖。【可执行验证：`cargo tree -p backend --edges normal` + 人工核对 `use` 语句】

---

## 1. 逐文件改动白名单（含公共文件扩展的显式披露）

> 只允许改动下表文件。**任何白名单外改动视为越界**，需先回写本表并经用户确认。

| 动作 | 文件 | 允许范围 | 裁定依赖 |
|---|---|---|---|
| 新增 | `project/backend/migrations/0005_knowledge_base.sql` | `CREATE EXTENSION IF NOT EXISTS vector`；`documents`/`document_chunks`/`ingestion_jobs`；`audit_logs` 仅在 KI-D8 选方案 A 时创建；全部 `IF NOT EXISTS`；**不写任何种子数据** | **KI-D1（编号）、KI-D5（双状态）、KI-D8（审计表）** |
| 新增 | `project/backend/src/domain/knowledge.rs` | 状态枚举、对外状态映射、任务状态机、阶段枚举、发布/归档前置规则、字段校验、切分纯函数、标题/条款识别、文件类型判定 | 无 |
| **修改（公共文件·追加式）** | `project/backend/src/domain/ports.rs` | 仅**追加** `EmbeddingProvider`/`ChatProvider`/`DocumentStorage`/`DocumentParser`/`KnowledgeRepo`/`IngestionJobRepo`/`AuditRepo` 与 `ProviderError`/`StorageError`/`ParseError`；不改既有 trait 与 `RepoError` | 无 |
| 新增 | `project/backend/src/application/knowledge.rs` | 上传/列表/详情/片段/重处理/发布/归档编排与范围隔离 | 无 |
| 新增 | `project/backend/src/application/ingestion.rs` | 单任务执行编排（解析→切分→向量→事务写入）、失败分类与任务级重试判定 | 无 |
| 新增 | `project/backend/src/infrastructure/ai_client.rs` | OpenAI 兼容 Chat/Embedding 客户端、超时、重试、错误分类、维度校验、脱敏日志 | 无 |
| 新增 | `project/backend/src/infrastructure/storage.rs` | `LocalDocumentStorage`（key 校验、路径穿越防护、临时文件与 rename、权限） | KI-D16 |
| 新增 | `project/backend/src/infrastructure/parser.rs` | TXT/MD 严格 UTF-8 解析；PDF 分支按 KI-D4 授权状态实现或返回 `Unsupported` | **KI-D4** |
| 新增 | `project/backend/src/infrastructure/knowledge_repo.rs` | `SqlxKnowledgeRepo`：建文档+建任务事务、列表/详情/片段、发布/归档条件更新 | KI-D5 |
| 新增 | `project/backend/src/infrastructure/ingestion_repo.rs` | `SqlxJobRepo`：条件领取、心跳、阶段推进、完成/失败、stale 回收 | KI-D18 |
| 新增（条件） | `project/backend/src/infrastructure/audit_repo.rs` | 仅 KI-D8 方案 A 时创建；方案 B 不建文件，改用 `tracing` 结构化日志 | **KI-D8** |
| 新增 | `project/backend/src/api/knowledge.rs` | 7 个 Handler、DTO、`validate_document_request` 前置校验、`multipart` 解析 | 无 |
| 新增 | `project/backend/src/worker/ingestion.rs` | `IngestionWorker` 轮询、并发槽、退避、心跳、回收、优雅停机 | KI-D17/KI-D18 |
| 新增 | `project/backend/tests/knowledge_api.rs` | 无库降级用例 + 单个 `#[ignore]` 真实库全链路用例 | 无 |
| 新增 | `project/backend/tests/support/mod.rs`、`project/backend/tests/support/fake_ai.rs` | `FakeEmbeddingProvider`/`FakeStorage` 等受控替身；不得声称代表真实模型 | 无 |
| 新增（条件） | `project/backend/tests/migration_smoke.rs` | `#[ignore]` 干净库 `0001`→`0005` 迁移回归 | KI-D1 |
| **修改（公共文件·追加式）** | `project/backend/src/error.rs` | 新增 5 个 `ErrorCode` 变体及 `as_str`/`status_code` 分支；新增 `ApiResponse::accepted`；不改既有错误分支语义 | KI-D7 附注 |
| **修改（公共文件·追加式）** | `project/backend/src/config.rs` | 追加 `ai_*`/`ingestion_*`/`chunk_*`/`max_request_body_mb` 字段与解析；手写 `Debug` 对 `ai_api_key` 输出 `<redacted>`；不改既有字段默认值 | 无 |
| **修改（公共文件·追加式）** | `project/backend/src/state.rs` | 追加 `knowledge`/`ingestion`/`storage`/`embedding`/`audit` 字段与装配；**不改**既有 auth/schedule/repair/dashboard 装配顺序与语义 | 无 |
| **修改（公共文件·追加式）** | `project/backend/src/api/router.rs` | 新增 `document_routes` 并 `merge`；全局 body limit 改为 `max_request_body_mb`；新增仅针对中间件 413 的包络改写；**不改**既有分组与层序 | KI-D24 |
| **修改（公共文件·追加式）** | `project/backend/src/main.rs` | 在 `axum::serve` 前 spawn Worker；新增 `shutdown_signal()`（`SIGINT`/`SIGTERM`）+ `watch` 通知；不改迁移与启动顺序 | KI-D17 |
| **修改（公共文件·注册）** | `project/backend/src/{domain,application,infrastructure,api,worker}/mod.rs` | 仅新增 `pub mod` 声明 | 无 |
| **修改（依赖）** | `project/backend/Cargo.toml` | 新增 `sha2 = "0.10"`（**待用户授权**）；`pdf-extract`（**待 KI-D4**，未授权不得加入）；`reqwest` 视需要增 `multipart` feature（仅测试用） | **KI-D4 / 依赖授权** |
| 自动变更（允许） | `project/backend/Cargo.lock` | 仅由上述 `Cargo.toml` 变更产生，禁止手工编辑 | 同上 |
| 修改（文档配置） | `project/backend/.env.example` | 解除 `AI_*` 注释并补安全默认说明；新增 `INGESTION_*`/`CHUNK_*`/`MAX_REQUEST_BODY_MB`；更新 `STORAGE_ROOT` 用途说明；**不得写入真实 key** | 需评审 |
| 修改（文档状态） | `README.md`（若存在）或 `project/docs/plans/` 之外的项目说明文件 | 仅追加"已实现/未实现/阻塞/真实服务未验证"清单；**不得改写契约文档** | 无 |

### 1.1 明确不改项（红线）

- [ ] **不修改** `project/backend/migrations/0001_core_entities.sql`–`0004_repair_entities.sql`。【可执行验证：`git diff --stat` 中不出现这四个文件】
- [ ] **不修改** `project/docs/plans/` 下任何契约文档（`API接口契约.md`、`数据库设计.md`、`开发规范.md`、`任务看板与开发路线.md`、`待确认事项与决策记录.md` 等）。契约变更只以提案形式汇报。【可执行验证：`git status --short` 无 `project/docs/plans/` 改动】
- [ ] **不修改** `project/frontend/**`（路径、状态枚举、表单字段冲突按 KI-D22 记录，不在本轮改）。【可执行验证：`git status --short` 无 `project/frontend/` 改动】
- [ ] **不修改** `database/compose.yaml`、`database/initdb/*`、任何 `Dockerfile`/compose 文件。【可执行验证：`git status --short` 无相关路径】
- [ ] **不加入未授权依赖**：`pdf-extract` 及任何 OCR/DOCX/MIME 检测 crate 在 KI-D4 裁定前不得写入 `Cargo.toml`。【可执行验证：`git diff Cargo.toml` 仅含已授权项】
- [ ] **不改既有接口语义**：`/health*`、`/auth/*`、`/me`、`/schedule/*`、`/repairs*`、`/me/dashboard` 的路径、包络、认证头、`request_id` 规则不变。【可执行验证：既有 `tests/*.rs` 全部通过】

### 1.2 公共文件扩展的回归护栏（每项修改必须自证）

- [ ] `error.rs` 新增码后，既有错误码的 `as_str`/`status_code` 与 HTTP 映射保持不变；新增 `accepted` 不改变 `ok`/`created`。【可执行验证：`cargo test --lib` 中包络单测 + 新增码映射断言】
- [ ] `config.rs` 新增字段全部带安全默认，缺失 AI 配置**不在启动期 fail-fast**；`Debug` 不输出 key。【可执行验证：配置单测 + `format!("{:?}", config)` 断言不含 key 明文】
- [ ] `state.rs` 装配保持既有服务可构造；无数据库时仍可 `AppState::new`。【可执行验证：`state.rs` 既有单测通过】
- [ ] `router.rs` 既有路由路径与中间件顺序不变，新增 `document_routes` 独立 `merge`；`validate_document_request` 位于 `auth_guard` 之前。【可执行验证：既有 HTTP 测试 + 新增无库 401/400 用例】
- [ ] `main.rs` 在 `INGESTION_WORKER_ENABLED=false` 时不 spawn Worker；迁移逻辑与启动顺序不变。【可执行验证：默认配置单测 + 手工启停观察日志】

---

## 2. 领域规则：状态、校验、切分、文件判定（BE31 纯规则前置）

> 全部为纯函数，不依赖数据库、HTTP、模型；先于基础设施实现，便于并行与单测。

- [ ] 在 `src/domain/knowledge.rs` 定义 `ProcessingStatus{Uploaded,Processing,Succeeded,Failed}` 与 `PublishStatus{PendingReview,Published,Archived}`，实现受控 `from_str`/`as_str`，未知值返回 `None`，不默认归类。【可执行验证：单测覆盖全部合法值与非法值】
- [ ] 在 `src/domain/knowledge.rs` 实现 `display_status(processing, publish, has_job)` 六值映射，判定顺序固定为 `failed → processing → uploaded → publish_status`；`queued` 不得映射为文档状态。【可执行验证：单测覆盖 6 条映射路径 + "已归档文档重处理中显示 processing"】
- [ ] 在 `src/domain/knowledge.rs` 定义 `JobStatus{Queued,Processing,Succeeded,Failed}` 与 `JobStage{Parsing,Chunking,Embedding,Finalizing}`，非法迁移返回具名错误（复用 `INVALID_STATE_TRANSITION` 语义）。【可执行验证：状态机单测覆盖合法/非法迁移矩阵】
- [ ] 在 `src/domain/knowledge.rs` 实现发布/归档前置规则：仅 `succeeded` 且 `chunk_count > 0` 可发布；仅 `published` 可归档；已发布文档重处理须先归档（KI-D20 建议默认）。规则以纯函数返回具名错误，不写数据库。【可执行验证：单测覆盖允许/拒绝组合】
- [ ] 在 `src/domain/knowledge.rs` 实现 `validate_document_fields`：标题/发布单位去空白后 1–200 字符、文号 ≤100、版本 ≤50、`effective_from ≤ effective_to`；返回 `KnowledgeFieldError{field, reason}`（按**字符数**计上限）。【可执行验证：单测覆盖空串、超长、日期倒置】
- [ ] 在 `src/domain/knowledge.rs` 实现切分纯函数 `split_blocks(blocks, config) -> Vec<ChunkDraft>`：标题/条款边界优先，超长按 `max_chars` 切、`overlap_chars` 重叠，`chunk_index` 从 0 递增，不丢正文。【可执行验证：单测断言"拼接后正文等价"、"序号连续无重复"】
- [ ] 在 `src/domain/knowledge.rs` 实现中文条款/标题识别（`第X章`/`第X条`/`（一）`/Markdown `#`），识别不到返回 `None`，**不得伪造** `article_no`/`heading_path`。【可执行验证：单测含"第三章 第十二条"样例 + 无条款样例返回 None】
- [ ] 在 `src/domain/knowledge.rs` 实现 `inspect_file(ext, declared_mime, head_bytes, size)`：PDF 魔数 `%PDF-`；TXT/MD 需合法 UTF-8；拒绝 `MZ`/`\x7fELF`/Mach-O/`#!`；三重一致性校验；错误对外只暴露"不支持的文件类型"。【可执行验证：单测覆盖伪造扩展名、伪造 MIME、可执行头、空文件、超限】
- [ ] 为上述纯规则补齐 `#[cfg(test)]` 单测，覆盖 spec §8.1 的 AC-KB-02/03/05/06 与 AC-KB-11/12/13 的规则部分。【可执行验证：`cargo test --lib domain::knowledge` 全绿】

---

## 3. AI 模型接入抽象与配置化（BE27）

- [ ] 在 `src/domain/ports.rs` 追加 `EmbeddingProvider`（`model_id`/`dimensions`/`embed`）与 `ChatProvider`（`complete`）trait，错误类型 `ProviderError` 仅含受控分类（`NotConfigured`/`Unauthorized`/`RateLimited`/`Timeout`/`Upstream`/`InvalidResponse`/`DimensionMismatch`），**不携带上游报文、URL、密钥**。【可执行验证：`cargo build` + `ProviderError` 无 String 透传字段的代码审查】
- [ ] 在 `src/domain/ports.rs` 追加 `ChatMessage` 等最小值对象，确保 `domain` 不依赖 `reqwest`/`serde_json` 具体响应结构。【可执行验证：`cargo tree` + 文件 `use` 审查】
- [ ] 在 `src/config.rs` 追加 `ai_provider`（默认 `openai_compatible`）、`ai_base_url`（空）、`ai_api_key`（空）、`ai_chat_model`、`ai_embedding_model`（空）、`ai_embedding_dimensions`（默认 1024）、`ai_connect_timeout_seconds`（5）、`ai_request_timeout_seconds`（30）、`ai_max_retries`（2）、`ai_embedding_batch_size`（16）。【可执行验证：配置单测断言默认值与显式注入值】
- [ ] 在 `src/config.rs` 扩展手写 `Debug`：`ai_api_key` 输出 `<redacted>`，其余数值原样；禁止 `derive(Debug)`。【可执行验证：单测断言 `format!("{:?}")` 不含 key 明文且含 `<redacted>`】
- [ ] 在 `src/config.rs` 追加 `ingestion_worker_enabled`（true）、`ingestion_worker_concurrency`（1，合法区间 1–2）、`ingestion_poll_interval_ms`（2000，≥500）、`ingestion_max_attempts`（3，1–10）、`ingestion_stale_seconds`（900，≥120）、`ingestion_heartbeat_seconds`（30，≥5）。【可执行验证：边界值单测；`concurrency=3` 返回 `InvalidValue`】
- [ ] 在 `src/config.rs` 追加 `chunk_max_chars`（1000，300–2000）、`chunk_overlap_chars`（150，0–max/2）、`chunk_min_chars`（50，≥1）与 `max_request_body_mb`（默认 `max_document_size_mb+5`，且 ≥ `max_document_size_mb`）。【可执行验证：边界值单测】
- [ ] 明确"AI 配置缺失不在启动期 fail-fast"，由入库前校验返回 `MODEL_NOT_CONFIGURED`；启动日志仅告警。【可执行验证：以空 `AI_*` 构造 `AppConfig` 成功 + 单测断言不 panic】
- [ ] 更新 `project/backend/.env.example`：解除 `AI_*` 注释（值留空/安全默认）、新增 `INGESTION_*`/`CHUNK_*`/`MAX_REQUEST_BODY_MB`、把"本轮未使用"改为"知识库入库使用"；不含真实值。【可执行验证：文件 diff 审查，无密钥】
- [ ] 在 `src/infrastructure/ai_client.rs` 定义 `NotConfiguredEmbedding`/`NotConfiguredChat` 占位实现，用于缺配置时不发起外部请求并直接返回 `ProviderError::NotConfigured`。【可执行验证：单测断言 `ai_base_url` 为空时 `embed` 立即返回 `NotConfigured` 且无网络调用】

---

## 4. OpenAI 兼容客户端：超时、重试、错误映射（BE28）

- [ ] 在 `src/infrastructure/ai_client.rs` 实现 `OpenAiCompatibleClient`，按 `AI_BASE_URL` 拼接 Embedding/Chat 路径，鉴权仅从 `AppConfig.ai_api_key` 读取，不写入任何结构体 `Debug`。【可执行验证：单测构造客户端后断言 `Debug` 无 key】
- [ ] 使用 `reqwest` 配置连接超时 `ai_connect_timeout_seconds` 与请求超时 `ai_request_timeout_seconds`；超时映射为 `ProviderError::Timeout`。【可执行验证：本地 `TcpListener` 延迟响应 + 单测断言超时分类】
- [ ] 实现有限重试：仅 `RateLimited`/`Upstream5xx`/`Timeout` 重试，次数 ≤ `ai_max_retries`，指数退避 200ms/800ms + 抖动；401/403/400 **不重试**。【可执行验证：受控本地 HTTP 服务依次返回 429→200 与 401，断言调用次数与分类】
- [ ] 实现错误映射：401/403 → `Unauthorized`、429 → `RateLimited`、5xx → `Upstream`、非 JSON/缺字段 → `InvalidResponse`；**不透传上游报文**，日志只记录状态码分类与耗时。【可执行验证：受控替身单测 + 日志断言不含响应体】
- [ ] 实现响应维度校验：返回向量条数必须等于输入文本数、每维必须等于 `ai_embedding_dimensions`，否则 `ProviderError::DimensionMismatch` 且不返回任何向量。【可执行验证：单测注入 1023 维响应断言失败】
- [ ] 实现批量切分：按 `ai_embedding_batch_size`（默认 16）分批调用，任一批失败即整体失败（KI-D14 建议默认），不静默丢片段。【可执行验证：单测断言 17 条文本触发 2 批且中途失败直接返回 Err】
- [ ] 在 `tests/support/fake_ai.rs` 实现 `FakeEmbeddingProvider`（确定性向量、可注入 429/401/超时/维度不符）与 `FakeStorage`，仅用于受控替身测试。【可执行验证：`cargo test --test knowledge_api` 可引用】
- [ ] 补齐 BE28 单测：缺配置、401、429 重试至上限、超时、非法 JSON、维度不符、批量部分失败。【可执行验证：`cargo test --lib infrastructure::ai_client` 全绿】
- [ ] **真实调用门槛 G1/G2/G3：** 使用用户提供的真实 key 执行一次 Chat、一次 Embedding（维度 1024）、至少一类真实错误（401/429/超时），记录模型名、耗时、请求标识，不记录 key。【需真实外部服务：阻塞、未执行】
- [ ] 门槛结论：G1/G2 未通过时，`D-04`/`D-05`/`D-07` 保持"暂定"，BE28 只能汇报"受控替身验证通过，真实服务未验证"。【需真实外部服务：阻塞、未执行】

---

## 5. 迁移 `0005` 与向量列（BE29）

> **前置裁定：KI-D1（编号）、KI-D5（双状态）、KI-D8（审计表）。未裁定前不得写入 `migrations/`。**

- [ ] 在迁移首部执行 `CREATE EXTENSION IF NOT EXISTS vector`；目标库无权限时让迁移**显式失败**并输出可执行提示，不做运行时静默降级。【需真实库：`migration_smoke`，本轮未执行】
- [ ] 创建 `documents` 表：字段与约束按 design §2.3.2（`school_id`/`campus_id` 外键、`processing_status`/`publish_status` 双状态、`effective_from ≤ effective_to` CHECK、`published_by/published_at/archived_at`）。【需真实库：迁移执行，本轮未执行】
- [ ] 创建 `document_chunks` 表：`embedding vector(1024) NULL`、`embedding_model`、`embedding_dimensions` 三者同时 NULL 或同时非 NULL 的 CHECK；`chunk_index ≥ 0`。【需真实库：迁移执行，本轮未执行】
- [ ] 创建 `ingestion_jobs` 表：`attempts/max_attempts/next_attempt_at/heartbeat_at/started_at/finished_at`、`status`/`stage` 受控 CHECK。【需真实库：迁移执行，本轮未执行】
- [ ] 创建唯一/普通索引：`UNIQUE(storage_key)`、`UNIQUE(school_id, file_hash, coalesce(version_label,''))`、`UNIQUE(document_id, chunk_index) WHERE superseded_at IS NULL`、`UNIQUE(document_id) WHERE status IN ('queued','processing')`、`INDEX(school_id, publish_status, created_at DESC)`、`INDEX(status, next_attempt_at, created_at)`；**不建 HNSW/IVFFlat**（KI-D15）。【需真实库：迁移执行，本轮未执行】
- [ ] 若 KI-D8 采用方案 A：同迁移创建最小 `audit_logs`（`actor_id/action/resource_type/resource_id/metadata/request_id/created_at` + 两个索引）；方案 B 则不建表，改用结构化日志。【需真实库 / 依裁定：未执行】
- [ ] 所有语句使用 `CREATE TABLE IF NOT EXISTS`/`CREATE INDEX IF NOT EXISTS`，重复执行幂等；不写任何业务数据或种子。【需真实库：连续执行两次迁移断言无错误，本轮未执行】
- [ ] 在 `src/application/ingestion.rs` 或 `src/domain/knowledge.rs` 增加维度一致性守卫：配置维度 ≠ 列宽 1024 时，入库前返回 `EMBEDDING_DIMENSION_MISMATCH`，任务 failed 且不写任何片段。【可执行验证：单测注入 768 维配置断言拒绝】
- [ ] 新增 `tests/migration_smoke.rs`（`#[ignore]`）：空库顺序执行 `0001`→`0005`，断言扩展、表、索引、约束存在，并重复执行一次验证幂等。【需真实库：`cargo test --test migration_smoke -- --ignored`，本轮未执行】
- [ ] **干净库门槛 G5：** 在未预装 pgvector 的干净库执行 `0001`→`0005`，成功或给出可执行错误。【需真实库：阻塞、未执行】

---

## 6. 本地文件存储与解析器（BE30 + 存储边界）

- [ ] 在 `src/infrastructure/storage.rs` 实现 `LocalDocumentStorage`：`put/read/delete`，**不返回绝对路径**；key 由服务端生成 `documents/<yyyy>/<mm>/<uuid>.<ext>`。【可执行验证：临时目录单测断言落盘路径与返回值为相对 key】
- [ ] 实现 key 校验：仅允许 `[a-zA-Z0-9/_.-]`、不含 `..`、不以 `/` 开头；`canonicalize` 后必须在 `STORAGE_ROOT` 之下。【可执行验证：单测覆盖 `../`、绝对路径、非法字符均拒绝】
- [ ] 实现上传临时文件 `tmp/<uuid>.part` → 校验通过后 `rename` 到最终 key；校验/事务失败删除临时文件与已落盘文件。【可执行验证：单测模拟失败路径断言文件不存在】
- [ ] 启动时 `create_dir_all(STORAGE_ROOT/documents, tmp)`；Unix 下目录 `0700`、文件 `0600`；Windows 仅在文档中标注"未做 ACL 硬化"（KI-D16）。【可执行验证：单测断言目录创建成功；平台条件编译审查】
- [ ] 存储不可写/读取失败映射为 `StorageError::Io` → 503 `SERVICE_UNAVAILABLE`，不泄露路径。【可执行验证：单测指向只读/不存在目录断言错误分类】
- [ ] `build_router` 不注册 `ServeDir`/`ServeFile`；直接 GET 存储 key 返回统一 404。【可执行验证：无库 HTTP 用例 `GET /documents/...` → 404 包络】
- [ ] 在 `src/infrastructure/parser.rs` 实现 TXT/MD 解析：严格 UTF-8 解码，失败返回 `ParseError::Corrupt`（不静默乱码）；正文为空/仅空白返回具名错误。【可执行验证：单测覆盖合法 UTF-8、非法字节、空文档、仅空白】
- [ ] 实现 Markdown 标题与中文条款行识别为 `ParsedBlock`（保留 `heading_level`/`heading_text`/`article_no`）；识别不到返回 `None`。【可执行验证：单测含"第三章 第十二条"样例】
- [ ] 按 KI-D4 处理 PDF：**未授权时** PDF 上传返回 415 `UNSUPPORTED_FILE_TYPE` 或任务失败"PDF 解析未启用"；**授权后**才在 `Cargo.toml` 加入 PDF crate 并实现文字层解析与页码，扫描件/加密/损坏返回明确错误。【可执行验证：未授权分支单测；授权后真实 PDF 属【需真实外部服务：阻塞、未执行】】
- [ ] 支持格式清单与失败文案固定为：TXT/MD 可用，PDF 依授权，DOCX/扫描件明确"暂不支持 OCR"。【可执行验证：单测断言 DOCX 扩展名被拒绝】

---

## 7. 知识库与入库任务仓储

- [ ] 在 `src/domain/ports.rs` 追加 `KnowledgeRepo`：`create_with_job`（事务内建文档+任务）、`find_by_id`、`list_by_scope`、`list_chunks`、`apply_publish`、`apply_archive`、`create_reprocess_job`。【可执行验证：`cargo build` + 端口签名审查】
- [ ] 在 `src/domain/ports.rs` 追加 `IngestionJobRepo`：`claim_next`、`heartbeat`、`advance_stage`、`mark_succeeded`、`mark_failed`、`reclaim_stale`、`find_latest_by_document`。【可执行验证：签名审查，无 SQL 类型外泄】
- [ ] 在 `src/infrastructure/knowledge_repo.rs` 实现 `create_with_job`：单事务插入 `documents` + `ingestion_jobs(queued)`；唯一冲突映射 `RepoError::Conflict`。【需真实库：事务回滚与唯一冲突用例，本轮未执行】
- [ ] 实现 `list_by_scope`：范围过滤来自授权（`school_id` 列表/campus），不信任请求参数；`keyword` 仅匹配 `title`/`document_no`；`effective_date` 命中区间（空端无界）；分页 `page/page_size`。【需真实库：分页/过滤/跨校隔离用例，本轮未执行】
- [ ] 实现 `find_by_id` + 最新任务联查、`list_chunks`（仅 `superseded_at IS NULL`，不返回向量）；不存在返回 `None`（上层 404）。【需真实库：用例，本轮未执行】
- [ ] 实现 `apply_publish`/`apply_archive`：条件更新 + 影响行数判定（`Applied`/`Conflict`/`NotFound`）+ 记录 `published_by/published_at/archived_at`；同事务写审计（若启用）。【需真实库：幂等与并发用例，本轮未执行】
- [ ] 在 `src/infrastructure/ingestion_repo.rs` 实现 `claim_next`：`SELECT ... WHERE status='queued' AND (next_attempt_at IS NULL OR next_attempt_at<=now()) ORDER BY created_at LIMIT 1 FOR UPDATE SKIP LOCKED` + 条件更新为 `processing`、`attempts+1`、`started_at`。【需真实库：双连接并发领取仅一方成功，本轮未执行】
- [ ] 实现 `mark_succeeded`：**单事务**内 `superseded_at = now()` 标记旧片段 + 插入新片段（含向量/模型/维度）+ 任务 `succeeded`/`stage=finalizing`/`finished_at`；任一步失败整体回滚。【需真实库：片段与状态一致性用例，本轮未执行】
- [ ] 实现 `mark_failed`：写 `error_code`/脱敏 `error_message`/`finished_at`；可重试错误且 `attempts < max_attempts` 时回 `queued` 并设 `next_attempt_at = now() + 30s × attempts`。【需真实库：重试与上限用例，本轮未执行】
- [ ] 实现 `reclaim_stale`：`processing` 且 `heartbeat_at < now() - ingestion_stale_seconds` → 可重试回 `queued`，否则 `failed(INGESTION_TIMEOUT)`。【需真实库：模拟过期心跳用例，本轮未执行】
- [ ] 审计端口落地：KI-D8 方案 A 写 `audit_logs`（仅非敏感元数据，失败不阻断主流程、仅告警）；方案 B 用 `tracing` 结构化日志（含 `request_id`/`document_id`/`job_id`/`action`）。【依裁定；方案 B 可用【可执行验证】日志断言】

---

## 8. 上传受理与任务入队（BE32）

- [ ] 在 `src/application/knowledge.rs` 实现 `upload` 编排：角色/范围校验 → 字段校验 → 文件安全检查 → 落盘 → 事务建文档+任务 → 审计；返回 `UploadAccepted{document_id, job_id, job_status}`。【可执行验证：受控端口单测；真实链路【需真实库】】
- [ ] 在 `src/api/knowledge.rs` 实现 multipart 解析：字段顺序无关，先缓存元数据，遇 `file` 流式写入临时文件；`Content-Type` 非 `multipart/form-data` → 400 `VALIDATION_ERROR`。【可执行验证：无库 HTTP 用例构造 multipart 断言字段缺失 400】
- [ ] 流式写入时累计字节数并增量计算 SHA-256（依赖 `sha2`），超过 `MAX_DOCUMENT_SIZE_MB` 立即中止 → 413 `FILE_TOO_LARGE`，不落最终文件。【可执行验证：单测构造超限流断言 413；依赖授权前不得合入】
- [ ] 上传字段校验：`title`/`issuing_authority`/`school_id` 必填；`campus_id` 必须属于 `school_id`；`effective_from ≤ effective_to`；缺任一必填 → 400 `VALIDATION_ERROR` 且无文档/任务/残留文件。【可执行验证：无库 400 用例 + 临时目录断言无文件】
- [ ] 文件安全检查调用 `inspect_file`，扩展名/MIME/魔数任一不符 → 415 `UNSUPPORTED_FILE_TYPE`，响应不返回检测细节，删除临时文件。【可执行验证：无库 415 用例】
- [ ] 重复上传策略：同 `school_id + file_hash + version_label` → 409 `DOCUMENT_DUPLICATE`（KI-D12 建议默认）；不同 `version_label` 新建文档、不静默覆盖。【需真实库：重复用例，本轮未执行】
- [ ] 事务失败时删除已 `rename` 的文件，避免"有文件无文档"；文件 IO 与模型调用均不在事务内。【需真实库：模拟插入失败断言文件被清理，本轮未执行】
- [ ] 在 `src/error.rs` 新增 `ApiResponse::accepted`（`code=202`、成功包络、无 `error_code`），上传返回 202 + `{document_id, ingestion_job_id, status:"queued"}`；DTO 内附 `document_status:"uploaded"` 消歧（KI-D5 附注、KI-D7）。【可执行验证：无库 202 前需先通过鉴权，真实库断言响应包络】
- [ ] 上传响应/日志不返回 `storage_key`、绝对路径、原始文件名以外的敏感信息。【可执行验证：响应体与日志断言】
- [ ] 在 `tests/knowledge_api.rs` 增加上传用例：无库 401、multipart 缺字段 400、伪造 `user_id`/`roles`/`storage_key` 字段被忽略；真实库 202、413、415、403。【可执行验证/需真实库：分别标注】

---

## 9. 文档列表、详情与片段查看（BE32 查询）

- [ ] 在 `src/api/knowledge.rs` 定义响应 DTO：列表项（`id/title/document_no/issuing_authority/school_id/campus_id/version_label/status/job/chunk_count/effective_from/effective_to/created_at`）、详情（`document+job`）、片段摘要（`id/chunk_index/heading_path/article_no/page_no/excerpt/embedding_model/embedding_dimensions`）。【可执行验证：序列化单测断言字段齐全且无 `storage_key`/向量】
- [ ] 实现列表查询参数字典：`status`（六值，未知 400）、`school_id`、`campus_id`、`keyword`、`effective_date`、`page`（≥1）、`page_size`（1–100）；未知参数忽略（KI-D9 建议默认）。【可执行验证：参数解析单测 + 无库非法参数 400】
- [ ] 列表范围过滤：`knowledge_admin(global)` 全部；`school` scope 仅本校；`campus` scope 仅该校区且**校级文档（`campus_id IS NULL`）不可见**（KI-D10 建议默认）；显式越权 `school_id` → 403。【需真实库：跨校/跨校区矩阵，本轮未执行】
- [ ] 详情/片段：不可见或不存在统一 404 `NOT_FOUND`（不泄露存在性）；不返回 `storage_key`、绝对路径、向量、正文全文（片段仅 `excerpt`）。【需真实库：他校 ID 用例，本轮未执行】
- [ ] 状态输出统一经 `display_status` 六值映射；`progress` 不返回（KI-D23）；`stage` 仅返回 `parsing/chunking/embedding/finalizing`。【可执行验证：DTO 单测断言无 `progress` 字段】
- [ ] 在 `src/api/knowledge.rs` 实现 `validate_document_request(path, query)`：路径 UUID、`status` 枚举、分页边界、日期格式；非法 → 400 且不触达数据库/鉴权。【可执行验证：无库用例断言非法参数 400 而非 401】
- [ ] 在 `src/api/router.rs` 新增 `document_routes` 并 `merge`：7 条路由（`GET/POST /admin/documents`、`GET /admin/documents/{id}`、`GET .../{id}/chunks`、`POST .../{id}/reprocess|publish|archive`）；`route_layer(auth_guard)` + `route_layer(validate_document_request)`（校验在前）。【可执行验证：`cargo test --test knowledge_api` 401/400 用例】
- [ ] `DELETE /api/v1/admin/documents/{id}` 不注册路由 → 统一 404；`POST /admin/knowledge/search-test` 不实现（B7）。【可执行验证：无库用例断言 404】
- [ ] 列表/详情/片段补充分页与过滤断言：`total` 与跨页一致、第 1 页边界、空结果。【需真实库：用例，本轮未执行】

---

## 10. 入库 Worker 与单任务执行（BE32/BE33）

- [ ] 在 `src/worker/ingestion.rs` 实现 `IngestionWorker`：按 `ingestion_worker_concurrency` 启动并发槽，循环 `claim_next`；无任务按 2s→4s→5s 退避。【可执行验证：单测用内存替身断言退避上限与无任务不空转】
- [ ] 实现任务执行前配置校验：`ai_base_url`/`ai_api_key`/`ai_embedding_model` 缺失 → 不发起外部请求，任务 failed `MODEL_NOT_CONFIGURED`。【可执行验证：替身单测断言 provider 调用次数为 0】
- [ ] 在 `src/application/ingestion.rs` 实现 `process_job` 编排：`stage=parsing` → 读存储 → 解析 → `stage=chunking` → 切分 → 分批 Embedding（**事务外**）→ `stage=finalizing` → 事务写片段+成功。【可执行验证：受控替身全链路单测；真实库【需真实库】】
- [ ] 每次阶段推进与每 30s 心跳更新 `heartbeat_at`；心跳间隔必须 < `stale/3`。【需真实库：心跳可见性用例，本轮未执行】
- [ ] 失败分类写库：`MODEL_NOT_CONFIGURED`/`MODEL_PROVIDER_ERROR`/`RATE_LIMITED`/`UPSTREAM_TIMEOUT`/`EMBEDDING_DIMENSION_MISMATCH`/`DOCUMENT_PARSE_FAILED`/`UNSUPPORTED_FILE_TYPE`/`STORAGE_UNAVAILABLE`/`INTERNAL_ERROR`；`error_message` 脱敏（无堆栈/路径/key/正文）。【可执行验证：替身注入各错误断言分类与文案】
- [ ] 任务级重试：仅可重试错误且 `attempts < max_attempts` 回 `queued` + `next_attempt_at`；达到上限后不再自动领取。【需真实库：连续失败用例，本轮未执行】
- [ ] 实现 `reclaim_stale` 并在每轮附带执行；进程崩溃/卡死不永久占用 `processing`。【需真实库：模拟过期心跳，本轮未执行】
- [ ] `src/state.rs` 追加 `knowledge`/`ingestion`/`storage`/`embedding`/`audit` 装配（全部在 `with_captcha_issuer` 内构造，保持既有顺序）。【可执行验证：`cargo test --lib state`】
- [ ] `src/main.rs` 在 `axum::serve` 前 spawn Worker（受 `ingestion_worker_enabled` 控制），新增 `shutdown_signal()` + `watch` 通知；`axum::serve(...).with_graceful_shutdown(...)`。【可执行验证：`INGESTION_WORKER_ENABLED=false` 启动不 spawn；手工 Ctrl+C 观察日志】
- [ ] 优雅停机：停止领取，当前任务最多等待 `ai_request_timeout_seconds + 30s`；超时交由 stale 回收。【可执行验证：单测用 `watch` 信号断言不再领取】
- [ ] 数据库不可用时轮询退避（5s→60s），不退出进程、不丢任务。【可执行验证：死端口启动 Worker 观察退避日志】

---

## 11. 重处理、发布与归档（BE32/BE34）

- [ ] 在 `src/application/knowledge.rs` 实现 `reprocess`：状态前置（failed 可；succeeded 须先归档，KI-D20 建议默认；processing 拒绝）→ 创建新任务（旧任务保留）→ 审计。【可执行验证：状态机单测；真实库【需真实库】】
- [ ] 并发重处理：依赖 `UNIQUE(document_id) WHERE status IN ('queued','processing')` 或条件插入；冲突 → 409 `INGESTION_JOB_BUSY`。【需真实库：并发用例，本轮未执行】
- [ ] 实现 `publish`：仅 `succeeded` 且 `chunk_count > 0` 可发布；否则 422 `BUSINESS_RULE_VIOLATION`；重复发布幂等 200；记录 `published_by/published_at`；审计。【可执行验证：规则单测；真实库【需真实库】】
- [ ] 实现 `archive`：仅 `published` 可归档（`pending_review` 是否允许由 KI-D19 裁定，建议默认仅 published）；重复归档幂等 200；**不删除片段与文件**；审计。【可执行验证：规则单测；真实库【需真实库】】
- [ ] 非法迁移统一映射 409 `INVALID_STATE_TRANSITION`；跨校/不可见统一 403/404，不泄露标题。【需真实库：权限矩阵，本轮未执行】
- [ ] 为 B7 预留可判定字段：发布状态、`effective_from/effective_to`、`school_id/campus_id` 均落库且可查询；**不实现检索**。【可执行验证：迁移与 DTO 字段审查】
- [ ] 补 `src/api/knowledge.rs` 三个 Handler：`reprocess`、`publish`、`archive`，复用统一包络与 DTO。【可执行验证：无库 401/400；真实库前需鉴权】
- [ ] 审计断言：上传/重处理/发布/归档均可按 `document_id` 追溯操作者、动作、结果、时间；方案 B 时标注"日志降级"。【需真实库 / 依裁定】

---

## 12. 分层测试与验收汇总（四层必须分开汇报）

- [ ] L1 纯规则单测：状态映射、任务状态机、切分、字段校验、文件类型判定、配置解析与脱敏，全部位于各模块 `#[cfg(test)]`。【可执行验证：`cargo test --lib` 全绿】
- [ ] L2 受控替身链路：上传→Worker→片段→发布→归档；注入 429/401/超时/维度不符；断言无"伪成功"。【可执行验证：`cargo test --test knowledge_api`（无库部分）】
- [ ] L3 真实库：全链路、并发重处理/并发发布、跨校隔离、迁移回归。【需真实库：`DATABASE_URL=... cargo test --test knowledge_api -- --ignored`，本轮未执行】
- [ ] L4 真实外部服务：G1–G6。【需真实外部服务：全部阻塞、未执行】
- [ ] 安全扫描：响应体/日志/测试产物断言不含 API key、连接串、绝对路径、堆栈；`student`/`service_admin` 全端点 403；`knowledge_admin(global)` 允许；`school` scope 跨校 403/404。【可执行验证 + 需真实库：分列汇报】
- [ ] 验收矩阵逐条对照 AC-KB-01–18、AC-SEC-01–07、AC-ERR-01–09，每条标注"通过/未执行/阻塞"，**不得合并为整体通过**。【可执行验证：产出对照表】
- [ ] 性能目标仅标注"目标/未验证"：上传 P95 ≤2s、列表/详情 P95 ≤500ms、单文档 ≤5min。【需真实库/外部服务：未执行】

---

## 13. 配置、部署与文档收尾（不改契约）

- [ ] 在项目说明文件追加"已实现/未实现/阻塞/真实服务未验证"清单：实现 BE27–BE34，未实现 B7 检索/问答/Agent、DELETE、search-test、OCR/DOCX。【可执行验证：文件 diff 审查】
- [ ] 在部署说明中补充：`STORAGE_ROOT` 目录与权限、`MAX_REQUEST_BODY_MB` 与 `MAX_DOCUMENT_SIZE_MB` 的余量关系（KI-D24）、Windows ACL 未硬化（KI-D16）、Worker 开关与并发上限。【可执行验证：文档审查】
- [ ] 产出契约变更提案（**只提案，不改 `project/docs/plans/`**）：202 响应、双状态映射、列表参数、阶段枚举、错误码 5 个、归档优先级、上传响应 `status` 语义、请求体上限。【可执行验证：提案文件/汇报内容与 design §2.10 对齐】
- [ ] 提交前检查：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`cargo test --lib`；确认 `git status` 无白名单外文件。【可执行验证：命令输出留证】
- [ ] 汇报时逐项列出改动文件、验证命令与实际输出、未执行项与阻塞原因、KI 裁定状态。【可执行验证：汇报材料核对】

---

## 14. 阻塞项与"未获裁定时的最小可执行路径"

> **以下均为"待用户裁定 + 建议默认"，不得由实现方自行定稿。** 表中"最小可执行路径"用于在裁定前仍可推进、且不产生不可回退的契约/迁移绑定。

| 编号 | 事项 | 建议默认（待裁定） | 阻塞级别 | 未获裁定时的最小可执行路径 |
|---|---|---|---|---|
| **KI-D1** | 新迁移编号与文件名 | `0005_knowledge_base.sql` | **阻塞迁移** | 不动 `migrations/`；只完成第 2–4 章（纯规则、AI 端口、客户端与替身测试），不建表、不接数据库 |
| **KI-D5** | 单字段 vs 处理/发布双状态 | 内部双字段，对外单一 `status` 六值映射 | **阻塞迁移设计** | 仅实现 `domain/knowledge.rs` 的双状态模型与 `display_status` 纯函数 + 单测；不建表、不接 API 状态输出 |
| **KI-D8** | `audit_logs` 是否本轮建表 | 方案 A：同 `0005` 建最小表 | 不阻塞编码，阻塞审计验收 | 采用方案 B：`AuditRepo` 以 `tracing` 实现日志降级，不建 `audit_logs`；AC-SEC-07 标注"日志降级" |
| **KI-D4** | PDF/内容检测依赖授权 | 授权 `sha2`（必需）+ 1 个 PDF 文本解析 crate；魔数用标准库 | **阻塞 PDF 验收**；`sha2` 阻塞上传去重 | 仅支持 TXT/MD；PDF 上传 415；不加入 `pdf-extract`；`sha2` 未授权前不实现上传（因 `file_hash` 必需），只做第 2–4 章 |
| KI-D12 | 重复上传策略 | 同 `school_id+file_hash+version_label` → 409；不同版本新建 | 阻塞重复验收 | 按建议默认实现并加单测；汇报中标注"按建议默认，待裁定可调整" |
| KI-D20 | 已发布文档重处理 | 必须先归档再重处理，否则 409 | 不阻塞编码 | 按建议默认实现；在 `reprocess` 单测中固定该断言，便于裁定后调整 |
| KI-D10/KI-D11 | 范围与 system_admin | `global` 可管全部；`system_admin` 允许（按 global） | 不阻塞编码 | 按建议默认实现并写死规则于 `application`，测试覆盖；汇报标注待确认 |
| KI-D13/KI-D14 | 切分与批量参数 | max 1000 / overlap 150 / min 50；批量 16、超时 30s、重试 2 | 不阻塞编码 | 全部做成配置项，默认值如左；测试断言配置生效 |
| KI-D15 | 向量索引 | 只建列与普通/唯一索引，不建 HNSW/IVFFlat | 不阻塞编码 | 迁移不建向量索引；B7 再补 |
| KI-D17/KI-D18 | Worker 方式与回收 | 进程内、并发 1、心跳 30s、stale 900s | 不阻塞编码 | 进程内实现；阈值全部可配；预留独立 bin 复用 `IngestionService`（不实现该 bin） |
| KI-D19 | 归档/删除/片段查看优先级 | 归档纳入 P0；片段只读实现；DELETE 不实现 | 不阻塞编码 | 7 条路由中不注册 DELETE；片段接口只读 |
| KI-D22/KI-D23 | 前端契约与进度 | 后端只提供 `/admin/documents*`；不返回 `progress` | 联调前必须解决 | 不碰前端；后端 DTO 不含 `progress`；汇报中列出前端待改点 |
| KI-D24 | 请求体上限 | `MAX_REQUEST_BODY_MB = MAX_DOCUMENT_SIZE_MB + 5`，并做 413 包络改写 | 不阻塞编码 | 按建议默认实现；配置项可覆盖 |

### 14.1 真实外部门槛状态（必须如实汇报）

| 门槛 | 内容 | 当前状态 |
|---|---|---|
| G1 | 真实 Chat 调用一次 | **未执行（无 key）** |
| G2 | 真实 Embedding 调用（维度 1024） | **未执行（无 key）** |
| G3 | 真实错误行为（401/429/超时） | **未执行** |
| G4 | 真实文档端到端（MD/TXT + 文字型 PDF） | **未执行**（PDF 依赖待授权） |
| G5 | 干净库 `0001`→`0005` 迁移 | **未执行（需真实库）** |
| G6 | 演示数据（自编、标注 demo） | **未执行** |

---

## 15. 任务依赖图（执行顺序）

```text
1 前置门禁
   ├─ 2 领域纯规则 ─────────────┐
   ├─ 3 AI 端口与配置（BE27）    │
   │     └─ 4 客户端（BE28）     │
   │           └─ 5 真实 key 门槛（阻塞）
   └─ 6 迁移 0005（BE29，待 KI-D1/D5/D8）
         └─ 7 存储与解析（BE30）
               └─ 8 仓储
                     ├─ 9 上传（BE32）
                     ├─ 10 查询（BE32）
                     └─ 11 Worker 与入库（BE32/BE33）
                           └─ 12 重处理/发布/归档（BE34）
                                 └─ 13 分层测试与验收
                                       └─ 14 配置/部署/文档收尾
```

- 第 2–4 章可并行于第 6 章的裁定等待期。
- 第 9/10/12 章依赖第 8 章仓储；第 11 章依赖第 4 章客户端与第 7 章解析器。
- 第 5 章（真实 key）与第 6 章 G5 不阻塞编码，但阻塞"真实验收"结论。