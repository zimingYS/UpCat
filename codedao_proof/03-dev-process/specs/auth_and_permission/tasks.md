# 认证与权限（auth_and_permission）编码任务规划

> **特性标识：** auth_and_permission
> **文档类型：** 编码任务规划（Tasks，"按什么顺序做、如何验收"）
> **需求基线：** `.codeartsdoer/specs/auth_and_permission/spec.md`（V1.1）
> **设计基线：** `.codeartsdoer/specs/auth_and_permission/design.md`
> **契约基线：** `project/docs/api.md`（1.4/1.5、第 3 章）、`database.md`（§2/§7/§8/§9）、`architecture.md`（§4）、`development-rules.md`（§6/§9/§10）、`deployment.md`（§5/§9/§10）、`testing.md`（§3.1）、`task-board.md`（B3、§8.3）
> **工作目录（除特别说明）：** `project/backend`
> **硬约束：** 禁止 `sqlx::query!` 编译期宏（无 `.sqlx` 离线数据），一律运行时 API；除 `argon2` 外不得新增任何 crate；`migrations/0001_core_entities.sql` 不得修改。

---

## 依赖顺序总览

```text
S1 沙箱编排 ─┬──────────────────────────────┐
S2 argon2 依赖 ─┬───────────────────────┐   │
S3 错误模型 401/403 ─┐                  │   │
S4 认证配置项 ───────┤                  │   │
                     ↓                  ↓   ↓
              S6 domain 层 ──→ S7 infrastructure 层 ──→ S5 会话迁移 0002（真实执行需 S1）
                     ↓                  ↓
              S8 application 层 ──→ S9 鉴权中间件与上下文 ──→ S10 授权检查 ──→ S11 认证 API
                     ↓
              S12 测试与验收 ──→ S13 决策点与不做清单归档
```

- S1 / S2 / S3 / S4 相互无强依赖，可并行。
- S5 的**真实执行验证**依赖 S1（沙箱）；S6/S7 不依赖沙箱。
- S7（infrastructure）依赖 S2（argon2）与 S6（domain 端口）。
- S11 依赖 S8/S9/S10。

---

## S1 建立本地数据库沙箱（PostgreSQL + pgvector）

- **目标：** 补齐 `project/backend/database/compose.yaml`（当前 0 字节占位），提供可离线启动的真实 PostgreSQL + pgvector 实例，使 `0001`/`0002` 迁移与认证端到端可**真实执行验证**。
- **涉及文件：** `project/backend/database/compose.yaml`、新增 `project/backend/database/initdb/01_extensions.sql`、新增 `project/backend/database/.env.example`（占位，可提交）、`project/backend/.env.example`（追加沙箱端口/凭据占位）。
- **依赖：** 无。
- **子任务：**
  - [ ] S1.1 编写 `database/compose.yaml`：单一服务 `db`、容器名 `campuslife-db`、镜像固定标签 `pgvector/pgvector:pg16`（**禁 `latest`**）、端口映射 `"${POSTGRES_PORT:-5432}:5432"`、命名卷 `campuslife_pgdata:/var/lib/postgresql/data`、环境变量 `POSTGRES_USER/PASSWORD/DB` 由 `.env` 提供（占位 `change_me`，**不硬编码真实密钥**）、健康检查 `pg_isready -U ${POSTGRES_USER} -d ${POSTGRES_DB}`（含 interval/timeout/retries）、重启策略 `unless-stopped`。
  - [ ] S1.2 新增 `database/initdb/01_extensions.sql`：仅执行幂等 `CREATE EXTENSION IF NOT EXISTS vector;`，**不写入任何业务数据**；在 `compose.yaml` 中挂载到 `/docker-entrypoint-initdb.d`。
  - [ ] S1.3 新增 `database/.env.example`（含 `POSTGRES_USER`/`POSTGRES_PASSWORD`/`POSTGRES_DB`/`POSTGRES_PORT` 占位）与 `project/backend/.env.example` 追加 `DATABASE_URL` 与沙箱端口示例；确认 `.env` 仍被 `.gitignore` 忽略（第 18–20 行）。
- **验收标准：** `up -d` 后容器转为 `healthy`；重启后数据持久（命名卷生效）；`vector` 扩展可用；凭据不在可提交文件中明文出现。
- **验证命令（需真实 Docker；未启动时标记为「阻塞/未执行」）：**
```powershell
# 工作目录：仓库根 E:\code\AAA
docker compose --env-file project/backend/database/.env -f project/backend/database/compose.yaml up -d
docker compose -f project/backend/database/compose.yaml ps          # 期望 STATUS 含 (healthy)
docker exec campuslife-db psql -U $env:POSTGRES_USER -d $env:POSTGRES_DB -c "SELECT extname FROM pg_extension WHERE extname='vector';"
docker compose -f project/backend/database/compose.yaml restart     # 重启后再次查询扩展/数据仍在
```

### S1.x 沙箱契约提示（不改文档）
- [ ] 在交付说明中提示：`deployment.md` §5「compose.yaml 目前为空占位」与 `architecture.md` §3 现状描述在 S1 后过时，**须单独提请更新契约并评审**（spec 7.6.4），本轮**不修改** `project/docs/`。

---

## S2 引入 `argon2` 依赖（本轮唯一授权新增）

- **目标：** 在 `Cargo.toml`/`Cargo.lock` 新增 `argon2`（版本策略 `0.6`），解除 BE13 密码哈希阻塞；其余依赖保持冻结。
- **涉及文件：** `project/backend/Cargo.toml`、`project/backend/Cargo.lock`。
- **依赖：** 无。
- **子任务：**
  - [ ] S2.1 以**默认 feature 集**新增 `argon2 = "0.6"`（含 `password-hash` 的 `rand`/`std` 能力用于盐生成），不额外开启非必要 feature。
  - [ ] S2.2 同步 `Cargo.lock`（首次需联网一次拉取 `argon2` 及传递依赖）；确认未引入 `jsonwebtoken`/其它哈希/缓存/中间件库。
- **验收标准：** `cargo check --locked` 通过；`git diff Cargo.toml` 仅新增 `argon2` 一行；`Cargo.lock` 同步锁定。
- **验证命令：**
```powershell
cargo check --locked
cargo tree -i argon2         # 确认引入路径与传递依赖
```

---

## S3 扩展错误模型：401/403（±409）

- **目标：** 为 `AppError` 新增 `Unauthorized`（401 `UNAUTHORIZED`）与 `Forbidden`（403 `FORBIDDEN`）变体，与已预留的 `ErrorCode::Unauthorized`/`ErrorCode::Forbidden` 对齐；认证（401）与授权（403）语义区分且响应脱敏。
- **涉及文件：** `project/backend/src/error.rs`。
- **依赖：** 无。
- **子任务：**
  - [ ] S3.1 在 `AppError` 新增 `Unauthorized { message }`、`Forbidden { message }` 变体，并在 `status_code`/`error_code`/`message`/`details`/构造方法（`unauthorized`/`forbidden`）**五处**补齐分支（Rust 强制穷尽 match）。
  - [ ] S3.2 新增单元测试：401→`UNAUTHORIZED`、403→`FORBIDDEN`；既有 400/404/500/503 语义**不变**；401/403 响应体不含 `details` 敏感信息。
  - [ ] S3.3（**待确认**）是否引入 `Conflict`（409 `CONFLICT`）用于重复登录/退出幂等冲突；未确认前**不新增**，在交付说明中标注。
- **验收标准：** `cargo test --locked error` 全绿；新增变体映射正确且脱敏。
- **验证命令：**
```powershell
cargo test --locked error
cargo fmt --all --check
```

---

## S4 新增认证配置项（含安全默认）

- **目标：** 在 `AppConfig` 集中新增令牌有效期与 Argon2 参数配置，带安全默认、非法值报错、不静默降级安全；同步 `.env.example`。
- **涉及文件：** `project/backend/src/config.rs`、`project/backend/.env.example`。
- **依赖：** 无。
- **子任务：**
  - [ ] S4.1 新增字段：`auth_token_ttl_seconds`（`AUTH_TOKEN_TTL_SECONDS`）、`auth_argon2_memory_kib`（`AUTH_ARGON2_MEMORY_KIB`）、`auth_argon2_iterations`（`AUTH_ARGON2_ITERATIONS`）、`auth_argon2_parallelism`（`AUTH_ARGON2_PARALLELISM`），沿用 `from_vars` 注入模式与安全默认值。
  - [ ] S4.2 非法值（非数字/为 0/低于安全基线）返回 `ConfigError::InvalidValue` 或明确拒绝，不 panic、不静默降级。
  - [ ] S4.3 同步扩展既有单元测试 `missing_optional_uses_defaults`（包含新增字段的默认值断言）并新增非法值用例；同步 `README.md` 配置说明与 `.env.example`（**不含真实密钥**）。
- **验收标准：** `cargo test --locked config` 全绿；`.env.example` 含认证项占位且无真实密钥。
- **验证命令：**
```powershell
cargo test --locked config
```
- **待确认项：** ①`AUTH_TOKEN_TTL_SECONDS` 默认值（缺失输入）；②Argon2 三参数具体基线值（缺失输入）。缺失时采用「可配置 + 安全默认」，并**如实标注**。

---

## S5 会话数据模型：`0002_auth_sessions.sql`

- **目标：** 新增会话表迁移（存令牌指纹，不存明文令牌），支撑服务端可撤销会话；**不改写 `0001`**。
- **涉及文件：** 新增 `project/backend/migrations/0002_auth_sessions.sql`。
- **依赖：** S1（真实执行验证）；字段设计参照 design 2.3.2。
- **子任务：**
  - [ ] S5.1 编写迁移：字段 `id uuid PK default gen_random_uuid()`、`user_id uuid NOT NULL FK→users(id) ON DELETE CASCADE`、`token_fingerprint text NOT NULL UNIQUE`、`issued_at timestamptz NOT NULL default now()`、`expires_at timestamptz NOT NULL`、`revoked_at timestamptz NULL`、`last_used_at timestamptz NULL`、`client_info text NULL`（禁存密码/明文令牌）。
  - [ ] S5.2 索引/约束：`UNIQUE(token_fingerprint)`、`INDEX(user_id)`；有效期与撤销在应用层判定，**不引入库级触发器**；**不创建向量列/索引**。
  - [ ] S5.3 在**干净沙箱库**按序执行 `0001`→`0002`，核对表结构与约束（真实执行并留存证据）。
- **验收标准：** 干净库可按编号顺序执行成功；`\d auth_sessions` 结构符合 design；`cargo check --locked` 通过。
- **验证命令（需真实沙箱，工作目录 `project/backend`）：**
```powershell
$env:DATABASE_URL="postgres://campuslife:change_me@localhost:5432/campuslife"
cargo run            # 启动时执行 sqlx::migrate!("./migrations")，观察迁移日志
# 另开终端核对结构（脱敏打印）
docker exec campuslife-db psql -U campuslife -d campuslife -c "\d auth_sessions"
```

---

## S6 实现 domain 层（纯业务规则，不依赖 axum/sqlx/argon2）

- **目标：** 建立领域模型、端口 trait 与规则，供上层依赖；`domain` 不引用 `axum`/`sqlx`/`argon2`。
- **涉及文件：** 新增 `project/backend/src/domain/`（建议 `user.rs`、`auth.rs`、`ports.rs`）、修改 `src/domain/mod.rs`。
- **依赖：** 无（可在 S2 之外并行）。
- **子任务：**
  - [ ] S6.1 领域模型：`Credential`、`Account`、`Session`（有效期/撤销判定为纯函数）、`Role`（受控枚举 `Student`/`ServiceAdmin`/`KnowledgeAdmin`/`SystemAdmin`）、`Scope`（`scope_type`+`scope_id`）、`RoleAssignment`、`CurrentUser`（`user_id`/`roles`/`scope`，请求内只读）、`Profile`。
  - [ ] S6.2 端口 trait：`PasswordHasher`（`hash`/`verify`）、`TokenService`（`issue`/`fingerprint`）、`AccountRepo`/`SessionRepo`/`ProfileRepo`（`async_trait`，返回具名 `RepoResult`）。
  - [ ] S6.3 领域规则：会话有效性（未过期且未撤销为有效）、授权判定（学生仅本人；管理员仅授权学校/校区范围）；非受控角色被拒绝/忽略。
  - [ ] S6.4 单元测试：会话有效性（未过期/过期/撤销）、授权判定（学生本人 vs 他人；管理员范围内 vs 跨范围）。
- **验收标准：** `cargo test --locked domain` 全绿；`domain` 模块**不出现** `axum`/`sqlx`/`argon2` 引用。
- **验证命令：**
```powershell
cargo test --locked domain
rg -n "axum|sqlx|argon2" src/domain   # 期望无匹配
```

---

## S7 实现 infrastructure 层（Argon2 / 令牌 / SQLx 仓储 / 装配）

- **目标：** 提供 `domain` 端口的具体实现并装配进 `AppState`；`db=None` 时仓储在调用期返回具名「库不可用」错误，由用例映射为 503，不 panic。
- **涉及文件：** 新增 `project/backend/src/infrastructure/{password.rs, token.rs, auth_repo.rs}`、修改 `src/infrastructure/mod.rs`、`src/state.rs`。
- **依赖：** S2（argon2）、S5（会话表）、S6（端口）。
- **子任务：**
  - [ ] S7.1 `Argon2PasswordHasher`：使用 `argon2`（**Argon2id**）生成形如 `$argon2id$...` 的带盐哈希；`verify` 正确密码通过、错误密码失败、同密码两次哈希不同；参数来自 `AppConfig`。单元测试覆盖（spec 10.2.3）。
  - [ ] S7.2 `OpaqueTokenService`：用已在依赖中的 `uuid`（v4）生成高熵不透明令牌；`fingerprint` 计算不可逆指纹；**不新增** `jsonwebtoken`/`hmac`/`sha2` 直接依赖。单元测试覆盖合法/非法/篡改令牌的解析与拒绝（spec 10.2.6）。
  - [ ] S7.3 SQLx 仓储（`SqlxAccountRepo`/`SqlxSessionRepo`/`SqlxProfileRepo`）：**运行时 API**（`sqlx::query`/`query_as`）完成账号按用户名查询、会话按指纹查询/插入/撤销、身份+角色+范围+资料的**一次查询**解析；`db=None` 返回具名错误。
  - [ ] S7.4 扩展 `AppState`：注入 `Arc<dyn PasswordHasher>`、`Arc<dyn TokenService>`、`Arc<dyn AccountRepo/SessionRepo/ProfileRepo>`，保持 `Clone`、只读；在 `main.rs` 装配时构造（`Argon2PasswordHasher::from_config(&config)` → `OpaqueTokenService` → 各 SQLx 仓储）。
- **验收标准：** `cargo test --locked infrastructure` 全绿；哈希与令牌纯逻辑测试不连库；`AppState` 未破坏既有 `state` 测试。
- **验证命令：**
```powershell
cargo test --locked infrastructure
cargo check --locked
```
- **待确认项：** 令牌**指纹算法**（缺失输入；在**不新增未授权 crate** 前提下选定，不得为求指纹擅自引入 `sha2` 等）。

---

## S8 实现 application 层（登录/登出/取当前用户用例）

- **目标：** 编排用例，经端口调用存储与哈希/令牌；统一失败语义，不泄露账号存在性；不依赖 Axum 请求对象。
- **涉及文件：** 新增 `project/backend/src/application/auth.rs`、修改 `src/application/mod.rs`。
- **依赖：** S6（domain 端口）、S7（infrastructure 实现）。
- **子任务：**
  - [ ] S8.1 登录用例 `login`：查账号 → 校验状态 → Argon2 verify → 签发会话令牌 → 返回 `(access_token, expires_at, user 摘要)`。**账号不存在/非 active 与密码错误走等价校验路径且同码同文案**（401 `UNAUTHORIZED`）；哈希格式非法视为校验失败（401），**不得 500**；数据库不可用 → 503。
  - [ ] S8.2 登出用例 `logout`：按令牌指纹撤销当前会话（幂等）。
  - [ ] S8.3 取当前用户用例 `current_user`：按指纹校验会话有效性 → 加载角色/范围/资料 → 产出 `CurrentUser` + `Profile`。
  - [ ] S8.4 授权判定用例：调用 domain 规则，返回允许/拒绝（供 S10）。
  - [ ] S8.5 单元测试（使用内存假仓储/假哈希）：不存在账号与错误密码返回一致语义；会话过期/撤销判定；越权判定。
- **验收标准：** `cargo test --locked application` 全绿；用例不含 Axum 类型；不泄露账号存在性。
- **验证命令：**
```powershell
cargo test --locked application
```

---

## S9 实现鉴权中间件与当前用户上下文（BE14）

- **目标：** 受保护路由统一鉴权；解析 Bearer → 校验会话 → 注入可信 `CurrentUser`；公开路由显式白名单；认证失败统一 401 并经统一包络与 `request_id`。
- **涉及文件：** 新增 `project/backend/src/api/auth_middleware.rs`（中间件 + `AuthContext` extractor）、修改 `src/api/mod.rs`、`src/api/router.rs`。
- **依赖：** S7（TokenService/会话仓储）、S8。
- **子任务：**
  - [ ] S9.1 鉴权中间件：解析 `Authorization: Bearer` → 计算指纹 → 按指纹校验会话（含用户状态/角色/范围）→ 有效则注入 `Extension<CurrentUser>`；缺失/非法/过期/已撤销/用户非 active → 401 `UNAUTHORIZED`。
  - [ ] S9.2 `AuthContext` extractor：从请求扩展读取身份；**缺失即 401**；**不信任**请求体/查询参数中的 `user_id`/`role`/`school_id`。
  - [ ] S9.3 路由分层：公开白名单显式挂载（`/health*`、`/auth/login`），受保护路由（`/me`、`/auth/logout`）**单独叠加**鉴权中间件（`route_layer`），避免误伤公开路由；新增接口未显式标公开即默认受保护。
  - [ ] S9.4 认证失败响应走 `into_api` 绑定 `request_id`，统一包络，不绕过。
- **验收标准：** 无令牌访问受保护路由 → 401 且业务逻辑不执行（AUTH-03）；认证失败响应含统一包络与 `request_id`；`/health*` 与登录不被鉴权误加。
- **验证命令：**
```powershell
cargo test --locked
# 降级（无库）手动验证：未携带令牌访问受保护路由应为 401
```

---

## S10 实现授权检查（角色与学校/校区范围，BE15）

- **目标：** 服务端执行授权：角色受控枚举、学生本人隔离、管理员授权范围隔离；越权拒绝（403 或按不可见策略 404）并记录可追踪日志。
- **涉及文件：** `project/backend/src/domain/`（授权规则）、`src/application/auth.rs`（判定用例）、`src/api/`（对接受保护 Handler）。
- **依赖：** S6、S8。
- **子任务：**
  - [ ] S10.1 角色受控枚举校验：非受控角色拒绝/忽略并记录。
  - [ ] S10.2 学生本人隔离：请求他人资源 → 拒绝（学生不使用他人数据）。
  - [ ] S10.3 管理员范围隔离：跨未授权学校/校区 → 拒绝。
  - [ ] S10.4 越权拒绝记录结构化日志（`request_id` + 用户 + 目标资源类型），**不含敏感内容**；401（未认证）与 403（已认证越权）职责分离。
  - [ ] S10.5 单元 + 集成测试：学生越权、管理员跨校（AUTH-04/AUTH-06）；本轮无管理端业务 API，以**授权判定用例**的集成测试覆盖。
- **验收标准：** 越权判定正确；越权日志可追踪且脱敏。
- **验证命令：**
```powershell
cargo test --locked
```
- **待确认项：** 越权语义 **403 `FORBIDDEN` vs 404（不可见）**（缺失输入）。建议：明确越权 403、资源不存在/不可见 404；未确认前以可配置策略实现并**如实标注**。

---

## S11 实现认证与个人信息 API（BE16）

- **目标：** 实现 `POST /api/v1/auth/login`、`POST /api/v1/auth/logout`、`GET /api/v1/me`，路径/字段与 `api.md` 第 3 章一致；统一包络与 `request_id` 正确。
- **涉及文件：** 新增 `project/backend/src/api/auth.rs`（Handler + DTO）、修改 `src/api/mod.rs`、`src/api/router.rs`。
- **依赖：** S8、S9、S10。
- **子任务：**
  - [ ] S11.1 `POST /auth/login`（公开）：DTO 校验（`username`/`password` 非空且长度合法 → 否则 400 `VALIDATION_ERROR`/`BAD_REQUEST`，**不查库**）→ 调用登录用例 → 200 返回 `data{access_token, token_type:"Bearer", expires_at, user{id, username, display_name, roles, school_id, campus_id}}`；401/503 映射正确。
  - [ ] S11.2 `POST /auth/logout`（受保护）：调用登出用例 → 200 `data{revoked:true}`；重复登出按幂等处理（**待确认**：200 幂等 vs 401，须与文档一致）。
  - [ ] S11.3 `GET /me`（受保护）：从 `AuthContext` 取 `CurrentUser`（忽略请求体身份）→ 200 返回 `api.md` 3.2 字段 `{id, username, display_name, student_no?, school_id, school_name?, campus_id?, college?, major?, grade?, roles[]}`；401 映射正确。
  - [ ] S11.4 `PATCH /me` 本轮**不实现**，请求返回 404 `NOT_FOUND`（不误报成功）。
  - [ ] S11.5 Handler 保持 ≤40 行、只做 HTTP 适配；DTO 与数据库实体分离；不使用 `String`/`any` 承载身份。
- **验收标准：** 三个接口请求/响应结构与 `api.md` 第 3 章一致；成功/失败包络含 `request_id`（spec 10.5）。
- **验证命令：**
```powershell
cargo check --locked
# 降级（无库）：
#   POST /auth/login 无库 → 503
#   GET /me 无令牌 → 401
#   PATCH /me → 404
```
- **待确认项：** `student_profiles.grade`（`text`）与 `api.md` 3.2 `grade`（数字 `2026`）的 DTO 转换策略（缺失输入）；**不改写 `0001`**。

---

## S12 测试与验收（单元 + 真实沙箱集成 + 无库降级）

- **目标：** 完成编译/格式/测试门槛；**真实沙箱验证项与无库降级项分别标注**，未执行项标记为「阻塞/未执行」，禁止伪报。
- **涉及文件：** 新增 `project/backend/tests/auth_api.rs`（复用 `tests/health_api.rs` 的 `127.0.0.1:0` + `tokio::spawn` + `reqwest` 范式，**禁用 tower oneshot**）、各层 `#[cfg(test)]` 单元测试。
- **依赖：** S1（真实沙箱）、S3–S11。
- **子任务：**
  - [ ] S12.1 单元测试汇总：错误映射（401/403）、认证配置默认/非法值、Argon2 哈希（`$argon2id$...`、带盐、可验证）、令牌识别、会话有效性、授权判定。
  - [ ] S12.2 **降级集（无沙箱/无库）**：数据库不可达时 `POST /auth/login`→503（或按新增-B5 决策）；`GET /me`（无令牌）→401；`GET /me`（伪造令牌）→401；未知路径→404；统一包络含 `request_id`；测试文件显式标注「无数据库环境（降级）」。
  - [ ] S12.3 **真实沙箱集（需 Docker + 真实 PostgreSQL，必须真实执行并留存脱敏证据）**：迁移 `0001`→`0002` 干净库按序成功；AUTH-01 正确凭据登录（演示账号 Argon2 真实校验）→ 200 + 令牌 + 用户摘要；AUTH-02 错误密码 → 401 不泄露账号存在性；AUTH-03 无令牌 → 401；AUTH-05 请求体伪造 `user_id` → 仍按令牌用户处理；AUTH-06 跨学校/校区 → 拒绝或不可见；退出后再用同令牌 → 401；过期令牌 → 401。
  - [ ] S12.4 沙箱自身验收：`up -d` 后 healthy；重启持久；`vector` 扩展可用；凭据不在可提交文件明文出现。
  - [ ] S12.5 门槛：`cargo fmt --all --check`、`cargo check --locked`、`cargo check --offline`、`cargo test --locked` 全绿。
- **验收标准：** 所有编译/格式/测试门槛通过；真实验证与降级验证**分开标注**；AUTH-04（学生访问管理端能力）以授权判定集成测试覆盖并标注方式。
- **验证命令：**
```powershell
cargo fmt --all --check
cargo check --locked
cargo check --offline
cargo test --locked
# 真实沙箱集（需先启动 S1 沙箱；未启动时标「阻塞/未执行」）
cargo test --locked auth_api
```
- **标注规则：** 需真实数据库/沙箱才能验证的项（S5 迁移执行、S12.3、S12.4）在沙箱未启动时标为**「阻塞/未执行」**；不得把降级验证报告为真实服务通过（`testing.md` §1、spec 10.7）。

---

## S13 决策点与不做清单归档

- **目标：** 在交付说明（`project/backend/README.md`）如实标注本轮不做、待确认决策点、阻塞项与降级测试说明。
- **涉及文件：** `project/backend/README.md`。
- **依赖：** S12。
- **子任务：**
  - [ ] S13.1 更新 README「已实现」段：认证配置、会话迁移 `0002`、`/auth/login`、`/auth/logout`、`/me`、鉴权中间件与授权、错误码 401/403、本地沙箱。
  - [ ] S13.2 标注**本轮不做**：B2 其余业务表（BE08–BE12）、课程/报修/知识库/AI 助手/公告通知等业务 API、管理端用户与角色 API、`GET /me/dashboard`、`PATCH /me`（返回 404）、`GET /system/info`、pgvector 向量列/索引、真实统一身份认证对接、前端改动、除 `argon2` 外的新依赖。
  - [ ] S13.3 标注**待确认决策点**：D08 令牌机制（推荐服务端会话 + 不透明令牌）、令牌有效期默认值、越权 403 vs 404、数据库不可用 401 vs 503、Argon2 参数、演示种子是否提供、沙箱端口与凭据、令牌指纹算法、D03 单/双校、`grade` 类型对齐、是否新增 409。
  - [ ] S13.4 标注**阻塞/未执行项**：沙箱未启动时的迁移真实执行与认证端到端验证；沙箱契约提示（`deployment.md` §5 / `architecture.md` §3 现状描述过时，须单独提请评审）。
- **验收标准：** README 无「已上线/真实可用」等失实表述；不做清单、待确认项、阻塞项齐备；沙箱验证与降级验证分别标注。
- **验证命令：**
```powershell
# 人工核对 README 完整性（无自动化命令）
```

---

## 本轮明确不做（Out of Scope）

1. 课程与日程 API、报修 API、知识库/文档 API、AI 助手/对话 API、公告/通知/清单/管理统计/Agent 配置 API。
2. B2 其余业务表（BE08–BE12）。
3. 管理端用户与角色管理 API（`/admin/users*`、`PATCH /admin/users/{id}/roles`）。
4. `GET /me/dashboard`、`GET /api/v1/system/info`。
5. `PATCH /me`（本轮请求返回 404，不误报成功）。
6. 文件上传、文档解析、Embedding、pgvector **向量列与向量索引**（D02 未决；沙箱仅启用 `vector` 扩展）。
7. 真实统一身份认证 / 教务或后勤系统对接（D11、D12，BLOCKED）。
8. 前端登录页、路由守卫与 Token 存储（前端负责）。
9. 除 `argon2` 之外的任何新 crate（`jsonwebtoken`/其它哈希/缓存/中间件库）。
10. 修改 `project/docs/`、`migrations/0001_core_entities.sql`、编译期 `sqlx::query!` 宏。

---

## 仍需用户确认的决策点（保持「待确认」，不擅自定稿）

| 编号 | 事项 | 状态 | 建议默认（待确认） |
|---|---|---|---|
| D08 | 令牌机制与撤销策略 | OPEN（首要） | 服务端会话 + 不透明令牌（`uuid` 生成）；备选 JWT 需另行授权 `jsonwebtoken` |
| 新增-B3 | 令牌有效期默认值 | 缺失输入 | 待用户确认；缺失用内部安全默认并如实体现 |
| 新增-B4 | 越权语义 403 vs 404（不可见） | 缺失输入 | 明确越权 403；资源不存在/不可见 404 |
| 新增-B5 | 数据库不可用时鉴权 401 vs 503 | 缺失输入 | 无法确认身份 → 503，避免误判为未登录 |
| 新增-B9 | Argon2 参数（内存/迭代/并行度）具体值 | 缺失输入 | 可配置 + 安全默认（不低于基线） |
| 新增-B10 | 是否提供演示账号与种子 | 缺失输入 | 建议提供（独立脚本、真实 Argon2 哈希、标注 demo、覆盖 ≥2 学校） |
| 新增-B11 | 沙箱宿主端口与凭据 | 缺失输入 | 默认 5432，冲突改 55432；凭据经 `.env` |
| — | 令牌指纹算法 | 缺失输入 | 不新增未授权 crate 前提下选定 |
| — | 重复登出语义（200 幂等 vs 401） | 待确认 | 建议按幂等 200，须与文档一致 |
| — | 是否新增 409 `CONFLICT` | 待确认 | 按需最小引入 |
| — | `grade`（`text`）与 `api.md` 3.2 `grade`（数字）对齐 | 缺失输入 | DTO 按契约输出，转换策略待确认；不改写 `0001` |
| D03 | 单校/双校数据范围 | OPEN | 默认严格隔离；种子若提供需覆盖 ≥2 学校 |

---

> **归档说明：** 本文档为编码任务规划，**不包含任何代码实现**；实际编码由后续实现阶段负责。所有「待确认」决策点须经用户确认后方可定稿实现，未确认前一律采用「可配置 + 安全默认 + 如实标注」策略，**不得以不安全实现冒充完成**。