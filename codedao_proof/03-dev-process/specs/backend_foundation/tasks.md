# 后端基础框架与基础 API 编码任务规划

> **特性标识：** backend_foundation
> **文档类型：** 编码任务规划（Tasks，"按依赖排序的可执行工作项"）
> **需求基线：** `.codeartsdoer/specs/backend_foundation/spec.md`（V1.0）
> **契约基线：** `project/docs/api.md`、`architecture.md`、`database.md`、`development-rules.md`、`task-board.md`、`open-decisions.md`、`testing.md`、`deployment.md`
> **对应后端路线：** `task-board.md` 的 B0 事实性修正 + B1（BE01–BE05）+ BE06/BE07 的机制部分
> **文档缺口说明：** 本目录下**不存在 design.md**。本轮不补写独立设计文档，改以 `spec.md` 的需求规格 + `project/docs/` 现有架构/API/数据库契约作为设计基线；涉及物理库表设计、迁移编号等仍属未决的项，按第 3 章"待确认决策点"处理，不擅自定稿。

---

## 0. 通用约束（每个任务均须遵守）

1. **依赖冻结**：仅使用 `project/backend/Cargo.toml` / `Cargo.lock` 已声明的 crate（axum 0.8.9、tokio 1.54.1、tower-http 0.7.1、sqlx 0.9.0、pgvector 0.4、reqwest 0.13、uuid、chrono、serde/serde_json、thiserror 2、anyhow、tracing、tracing-subscriber、dotenvy）。**沙箱无外网，禁止新增任何 crate**；编译失败按实际错误修复。
2. **禁止编译期数据库依赖**：本轮**不得使用** `sqlx::query!` / `query_as!` 等需要 `DATABASE_URL` 或 `.sqlx/` 离线数据的编译期宏。数据库访问一律使用运行时 API（`sqlx::query` / `query_as` / `QueryBuilder`）。可用 `sqlx::migrate!`（该宏仅读取文件系统，不需要数据库）。
3. **可编译可验证**：每个任务完成后必须可通过 `cargo fmt --all --check` 且 `cargo check --locked`（必要时 `--offline`）编译通过；涉及逻辑的任务须附单元测试。
4. **分层边界**：`api`（路由/DTO/校验/状态码转换）→ `application` → `domain`；`infrastructure` 提供连接池/迁移等适配。业务逻辑不入 `main.rs` 或 Handler；`domain` 不依赖 axum/sqlx。
5. **安全**：密钥只来自后端环境变量；响应与日志禁止出现连接串、Token、堆栈、SQL 或内部路径。
6. **只改当前阶段文件**：不改动 `project/frontend/`、不改动 `project/docs/` 契约内容（如需更新契约先评审）；migration 编号后续统一分配。
7. **验证命令统一工作目录**：`project/backend`。

**统一验证命令：**

```powershell
# 工作目录：project/backend
cargo fmt --all --check
cargo check --locked
cargo check --offline        # 依赖已缓存时的离线校验
cargo test --locked
```

---

## 1. 任务依赖关系

```text
S1 事实性修正与库模块声明（无前置）
      ↓
S2 配置加载与 fail-fast 校验
      ↓
S3 统一响应包络与错误模型
      ↓
S4 应用状态装配（AppState）
      ↓
S5 路由、request_id 追踪与日志中间件
      ↓
S6 健康检查 API（/health、/health/database）
      ↓
S7 连接池、SQLx 迁移机制与首个合法 migration
      ↓
S8 main.rs 启动装配与 fail-fast 退出
      ↓
S9 测试补齐、离线验收与交付说明
      ↓
S10 决策点与不做清单归档（可由 S9 附带完成）
```

> 说明：S2 与 S3 无相互依赖，可并行；S4 依赖 S2；S5 依赖 S3；S6 依赖 S4、S5；S7 依赖 S4；S8 依赖 S2/S4/S5/S6/S7。

---

## 2. 编码任务清单

## S1 事实性修正与库模块声明

**目标**：使 `project/backend` 从"空骨架"变为"可编译的库结构"，修正已知事实性偏差（spec 1.4.1）。

### S1.1 修正 `infrastructure/moc.rs` 为合法模块入口

- [ ] 删除 `project/backend/src/infrastructure/moc.rs`（0 字节、疑似 `mod.rs` 笔误），新建 `project/backend/src/infrastructure/mod.rs`（最小合法内容：模块文档注释；暂不声明子模块）。
- 涉及文件：删除 `src/infrastructure/moc.rs`；新建 `src/infrastructure/mod.rs`
- 依赖：无
- 验收标准：`src/infrastructure/` 下存在合法 `mod.rs`；`moc.rs` 不再存在；`cargo check --locked` 可编译（`mod.rs` 为空即合法模块）。
- 验证命令：`cargo fmt --all --check && cargo check --locked`

### S1.2 在 `lib.rs` 声明各层模块

- [ ] 修改 `project/backend/src/lib.rs`，声明 `pub mod config; pub mod error; pub mod state; pub mod api; pub mod application; pub mod domain; pub mod infrastructure; pub mod worker;`（对应文件已存在，空文件为合法模块）。
- 涉及文件：`src/lib.rs`
- 依赖：S1.1
- 验收标准：`cargo check --locked` 通过；`cargo build --lib` 生成的 `libbackend.rlib` 含全部模块；无 `unresolved module` 错误。
- 验证命令：`cargo check --locked`

### S1.3 移除非法占位 migration 文件

- [ ] 删除 `project/backend/migrations/此部分是数据库迁移`（0 字节、文件名非法，会导致 `sqlx migrate` 与后续 `sqlx::migrate!` 宏解析失败）。
- 涉及文件：删除 `migrations/此部分是数据库迁移`
- 依赖：无
- 验收标准：`migrations/` 目录下不再存在非法命名文件；后续 S7 将创建首个合法 `0001_*.sql`。
- 验证命令：`cargo check --locked`（此时目录可为空，不得引入 `sqlx::migrate!` 宏，避免空目录编译报错——该宏在 S7 内一并引入）

> **降级/无库说明**：本任务与数据库、模型服务无关，纯静态改动，可直接离线验证。

---

## S2 配置加载与 fail-fast 校验

**目标**：实现配置读取、默认值填充与必需项 fail-fast 校验（spec 5.1，对应 BE02）。

### S2.1 定义配置结构与字段清单

- [ ] 在 `src/config.rs` 定义 `AppConfig`（只读）及其字段：`app_env`、`app_host`、`app_port`、`rust_log`、`database_url`（必填）、`database_max_connections`、`database_connect_timeout_seconds`、`storage_root`、`max_document_size_mb`、`max_image_size_mb`、`cors_allowed_origins`（复数列表）；`AI_*` 系列仅**预留字段/枚举**，本轮不强制必填、不接入。
- 涉及文件：`src/config.rs`
- 依赖：S1
- 验收标准：字段命名与 spec 5.1.1 配置项清单一致；无硬编码密钥；结构体可 `Debug`（但 `database_url` 等敏感字段在日志中须脱敏）。
- 验证命令：`cargo check --locked`

### S2.2 实现 `from_env()` 加载与默认值

- [ ] 实现 `AppConfig::from_env() -> Result<AppConfig, ConfigError>`：使用 `dotenvy` 兜底加载 `.env`，经 `std::env::var` 读取；可选项缺失时回落安全默认值（`APP_ENV=development`、`APP_HOST=127.0.0.1`、`APP_PORT=8080`、`RUST_LOG=info,tower_http=info`、`DATABASE_MAX_CONNECTIONS=10`、`DATABASE_CONNECT_TIMEOUT_SECONDS=5`、`STORAGE_ROOT=./storage`、`MAX_DOCUMENT_SIZE_MB=20`、`MAX_IMAGE_SIZE_MB=5`）。`DATABASE_MAX_CONNECTIONS`/连接超时默认值在 spec 中标注"待确认"，先用建议默认并在交付说明中标注。
- 涉及文件：`src/config.rs`
- 依赖：S2.1
- 验收标准：未提供 `DATABASE_URL` 时返回 `Err(ConfigError::MissingRequired { name: "DATABASE_URL", .. })`（明确缺失项名称与修复提示），**不得 panic**；未提供可选端口时使用 8080。
- 验证命令：`cargo test --locked`

### S2.3 定义 `ConfigError` 并保证可读错误

- [ ] 用 `thiserror` 定义 `ConfigError`（`MissingRequired`、`InvalidValue` 等），错误消息包含配置项名称与修复提示；敏感值不得进入错误消息。
- 涉及文件：`src/config.rs`
- 依赖：S2.2
- 验收标准：错误类型可被上层 `downcast`/匹配，便于 S8 fail-fast 打印与退出。
- 验证命令：`cargo test --locked`

### S2.4 配置单元测试

- [ ] 在 `src/config.rs` 的 `#[cfg(test)] mod tests` 覆盖：缺失 `DATABASE_URL` → 报错且信息含项名；可选项缺失 → 默认值正确；非法端口（非数字/越界） → 报错。测试使用假 `DATABASE_URL`（如 `postgres://demo:demo@localhost:5432/demo`），**不建立真实连接**。
- 涉及文件：`src/config.rs`
- 依赖：S2.3
- 验收标准：`cargo test --locked` 中配置测试全部通过；测试不依赖数据库/模型服务。
- 验证命令：`cargo test --locked config`

> **降级/无库说明**：配置校验为纯逻辑，测试仅设置环境变量，不做任何网络/数据库访问。

---

## S3 统一响应包络与错误模型

**目标**：落地统一成功/错误包络、业务码与 HTTP 状态码映射、脱敏（spec 5.3，对应 BE04 的错误部分）。

### S3.1 定义业务码与统一响应结构

- [ ] 在 `src/error.rs` 定义 `ErrorCode` 枚举（至少落地 `OK`、`BAD_REQUEST`、`VALIDATION_ERROR`、`NOT_FOUND`、`INTERNAL_ERROR`、`SERVICE_UNAVAILABLE`；其余 `CREATED`、`ACCEPTED`、`UNAUTHORIZED`、`FORBIDDEN`、`CONFLICT`、`INVALID_STATE_TRANSITION`、`FILE_TOO_LARGE`、`UNSUPPORTED_FILE_TYPE`、`BUSINESS_RULE_VIOLATION`、`RATE_LIMITED`、`MODEL_PROVIDER_ERROR`、`UPSTREAM_TIMEOUT` **定义并预留**，本轮不主动触发），并提供 `as_str()`。定义 `ApiResponse<T> { success, code, message, data: Option<T>, request_id }`（`serde` 序列化）。
- 涉及文件：`src/error.rs`
- 依赖：S1
- 验收标准：成功包络字段为 `success/code/message/data/request_id`；`code` 取值与 `api.md` 1.4 一致。
- 验证命令：`cargo check --locked`

### S3.2 定义 `AppError` 与 HTTP 映射

- [ ] 定义 `AppError`（`thiserror`），覆盖本轮最小集合；实现 `IntoResponse`：状态码与业务码严格按 `api.md` 1.4 / spec 5.3.1 表映射（400→`BAD_REQUEST`/`VALIDATION_ERROR`、404→`NOT_FOUND`、500→`INTERNAL_ERROR`、503→`SERVICE_UNAVAILABLE`）。错误响应体为 `success=false`、`code`、可读 `message`、可选 `details`、`request_id`。
- 涉及文件：`src/error.rs`
- 依赖：S3.1
- 验收标准：`details` 省略或仅含安全字段；**禁止**包含 SQL、堆栈、连接串、API Key、内部路径；未预期错误映射为 500 且对外脱敏。
- 验证命令：`cargo test --locked`

### S3.3 定义 `RequestId` 公共类型

- [ ] 在 `src/error.rs` 定义 `RequestId(String)` newtype（`Clone`），提供生成（uuid v4）与从字符串解析（校验非空/长度上限）能力；作为错误与成功响应共用的追踪标识类型（供 S5 中间件注入）。
- 涉及文件：`src/error.rs`
- 依赖：S3.1
- 验收标准：可生成合法 request_id；非法输入可安全回落为生成值（供 S5 使用）。
- 验证命令：`cargo test --locked`

### S3.4 错误映射与包络单元测试

- [ ] 覆盖：各类 `AppError` → 期望 HTTP 状态码与业务码；成功/错误包络 JSON 字段完整且脱敏；序列化后不含敏感字段。
- 涉及文件：`src/error.rs`
- 依赖：S3.2、S3.3
- 验收标准：`cargo test --locked` 通过；无数据库/模型依赖。
- 验证命令：`cargo test --locked error`

> **降级/无库说明**：包络与错误映射为纯逻辑，测试仅构造错误并检查 `Response`/JSON，不访问外部系统。

---

## S4 应用状态装配（AppState）

**目标**：集中装配只读共享状态（配置 + 数据库连接池），支持数据库不可用时的降级启动（spec 5.1.3、5.2.1，对应 BE03）。

### S4.1 定义 `AppState`

- [ ] 在 `src/state.rs` 定义 `AppState { config: Arc<AppConfig>, db: Option<sqlx::PgPool> }`，`#[derive(Clone)]`；提供 `AppState::new(config) -> AppState`（同步装配，不建立连接）。
- 涉及文件：`src/state.rs`
- 依赖：S2
- 验收标准：Handler 可经 `State<AppState>` 读取配置与连接池，不得自行读环境变量或建池。
- 验证命令：`cargo check --locked`

### S4.2 使用 lazy 连接池避免启动阻塞

- [ ] 在 `src/state.rs`（或复用 S7 的 `infrastructure::database`）以 `PgPoolOptions::new().max_connections(cfg.database_max_connections).acquire_timeout(Duration::from_secs(cfg.database_connect_timeout_seconds)).connect_lazy(url)` 创建 `Option<PgPool>`；`connect_lazy` 不实际建立连接，保证数据库不可用时长也能启动（spec 4.2.1）。
- 涉及文件：`src/state.rs`
- 依赖：S4.1
- 验收标准：给定合法但不可达的 `DATABASE_URL`，`AppState::new` 不 panic、不阻塞；`db` 为 `Some(lazy pool)`。
- 验证命令：`cargo test --locked state`

### S4.3 状态装配单元测试

- [ ] 覆盖：合法假 URL → `AppState::new` 成功且 `db.is_some()`；无 `DATABASE_URL` 场景由 S2 在配置层拦截（本测试仅覆盖有值情形）。测试不发起真实连接。
- 涉及文件：`src/state.rs`
- 依赖：S4.2
- 验收标准：测试通过且不依赖数据库。
- 验证命令：`cargo test --locked state`

> **降级/无库说明**：`connect_lazy` 不触发网络；无数据库时 Health 检查由 S6 如实返回 503。

---

## S5 路由、request_id 追踪与日志中间件

**目标**：装配 `/api/v1` 路由骨架与公共中间件（request_id、tracing、CORS、请求体限制），并统一未知路由 404（spec 5.5、5.6，对应 BE04）。

### S5.1 初始化结构化日志

- [ ] 提供 `init_tracing()`（放 `src/main.rs` 私有辅助或 `src/api/` 内的启动辅助），使用 `tracing_subscriber::fmt().with_env_filter(EnvFilter::new(cfg.rust_log))`（`RUST_LOG` 可覆盖），输出结构化日志；初始化失败须显式报错，不得静默进入"无日志"状态（spec 5.5.3）。
- 涉及文件：`src/main.rs`（或经 S8 统一）
- 依赖：S2
- 验收标准：`RUST_LOG` 生效；启动日志为结构化输出；不打印敏感值。
- 验证命令：`cargo check --locked`

### S5.2 实现 request_id 中间件

- [ ] 在 `src/api/middleware.rs` 实现 `axum::middleware::from_fn`：读取请求头 `x-request-id`；缺失或非法时用 `RequestId` 生成 uuid v4；写入请求 `Extensions` 供 Handler 读取；在**响应头**回显 `x-request-id`（spec 5.5.1）。成功/错误响应体中的 `request_id` 由 Handler 从扩展读取后填（保证一致）。
- 涉及文件：新建 `src/api/middleware.rs`；修改 `src/api/mod.rs`（声明 `pub mod middleware;`）
- 依赖：S3
- 验收标准：客户端携带合法标识 → 沿用；未携带 → 生成；响应头与响应体 `request_id` 一致。
- 验证命令：`cargo test --locked`

### S5.3 装配 Router 骨架与公共中间件

- [ ] 新建 `src/api/router.rs`，实现 `pub fn build_router(state: AppState) -> Router`：`Router::new().nest("/api/v1", ...).fallback(not_found).with_state(state)`，并叠加 `TraceLayer::new_for_http()`（tower-http `trace`）、`CorsLayer`（`cors`，来源来自 `cors_allowed_origins` 配置白名单，**不任意放开**）、`RequestBodyLimitLayer`（`limit`，上限取 `max_document_size_mb`）、`request_id` 中间件。`fallback` 返回统一 404 `NOT_FOUND` 包络。在 `src/api/mod.rs` 声明 `pub mod router;`。
- 涉及文件：新建 `src/api/router.rs`；修改 `src/api/mod.rs`
- 依赖：S4、S5.2
- 验收标准：所有基础路径带 `/api/v1` 前缀；未知路径返回 404 + `NOT_FOUND` 统一包络；CORS 白名单来自配置。
- 验证命令：`cargo check --locked`

### S5.4 中间件单元测试（无服务、无数据库）

- [ ] 覆盖：request_id 生成/沿用逻辑；`fallback` 404 包络结构。测试直接调用中间件/ handler 函数，或使用 S9 的 reqwest 起本地服务方式，**不依赖数据库**。
- 涉及文件：`src/api/middleware.rs`、`src/api/router.rs`
- 依赖：S5.3
- 验收标准：`cargo test --locked` 通过。
- 验证命令：`cargo test --locked`

> **降级/无库说明**：`build_router` 只做装配，构造 Router 不需要数据库连接；CORS/limit 为静态配置。

---

## S6 健康检查 API

**目标**：实现 `GET /api/v1/health` 与 `GET /api/v1/health/database`（spec 5.4，对应 BE05）。

### S6.1 进程健康检查接口

- [ ] 新建 `src/api/health.rs` 实现 `GET /api/v1/health`：**不访问数据库**，返回 200 与统一包络，`data: { status: "ok", version: env!("CARGO_PKG_VERSION") }`，含 `request_id`（spec 5.4.1）。在 `src/api/mod.rs` 声明 `pub mod health;`。
- 涉及文件：新建 `src/api/health.rs`；修改 `src/api/mod.rs`
- 依赖：S5、S3
- 验收标准：数据库不可用时仍返回 200 且 `success=true`；`data` 含非敏感 `version`；不含连接串。
- 验证命令：`cargo test --locked health`

### S6.2 数据库连通性检查接口

- [ ] 实现 `GET /api/v1/health/database`：从 `AppState.db` 取连接池，执行 `sqlx::query("SELECT 1").fetch_one(&pool)` 并包 `tokio::time::timeout(cfg.database_connect_timeout_seconds)`；连通 → 200，`data: { status: "ok", database: "up" }`；不可用/超时/无池 → 503 + `SERVICE_UNAVAILABLE`，不 panic；响应与日志不含连接串（spec 5.4.1b、5.4.3）。
- 涉及文件：`src/api/health.rs`
- 依赖：S6.1、S4
- 验收标准：`db=None` 或探测失败时返回 503 与 `SERVICE_UNAVAILABLE`；不得无限等待。
- 验证命令：`cargo test --locked health`

### S6.3 在 Router 注册健康检查路由

- [ ] 在 `src/api/router.rs` 的 `/api/v1` 下注册 `/health` 与 `/health/database`。
- 涉及文件：`src/api/router.rs`
- 依赖：S6.2
- 验收标准：路径与 `api.md` 第 2 节一致。
- 验证命令：`cargo check --locked`

### S6.4 健康检查测试（含降级）

- [ ] 覆盖：`/health` → 200 且包络字段完整；`/health/database` 在 `db=None` 时 → 503 + `SERVICE_UNAVAILABLE`；未定义路径 → 404 + `NOT_FOUND`；响应含 `request_id` 且无敏感字段。
- 涉及文件：`src/api/health.rs`、`tests/`（见 S9.2）
- 依赖：S6.3
- 验收标准：测试通过并标注"无数据库环境（降级）"。
- 验证命令：`cargo test --locked`

> **降级/无库说明**：无数据库时 `/health` 必须 200、`/health/database` 必须 503，且测试须标记为无数据库环境，不得报告为"真实服务通过"（对齐 `testing.md` §1、INF-03）。

---

## S7 连接池、SQLx 迁移机制与首个合法 migration

**目标**：建立唯一迁移来源与首个核心主体 migration（spec 5.2，对应 BE06/BE07 机制部分）。

### S7.1 infrastructure 层封装连接池与迁移

- [ ] 新建 `src/infrastructure/database.rs`：提供 `create_lazy_pool(cfg) -> Option<PgPool>`（供 S4 复用/统一）与 `run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError>`（调用编译期嵌入的 `sqlx::migrate!("./migrations")` 宏）。在 `src/infrastructure/mod.rs` 声明 `pub mod database;`。
- 涉及文件：新建 `src/infrastructure/database.rs`；修改 `src/infrastructure/mod.rs`、`src/state.rs`（改为复用此函数）
- 依赖：S4
- 验收标准：迁移执行逻辑唯一（仅此一处），不存在 CLI 与启动两套冲突执行；`sqlx::migrate!` 宏在编译期仅读文件系统，不需数据库。
- 验证命令：`cargo check --locked`

### S7.2 创建首个合法 migration

- [ ] 新建 `project/backend/migrations/0001_core_entities.sql`，按 spec 5.2.1 与 `database.md` 第 2 章、第 7 章落地核心主体：`schools`、`campuses`、`users`、`user_roles`、`student_profiles`。约束（逻辑层面）：校区唯一归属学校、`users.username` 唯一、`user_roles` 能表达"角色 + 授权范围（scope_type/scope_id）"、`student_profiles` 归属唯一账号并可归属学校、学校/校区相关主体携带明确归属（学校隔离）。**不创建 pgvector 向量列/索引**（依赖 D02 维度决策）。
- 涉及文件：新建 `migrations/0001_core_entities.sql`
- 依赖：S7.1
- 验收标准：迁移文件命名合法（递增编号 + 简短描述）；含主外键、唯一、非空约束；不含真实密钥/授权数据；可被 `sqlx::migrate!` 识别。
- 验证命令：`cargo check --locked`（离线宏解析通过）；**迁移执行验证需真实数据库**（见下）

### S7.3 迁移执行策略与错误可见

- [ ] 约定迁移执行方式为"启动时若数据库可达则 `run_migrations`"，失败记录迁移编号与原因、不静默忽略（spec 5.2.3）；数据库不可用时记录 warning 并继续启动。
- 涉及文件：`src/infrastructure/database.rs`
- 依赖：S7.2
- 验收标准：迁移失败有可读错误且不进入"假装成功"；执行方式在 README/交付说明中标注。
- 验证命令：需真实数据库（见 S9.4）

> **降级/无库说明**：`sqlx::migrate!` 为编译期宏，无数据库时 `cargo check`/`cargo test` 仍可编译通过；迁移"实际执行"验证必须连接真实 PostgreSQL，无库环境下标记为**阻塞/未执行**，禁止伪造通过。

---

## S8 main.rs 启动装配与 fail-fast 退出

**目标**：实现最小可运行入口：加载配置、初始化日志、装配状态、尝试迁移、启动 HTTP 服务（spec 5.1、1.4.1-3，对应 BE01–BE05 串联）。

### S8.1 实现 async 主函数启动流程

- [ ] 修改 `src/main.rs` 为 `#[tokio::main] async fn main()`：加载 `.env` → 初始化日志 → `AppConfig::from_env()`；失败则打印缺失/非法项并 `std::process::exit(1)`（非 0）；成功则装配 `AppState` → 若 `db` 可用尝试 `run_migrations`（失败记录并退出或按策略处理，需在 README 标注）→ `build_router(state)` → 绑定 `APP_HOST:APP_PORT`（绑定失败记录原因并非 0 退出）→ `axum::serve` 启动。
- 涉及文件：`src/main.rs`
- 依赖：S2、S4、S5、S6、S7
- 验收标准：缺失 `DATABASE_URL` → 非 0 退出且日志指明缺失项、不进入监听；提供配置 → 监听 `127.0.0.1:8080`（数据库不可达仍启动）；`main.rs` 保持薄层（装配与编排，无业务逻辑）。
- 验证命令：`cargo check --locked`；手工：`cargo run`

### S8.2 启动日志脱敏

- [ ] 启动时记录生效环境、监听地址、是否已配置数据库（如仅打印 host/端口或掩码），**禁止**打印完整 `DATABASE_URL`/密钥/Token。
- 涉及文件：`src/main.rs`
- 依赖：S8.1
- 验收标准：日志含监听地址与生效环境；无敏感串。
- 验证命令：`cargo run` 目视核对日志

### S8.3 启动与降级手工验收

- [ ] 手工验证三条路径：① 无 `DATABASE_URL` → 非 0 退出；② 有配置且无数据库 → 正常监听且 `/health` 200、`/health/database` 503；③ 未定义路径 → 404。
- 涉及文件：无（验证）
- 依赖：S8.1、S8.2、S6
- 验收标准：三条路径结果可复现；证据（日志/响应）留存，并标注"无数据库环境"。
- 验证命令：

```powershell
# 缺失必填配置
Remove-Item Env:DATABASE_URL -ErrorAction SilentlyContinue
cargo run   # 期望：非 0 退出 + 缺失项提示

# 有配置但无数据库
$env:DATABASE_URL="postgres://demo:demo@localhost:5432/demo"
cargo run   # 另开终端执行：
Invoke-RestMethod http://127.0.0.1:8080/api/v1/health
Invoke-RestMethod http://127.0.0.1:8080/api/v1/health/database   # 期望 503
```

---

## S9 测试补齐、离线验收与交付说明

**目标**：完成编译/格式/测试门槛与 HTTP 集成验证，补齐可提交的配置样例与现状说明（spec 9，对应 BE50 基础部分）。

### S9.1 编译与格式门槛

- [ ] 逐项通过并记录真实结果：`cargo fmt --all --check`、`cargo check --locked`、`cargo check --offline`、`cargo test --locked`。
- 涉及文件：无（验证）
- 依赖：S8
- 验收标准：四命令全部通过；`--offline` 在依赖已缓存时可用；失败项记录真实错误，不得伪报。
- 验证命令：见第 0 章统一验证命令

### S9.2 HTTP 集成测试（使用 reqwest，不新增依赖）

- [ ] 在 `project/backend/tests/health_api.rs` 新增集成测试：以 `axum::serve` 绑定 `127.0.0.1:0` 起本地服务（`tokio::spawn`），用**已在依赖中的 `reqwest`** 请求 `/api/v1/health`（期望 200、包络字段完整、含 `request_id`）、`/api/v1/health/database`（无数据库 → 503 + `SERVICE_UNAVAILABLE`）、未知路径（404 + `NOT_FOUND`）。**不得使用 `tower::ServiceExt::oneshot`**（`tower` 未声明为直接依赖）。
- 涉及文件：新建 `tests/health_api.rs`
- 依赖：S8
- 验收标准：测试通过并标注"无数据库/无模型环境（降级）"；不依赖外部服务。
- 验证命令：`cargo test --locked --test health_api`

### S9.3 创建可提交的 `.env.example`

- [ ] 新建 `project/backend/.env.example`（可提交），列出 `APP_ENV`、`APP_HOST`、`APP_PORT`、`RUST_LOG`、`DATABASE_URL`（占位符）、`DATABASE_MAX_CONNECTIONS`、`DATABASE_CONNECT_TIMEOUT_SECONDS`、`STORAGE_ROOT`、`MAX_DOCUMENT_SIZE_MB`、`MAX_IMAGE_SIZE_MB`、`CORS_ALLOWED_ORIGINS`，以及预留但注释的 `AI_*`；不含真实密钥。确认根 `.gitignore` 已忽略 `.env`（现状已忽略）。
- 涉及文件：新建 `.env.example`
- 依赖：S2
- 验收标准：样例可提交且与 `config.rs` 字段名一致。
- 验证命令：目视核对字段名与 `config.rs`

### S9.4 数据库迁移真实验证（需真实库，条件执行）

- [ ] 在具备 PostgreSQL 的环境（`database/compose.yaml` 补齐后）于**干净库**执行迁移并验证表结构约束；无库环境须将此项标记为**阻塞/未执行**，在交付说明中写明，不得伪报通过。
- 涉及文件：无（验证）
- 依赖：S7
- 验收标准：干净库按编号顺序执行成功；约束与索引符合 `database.md`；结果如实记录。
- 验证命令：

```powershell
# 需真实数据库；示例（迁移执行方式以 S7.3 约定为准）
$env:DATABASE_URL="postgres://<user>:<pass>@localhost:5432/<db>"
cargo run   # 启动时执行迁移，观察日志
```

### S9.5 更新后端现状说明

- [ ] 更新 `project/backend/README.md` 的"当前状态"章节，反映真实实现（模块声明、配置、健康检查、迁移机制）与仍延后项；记录迁移执行方式、无库降级行为、本轮不做清单与待确认决策点。
- 涉及文件：`project/backend/README.md`
- 依赖：S9.1–S9.4
- 验收标准：README 与实际实现一致；未验证项明确标注；无"已上线/业务完成"失实表述。
- 验证命令：目视核对

> **降级/无库说明**：S9.1、S9.2、S9.3 可在无数据库/无模型环境完成并通过；S9.4 依赖真实数据库，须单独标记；不得将降级测试报告为真实服务通过。

---

## S10 决策点与不做清单归档

**目标**：显式标注本轮不做的内容与仍需用户确认的决策点，防止职责蔓延（spec 第 7 章、1.4）。

### S10.1 记录未决决策点

- [ ] 在交付说明 / README / 任务文档中列出并保持"待确认"状态，**不得擅自定稿**：认证模型（D07）、Token 机制与撤销（D08）、Embedding 维度与模型（D02）、是否 zhparser（D02b）、是否 SSE、单校/双校范围（D03）、上传存储方式（D09）、部署平台与域名/HTTPS（D13）、`CORS_ALLOWED_ORIGINS` 具体来源、首个 migration 命名、迁移执行方式、`compose.yaml` 镜像/账号、连接池默认值、`system/info` 是否纳入、`AI_*` 是否解析校验。
- 涉及文件：`project/backend/README.md`（或交付说明）
- 依赖：S9.5
- 验收标准：清单完整对应 spec 第 7 章与 `open-decisions.md`；标注"待确认"。
- 验证命令：目视核对

### S10.2 标注本轮不做清单

- [ ] 明确标注本轮 Out of Scope：认证/个人信息 API（B3）、课程/日程 API（B4）、报修 API（B5）、知识库/文档 API（B6）、AI 助手/对话 API（B7）、公告/通知/清单/管理统计/Agent 配置与评测（B8）、业务表完整物理建模与索引、文件上传与文档解析、Embedding 与 pgvector 向量列/索引、SSE、`GET /api/v1/system/info`、前端任何改动。
- 涉及文件：`project/backend/README.md`（或交付说明）
- 依赖：S9.5
- 验收标准：不做清单与 spec 1.4 一致；无越界实现。
- 验证命令：目视核对

---

## 3. 待确认决策点（本轮不得擅自定稿）

| 编号 | 事项 | 状态 | 对本轮影响 | 处理方式 |
|---|---|---|---|---|
| D07 | 认证模型（账号登录 vs 匿名会话） | OPEN | 影响未来鉴权中间件边界；本轮不实现 | 预留，不实现 |
| D08 | Token 机制与撤销策略 | OPEN | 影响未来中间件与错误码语义 | 预留错误码，不实现 |
| D02 | Embedding 维度与模型 | OPEN | 决定 pgvector 向量列维度；本轮不建向量列 | 不创建向量列 |
| D02b | 是否引入 zhparser | OPEN | 影响检索实现；本轮不涉及 | 不涉及 |
| — | 是否采用 SSE | OPEN | 影响未来 `/assistant/chat` | 不涉及 |
| D03 | 单校/双校数据范围 | OPEN | 影响学校隔离默认范围与 migration 种子 | 迁移仅建结构，不写种子数据 |
| D09 | 上传文件存储方式 | OPEN | 影响 `STORAGE_ROOT` 语义；本轮不使用 | 仅保留配置项 |
| D13 | 部署平台与域名/HTTPS | OPEN | 影响 CORS 与端口配置 | 默认仅本地可复现 |
| — | `CORS_ALLOWED_ORIGINS` 具体来源 | 缺失输入 | 影响跨域白名单默认值 | **待用户提供**；未提供时不放开任意来源 |
| — | 首个 migration 编号/命名 | 缺失输入 | 影响迁移文件命名 | 暂用 `0001_*.sql`，待确认 |
| — | 迁移执行方式（启动自动 vs CLI） | 缺失输入 | 决定"迁移来源唯一"实现 | 暂用"启动时若库可达则执行"，**待用户确认** |
| — | `compose.yaml` 镜像/版本/账号 | 缺失输入 | 影响本地数据库编排 | 本轮标注为待办（部署阶段补齐） |
| — | `DATABASE_MAX_CONNECTIONS`/超时默认值 | 缺失输入 | 影响连接池默认值 | 暂用建议默认 10 / 5s，待确认 |
| — | `GET /api/v1/system/info` 是否纳入 | 待确认 | 若是需管理员权限 | 本轮延后（请求返回 404） |
| — | 本轮是否解析/校验 `AI_*` | 待确认 | 影响配置校验严格度 | 预留但不强制必填 |

> 另需注意事实偏差：`project/docs/deployment.md` 第 70 行称根 `.gitignore` 尚未忽略 `.env`，实际已忽略（`.gitignore` 第 18–20 行）。本轮不改契约文档，仅在交付说明中提示。

---

## 4. 本轮明确不做（Out of Scope）

1. 认证与个人信息 API（`/auth/*`、`/me*`）→ 延后 B3。
2. 课程与日程 API（`/semesters/*`、`/schedule/*`、`/courses*`、导入任务）→ 延后 B4。
3. 报修 API（`/repair-categories`、`/repairs*`、`/admin/repairs*`）→ 延后 B5。
4. 知识库与文档 API（`/admin/documents*`、`/admin/knowledge/*`）→ 延后 B6。
5. AI 助手与对话 API、Agent 工具与待确认动作 → 延后 B7。
6. 公告、通知、清单、管理端统计、Agent 配置与评测 API → 延后 B8。
7. 业务表完整物理建模与索引（课表、工单、文档、对话等）→ 各阶段负责；本轮仅落核心主体机制（S7.2）。
8. 文件上传处理、文档解析、Embedding、pgvector 向量列与索引 → 未决，本轮不做。
9. `GET /api/v1/system/info` → 本轮延后（请求 404）。
10. 前端任何改动 → 不在本轮范围。
11. 任何伪造规章内容、依据、测试结果或"已上线"结论。

---

## 5. 可执行验收清单（交付判据）

- [ ] `cargo fmt --all --check` 通过。
- [ ] `cargo check --locked` 通过。
- [ ] `cargo check --offline` 通过（依赖已缓存）。
- [ ] `cargo test --locked` 通过（配置、错误映射、包络、request_id、health 降级、404）。
- [ ] `infrastructure/moc.rs` 已修正为合法模块入口；`lib.rs` 声明全部模块。
- [ ] 缺失 `DATABASE_URL` → 进程非 0 退出并输出缺失项；提供配置 → 启动监听。
- [ ] 无数据库时 `/api/v1/health` 200、`/api/v1/health/database` 503、未知路径 404，均带统一包络与 `request_id`，且无敏感信息。
- [ ] `migrations/` 非法占位文件已移除，存在首个合法 `0001_*.sql`（真实库执行验证按 S9.4 条件标记）。
- [ ] `.env.example` 已创建且不含真实密钥。
- [ ] 交付说明明确标注：无库降级测试、未执行项（如迁移真实执行）、本轮不做清单与待确认决策点。