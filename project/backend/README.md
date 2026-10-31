# CampusLife 后端（project/backend）

> Rust + Axum + Tokio + SQLx + PostgreSQL/pgvector。当前已实现**基础框架 + 健康检查 API**（`backend_foundation`）与**认证与权限**（`auth_and_permission`）；其余业务 API 尚未实现。

## 已实现

### 基础框架（backend_foundation）

- `lib.rs` 声明 `api`/`application`/`domain`/`infrastructure`/`worker`/`config`/`error`/`state`。
- 配置加载与 fail-fast：`src/config.rs`（`DATABASE_URL` 必填，缺失时非 0 退出）。
- 统一响应包络与错误模型：`src/error.rs`（对齐 `project/docs/api.md` 1.2/1.3/1.4；含 401/403）。
- 共享状态与惰性连接池：`src/state.rs`、`src/infrastructure/database.rs`（`sqlx::migrate!("./migrations")`）。
- 路由与中间件：`src/api/router.rs`、`src/api/middleware.rs`（`/api/v1` 前缀、`x-request-id`、TraceLayer、CORS 白名单、请求体上限、统一 404）。
- 健康检查：`GET /api/v1/health`（200）、`GET /api/v1/health/database`（不可用 503）。

### 认证与权限（auth_and_permission）

- 依赖：新增 `argon2`（0.6，Argon2id 密码哈希；唯一授权新增 crate）。
- 分层：
  - `domain/`：`user.rs`（角色/范围/当前用户与授权规则）、`auth.rs`（账号/会话及有效性规则）、`ports.rs`（`PasswordHasher`/`TokenService`/`AccountRepo`/`SessionRepo`/`IdentityRepo`）。不依赖 axum/sqlx/argon2。
  - `application/auth.rs`：登录、登出、取当前用户、授权判定用例；账号不存在/非 active 与密码错误同码同文案（`UNAUTHORIZED`），不泄露账号存在性。
  - `infrastructure/`：`password.rs`（Argon2id）、`token.rs`（不透明令牌 + argon2 固定盐确定性指纹）、`auth_repo.rs`（运行时 SQLx 仓储；连接失败映射为 503）。
  - `api/`：`auth.rs`（`/auth/login`、`/auth/logout`、`/me`、PATCH `/me` 返回 404）、`auth_middleware.rs`（Bearer 鉴权中间件 + `AuthContext`）。
- 会话迁移：`migrations/0002_auth_sessions.sql`（仅存令牌指纹，不存明文；含 `UNIQUE(token_fingerprint)`、`INDEX(user_id)`）。
- 鉴权与授权：受保护路由 `route_layer` 叠加鉴权；身份来自服务端上下文，不信任请求体；未认证 401、越权 403。

## 本地数据库沙箱

`project/backend/database/compose.yaml`（PostgreSQL + pgvector，镜像 `pgvector/pgvector:pg16`）已就绪：

```powershell
# 仓库根目录
docker compose --env-file project/backend/database/.env -f project/backend/database/compose.yaml up -d
docker compose -f project/backend/database/compose.yaml ps   # 期望 healthy
```

凭据经 `database/.env` 提供（占位 `change_me`，`database/.env.example` 为可提交样例）。

## 运行

```powershell
cd project/backend
cp .env.example .env   # 按需填写 DATABASE_URL 等
cargo run
```

默认监听 `127.0.0.1:8080`；未提供 `DATABASE_URL` 时以非 0 退出。

## 验证命令

```powershell
cargo fmt --all --check
cargo check --locked
cargo check --offline
cargo test --locked
# 需真实沙箱的认证用例（当前未执行）
cargo test --locked --test auth_api -- --ignored
```

## 数据库迁移

- 来源唯一：启动时若数据库可达则执行 `sqlx::migrate!("./migrations")`；失败记录原因但不静默忽略。
- `0001_core_entities.sql`（学校/校区/账号/角色/学生资料）、`0002_auth_sessions.sql`（会话）。
- **迁移真实执行验证需真实 PostgreSQL**：当前环境 Docker daemon 不可用，标记为**阻塞/未执行**，未伪报通过。

## 本轮不做（Out of Scope）

B2 其余业务表（BE08–BE12）；课程/日程、报修、知识库/文档、AI 助手/对话、公告/通知/清单/管理统计/Agent 配置与评测 API；管理端用户与角色 API；`GET /me/dashboard`、`GET /api/v1/system/info`；`PATCH /me`（返回 404）；文件上传/文档解析/Embedding 与 pgvector 向量列/索引；SSE；真实统一身份认证对接；前端任何改动；除 `argon2` 外的任何新 crate。

## 待确认决策点（未擅自定稿）

- D08 令牌机制（当前实现为**服务端会话 + 不透明令牌**；JWT 备选需另行授权 `jsonwebtoken`）。
- 令牌有效期默认值（当前安全默认 `AUTH_TOKEN_TTL_SECONDS=86400`）。
- Argon2 参数（当前安全默认 `m=19456,t=2,p=1`，可经 `AUTH_ARGON2_*` 覆盖）。
- 越权语义 403 vs 404（当前明确越权 403、资源不存在/不可见 404）。
- 数据库不可用时鉴权降级（当前无法确认身份 → 503）。
- 是否提供演示账号与种子（当前无种子）。
- 沙箱宿主端口与凭据（当前默认 5432 / `change_me`）。
- 令牌指纹算法（当前用 argon2 固定盐确定性指纹，未新增未授权 crate）。
- 重复登出语义（当前幂等 200）。
- 是否新增 409 `CONFLICT`（当前未引入）。
- `student_profiles.grade`（text）与 `api.md` 3.2 `grade`（数字）对齐策略。
- D03 单校/双校数据范围。

## 已知限制 / 阻塞项

- **沙箱未启动**：Docker daemon 在本环境不可用，`0001`→`0002` 迁移真实执行与认证端到端验证（登录/撤销/过期）**阻塞/未执行**；相关用例以 `#[ignore]` 标注。降级验证（无库）已执行，**不代表真实服务通过**。
- 无数据库环境：`/health` 200、`/health/database` 503、`/auth/login` 503；未携带或形态非法令牌访问受保护路由 401。
- 未接入任何模型服务；`AI_*` 仅预留。
- 契约提示：`project/docs/deployment.md` §5 与 `architecture.md` §3 关于 compose「空占位」的现状描述在沙箱文件补齐后已过时，须单独提请更新契约并评审（本轮未改 `project/docs/`）。