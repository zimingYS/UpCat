# CampusLife 校园报修业务第一批（报修分类 / 工单 / 状态机）需求规格

> **特性标识：** repair_ticket
> **任务编号：** B5-S1（对应 `project/docs/task-board.md` 的 BE22 + BE23 + BE24 + BE25 + BE26 之 P0 部分）
> **文档类型：** 需求规格（Spec，"做什么"，不含实现细节；物理表结构/字段类型/索引实现/类与函数签名属设计阶段）
> **契约基线（以当前仓库为准）：** `project/docs/api.md`（§1.2 统一成功响应、§1.3 统一错误响应、§1.4 状态码与业务错误码、§1.5 角色与数据权限、§5 校园报修：5.1 清单 / 5.2 创建请求 / 5.3 工单状态 / 5.4 列表筛选 / 5.5 工单创建与 Agent 确认、§13 前后端联调规则、§14 最小 API 交付清单）、`project/docs/database.md`（§2 核心实体、§3 主要关系、§5 报修状态机、§7 索引与约束建议、§8 migration 规范、§9 数据种子与隐私）、`project/docs/architecture.md`（§4 后端依赖方向、§5.4 智能报修 Agent、§7 架构约束）、`project/docs/development-rules.md`（§2.1 Rust 后端分层、§3 文件与函数规模、§5 注释、§6 Rust 代码规范、§8 API 规范、§9 数据库规范、§10 安全规范、§12 测试要求、§14 DoD）、`project/docs/task-board.md`（B5 BE22–BE26、§2.2 DoD、§8.3/§8.4、§9.1 P0 主流程步骤 7–10、§9.2 权限测试）、`project/docs/testing.md`（§2 测试层级、§3.3 报修 REP-01…REP-10、§6 PR 门槛、§7 发布前验收）、`project/docs/open-decisions.md`（D03 数据范围、D11 实际后勤工单对接 BLOCKED）
> **上一阶段基线（均已合入 `main`）：** `backend_foundation`（B1 + 迁移机制 + `0001_core_entities.sql`）、`auth_and_permission`（认证/鉴权/当前用户上下文 + `0002_auth_sessions.sql` + 沙箱）、`docker_configuration`（容器化编排）、`schedule_query`（B4-S1：`0003_schedule_entities.sql` + 三个只读端点 + 领域纯计算，已实现并提交）、`infra_hardening`（`request_id` 的 `req_` 前缀、`seed_demo` 独立种子 bin、容器 restart 策略）
> **本轮结论（V1.0）：** 落地 B5 的第一批——**新增迁移 `0004_repair_entities.sql`（报修分类 / 工单 / 工单事件三张表）**，按既有分层（`api` → `application` → `domain`，`infrastructure` 实现端口；`state` 装配；`router` 复用既有 `auth_guard` 受保护分组）实现**11 个受保护端点**（报修分类查询；学生创建 / 列表 / 详情 / 事件 / 确认完成；管理员列表 / 详情 / 受理 / 开始处理 / 请求确认）与**工单状态机领域纯规则**；用户身份一律取自认证上下文，状态变更一律在事务内"改状态 + 写事件"。工单取消 / 退回 / 分派 / 重开、附件、Agent 待确认动作、首页聚合、课程 CRUD/导入、AI Provider、前端**均不在本轮**。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责校园报修工单的全生命周期主流程（提交 → 受理 → 处理 → 请求确认 → 学生确认完成），实现"工单归属可判定、状态迁移可校验、每次变更可审计"的报修受理能力。

## 1.2 核心输入

1. 学生报修请求：`POST /api/v1/repairs`（来源：前端报修页 / 后续 Agent 已确认动作 / 测试脚本；内容：类别、位置与描述等报修字段，**不含身份**）。
2. 学生本人报修查询请求：`GET /api/v1/repairs`、`GET /api/v1/repairs/{ticket_id}`、`GET /api/v1/repairs/{ticket_id}/events`（来源：前端报修列表 / 详情 / 时间轴；内容：受保护请求与查询参数）。
3. 学生确认完成请求：`POST /api/v1/repairs/{ticket_id}/confirm-completion`（来源：前端；内容：对处于待确认状态的本人/本范围工单的确认操作）。
4. 管理员工单处理请求：`GET /api/v1/admin/repairs`、`GET /api/v1/admin/repairs/{ticket_id}`、`POST .../{ticket_id}/accept|start|request-confirmation`（来源：前端管理端工单处理页；内容：受保护请求与管理筛选参数）。
5. 报修分类查询请求：`GET /api/v1/repair-categories`（来源：前端报修表单；内容：登录用户的可用分类）。
6. 当前用户上下文：可信的 `user_id`、`roles`、`school_id`、`campus_id`（来源：既有认证中间件 `auth_guard` 注入的 `AuthContext`；内容：身份与授权范围）。
7. 报修领域数据：报修分类、报修工单、工单事件（来源：PostgreSQL，由本轮 `0004_repair_entities.sql` 建立；内容：分类可用性、工单归属与状态、事件轨迹）。
8. 后端运行配置：数据库连接与超时、演示种子凭据等（来源：部署环境变量 / `.env`；内容：运行参数；密钥不进入源码）。
9. 干净库迁移与沙箱输入：`deploy/compose.yaml` 编排下的 PostgreSQL + pgvector 实例（来源：`docker_configuration` 交付物；内容：真实执行迁移与端到端验证的环境）。

## 1.3 核心输出

1. 可用报修分类列表（目标：前端报修表单）：登录用户在范围内的可用分类。
2. 创建成功的工单摘要：**工单编号**与初始状态 `submitted`（目标：创建调用方 / 前端）。
3. 学生本人工单列表与详情、工单事件时间轴（目标：学生端）：服务端自动限定本人。
4. 管理员范围内工单列表与详情（目标：管理端）：服务端自动限定授权学校/校区范围。
5. 状态迁移结果：受理 / 开始处理 / 请求确认 / 确认完成后的最新状态与新增事件（目标：调用方）。
6. 统一 JSON 响应与错误包络：成功 `{ code(HTTP 整数), message, data, request_id }`；错误 `{ code, error_code, message, data:null, [details], request_id }`，含 400 / 401 / 403 / 404 / 409 / 422 / 503（目标：所有调用方）。
7. 结构化操作日志与审计轨迹：工单创建、状态迁移、越权拒绝等事件（含 `request_id`，脱敏；目标：运维与审计）。

## 1.4 职责边界

**本轮明确负责（In Scope）：**

1. **报修数据迁移**（对应 BE11 的报修部分，`database.md` §2/§3/§5/§7/§8）：新增 `0004_repair_entities.sql`（序号由后端负责人分配），建立**报修分类**、**报修工单**、**工单事件**三张表；支持学校/校区归属、工单归属创建者、状态受控取值、事件历史；不含种子数据。
2. **报修分类查询**（对应 BE22）：`GET /api/v1/repair-categories`，仅返回当前用户所属范围内的可用分类。
3. **学生创建报修工单**（对应 BE23）：`POST /api/v1/repairs`，创建者来自认证上下文，字段校验，返回工单编号。
4. **学生工单列表 / 详情 / 事件查询**（对应 BE24）：`GET /api/v1/repairs`、`GET /api/v1/repairs/{ticket_id}`、`GET /api/v1/repairs/{ticket_id}/events`，仅本人可访问。
5. **管理员受理 / 开始处理 / 请求学生确认**（对应 BE25）：`POST .../accept`、`POST .../start`、`POST .../request-confirmation`，状态机校验，每次变更新增事件。
6. **学生确认完成**（对应 BE26 的 P0 部分）：`POST /api/v1/repairs/{ticket_id}/confirm-completion`，仅本人且状态为待确认。
7. **管理端列表 / 详情**（对应 BE25 的前置读取能力）：`GET /api/v1/admin/repairs`、`GET /api/v1/admin/repairs/{ticket_id}`，限定管理员授权范围。
8. **工单状态机领域纯规则**：受控状态集合、允许/禁止的状态迁移、事件不可变与"改状态 + 写事件"原子性、幂等与并发冲突语义（`domain` 层纯规则，可独立单测）。
9. **数据隔离规则**（安全红线）：学生只能读写本人工单；管理员只能操作授权学校/校区范围工单；身份一律来自认证上下文。
10. **路由注册**：仅在 `api/router.rs` 的受保护分组新增上述 11 个路由，复用既有 `auth_guard`，不改动既有 `health`/`auth`/`schedule` 路由与中间件顺序。
11. **最小状态装配**：`state.rs` 仅新增 `RepairService` 装配（最小改动）。
12. **测试**：单元测试（状态机纯规则）+ 无库降级 API 测试（401/403/400/404/409/503）+ `#[ignore]` 真实数据库用例（REP-01…REP-10）+ 干净库迁移验证（`0001`→`0004`）。

**本轮明确不负责（Out of Scope，延后）：**

1. `POST /api/v1/repairs/{ticket_id}/cancel`（学生取消）、`POST /api/v1/admin/repairs/{ticket_id}/reject`（退回）、`POST /api/v1/admin/repairs/{ticket_id}/assign`（分派）、`POST /api/v1/admin/repairs/{ticket_id}/reopen`（重开）→ 均为 P1，延后下一批（`api.md` §5.1、§14 P1 清单）。
2. 报修**附件上传**：`attachment_ids` 的落库与文件校验、`api.md` §12 文件上传约定 → 本轮**不实现**（P1；见 §7 待确认）；创建请求是否预留 `attachment_ids` 字段见 §7。
3. **Agent 待确认动作**与 `create_repair_ticket` 工具（BE41/BE42）：本轮仅保证服务能力可被其复用；Agent 不得绕过确认直接建单（`api.md` §5.5、`architecture.md` §5.4）。
4. 报修分类 / 工单的**管理端写接口**（创建/编辑/停用分类、管理员改派与备注模板等）→ 延后。
5. `GET /api/v1/me/dashboard` 首页聚合（BE21，依赖报修聚合数据）→ 延后；本轮不实现 `repair_summary`。
6. 通知 / 消息推送（工单状态变更通知学生）→ 延后 B8。
7. `GET /api/v1/admin/statistics/overview` 等管理端统计（含报修概览）→ 延后。
8. **BE19 课程 CRUD、BE20 课表导入、B6 AI Provider、B7 RAG/Agent**、前端页面与 Mock → 其他批次/前端负责。
9. 实际后勤系统对接（D11，BLOCKED）→ 本轮以可运行原型为准，不声称已对接。
10. `0001`/`0002`/`0003` 既有迁移的改写、`project/docs/` 任何契约文档、`Dockerfile`/compose 的修改。
11. 任何种子数据写入 migration（对齐 `database.md` §9：种子独立脚本、标注 demo）。

**禁止项（防止职责蔓延与安全退化）：**

1. 禁止在 Handler 中承载业务计算或直接拼接 SQL；状态机与校验须在 `domain`/`application`。
2. 禁止信任请求体/查询参数中的 `user_id`/`creator_id`/角色/`school_id`/`campus_id`；身份与范围只能来自认证上下文（对齐 `api.md` §1.5 关键约束 1、`development-rules.md` §8/§10）。
3. 禁止提供允许客户端任意设置 `status` 的通用 PATCH 接口（`api.md` §5.3 明文禁止）。
4. 禁止在 Handler/`infrastructure` 中扩大权限：越权判定必须在服务端，前端隐藏不作为安全措施。
5. 禁止把 SQLx 数据库实体直接作为 API 响应（必须 DTO 转换，参考既有 `MeData`/`WeekDataDto`）。
6. 禁止 `todo!()`/`unimplemented!()`/`panic!()` 作为未完成占位；非法状态迁移等应返回可理解错误而非崩溃。
7. 禁止在迁移中写种子数据；禁止改写既有迁移；禁止使用非参数绑定 SQL。
8. 禁止在本轮新增任何 crate（B5 预计**零新增依赖**；如需新增必须标注为**需用户授权**的缺失输入）。
9. 禁止伪造迁移/测试/真实数据库执行结果（对齐 `testing.md` §1）；未执行项须标注"阻塞/未执行"。
10. 禁止修改 `project/docs/api.md` 等契约文档：实现与契约不一致时必须**停下来报告**，不得静默偏离契约（本轮拟修改点仅在 §7.2 列出并提请评审，**不在本轮实际改写**）。
11. 禁止以"清空前端状态"或"Agent 已生成建议"冒充工单已创建 / 已受理。

### 1.4.1 本轮范围与依赖关系（B5 分批）

| 选项 | 结论 | 理由 |
|---|---|---|
| 一次性完成 B5 全部（BE22–BE26 含取消/退回/分派/重开） | **不选** | 取消/退回/分派/重开属 P1 且各自带来额外状态分支与权限语义；一次交付面过大，违反"优先小而完整可运行"。 |
| 仅"建表"（BE11 报修部分） | **不选为唯一主线** | 仅建表无法机器验证端到端价值；`database.md` §7 要求索引在真实查询模式确定后创建，本轮端点正是确定该模式与状态机的依据。 |
| **建表 + 11 个受保护端点 + 状态机** | **选为本轮主线** | ①是 `task-board.md` §9.1 P0 主流程步骤 7–10（描述故障 → 确认建单 → 管理员受理推进 → 学生确认完成）的**唯一缺口**；②零新增依赖、无未决输入阻塞、可真实端到端实测；③为 BE21 首页聚合（`repair_summary`）与 B7 Agent 工具（`get_repair_tickets`/`create_repair_ticket`）解除前置依赖（`task-board.md` §5 B7 BE39–BE42）。 |

**依赖关系：**

```text
backend_foundation（0001 核心主体：schools/campuses/users/user_roles/student_profiles）
        + auth_and_permission（auth_guard + AuthContext + 0002 会话 + CurrentUser.can_access_self/can_manage_scope）
        + schedule_query（同构分层范本 + 0003 + 端点/测试范式）
                          ↓
本轮 B5-S1（BE22 + BE23 + BE24 + BE25 + BE26-P0）
   = 0004 三张表（分类 / 工单 / 事件）
   + 学生侧 6 个端点 + 管理端 5 个端点
   + domain 状态机纯规则 + RepairService + SQLx 仓储
                          ↓
BE21 首页聚合（repair_summary）/ BE41–BE42 Agent 待确认动作与 create_repair_ticket 工具 /
B5 下一批（取消 / 退回 / 分派 / 重开）   （后续批次）
```

- 上行依赖（已满足）：鉴权中间件与可信用户上下文已就绪；`student_profiles` 提供学生学校归属；`CurrentUser` 已提供 `can_access_self` / `can_manage_scope` / `Scope::covers` 判定能力。
- 本轮**不依赖** D11（实际后勤对接，BLOCKED）；也不依赖 D02/D01（AI Provider）。
- 本轮不新增依赖、不新增配置项；沿用既有 `AppConfig` 与既有 `ErrorCode`/`AppError` 机制。

### 1.4.2 已确认的现状事实（实测基线，2026-11-01，作为范围与可行性依据）

> 以下为**以当前代码与当前 `project/docs/api.md` 为准**的实测结论，替换任何早期假设；与旧描述冲突处一律以现状为准。

| 项 | 实测现状 | 对本轮影响 |
|---|---|---|
| Git 分支 | 当前 `main`；本地存在 `feature/auth-captcha`、`feature/infra-hardening`；**不存在 `develop`**（仅 `main`/`origin/main`/`origin/feature/wsy-front`/`origin/feature/auth-captcha`）；工作区干净 | 特性分支基线**待确认**；建议**沿用 B4-S1 的用户裁定"直接在主分支开发"**（见 §7） |
| 报修相关代码 | `grep repair/Repair/REPAIR` 于 `project/backend` **零命中**：`migrations/` 无 `0004`，`src/` 无 `api|application|domain|infrastructure` 报修模块，`tests/` 无报修用例 | 三张表 + 四件套 + 测试均为本轮**全新新增** |
| 迁移现状 | `migrations/` 仅有 `0001_core_entities.sql`、`0002_auth_sessions.sql`、`0003_schedule_entities.sql`；**无 `0004`** | `0004_repair_entities.sql` 为本轮新增；编号由后端负责人分配；`0001`/`0002`/`0003` 禁止改写 |
| 统一成功包络 | `ApiResponse<T>`：`{ code: u16(HTTP), message, data, request_id }`；**无 `success` 字段**；`ApiResponse::ok`（200）/`ApiResponse::created`（201）（`src/error.rs:122-155`） | 报修成功响应须用该包络；创建成功用 **201**（`ApiResponse::created`） |
| 统一错误包络 | `ApiErrorBody`：`{ code: u16(HTTP), error_code: string, message, data: null, [details], request_id }`；`details` 仅参数校验错误出现（`src/error.rs:157-167,332-345`） | 报修错误响应须用 `AppError::into_api(request_id)`；不得绕过 |
| 业务错误码 | `ErrorCode` 已含通用码 `BadRequest/ValidationError/Unauthorized/Forbidden/NotFound/Conflict/InvalidStateTransition/FileTooLarge/UnsupportedFileType/BusinessRuleViolation/RateLimited/InternalError/ServiceUnavailable/...` 与领域细分码 `AuthInvalidCredentials/AuthUsernameTaken/ScheduleSemesterNotFound/ScheduleSectionTimeNotConfigured/ScheduleInvalidSemesterRange`（`src/error.rs:17-90`） | 报修状态冲突用 `InvalidStateTransition`（409）或 `Conflict`（409）；**尚无 `REPAIR_*` 领域细分码**（见 §7.2 拟修改点） |
| `AppError` 变体 | `BadRequest/Validation/Unauthorized/Forbidden/BusinessRuleViolation(422)/NotFound/ServiceUnavailable/Internal` + **`Coded{code,message}`**（可携带任意 `ErrorCode` 且 HTTP 码由该码推导）（`src/error.rs:170-290`） | 新增报修领域码只需在 `ErrorCode` 增变体 + 用 `AppError::coded`，**不必**新增 `AppError` 变体 |
| `request_id` | 服务端生成带 `req_` 前缀；客户端 `x-request-id` 合法（非空、≤128、仅字母数字与 `-_`）则原样沿用并在响应头回显（`src/error.rs:92-120`、`src/api/middleware.rs`） | 报修响应回显 `request_id`；`details` 仅在参数校验错误出现（如位置字段缺失） |
| 受保护路由分组 | `router.rs` 有 `protected`（`/me`、`/auth/logout`）+ `schedule_routes`（3 条 + `route_layer(auth_guard)` + 前置 `validate_schedule_query`）；`public` 含 `/health*`、`/auth/login`、`/auth/captcha`、`/auth/register`、`PATCH /me`（显式 404）；`fallback(not_found)` 统一 404 | 报修路由注册进**受保护分组**，复用既有 `auth_guard`；不改公开路由与中间件顺序 |
| 认证上下文 | `AuthContext{user: CurrentUser, profile: Option<Profile>}` 由 `auth_guard` 注入；`AuthContext: FromRequestParts`（缺失即 401）（`src/api/auth_middleware.rs`） | 报修 Handler 以 `context: AuthContext` 取身份；**禁止**读取请求体身份字段 |
| 身份与范围判定 | `CurrentUser{user_id, username, roles: Vec<RoleAssignment>, school_id: Option<Uuid>, campus_id: Option<Uuid>}`；`can_access_self(target)`；`can_manage_scope(school_id, campus_id)`；`Role::is_admin()`；`Scope::covers`（支持 `global`/`school`/`campus`）（`src/domain/user.rs`） | 学生隔离用 `can_access_self`；管理员范围用 `can_manage_scope`（本轮直接复用，不新造授权逻辑） |
| `campus_id` 现状 | `student_profiles` **无 campus 列**，`load_profile` 将 `Profile.campus_id` 固定为 `None`；故 `CurrentUser.campus_id` 目前恒为 `None`（`src/infrastructure/auth_repo.rs:219-245`） | 管理员"校区范围"判定目前缺少可用数据；本轮**以学校粒度为主**，校区粒度见 §7 待确认 |
| 分层与端口 | `domain`（含 `ports.rs` 端口 trait + `RepoError{Unavailable,Conflict,Database(String)}`）→ `application`（`AuthService`/`ScheduleService`）→ `infrastructure`（SQLx 运行时 API，`pool_or_unavailable`/`map_db_error`：`db=None`→`Unavailable`）→ `api`（薄 Handler + DTO）；`domain` 不依赖 axum/sqlx/argon2（`src/domain/mod.rs` 注释、`architecture.md` §4） | 报修按**同构四件套**落地；`domain` 纯规则不含 SQL |
| 事务支持现状 | 既有仓储 `SqlxAccountRepo::create` 已使用 `pool.begin()` + 多语句 + `commit()`（`src/infrastructure/auth_repo.rs:80-112`） | 报修"改状态 + 写事件"复用同一事务范式；端口需能表达事务内多步写入 |
| 状态装配 | `AppState{config, db:Option<PgPool>, auth, schedule, captcha}`（`src/state.rs`） | 新增 `repair: Arc<RepairService>` 字段与装配，最小改动 |
| 配置项 | `AppConfig` 含 `database_*`、`auth_*`、`captcha_*`、`max_document_size_mb`、`max_image_size_mb`、`storage_root`、`cors_allowed_origins` 等；布尔/数值解析含安全基线下限（`src/config.rs`） | 本轮**不新增**配置项；`max_image_size_mb` 供后续附件用（本轮不用） |
| 依赖 | `axum 0.8.9`、`tokio`、`tower-http`、`sqlx 0.9`（**禁用 `sqlx::query!` 编译期宏**）、`pgvector 0.4`、`reqwest 0.13`、`uuid 1`、`chrono 0.4`、`serde/serde_json`、`thiserror 2`、`anyhow 1`、`tracing`、`dotenvy`、`argon2 0.6`、`image`/`imageproc`/`moka`/`base64`/`rand`/`ab_glyph`；edition 2024（`Cargo.toml`） | 报修所需的 UUID/时间戳/serde 由既有依赖承担；**本轮不新增任何 crate** |
| 既有测试范式 | `tests/schedule_api.rs`：`test_state()`（`DATABASE_URL` 指向本机未监听端口 `127.0.0.1:59999` → 无库降级）+ `spawn_server()`（`127.0.0.1:0` 随机端口 + `axum::serve`）+ `#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]` 真实库用例（含 `purge_fixtures` 自清理、`seed_fixture`、`login`） | 报修 API 测试照此复刻（`tests/repair_api.rs`）；真实库用例同样**合并为一个**避免并发用例互相干扰 |
| 演示种子 | `src/bin/seed_demo.rs` 独立 bin（`ON CONFLICT` 幂等）：学校 `DEMO`、校区 `MAIN`、账号 `demo_student`（student/self）、`demo_service_admin`（service_admin/**global**）、`demo_knowledge_admin`（knowledge_admin/global），初始口令 `Demo@2026`，学号 `2024DEMO001`；**无报修分类/工单数据** | 报修真实库验证需自建 fixture；是否扩展 `seed_demo` 见 §7 待确认；`demo_service_admin` 为 `global` 范围，**不能**直接用于"跨范围拒绝"用例，需自建 school 范围管理员 |
| `01.4` 契约示例 | `api.md` §1.3 错误示例已使用 `"error_code": "REPAIR_NOT_FOUND"`（404，"未找到该报修工单"）；但 §1.4 已定义领域码表中**未登记** `REPAIR_NOT_FOUND` | 需在 §7.2 提请登记（实现前须先补 `ErrorCode` 变体或改用 `NotFound`） |
| `api.md` §5 缺口 | §5.2 已给创建请求字段；§5.3 已给状态集合与建议转换；§5.4 已给筛选参数；**但缺少**：创建成功响应示例（仅文字"返回 201 和工单编号"）、分类/详情/事件响应字段、列表分页外层结构、越权口径、幂等键名 | 上述字段须与契约对齐；本轮按"最小一致实现 + §7 列入待确认 + §7.2 提请评审"处理，**不擅自改文档** |

---

# 2. 领域术语

**报修（Repair / Repair Ticket）**
: 指学生对校园设施故障的一次报修请求及其受理工单；本组件以其全生命周期主流程为对象。

**报修分类（Repair Category）**
: 指对报修问题类型的受控归类（如水电、家具、网络），带学校（或校区）归属与可用开关；工单必须归属某个分类。

**报修工单（Repair Ticket / Work Order）**
: 指一次报修从创建到完成的过程载体，具有唯一工单编号、创建者、归属学校/校区、状态与位置描述。

**工单编号（Ticket No）**
: 指创建成功时返回给学生、用于对外引用工单的**业务编号**；与内部 `id`（UUID）区分。
: 备注：格式待确认（见 §7）。

**工单事件（Repair Ticket Event）**
: 指一次状态变更的历史记录，包含操作者、原状态、新状态与备注；**只追加、不修改、不删除**。

**状态迁移（State Transition）**
: 指工单状态从一个受控取值变为另一个受控取值的过程；每次迁移必须经领域规则校验并在事务内与事件写入一起提交。

**受控状态（Controlled Status）**
: 指工单状态的合法取值集合：`submitted`、`accepted`、`processing`、`pending_confirmation`、`completed`、`rejected`、`cancelled`；禁止自由字符串（对齐 `api.md` §5.3）。

**待受理（submitted）**
: 指学生已提交、尚未被管理员受理的工单初始状态。

**已受理（accepted）**
: 指管理员已接单、尚未开始处理的工单状态。

**处理中（processing）**
: 指管理员已开始处理故障的工单状态。

**待学生确认（pending_confirmation）**
: 指管理员已标记维修完成、等待学生确认的工单状态。

**已完成（completed）**
: 指学生已确认维修完成的终态；本轮为唯一可达终态。

**已退回（rejected）/ 已取消（cancelled）**
: 指本轮**不驱动**的状态（退回/取消为 P1）；但其取值属受控集合，数据库层可接受。

**创建者（Creator）**
: 指发起报修的认证用户；工单归属创建者，学生只能访问本人创建的工单（对齐 `database.md` §3 `users 1---N repair_tickets`）。

**授权范围（Scope）**
: 指管理员角色生效的学校/校区边界（`global`/`school`/`campus`）；管理员只能操作落在其授权范围内的工单（对齐 `api.md` §1.5 关键约束 4）。

**数据隔离（Data Isolation）**
: 指服务端自动将学生查询限定为本人、将管理员操作限定为其授权范围，不依赖前端隐藏或请求参数声明。

**状态冲突（State Conflict）**
: 指请求的状态迁移在当前工单状态下不被允许，或并发导致状态已被他人改变；系统必须拒绝（409）且不修改数据、不写事件。

**幂等（Idempotency）**
: 指同一请求重复提交不产生意外重复工单的能力；对齐 `api.md` §13.7"对创建报修、创建清单等写操作处理重复提交"。

**审计轨迹（Audit Trail）**
: 指由工单事件表承载、可追溯"谁在何时把工单从什么状态改为什么状态"的记录。

---

# 3. 角色与边界

## 3.1 核心角色

1. 学生（`student`）：提交报修、查询本人工单列表/详情/事件、确认完成；本轮主要业务角色。
2. 服务管理员（`service_admin`）：在其授权学校/校区范围内查看工单列表/详情、受理、开始处理、请求学生确认。
3. 系统管理员（`system_admin`）：`can_manage_scope` 覆盖全部范围（对齐 `user.rs` 中 `SystemAdmin => true`）；本轮可视作全范围服务管理员，但不额外提供管理写接口。
4. 测试员：验证状态迁移合法性、本人与范围隔离、幂等与并发冲突、干净库迁移；区分无库降级验证与真实数据库验证。
5. 运维/部署人员：启动 `campuslife-db` 沙箱、执行干净库迁移验证、装载演示种子、探活与排障。
6. 项目负责人/后端：维护 `router.rs`、`state.rs`、迁移、公共 DTO 与错误码，审核公共文件变更（对齐 `task-board.md` §8.3）。

## 3.2 外部系统

1. PostgreSQL（+pgvector，由 `campuslife-db`/compose 提供）：提供报修分类、工单与事件数据；本组件执行读写查询、事务与迁移。
2. 认证与权限组件（既有 `auth_guard` + `AuthContext` + `AuthService::authorize_resource_access`）：为受保护路由注入可信身份与授权范围。
3. 前端应用（学生端报修页与管理端工单处理页）：作为能力消费方；不承担权限判定。
4. 后续 Agent（`get_repair_tickets`/`create_repair_ticket` 工具，BE39–BE42）：本轮不接入，仅保证服务能力可被复用。
5. 上游构建/检查工具链（cargo、rustfmt）与 Docker/Compose：触发编译、格式检查、测试与干净库迁移验证。

## 3.3 交互上下文

```plantuml
@startuml
skinparam componentStyle rectangle

actor "学生" as STU
actor "服务管理员" as ADM
actor "运维/部署人员" as OPS
actor "测试员" as QA

rectangle "CampusLife 校园报修\n(Repair Ticket)" as CORE

component "认证与权限组件\n(auth_guard + AuthContext)" as AUTH
component "前端应用\n(学生报修页 / 管理端工单处理页)" as FE
component "Agent 工具(后续接入)\nget_repair_tickets / create_repair_ticket" as AGT
database "PostgreSQL\n(repair_categories /\nrepair_tickets /\nrepair_ticket_events)" as DB
component "构建/检查工具链\n(cargo / rustfmt)" as CI
component "Docker 沙箱\n(campuslife-db)" as SBX

STU --> FE : 提交报修 / 查看状态 / 确认完成
ADM --> FE : 受理 / 开始处理 / 请求确认
FE --> CORE : POST /repairs\nGET /repairs* /repair-categories\nPOST /admin/repairs/* (Bearer)
CORE -> AUTH : 取可信 user_id / 角色 / 范围
AGT ..> CORE : 后续复用服务能力（本轮不接入）
OPS --> SBX : 启动沙箱 / 干净库迁移 / 种子
OPS --> CORE : 部署 / 探活 / 排障
QA --> CORE : 验证状态机/隔离/幂等/冲突
CI --> CORE : cargo check / test / fmt
CORE --> DB : 事务读写（建单 / 改状态 + 写事件 / 查询）
CORE ..> FE : 统一包络\n(code/message/data/request_id) 与错误包络
@enduml
```

> 说明：报修状态变更一律经服务端领域规则校验；认证组件以"身份与范围来源"出现，不展示其内部结构；沙箱仅用于本地开发/验证；Agent 工具本轮不接入（虚线）。

---

# 4. DFX 约束

> 验收条件采用"当[场景]时 → 系统应[行为]"表述。

## 4.1 性能

1. 11 个端点在数据库正常时的 P95 响应时间应当 ≤ 500ms（本地开发机基线）。
2. 列表查询应当一次取数完成（学生列表按 `creator_id`、管理员列表按 `school_id`/`campus_id` + 状态收敛），不产生 N+1 次查询。
3. 详情 / 事件查询应当使用 `ticket_id` 主键或 `(ticket_id, created_at)` 索引路径；索引设计属设计阶段，但必须覆盖本轮查询模式（对齐 `database.md` §7）。

## 4.2 可靠性

1. 数据库不可用时：所有报修接口应当返回受控错误（503 `SERVICE_UNAVAILABLE`），禁止 panic 或崩溃（对齐 `testing.md` §3.1 INF-03 精神）。
2. 状态迁移必须**原子**：改状态与写事件在同一事务内提交；任一步失败即回滚，不得出现"状态已改但无事件"或"有事件但状态未改"（对齐 `database.md` §5）。
3. 状态冲突（非法迁移或并发竞争）必须返回 409 且**不修改数据、不写事件**，不得静默成功（对齐 `testing.md` REP-09）。
4. 工单事件**不可变**：只允许追加，禁止业务路径更新或删除既有事件（对齐 `database.md` §1"不随意级联删除历史消息与工单事件"）。
5. 迁移执行失败时必须记录编号与原因，不进入"假装成功"状态（沿用既有策略）。

## 4.3 安全性

1. 11 个端点均为受保护接口；未认证请求一律返回 401 `UNAUTHORIZED`（对齐 `api.md` §1.5、`testing.md` §3.2）。
2. `user_id`/`creator_id`/角色/`school_id`/`campus_id` 只能来自认证上下文；即使请求携带伪造身份字段，服务端仍按令牌用户过滤（对齐 `testing.md` AUTH-05、§3.2）。
3. 学生只能读写本人报修（创建/列表/详情/事件/确认完成均限定 `creator_id = 当前 user_id`）；不得因查询参数而读到他人数据（对齐 `testing.md` REP-04）。
4. 管理员只能操作其授权学校/校区范围内的工单；跨范围必须拒绝（对齐 `api.md` §1.5 关键约束 4、`testing.md` AUTH-06）。
5. 学生调用管理端端点 / 管理员调用学生专属端点（如确认完成）必须被拒绝（403 或按不可见策略 404；口径见 §7）。
6. 错误响应不得泄露 SQL、堆栈、连接串、内部路径或资源存在性细节（对齐 `api.md` §1.3）。
7. 工单状态变更与管理操作应当记录审计信息（含 `request_id`、操作者、工单与目标状态），不记录不必要的敏感内容（对齐 `api.md` §1.5 关键约束 5）。

## 4.4 可维护性

1. 工单创建、状态迁移、越权拒绝、状态冲突等事件应当记录结构化日志（含 `request_id`，脱敏）。
2. 状态机允许/禁止迁移的判定依据必须以注释说明"为什么"（对齐 `development-rules.md` §5）。
3. Handler 保持薄层（≤40 行且不含业务计算），状态机与校验进入 `domain`/`application`（对齐 `development-rules.md` §3/§6）。
4. 普通 Rust 源文件建议 ≤400 行，超出需拆分或说明。

## 4.5 兼容性

1. API 前缀固定 `/api/v1`；11 个端点的路径、方法、权限、请求参数与响应字段必须与 `api.md` §5 一致；契约变更须先更新文档并评审（对齐 `development-rules.md` §8）。
2. 成功包络为 `code(HTTP 整数)/message/data/request_id`，错误包络含 `error_code`；报修响应必须遵循**当前**包络（对齐 `api.md` §1.2/§1.3），不得沿用旧的 `success` 字段。
3. 新增迁移不得改写 `0001`/`0002`/`0003`；迁移须能在干净库按序执行（对齐 `database.md` §8）。
4. 路由与中间件顺序保持既有约束：公开路由（`/health*`、`/auth/login`、`/auth/captcha`、`/auth/register`）与既有受保护路由（`/me`、`/auth/logout`、3 条课表路由）行为不变。

## 4.6 运行与验证环境

1. 迁移与真实读写验证须在**正在运行的 `campuslife-db` 容器**上执行，`DATABASE_URL` 经环境变量传入（不得硬编码）。
2. 干净库验证：`docker compose -f deploy/compose.yaml down -v` 后重新 `up -d`，`0001`→`0004` 依序执行成功、`/api/v1/health` 探活 200、既有功能无回归。
3. 真实库用例须自行 `purge_fixtures` / 自建 fixture 并在结束时清理，避免污染"当前学期"等既有判定（沿用 `tests/schedule_api.rs` 范式）。

---

# 5. 核心能力

> 所有验收条件采用"当[场景]时 → 系统应[行为]"表述。
> 本轮 11 个端点清单（严格对齐当前 `api.md` §5.1）：

| # | 方法 | 路径 | 权限 | 优先级 | 本轮 |
|---|---|---|---|---|---|
| 1 | GET | `/api/v1/repair-categories` | 登录用户 | P0 | ✅ |
| 2 | POST | `/api/v1/repairs` | 学生 | P0 | ✅ |
| 3 | GET | `/api/v1/repairs` | 学生 | P0 | ✅ |
| 4 | GET | `/api/v1/repairs/{ticket_id}` | 工单本人/授权管理员 | P0 | ✅ |
| 5 | GET | `/api/v1/repairs/{ticket_id}/events` | 工单本人/授权管理员 | P0 | ✅ |
| 6 | POST | `/api/v1/repairs/{ticket_id}/confirm-completion` | 工单本人 | P0 | ✅ |
| 7 | GET | `/api/v1/admin/repairs` | 服务管理员 | P0 | ✅ |
| 8 | GET | `/api/v1/admin/repairs/{ticket_id}` | 服务管理员 | P0 | ✅ |
| 9 | POST | `/api/v1/admin/repairs/{ticket_id}/accept` | 服务管理员 | P0 | ✅ |
| 10 | POST | `/api/v1/admin/repairs/{ticket_id}/start` | 服务管理员 | P0 | ✅ |
| 11 | POST | `/api/v1/admin/repairs/{ticket_id}/request-confirmation` | 服务管理员 | P0 | ✅ |
| — | POST | `/api/v1/repairs/{ticket_id}/cancel` | 工单本人 | P1 | ❌ 延后 |
| — | POST | `/api/v1/admin/repairs/{ticket_id}/reject` | 服务管理员 | P1 | ❌ 延后 |
| — | POST | `/api/v1/admin/repairs/{ticket_id}/assign` | 服务管理员 | P1 | ❌ 延后 |
| — | POST | `/api/v1/admin/repairs/{ticket_id}/reopen` | 服务管理员 | P1 | ❌ 延后 |

**统一响应包络（对齐当前 `api.md` §1.2/§1.3）：**

成功（200 / 201）——`code` 为 HTTP 状态码整数，**无 `error_code`**：

```json
{
  "code": 200,
  "message": "请求成功",
  "data": {},
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

错误——`data` 固定 `null`，`details` 仅参数校验错误出现：

```json
{
  "code": 404,
  "error_code": "REPAIR_NOT_FOUND",
  "message": "未找到该报修工单",
  "data": null,
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

**列表外层结构（对齐 `api.md` §1.2 "列表数据"）：**

```json
{
  "code": 200,
  "message": "请求成功",
  "data": {
    "items": [],
    "page": 1,
    "page_size": 20,
    "total": 0
  },
  "request_id": "req_..."
}
```

> 分页约定：`page` 从 1 开始；`page_size` 默认 20、最大 100（对齐 `api.md` §1.1）；排序仅允许服务端白名单字段（建议 `created_at` 倒序）。

## 5.1 报修分类查询（`GET /api/v1/repair-categories`）

### 5.1.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/repair-categories`，权限"登录用户"（学生与管理员均可），与 `api.md` §5.1 一致。
   a. 验收条件：当未携带有效令牌访问时 → 返回 401 `UNAUTHORIZED`。
2. **仅返回可用分类**：必须只返回 `enabled` 的分类；停用分类不得出现。
   a. 验收条件：当某分类被停用时 → 响应中不包含该分类。
3. **范围隔离**：分类必须按其归属学校（或校区，粒度见 §7）对当前用户可见；不得返回其他学校的分类。
   a. 验收条件：当登录用户属于学校 A 时 → 仅返回学校 A（及其可用范围）的分类。
4. **响应结构待契约确认**：`api.md` §5.1/§5 未给出分类响应字段示例；具体字段名与结构须与契约对齐；缺失时按"分类标识 + 名称（+ 可选编码/排序）"最小实现，并列入 §7 待确认与 §7.2 提请点。
   a. 验收条件：当审查响应时 → 字段语义为"可用报修分类"，且不新增契约外字段含义。
5. **禁止项**：禁止返回停用分类；禁止使用固定假分类冒充真实数据；禁止把 SQLx 实体直接序列化为响应。

### 5.1.2 交互流程

```plantuml
@startuml
actor "登录用户" as U
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(repair_categories)" as DB

U -> AUTH : Bearer 令牌（受保护路由）
AUTH --> APP : 可信 user_id + 学校范围
APP -> DB : 按范围查询 enabled 分类
alt 有可用分类
    APP --> U : 200 + 分类列表
else 无可用分类
    APP --> U : 200 + 空列表（或按 §7 语义）
end
@enduml
```

### 5.1.3 异常场景

1. **未认证**
   a. 触发条件：无有效令牌。
   b. 系统行为：鉴权中间件拒绝，业务逻辑不执行。
   c. 用户感知：401 + `UNAUTHORIZED`。
2. **无可用分类**
   a. 触发条件：范围内无可用的 enabled 分类。
   b. 系统行为：返回空列表（或按 §7 待确认语义），不伪造分类。
   c. 用户感知：200 + `data` 为空列表。
3. **数据库不可用**
   a. 触发条件：数据库不可达。
   b. 系统行为：返回受控错误，不崩溃。
   c. 用户感知：503 + `SERVICE_UNAVAILABLE`。

## 5.2 学生创建报修工单（`POST /api/v1/repairs`）

### 5.2.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/repairs`，权限"学生"，与 `api.md` §5.1 一致；成功返回 **201 Created** 与工单编号（`api.md` §5.2）。
   a. 验收条件：当学生提交有效报修时 → 返回 201，`data` 含工单编号与初始状态 `submitted`（对齐 `testing.md` REP-01）。
2. **创建者来自认证上下文**：工单 `creator_id` 必须取当前认证用户的 `user_id`；禁止请求体传入 `user_id`/`creator_id`（`api.md` §5.2 明文要求）。
   a. 验收条件：当请求体伪造 `user_id` 时 → 服务端仍以令牌用户为创建者（对齐 `testing.md` AUTH-05）。
3. **归属学校/校区来自认证上下文**：工单的 `school_id`（及可选 `campus_id`）必须取当前用户归属与授权范围；禁止以请求参数决定归属（`api.md` §5.2 明文要求）。
   a. 验收条件：当用户以伪造 `school_id` 提交时 → 服务端仍按其真实归属落库。
4. **请求字段（对齐 `api.md` §5.2）**：请求体至少含 `category_id`、`campus_id`、`building`、`room`、`location_detail`、`description`，以及（若契约保留）`attachment_ids`。
   a. 验收条件：当上述必填字段缺失时 → 返回 400 参数校验失败（对齐 `testing.md` REP-02）。
5. **分类有效性校验**：`category_id` 必须存在、`enabled` 且属于当前用户可见范围；否则拒绝。
   a. 验收条件：当引用不存在/停用/非本范围分类时 → 返回受控错误（404 或 422，待 §7 定稿）。
6. **必填与长度校验**：`description` 必填且长度受限；`building` 必填；`room` 必填性待确认（见 §7）；字段长度上限待确认。
   a. 验收条件：当 `description` 为空或超长时 → 返回 400 `VALIDATION_ERROR`（`details` 指明字段）。
7. **初始状态与事件**：创建必须写入工单（状态 `submitted`）与**一条创建事件**（`old_status = null`、`new_status = submitted`、操作者为创建者）。
   a. 验收条件：当创建成功时 → 工单状态为 `submitted` 且事件表存在对应创建事件。
8. **附件字段**：`attachment_ids` 的落库与校验属附件能力（本轮不做）；是否在请求中**预留**该字段见 §7。
   a. 验收条件：当本轮不实现附件时 → 不校验、不落库附件 ID，且不得错误接受为"附件已存储"（见 §7 待确认）。
9. **重复提交（幂等）**：同一请求重复提交不得产生意外重复工单（`api.md` §13.7、`testing.md` REP-10）；是否引入 `client_request_id` 幂等键见 §7。
   a. 验收条件：当同一幂等键重复提交时 → 返回已有工单或明确 409 冲突，不新建重复工单。
10. **禁止项**：禁止由 Handler 直接拼 SQL；禁止信任请求体身份/范围；禁止把 SQLx 实体直接作为响应。

**创建请求示例（对齐 `api.md` §5.2）：**

```json
{
  "category_id": "uuid",
  "campus_id": "uuid",
  "building": "5号宿舍楼",
  "room": "302",
  "location_detail": "卫生间",
  "description": "水龙头持续漏水，关闭后仍然漏水",
  "attachment_ids": []
}
```

**创建成功响应示例（`api.md` §5.2 未给示例，本轮拟按此最小实现并提请补契约）：**

```json
{
  "code": 201,
  "message": "创建成功",
  "data": {
    "id": "uuid",
    "ticket_no": "REP-20261101-0001",
    "status": "submitted",
    "category_id": "uuid",
    "building": "5号宿舍楼",
    "room": "302",
    "created_at": "2026-11-01T03:20:00Z"
  },
  "request_id": "req_..."
}
```

### 5.2.2 交互流程

```plantuml
@startuml
actor "学生" as U
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(分类/工单/事件)" as DB

U -> AUTH : Bearer 令牌
AUTH --> APP : 可信 user_id + 学校/校区范围
U -> APP : POST /repairs (category_id/位置/描述)
APP -> APP : 参数校验（必填/长度/范围）
APP -> DB : 校验分类可用（存在+enabled+范围）
alt 校验通过
    APP -> DB : 事务：插入工单(submitted) + 插入创建事件
    DB --> APP : 工单编号
    APP --> U : 201 + 工单编号 + 状态 submitted
else 校验失败（缺参/分类无效）
    APP --> U : 400 VALIDATION_ERROR（或 404/422，按 §7）
end
@enduml
```

### 5.2.3 异常场景

1. **未认证** → 401 `UNAUTHORIZED`。
2. **必填字段缺失/非法**（`testing.md` REP-02）
   a. 触发条件：`category_id`/`building`/`description` 等必填缺失或格式非法。
   b. 系统行为：参数校验失败，不写库。
   c. 用户感知：400 + `VALIDATION_ERROR`（`details` 含字段级原因）。
3. **分类不存在 / 停用 / 非本范围**
   a. 触发条件：`category_id` 无效或不可见。
   b. 系统行为：拒绝创建，不泄露资源存在性。
   c. 用户感知：404 `NOT_FOUND` 或 422（按 §7 定稿，须一致）。
4. **重复提交**
   a. 触发条件：同一幂等键（若引入）重复提交。
   b. 系统行为：返回已有工单或明确冲突，不新建重复工单。
   c. 用户感知：200/201（返回已有）或 409 `CONFLICT`（按 §7）。
5. **数据库不可用** → 503 `SERVICE_UNAVAILABLE`。

## 5.3 学生工单列表（`GET /api/v1/repairs`）

### 5.3.1 业务规则

1. **契约路径、权限与筛选**：路径 `/api/v1/repairs`，权限"学生"；可选筛选 `status`、`page`、`page_size`（对齐 `api.md` §5.1、§5.4）。
   a. 验收条件：当不传 `status` 时 → 返回本人全部工单；当传合法 `status` 时 → 仅返回该状态工单。
2. **仅返回本人**：结果必须限定 `creator_id = 当前 user_id`（对齐 `testing.md` REP-03）。
   a. 验收条件：当存在他人工单时 → 响应不含他人工单。
3. **身份参数禁止**：即使请求携带 `creator_id`/`user_id`/`school_id` 等参数，服务端仍按令牌用户过滤。
   a. 验收条件：当伪造 `creator_id` 查询时 → 仍返回本人数据（对齐 `testing.md` AUTH-05）。
4. **分页**：响应 `data` 使用列表外层结构（`items`/`page`/`page_size`/`total`）；`page_size` 默认 20、最大 100。
   a. 验收条件：当不传分页参数时 → 默认第 1 页、20 条；当 `page_size > 100` 时 → 受控（拒绝 400 或收敛到 100，须一致）。
5. **`status` 非法值**：`status` 必须取自受控状态集合；非法值必须被拒绝。
   a. 验收条件：当 `status=unknown` 时 → 400 `VALIDATION_ERROR`。
6. **排序**：仅允许服务端白名单字段（建议 `created_at` 倒序）。
   a. 验收条件：当传任意排序表达式时 → 被拒绝或忽略（须一致）。
7. **禁止项**：禁止返回他人工单；禁止无上限返回（必须有分页或数量上限）。

### 5.3.2 交互流程

```plantuml
@startuml
actor "学生" as U
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(repair_tickets)" as DB

U -> AUTH : Bearer + status? + page/page_size
AUTH --> APP : 可信 user_id
APP -> APP : 校验 status/分页参数（非法 → 400）
APP -> DB : 按 creator_id = 本人（+ status）分页查询
DB --> APP : 本人工单页
APP --> U : 200 + { items/page/page_size/total }
@enduml
```

### 5.3.3 异常场景

1. **未认证** → 401 `UNAUTHORIZED`。
2. **`status` 非法** → 400 `VALIDATION_ERROR`（不查库）。
3. **分页参数非法**（如 `page=0`、`page_size=0`）→ 400 或按约定收敛（须一致）。
4. **数据库不可用** → 503 `SERVICE_UNAVAILABLE`。
5. **无数据** → 200 + 空 `items` + `total=0`（不报错）。

## 5.4 工单详情（`GET /api/v1/repairs/{ticket_id}`）

### 5.4.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/repairs/{ticket_id}`，权限"工单本人/授权管理员"（对齐 `api.md` §5.1）。
   a. 验收条件：当工单本人或授权管理员访问时 → 返回 200 详情。
2. **本人可见性**：学生只能访问 `creator_id = 当前 user_id` 的工单；他人工单不得返回内容（对齐 `testing.md` REP-04）。
   a. 验收条件：当学生访问他人工单时 → 拒绝（403 或按不可见 404，见 §7），不泄露内容。
3. **管理员范围可见性**：管理员只能访问落在其授权学校/校区范围内的工单。
   a. 验收条件：当管理员访问未授权范围工单时 → 拒绝（403 或 404）。
4. **`ticket_id` 格式校验**：路径参数必须为合法 UUID；非法格式必须被拒绝。
   a. 验收条件：当 `ticket_id` 非 UUID 时 → 400 `VALIDATION_ERROR`（或 404，须一致，见 §7）。
5. **响应结构待契约确认**：`api.md` §5 未给出详情响应字段示例；按"工单核心字段 + 事件摘要（可选）"最小实现并列入 §7/§7.2。
   a. 验收条件：当访问详情时 → `data` 含工单标识、编号、状态、分类、位置、描述、创建者、时间等字段，语义清晰且不新增契约外含义。
6. **禁止项**：禁止把 SQLx 实体直接序列化为响应；禁止泄露非可见工单存在性细节。

### 5.4.2 交互流程

```plantuml
@startuml
actor "调用方(本人/管理员)" as U
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(repair_tickets)" as DB

U -> AUTH : Bearer + /repairs/{ticket_id}
AUTH --> APP : 可信 user_id + 角色/范围
APP -> APP : 校验 ticket_id 为 UUID
APP -> DB : 按 id 取工单（含归属/范围字段）
alt 存在且可访问（本人 或 管理员范围内）
    APP --> U : 200 + 工单详情
else 不存在 或 不可见
    APP --> U : 403/404（按 §7 口径）
end
@enduml
```

### 5.4.3 异常场景

1. **未认证** → 401 `UNAUTHORIZED`。
2. **`ticket_id` 非 UUID** → 400 或 404（须一致）。
3. **工单不存在或不可见** → 403 `FORBIDDEN`（已认证但无权）或 404 `NOT_FOUND`（不可见策略）；两者取舍见 §7，须与列表/事件/确认完成保持一致。
4. **数据库不可用** → 503 `SERVICE_UNAVAILABLE`。

## 5.5 工单事件历史（`GET /api/v1/repairs/{ticket_id}/events`）

### 5.5.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/repairs/{ticket_id}/events`，权限"工单本人/授权管理员"（对齐 `api.md` §5.1）。
   a. 验收条件：当工单本人或授权管理员访问时 → 返回 200 事件列表。
2. **可见性同详情**：学生仅本人、管理员仅范围内；不可见按详情口径拒绝。
   a. 验收条件：当学生访问他人工单事件时 → 拒绝，不返回事件内容。
3. **事件按时间升序**：事件必须按发生时间（`created_at`）升序返回，体现流转轨迹。
   a. 验收条件：当工单存在多次状态迁移时 → 事件依时间顺序排列。
4. **事件字段**：每条事件至少含 `operator_id`（或操作者摘要）、`old_status`（创建事件为 `null`）、`new_status`、`remark`（可空）、`created_at`。
   a. 验收条件：当查看事件时 → 上述字段存在且语义正确。
5. **事件不可变体现**：查询不得出现被修改/删除的历史（系统保证只追加）。
   a. 验收条件：当对同一工单多次查询时 → 历史事件集合单调增加，既有事件内容不变。
6. **响应结构待契约确认**：`api.md` §5 未给出事件响应字段示例 → 列入 §7/§7.2。
7. **禁止项**：禁止返回非可见工单的事件；禁止在查询路径修改事件。

### 5.5.2 交互流程

```plantuml
@startuml
actor "调用方(本人/管理员)" as U
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(工单/事件)" as DB

U -> AUTH : Bearer + /repairs/{ticket_id}/events
AUTH --> APP : 可信 user_id + 角色/范围
APP -> DB : 先取工单（判可见性），再按 ticket_id 取事件
alt 可访问
    APP --> U : 200 + 事件列表（升序）
else 不可见
    APP --> U : 403/404（与详情一致）
end
@enduml
```

### 5.5.3 异常场景

1. **未认证** → 401 `UNAUTHORIZED`。
2. **工单不存在/不可见** → 403/404（与详情一致）。
3. **事件为空**（异常数据）→ 200 + 空列表（不报 500）。
4. **数据库不可用** → 503 `SERVICE_UNAVAILABLE`。

## 5.6 学生确认完成（`POST /api/v1/repairs/{ticket_id}/confirm-completion`）

### 5.6.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/repairs/{ticket_id}/confirm-completion`，权限"工单本人"（对齐 `api.md` §5.1）；`api.md` §5.3 状态机要求只有本人且处于待确认状态可确认（`database.md` §5 明文）。
   a. 验收条件：当本人对 `pending_confirmation` 工单确认时 → 状态变为 `completed` 并写事件（对齐 `testing.md` REP-08）。
2. **仅本人可确认**：管理员不得调用该端点确认完成；他人不得确认。
   a. 验收条件：当非工单本人调用时 → 拒绝（403 或 404）。
3. **状态前置校验**：仅 `pending_confirmation` 可转 `completed`；其他状态调用必须冲突拒绝。
   a. 验收条件：当对 `submitted`/`processing` 等工单调用确认完成时 → 409 `INVALID_STATE_TRANSITION`，不修改数据（对齐 `testing.md` REP-09）。
4. **事务原子与事件**：改状态 + 写事件（`old_status=pending_confirmation`、`new_status=completed`、操作者=本人）同事务提交。
   a. 验收条件：当确认成功时 → 状态为 `completed` 且存在对应事件；失败则无状态变更、无事件。
5. **幂等**：对已 `completed` 工单再次确认，返回明确语义（幂等成功或 409），不得重复变更。
   a. 验收条件：当重复确认同已完工单时 → 语义一致、不产生额外事件（须与 §7 口径一致）。
6. **禁止项**：禁止允许客户端指定任意目标状态；禁止绕过状态前置校验。

### 5.6.2 交互流程

```plantuml
@startuml
actor "学生(工单本人)" as U
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(工单/事件)" as DB

U -> AUTH : Bearer + /repairs/{ticket_id}/confirm-completion
AUTH --> APP : 可信 user_id
APP -> DB : 事务：取工单(判本人 + 判 pending_confirmation)
alt 本人且待确认
    APP -> DB : 更新状态 completed + 插入事件
    DB --> APP : ok
    APP --> U : 200 + 最新状态 completed
else 非本人 / 状态不符
    APP --> U : 403/404 或 409 INVALID_STATE_TRANSITION
end
@enduml
```

### 5.6.3 异常场景

1. **未认证** → 401 `UNAUTHORIZED`。
2. **非本人** → 403/404。
3. **状态不符**（`testing.md` REP-09）
   a. 触发条件：工单不处于 `pending_confirmation`。
   b. 系统行为：拒绝，不修改数据、不写事件。
   c. 用户感知：409 + `INVALID_STATE_TRANSITION`（或 `CONFLICT`）。
4. **并发重复确认**
   a. 触发条件：同一工单被并发确认。
   b. 系统行为：仅一次成功，其余按冲突/幂等处理。
   c. 用户感知：单次成功返回 200，其余 409 或幂等 200（须一致）。
5. **数据库不可用** → 503 `SERVICE_UNAVAILABLE`。

## 5.7 管理员工单列表（`GET /api/v1/admin/repairs`）

### 5.7.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/admin/repairs`，权限"服务管理员"（对齐 `api.md` §5.1）；学生访问必须被拒绝（403，对齐 `testing.md` AUTH-04）。
   a. 验收条件：当学生访问管理端列表时 → 403 `FORBIDDEN`（或按不可见 404，须一致）。
2. **范围内限定**：结果必须限定管理员授权学校/校区范围内的工单（对齐 `api.md` §1.5 关键约束 4）。
   a. 验收条件：当管理员仅授权学校 A 时 → 不返回学校 B 的工单。
3. **筛选参数（对齐 `api.md` §5.4）**：管理员额外支持 `school_id`、`campus_id`、`category_id`、`created_from`、`created_to`，以及 `status`、`page`、`page_size`。
   a. 验收条件：当传入上述筛选时 → 结果按条件过滤，且**仍**受管理员授权范围约束。
4. **授权范围校验优先**：即使传入的 `school_id` 在授权范围外，也必须拒绝或收敛到授权范围（不得因参数越权读数据）。
   a. 验收条件：当 `school_id` 指向未授权学校时 → 拒绝（403）或返回空（须一致，见 §7）。
5. **分页与排序**：同学生列表（列表外层结构；`page_size` 上限 100；排序白名单）。
6. **身份/范围参数禁止信任**：角色与范围只来自认证上下文。
7. **禁止项**：禁止越范围返回；禁止无上限返回。

### 5.7.2 交互流程

```plantuml
@startuml
actor "服务管理员" as A
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(repair_tickets)" as DB

A -> AUTH : Bearer + 筛选参数
AUTH --> APP : 可信 角色 + 授权范围（global/school/campus）
APP -> APP : 校验角色=管理员 且 筛选在授权范围内
APP -> DB : 按授权范围 + 筛选 分页查询
DB --> APP : 工单页
APP --> A : 200 + { items/page/page_size/total }
@enduml
```

### 5.7.3 异常场景

1. **未认证** → 401 `UNAUTHORIZED`。
2. **非管理员**（学生）→ 403 `FORBIDDEN`（对齐 `testing.md` AUTH-04）。
3. **筛选越范围** → 403 或空结果（须一致，见 §7）。
4. **筛选参数非法**（如 `created_from` 非日期、`status` 非法）→ 400 `VALIDATION_ERROR`。
5. **数据库不可用** → 503 `SERVICE_UNAVAILABLE`。

## 5.8 管理员工单详情（`GET /api/v1/admin/repairs/{ticket_id}`）

### 5.8.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/admin/repairs/{ticket_id}`，权限"服务管理员"（对齐 `api.md` §5.1）。
   a. 验收条件：当授权管理员访问范围内工单时 → 200 详情。
2. **范围校验**：工单归属必须落在管理员授权范围内；越范围拒绝。
   a. 验收条件：当管理员访问未授权范围工单时 → 403/404。
3. **字段**：与 §5.4 详情语义一致（可含更多管理字段，如 `assignee_id`，本轮不驱动分派）。
4. **`ticket_id` UUID 校验**同 §5.4。
5. **禁止项**：同 §5.4。

### 5.8.2 交互流程

```plantuml
@startuml
actor "服务管理员" as A
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(repair_tickets)" as DB

A -> AUTH : Bearer + /admin/repairs/{ticket_id}
AUTH --> APP : 可信 角色 + 授权范围
APP -> DB : 取工单；校验归属在授权范围内
alt 范围内
    APP --> A : 200 + 工单详情
else 越范围/不存在
    APP --> A : 403/404
end
@enduml
```

### 5.8.3 异常场景

1. **未认证** → 401。
2. **非管理员** → 403。
3. **越范围或不存在** → 403/404（须一致）。
4. **`ticket_id` 非法** → 400 或 404（须一致）。
5. **数据库不可用** → 503。

## 5.9 管理员受理（`POST /api/v1/admin/repairs/{ticket_id}/accept`）

### 5.9.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/admin/repairs/{ticket_id}/accept`，权限"服务管理员"（对齐 `api.md` §5.1）。
   a. 验收条件：当授权管理员受理 `submitted` 工单时 → 状态变为 `accepted` 并写事件（对齐 `testing.md` REP-05）。
2. **状态前置**：仅 `submitted` 可转 `accepted`；其他状态冲突拒绝。
   a. 验收条件：当受理非 `submitted` 工单时 → 409 `INVALID_STATE_TRANSITION`，不修改数据。
3. **范围校验**：工单必须落在管理员授权范围内。
   a. 验收条件：当管理员受理未授权范围工单时 → 403/404。
4. **事务原子与事件**：改状态 + 写事件（`old_status=submitted`、`new_status=accepted`、操作者=管理员）同事务提交。
   a. 验收条件：当受理成功时 → 状态 `accepted` 且存在对应事件。
5. **幂等**：对已 `accepted` 工单再次受理，返回明确语义（幂等或 409），不得重复写事件。
   a. 验收条件：当重复受理时 → 不产生额外事件（须与 §7 口径一致）。
6. **禁止项**：禁止客户端指定任意状态；禁止跳过状态前置。

### 5.9.2 交互流程

```plantuml
@startuml
actor "服务管理员" as A
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(工单/事件)" as DB

A -> AUTH : Bearer + /admin/repairs/{ticket_id}/accept
AUTH --> APP : 可信 角色 + 授权范围
APP -> DB : 事务：取工单(校验范围 + 状态 submitted)
alt 合法
    APP -> DB : 更新 accepted + 插入事件
    APP --> A : 200 + 最新状态 accepted
else 越范围 / 状态不符
    APP --> A : 403/404 或 409 INVALID_STATE_TRANSITION
end
@enduml
```

### 5.9.3 异常场景

1. **未认证** → 401。
2. **非管理员** → 403。
3. **越范围** → 403/404。
4. **状态不符** → 409 `INVALID_STATE_TRANSITION`。
5. **并发受理**
   a. 触发条件：两名管理员并发受理同一工单。
   b. 系统行为：仅一次成功（乐观更新 `WHERE status='submitted'`，命中 0 行即冲突）。
   c. 用户感知：一方 200，另一方 409。
6. **数据库不可用** → 503。

## 5.10 管理员开始处理（`POST /api/v1/admin/repairs/{ticket_id}/start`）

### 5.10.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/admin/repairs/{ticket_id}/start`，权限"服务管理员"（对齐 `api.md` §5.1）。
   a. 验收条件：当授权管理员对 `accepted` 工单开始处理时 → 状态变为 `processing` 并写事件（对齐 `testing.md` REP-06）。
2. **状态前置**：仅 `accepted` 可转 `processing`；其他状态冲突拒绝。
   a. 验收条件：当对非 `accepted` 工单开始时 → 409，不修改数据。
3. **范围校验**：工单须在管理员授权范围内。
4. **事务原子与事件**：改状态 + 写事件（`old_status=accepted`、`new_status=processing`）同事务提交。
5. **幂等**：对已 `processing` 工单再次开始，返回明确语义，不重复写事件。
6. **禁止项**：同 §5.9。

### 5.10.2 交互流程

```plantuml
@startuml
actor "服务管理员" as A
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(工单/事件)" as DB

A -> AUTH : Bearer + /admin/repairs/{ticket_id}/start
AUTH --> APP : 可信 角色 + 授权范围
APP -> DB : 事务：取工单(校验范围 + 状态 accepted)
alt 合法
    APP -> DB : 更新 processing + 插入事件
    APP --> A : 200 + 最新状态 processing
else 越范围 / 状态不符
    APP --> A : 403/404 或 409
end
@enduml
```

### 5.10.3 异常场景

1. **未认证** → 401。
2. **非管理员** → 403。
3. **越范围** → 403/404。
4. **状态不符** → 409。
5. **并发开始处理** → 一方 200，其余 409。
6. **数据库不可用** → 503。

## 5.11 管理员请求学生确认（`POST /api/v1/admin/repairs/{ticket_id}/request-confirmation`）

### 5.11.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/admin/repairs/{ticket_id}/request-confirmation`，权限"服务管理员"（对齐 `api.md` §5.1）；语义为"标记维修完成并请求学生确认"。
   a. 验收条件：当授权管理员对 `processing` 工单请求确认时 → 状态变为 `pending_confirmation` 并写事件（对齐 `testing.md` REP-07）。
2. **状态前置**：仅 `processing` 可转 `pending_confirmation`；其他状态冲突拒绝。
   a. 验收条件：当对非 `processing` 工单请求确认时 → 409，不修改数据。
3. **范围校验**：工单须在管理员授权范围内。
4. **事务原子与事件**：改状态 + 写事件（`old_status=processing`、`new_status=pending_confirmation`）同事务提交。
5. **不代替学生确认**：请求确认**不等于**完成；`completed` 只能由学生确认产生（`api.md` §5.3）。
   a. 验收条件：当管理员请求确认后 → 状态为 `pending_confirmation`（非 `completed`），`completed` 仍需学生确认。
6. **幂等**：对已 `pending_confirmation` 工单再次请求，返回明确语义，不重复写事件。
7. **禁止项**：禁止管理员一步置为 `completed`；禁止跳过 `processing`。

### 5.11.2 交互流程

```plantuml
@startuml
actor "服务管理员" as A
participant "报修组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(工单/事件)" as DB

A -> AUTH : Bearer + /admin/repairs/{ticket_id}/request-confirmation
AUTH --> APP : 可信 角色 + 授权范围
APP -> DB : 事务：取工单(校验范围 + 状态 processing)
alt 合法
    APP -> DB : 更新 pending_confirmation + 插入事件
    APP --> A : 200 + 最新状态 pending_confirmation
else 越范围 / 状态不符
    APP --> A : 403/404 或 409
end
@enduml
```

### 5.11.3 异常场景

1. **未认证** → 401。
2. **非管理员** → 403。
3. **越范围** → 403/404。
4. **状态不符** → 409。
5. **并发请求确认** → 一方 200，其余 409。
6. **数据库不可用** → 503。

## 5.12 工单状态机与领域纯规则（本轮核心）

### 5.12.1 业务规则

1. **受控状态集合**：工单状态仅允许 `submitted`、`accepted`、`processing`、`pending_confirmation`、`completed`、`rejected`、`cancelled`；禁止自由字符串（对齐 `api.md` §5.3）。
   a. 验收条件：当检查状态取值时 → 均属上述集合；数据库约束与业务枚举双重保证。
2. **允许迁移（本轮）**：仅下列迁移合法（其余一律禁止）：

   | 触发动作 | 触发者 | 原状态 | 新状态 |
   |---|---|---|---|
   | 创建报修 | 学生本人 | `null` | `submitted` |
   | 受理 | 授权管理员 | `submitted` | `accepted` |
   | 开始处理 | 授权管理员 | `accepted` | `processing` |
   | 请求确认 | 授权管理员 | `processing` | `pending_confirmation` |
   | 确认完成 | 工单本人 | `pending_confirmation` | `completed` |

   a. 验收条件：当发起上表任一迁移且前置成立时 → 迁移成功并写事件。
3. **禁止迁移**：其他任意组合必须拒绝，包括但不限于：跳过中间状态（如 `submitted → processing`）、终态再变更（`completed → *`）、学生执行管理员动作、管理员执行学生确认、无人可用的 `rejected`/`cancelled` 迁移（本轮不驱动）。
   a. 验收条件：当发起禁止迁移时 → 409 `INVALID_STATE_TRANSITION`，不修改数据、不写事件（对齐 `testing.md` REP-09）。
4. **事务原子性**：每次迁移必须"改状态 + 写事件"在同一事务内提交；任一步失败即回滚（对齐 `database.md` §5）。
   a. 验收条件：当迁移过程任一步失败时 → 工单状态保持原值且无新增事件。
5. **事件不可变**：工单事件只追加；任何业务路径不得更新/删除既有事件。
   a. 验收条件：当审查事件写入路径时 → 仅存在插入操作。
6. **并发冲突**：迁移必须基于"原状态"做条件更新（乐观控制）；若并发已改变状态，后到者必须冲突失败。
   a. 验收条件：当两请求并发对同一工单做同一迁移时 → 仅一成功，另一返回 409。
7. **幂等策略**：重复提交已完成的同一迁移，返回明确语义（幂等成功或 409），且不得产生额外事件。
   a. 验收条件：当重复同一迁移时 → 事件数不增加。
8. **纯函数约束**：状态迁移合法性与目标状态推导必须是 `domain` 层纯规则（不依赖 HTTP/sqlx），可独立单测（对齐 `development-rules.md` §2.1/§12）。
   a. 验收条件：当编写单元测试时 → 无需数据库即可覆盖允许/禁止迁移矩阵。
9. **禁止项**：禁止提供通用 `PATCH status` 接口；禁止在 Handler 内判定状态迁移；禁止以字符串魔法值散落状态。

### 5.12.2 交互流程

```plantuml
@startuml
participant "报修组件(application)" as APP
participant "领域状态机(domain)" as DOM
participant "PostgreSQL(事务)" as DB

APP -> DOM : 提交（当前状态, 目标动作, 操作者角色/归属）
DOM -> DOM : 判定是否允许迁移（纯规则）
DOM --> APP : 允许 / 拒绝（具名错误）
alt 允许
    APP -> DB : BEGIN
    APP -> DB : 条件更新状态（WHERE 原状态）
    APP -> DB : 插入事件（old/new/operator/remark）
    APP -> DB : COMMIT
else 拒绝 或 条件更新 0 行
    APP -> DB : ROLLBACK（无副作用）
end
@enduml
```

### 5.12.3 异常场景

1. **非法迁移** → 409 `INVALID_STATE_TRANSITION`，无副作用。
2. **并发竞争** → 409，无副作用。
3. **事务中途失败** → 回滚，状态与事件均不变化。
4. **事件写入失败** → 整体回滚（禁止出现"改状态成功但事件缺失"）。
5. **领域规则与 DB 约束不一致** → 视为设计缺陷，须以"领域规则 + 数据库约束"双重保证。

## 5.13 数据隔离与身份安全（对齐既有 auth 模块）

### 5.13.1 业务规则

1. **四件套同构落地**：报修按 `api` → `application` → `domain` → `infrastructure` 分层，结构对齐既有 `auth`/`schedule` 模块。
   a. 验收条件：当审查代码时 → 各层职责符合 §7.1 表格，风格与 auth/schedule 一致。
2. **依赖方向单向**：`api → application → domain`；`infrastructure` 实现端口；`domain` 不依赖 axum/sqlx（对齐 `architecture.md` §4）。
   a. 验收条件：当审查依赖时 → `domain` 不引用 axum/sqlx。
3. **Handler 薄层**：Handler ≤40 行且不含业务计算；状态机与校验在 `domain`/`application`。
   a. 验收条件：当审查 Handler 时 → 仅做参数解析、DTO 校验、服务调用与包络转换。
4. **DTO 转换**：响应必须经 DTO 转换，禁止直接序列化 SQLx 实体（对齐 `api.md` §13.3）。
   a. 验收条件：当审查响应构造时 → 存在显式 DTO 映射。
5. **身份来自认证上下文**：受保护路由经既有 `auth_guard`；Handler 从 `AuthContext` 取可比 `user_id`/角色/范围；禁止请求参数/请求体身份（`api.md` §1.5、`development-rules.md` §10）。
   a. 验收条件：当审查 Handler 时 → 未读取客户端传入的身份/范围字段。
6. **学生本人隔离**：所有学生路径必须以 `creator_id = 当前 user_id` 过滤（复用 `CurrentUser::can_access_self` 语义）。
   a. 验收条件：当学生访问他人工单时 → 拒绝。
7. **管理员范围隔离**：所有管理端路径必须校验工单归属落在授权范围（复用 `CurrentUser::can_manage_scope`）。
   a. 验收条件：当管理员操作未授权范围工单时 → 拒绝。
8. **路由最小改动**：仅在 `router.rs` 受保护分组新增 11 条 `.route(...)`；公开路由与中间件顺序不变。
   a. 验收条件：当审查 `router.rs` 时 → 既有 `health`/`auth`/`schedule` 路由与层顺序未被改动。
9. **状态最小装配**：`state.rs` 仅新增 `repair: Arc<RepairService>`（及其端口/仓储）装配，既有字段语义不变。
   a. 验收条件：当审查 `state.rs` 时 → 既有 `AppState` 字段语义不变，仅新增报修服务。

### 5.13.2 交互流程

```plantuml
@startuml
actor "调用方" as U
participant "api 层(Handler/鉴权)" as API
participant "application 层" as APP
participant "domain 层" as DOM
participant "infrastructure 层" as INF
participant "PostgreSQL" as DB

U -> API : HTTP 请求（Bearer）
API -> API : 参数校验 / 取认证上下文
API -> APP : 调用用例（含 user_id/角色/范围）
APP -> DOM : 状态机判定 / 字段规则
APP -> INF : 通过端口读工单 / 事务写入（改状态 + 写事件）
INF -> DB : 参数绑定 SQL（事务）
DB --> INF : 行数据 / 影响行数
INF --> APP : 领域数据
APP --> API : 用例结果（领域视图）
API --> U : 统一包络（DTO 转换后）
@enduml
```

### 5.13.3 异常场景

1. **身份上下文缺失** → 视为未认证，401 `UNAUTHORIZED`。
2. **端口实现未就绪** → 不启动该用例，如实标注未实现，不返回伪成功。
3. **层间错误传播**：`infrastructure` 具名错误映射为统一 `AppError`（400/401/403/404/409/422/500/503），不泄露内部细节。

## 5.14 错误语义与状态码

### 5.14.1 业务规则

1. **统一包络**：成功与错误均使用**当前**统一包络（成功 `code/message/data/request_id`；错误 `code/error_code/message/data:null/[details]/request_id`），并回显 `request_id`（对齐 `api.md` §1.2/§1.3）。
   a. 验收条件：当调用任一报修端点时 → 响应含 `code`/`message`/`request_id`（错误另含 `error_code`）。
2. **状态码映射（本轮）**：

   | 场景 | HTTP | 业务码（error_code） | 备注 |
   |---|---|---|---|
   | 成功查询/状态迁移 | 200 | — | 统一成功包络 |
   | 创建成功 | 201 | — | `ApiResponse::created` |
   | 未认证（无/无效令牌） | 401 | `UNAUTHORIZED` | 由 `auth_guard` 产出 |
   | 已认证但无权限（学生访问管理端 / 非本人 / 越范围） | 403 | `FORBIDDEN` | 或按不可见策略 404（见 §7） |
   | 资源不存在或不可见 | 404 | `NOT_FOUND`（或 `REPAIR_NOT_FOUND`，见 §7/§7.2） | 不泄露存在性 |
   | 状态冲突 / 非法迁移 / 并发竞争 / 重复提交 | 409 | `INVALID_STATE_TRANSITION` 或 `CONFLICT` | 不修改数据 |
   | 参数/格式错误（必填缺失、非法 status、非法 UUID、非日期） | 400 | `VALIDATION_ERROR` 或 `BAD_REQUEST` | 可含 `details` |
   | 业务规则无法满足（如分类不可用，若采用） | 422 | `BUSINESS_RULE_VIOLATION` | 待 §7 定稿 |
   | 数据库不可用 | 503 | `SERVICE_UNAVAILABLE` | 不 panic |

   a. 验收条件：当触发对应场景时 → 返回对应状态码与业务码（对齐 `api.md` §1.4）。
3. **错误脱敏**：错误体不得含 SQL、堆栈、连接串或内部路径（对齐 `api.md` §1.3）。
   a. 验收条件：当发生错误时 → 响应与日志不含敏感信息。
4. **`details` 使用限制**：仅参数校验错误可携带 `details`（字段级原因）；认证/授权/状态冲突错误不得携带（对齐既有 `AppError::details` 语义）。
   a. 验收条件：当返回 401/403/409 时 → 无 `details`。

### 5.14.2 交互流程

```plantuml
@startuml
actor "调用方" as C
participant "报修组件" as APP

C -> APP : 请求
alt 未认证
    APP --> C : 401 UNAUTHORIZED（统一包络 + request_id）
else 无权限/越权
    APP --> C : 403 FORBIDDEN（或 404，按 §7）
else 资源不存在/不可见
    APP --> C : 404 NOT_FOUND
else 状态冲突
    APP --> C : 409 INVALID_STATE_TRANSITION / CONFLICT
else 参数非法
    APP --> C : 400 VALIDATION_ERROR（含 details）
else 数据库不可用
    APP --> C : 503 SERVICE_UNAVAILABLE
else 通过
    APP --> C : 200/201 + 统一包络
end
@enduml
```

### 5.14.3 异常场景

1. **错误信息泄露内部细节** → 使用统一、不可区分的对外语义。
2. **状态冲突被当作成功** → 必须 409，不得返回 200 冒充成功。
3. **存在性泄露**（越权时提示"工单存在但无权"）→ 使用不可区分语义（403/404 一致口径）。

## 5.15 报修数据模型与迁移（`0004_repair_entities.sql`）

### 5.15.1 业务规则

1. **迁移与编号**：本轮新增且仅新增一个迁移文件 `0004_repair_entities.sql`（序号由后端负责人分配；命名与 `0001`/`0002`/`0003` 风格一致），建立三张表。
   a. 验收条件：当在干净库按序执行时 → `0001`→`0004` 全部成功，无错误。
2. **报修分类表（repair_categories）**：必须表达分类归属学校（可选校区，粒度见 §7）、名称、可用开关（对齐 `database.md` §2）。
   a. 验收条件：当插入分类时 → 名称、归属、`enabled` 可读且可判定"是否可用"。
3. **报修工单表（repair_tickets）**：必须表达工单归属创建者（`creator_id`）、归属学校/校区、所属分类、位置（楼栋/房间/位置补充）、描述、状态（受控取值）、可选分派人（`assignee_id`），以及可选幂等键（见 §7）（对齐 `database.md` §2/§3/§5）。
   a. 验收条件：当插入工单时 → 上述字段可约束并可查询；工单归属为 `creator_id`（`users 1---N repair_tickets`）。
4. **工单事件表（repair_ticket_events）**：必须表达事件归属工单（`ticket_id`）、操作者（`operator_id`）、原状态（`old_status`，创建事件为 `null`）、新状态（`new_status`）、备注（`remark`）与发生时间（对齐 `database.md` §2/§5）。
   a. 验收条件：当插入事件时 → 上述字段可读；事件只追加。
5. **必要约束**：`status` 取值受控（七值之一）；`room`/`description`/`building` 非空；`old_status` 若存在须属受控集合；事件新状态须属受控集合；约束以数据库约束与业务校验双重保证（对齐 `database.md` §4 精神）。
   a. 验收条件：当插入非法状态取值时 → 被拒绝（DB 或业务层）。
6. **外键与隔离**：工单 `creator_id`→`users`、`school_id`→`schools`、`category_id`→`repair_categories`；事件 `ticket_id`→`repair_tickets`、`operator_id`→`users`；分类/工单的学校/校区归属用于范围隔离。
   a. 验收条件：当审查外键时 → 上述引用关系成立，且归属字段可支撑隔离查询。
7. **查询索引**：必须按本轮查询模式建立必要索引（对齐 `database.md` §7）：`repair_tickets(creator_id, status, created_at)`、`repair_tickets(school_id, campus_id, status, created_at)`、`repair_ticket_events(ticket_id, created_at)`；索引实现属设计阶段。
   a. 验收条件：当执行学生/管理员列表与事件查询时 → 查询按预期使用索引（设计阶段验证）。
8. **禁止项**：禁止在迁移中写入种子数据（对齐 `database.md` §9）；禁止改写 `0001`/`0002`/`0003`；禁止创建本轮未使用的空表（如附件表、通知表）。

### 5.15.2 交互流程

```plantuml
@startuml
participant "开发者/运维" as OPS
participant "SQLx 迁移机制" as MIG
participant "PostgreSQL(干净库)" as DB

OPS -> DB : 清空并重建干净库（compose down -v / up -d）
OPS -> MIG : 启动迁移（0001 → 0002 → 0003 → 0004）
MIG -> DB : 依序执行 DDL（分类 → 工单 → 事件）
DB --> MIG : 成功/失败
MIG --> OPS : 结果（成功或记录失败编号与原因）
@enduml
```

### 5.15.3 异常场景

1. **迁移失败**：记录编号与原因，不进入"假装成功"。
2. **约束与业务校验不一致**：属设计缺陷，须以 DB 约束 + 业务校验双重保证。
3. **误改既有迁移**：违反 `database.md` §8，须回退（代码审查不通过）。
4. **建表顺序错误**（先建工单后建分类）：外键引用失败，迁移不通过。

## 5.16 报修模块分层与端口（约束，非实现）

> 本节界定分层的**职责边界**；具体文件名/函数签名/DDL 在 design 阶段定稿。结构对齐既有 `auth`/`schedule` 模块。

**各层职责与约束：**

| 层 | 本轮职责 | 禁止事项 |
|---|---|---|
| `api` | 11 个报修路由的 Handler、HTTP DTO、参数校验、身份上下文提取、状态码与包络转换（复用 `auth_guard`，受保护分组） | 业务计算、状态机判定、直接拼接 SQL |
| `application` | `RepairService` 用例编排：创建/列表/详情/事件/确认完成/管理员受理-开始-请求确认；事务边界；授权/隔离；错误映射 | 依赖 Axum 请求对象、暴露 SQLx 实体 |
| `domain` | 报修实体（分类/工单/事件）、受控状态枚举、允许/禁止迁移纯规则、字段校验规则、端口 trait 定义 | 依赖 HTTP、SQLx 或具体存储实现 |
| `infrastructure` | 报修仓储 SQLx 实现（运行时 API，全参数绑定）：分类查询、工单查询/分页、事务内"条件更新状态 + 插入事件"、事件查询；`db=None`→`Unavailable` | 擅自定义业务规则、绕过事务 |
| `state` | 新增 `repair: Arc<RepairService>` 装配（含端口/仓储） | 改动既有字段语义与构造顺序 |
| `api/router.rs` | 仅在受保护分组新增 11 条路由 | 改动公开路由/既有路由/中间件顺序 |

**端口 trait（概念级，签名在 design 阶段定稿）：**

- 分类仓储：按用户可见范围查询 `enabled` 分类。
- 工单仓储：创建工单（返回编号）；按 `id` 取工单（含归属/范围字段用于隔离）；按 `creator_id`（+状态）分页列表；按 `school_id`/`campus_id`（+筛选）分页列表；**事务内条件更新状态并按影响行数判定冲突**；在事务内插入事件。
- 事件仓储：按 `ticket_id` 升序查询事件；在事务内插入事件。
- **事务边界约束**：状态变更 + 事件写入必须由仓储层在同一事务内完成（沿用既有 `pool.begin()`/`commit()` 范式），`application` 负责编排与错误映射。

**不变量（Invariants）：**

1. Handler 薄层（≤40 行，无业务计算）。
2. 依赖单向：`api → application → domain`；`infrastructure` 实现端口；`domain` 不引用 axum/sqlx。
3. 身份唯一来源：Handler 只从 `AuthContext` 取 `user_id`/角色/范围；禁止请求体/查询参数身份。
4. DTO 隔离：禁止直接序列化 SQLx 实体。
5. 状态受控：状态以受控枚举表达，禁止字符串魔法值散落。
6. 数据库访问运行时 API：禁用 `sqlx::query!` 编译期宏；SQL 全参数绑定。
7. 事务原子：状态变更与事件写入同事务。
8. 最小改动：`router.rs` 不改公开/既有路由与中间件顺序；`state.rs` 不改既有装配语义。
9. 文件规模：普通文件 ≤400 行。

---

# 6. 数据约束

> 本章仅记录领域对象的**逻辑约束**（字段业务含义、取值范围、唯一性、必填性、字段间关系）。**物理表结构、字段类型、索引实现与外键实现属设计阶段**，须遵循 `project/docs/database.md` §7/§8；本章不在此定稿 DDL。
> 三张表均**本轮新增**，与本轮能力一一对应；工单归属**创建者**（不归属班级）。

## 6.1 报修分类（Repair Category）—— 本轮新增对象

1. **标识（id）**：必须唯一。
2. **所属学校（school_id）**：必填，用于学校范围归属（对齐 `database.md` §2）。
3. **所属校区（campus_id）**：可选；分类范围粒度（学校 / 校区）见 §7 待确认。
4. **名称（name）**：必填；用于分类展示；建议同一归属范围内名称唯一。
5. **分类编码（code）**：可选；契约是否提供待确认（§7）。
6. **可用开关（enabled）**：必填，默认可用；仅 `enabled` 分类对外可见（对齐 `database.md` §2）。
7. **排序（sort_order）**：可选；用于分类展示顺序。

## 6.2 报修工单（Repair Ticket）—— 本轮新增对象

1. **标识（id）**：必须唯一（内部 UUID）。
2. **工单编号（ticket_no）**：必填且唯一；对外展示的工单编号；格式待确认（§7）。
3. **归属学校（school_id）**：必填，指向 `schools`；用于管理员范围隔离。
4. **归属校区（campus_id）**：可选，指向 `campuses`；用于校区范围隔离。
5. **创建者（creator_id）**：必填，指向 `users`；学生只能访问本人创建工单（`database.md` §3）。
6. **所属分类（category_id）**：必填，指向 `repair_categories`；须存在、`enabled` 且属可见范围。
7. **楼栋（building）**：必填；校园位置信息（对齐 `api.md` §5.2）。
8. **房间（room）**：必填性待确认（§7）；建议必填。
9. **位置补充（location_detail）**：可选；如"卫生间"等更细位置。
10. **描述（description）**：必填；长度上限待确认（§7）；禁止为空。
11. **状态（status）**：必填，默认 `submitted`；受控七值之一（见 6.4）。
12. **分派人（assignee_id）**：可选，指向 `users`；本轮**不驱动**（分派为 P1）。
13. **幂等键（client_request_id）**：可选；是否本轮引入见 §7；引入时须唯一以支持重复提交去重。
14. **时间（created_at/updated_at）**：必填；用于列表排序与事件时间轴。
15. **位置字段与 `database.md` 差异**：`database.md` §2 记为单一 `location`；`api.md` §5.2 要求 `building`/`room`/`location_detail` 三字段——本组件按 `api.md` 拆分为三字段，属**拟修改契约点**（见 §7.2，本轮不改文档）。

## 6.3 工单事件（Repair Ticket Event）—— 本轮新增对象

1. **标识（id）**：必须唯一。
2. **所属工单（ticket_id）**：必填，指向 `repair_tickets`。
3. **操作者（operator_id）**：必填，指向 `users`（创建者为学生、迁移者为管理员/学生）。
4. **原状态（old_status）**：创建事件为 `null`；其余迁移必填且属受控集合。
5. **新状态（new_status）**：必填且属受控集合。
6. **备注（remark）**：可选；承载操作说明（本轮不强制）。
7. **发生时间（created_at）**：必填；事件按此升序返回。
8. **不可变**：只允许追加，禁止业务路径更新或删除（对齐 `database.md` §1）。
9. **每次状态变更必须对应一条事件**：无事件的状态变更视为非法（对齐 `database.md` §5）。

## 6.4 状态取值（受控枚举，逻辑约束）

1. **允许取值**：`submitted`、`accepted`、`processing`、`pending_confirmation`、`completed`、`rejected`、`cancelled`（对齐 `api.md` §5.3）。
2. **本轮驱动取值**：`submitted` → `accepted` → `processing` → `pending_confirmation` → `completed`。
3. **本轮不驱动取值**：`rejected`、`cancelled`（P1；取值仍受控，DB 层可接受）。
4. **`status` 查询筛选**：仅允许受控取值；非法 → 400。

## 6.5 查询/请求参数（逻辑约束）

| 参数 | 端点 | 类型 | 必填 | 约束 |
|---|---|---|---|---|
| `ticket_id` | `/repairs/{ticket_id}`、`/admin/repairs/{ticket_id}` 及动作端点 | UUID(路径) | 是 | 合法 UUID；非法 → 400（或 404，须一致） |
| `status` | `/repairs`、`/admin/repairs` | string | 否 | 受控状态集合；非法 → 400 |
| `page` | 列表端点 | integer | 否 | 从 1 开始；非法 → 400 |
| `page_size` | 列表端点 | integer | 否 | 默认 20、最大 100 |
| `school_id` | `/admin/repairs` | UUID | 否 | 须在管理员授权范围内 |
| `campus_id` | `/admin/repairs` | UUID | 否 | 须在管理员授权范围内 |
| `category_id` | `/admin/repairs` | UUID | 否 | 合法 UUID |
| `created_from` | `/admin/repairs` | date | 否 | `YYYY-MM-DD`；非法 → 400 |
| `created_to` | `/admin/repairs` | date | 否 | `YYYY-MM-DD`；非法 → 400 |
| 请求体字段 | `POST /repairs` | 见 §6.2 | 是 | `category_id`/`building`/`description` 必填；长度上限待确认 |

> 身份参数（`user_id`/`creator_id`/角色/`school_id`(请求体)）**不在**本表：它们**禁止**作为身份输入（来自认证上下文）。

## 6.6 报修演示数据（约束，非默认交付）

1. **不写种子**：迁移中禁止写入分类/工单/事件种子数据（对齐 `database.md` §9）。
2. **演示数据独立**：真实数据库验证所需的演示分类/工单数据须使用**独立脚本或 fixture**并标注 demo；是否扩展 `seed_demo` 见 §7。
3. **不写真实隐私**：禁止写入真实学生个人信息或真实报修位置（对齐 `database.md` §9）。
4. **可重复装载**：种子/fixture 须可重复执行且不污染正式数据。
5. **管理员范围用例数据**：`demo_service_admin`（`global` 范围）不足以验证"跨范围拒绝"，需自建 school 范围管理员 fixture（见 §7 缺失输入）。

---

# 7. 本轮待确认的决策点、缺失输入与拟修改契约点

> 下列事项保持"待确认"，**禁止擅自定稿**。缺失时采用"对齐契约 + 安全默认 + 如实标注"策略。

## 7.1 待确认决策点与缺失输入

| 编号 | 事项 | 状态 | 对本轮的影响 | 建议默认（待确认） |
|---|---|---|---|---|
| **新增-R1** | 特性分支基线（仓库无 `develop`） | **待确认** | 决定开发分支 | **沿用 B4-S1 用户裁定"直接在主分支开发"**（`main`）；如需 `feature/repair` 由用户明确 |
| **新增-R2** | `ticket_no` 格式 | **缺失输入** | 决定创建响应的编号形态与唯一性 | 建议 `REP-YYYYMMDD-XXXX`（日期+序号），DB 唯一；或 UUID 短码；须与前端一致 |
| **新增-R3** | 是否引入 `client_request_id` 幂等键 | **缺失输入** | 决定 `POST /repairs` 请求字段、工单列与唯一约束、`testing.md` REP-10 实现方式 | 建议**引入**（对齐 `api.md` §13.7 与 §7.2 中 `assistant/chat` 的 `client_request_id` 用法）；未引入时以"短时间窗口重复内容去重"或 409 处理 |
| **新增-R4** | 越权口径（403 vs 404） | **缺失输入** | 决定学生访问他人工单、管理员越范围、学生访问管理端的错误码 | 建议**已认证但无权 → 403 `FORBIDDEN`**；对"不存在/不可见"资源 → 404；须在列表/详情/事件/动作间**保持一致**（`api.md` §1.4：404=不存在或不可见，403=已登录但无权限） |
| **新增-R5** | 学生访问管理端端点口径 | **缺失输入** | 决定 AUTH-04 用例断言 | 建议 403 `FORBIDDEN`（角色不符），与 R4 一致 |
| **新增-R6** | `attachment_ids` 是否在创建请求中预留 | **缺失输入** | 决定请求 DTO 字段与是否校验 | 建议本轮**保留字段但忽略/报 400 说明暂不支持**（不落库）；附件能力延后；不得错误接受为"已存储" |
| **新增-R7** | 分类范围粒度（学校 / 校区） | **缺失输入** | 决定分类表归属字段与可见性判定 | 建议**以学校为主**（`school_id` 必填，`campus_id` 可选）；因 `CurrentUser.campus_id` 当前恒为 `None`，校区粒度暂不可判定 |
| **新增-R8** | 分类 / 详情 / 事件 / 创建四类响应字段（`api.md` §5 缺示例） | **契约缺失** | 决定四个端点的输出字段 | 按下表最小实现，须与前端/契约对齐后再定稿：<br>· 分类：`{ id, name, code?, sort_order? }`<br>· 创建：`{ id, ticket_no, status, category_id, building, room, created_at }`<br>· 详情：`{ id, ticket_no, status, category, school_id, campus_id, creator_id, building, room, location_detail, description, assignee_id?, created_at, updated_at }`<br>· 事件：`{ items:[{ id, operator_id, old_status, new_status, remark, created_at }] }` |
| **新增-R9** | 列表外层结构（`items/page/page_size/total`）是否用于学生/管理员工单列表 | **契约一致**（`api.md` §1.2 列表数据） | 决定列表响应结构 | 直接采用 `api.md` §1.2 列表外层结构 |
| **新增-R10** | `room` 必填性 与 各字段长度上限 | **缺失输入** | 决定 400 触发点 | 建议 `building`/`description` 必填，`room` 必填；`description` ≤ 2000 字符、`building`/`room`/`location_detail` ≤ 200 字符（待用户确认） |
| **新增-R11** | 是否扩展 `seed_demo` 提供报修演示数据 | **缺失输入** | 影响真实库端到端验证的便利性 | 建议**新增独立 fixture/扩展 `seed_demo`**：demo 分类（如 `REPAIR_CAT_WATER`）与可选 demo 工单；明确标注 demo，可重复装载 |
| **新增-R12** | 404 领域码：`NOT_FOUND` vs `REPAIR_NOT_FOUND` | **契约示例已用 `REPAIR_NOT_FOUND`，但 `ErrorCode` 未定义** | 决定 404 的 `error_code` 字符串 | 建议登记 **`REPAIR_NOT_FOUND`** 领域细分码（见 §7.2），并保持 403/404 口径一致 |
| **新增-R13** | 状态冲突码：`INVALID_STATE_TRANSITION` vs `CONFLICT` | **`ErrorCode` 已含两者** | 决定 409 的 `error_code` | 建议**非法迁移用 `INVALID_STATE_TRANSITION`**；重复提交/通用冲突用 `CONFLICT` |
| **新增-R14** | 幂等/重复提交的响应语义（幂等 200 vs 409） | **缺失输入** | 决定 REP-10 断言与前端处理 | 建议：重复**创建**返回已有工单（200/201 或 409，须一致）；重复**状态迁移**返回 409（已变更）或幂等 200（须一致） |
| **新增-R15** | 管理员列表传入越范围 `school_id` 的语义（403 vs 空结果） | **缺失输入** | 决定 AUTH-06 断言 | 建议 403 `FORBIDDEN`（显式越权），或返回空（隐式过滤）；须一致 |
| **新增-R16** | `created_from`/`created_to` 的时区口径 | **缺失输入** | 决定日期边界过滤 | 建议按 UTC 日期或学校时区（`schools.timezone`，默认 `Asia/Shanghai`）过滤；须一致并说明 |
| **新增-R17** | 是否新增报修领域细分码（`REPAIR_*`） | **缺失输入** | 决定 `ErrorCode` 扩展 | 建议至少登记 `REPAIR_NOT_FOUND`（见 §7.2）；其余按需 |
| **D11** | 实际后勤工单对接 | **BLOCKED** | 本轮不涉及 | 保持 BLOCKED；本轮以可运行原型为准，不声称已对接 |
| **D03** | 单校/双校数据范围 | OPEN | 影响学校范围隔离测试 | 默认严格隔离；fixture 覆盖多学校以验证隔离 |
| **0004 编号** | migration 序号与文件名 | 需求为 `0004_repair_entities.sql`（**编号由后端负责人分配**） | 决定新增迁移命名 | `0004_repair_entities.sql` |

**缺失输入清单（需用户提供）：** ①特性分支基线（沿用/变更）；②`ticket_no` 格式；③是否引入 `client_request_id` 幂等键；④越权 403/404 口径（含学生访问管理端、管理员越范围）；⑤`attachment_ids` 是否在创建请求中预留；⑥分类范围粒度（学校 / 校区）；⑦四个端点（分类/创建/详情/事件）的响应字段；⑧`room` 必填性与各字段长度上限；⑨是否扩展 `seed_demo`（或独立 fixture）提供报修演示数据；⑩`created_from`/`created_to` 时区口径。

## 7.2 拟修改的契约点（待评审，本轮不改文档）

> 以下为**实现与当前契约之间需要对齐**的点。本轮**不修改** `project/docs/` 任何契约文档；此处仅列出拟改点并提请评审（对齐 `spec` §1.4 禁止项 10、`development-rules.md` §13）。若评审通过，应由契约维护人单独更新文档后再落地实现。

| 编号 | 契约文件 | 拟改点 | 现状 | 建议 | 是否需要本轮先落地 |
|---|---|---|---|---|---|
| **C-R1** | `api.md` §1.3 / §1.4 | 错误示例已使用 `"error_code": "REPAIR_NOT_FOUND"`，但 §1.4 领域细分码表**未登记** `REPAIR_NOT_FOUND`；且 `src/error.rs` 的 `ErrorCode` **无该变体** | 示例与登记表不一致，代码无法产出该码 | 在 `api.md` §1.4 登记 `REPAIR_NOT_FOUND`（404）；实现前在 `ErrorCode` 增补变体（或在评审前统一改用通用 `NOT_FOUND`） | **是**（否则 404 无法与示例一致） |
| **C-R2** | `api.md` §5.2 | 创建成功响应**仅有文字**"返回 201 Created 和工单编号"，**无响应示例**与编号字段名 | 字段名（`ticket_no`?`ticket_id`?）未定 | 补充 201 响应示例与工单编号字段名（建议 `ticket_no`）；与 §5.1 的 `{ticket_id}` 路径参数命名协调 | 否（可先按 §7.1-R8 最小实现） |
| **C-R3** | `api.md` §5 | `GET /repair-categories` **无响应示例**（字段名/结构） | 分类响应字段未定 | 补充分类响应示例（建议 `{ id, name, code?, sort_order? }`） | 否（先按 §7.1-R8） |
| **C-R4** | `api.md` §5 | `GET /repairs/{ticket_id}`（详情）**无响应示例** | 详情字段未定 | 补充详情响应示例（语义与 §7.1-R8 一致） | 否 |
| **C-R5** | `api.md` §5 | `GET /repairs/{ticket_id}/events`（事件）**无响应示例** | 事件字段未定 | 补充事件响应示例（建议列表外层结构 + `items[]`） | 否 |
| **C-R6** | `api.md` §5.2 / §13.7 | 报修创建未明确**幂等键**（`client_request_id` 仅出现在 §7.2 聊天与 §7.3 待确认动作）；§13.7 仅原则性要求"写操作处理重复提交" | 幂等键名与语义未在报修契约登记 | 明确报修创建是否使用 `client_request_id` 及重复提交响应语义 | 否（按 §7.1-R3） |
| **C-R7** | `api.md` §5.4 | 管理员筛选参数已列出，但**越权口径**（传未授权 `school_id` 时 403 还是空结果）未明确 | 断言口径未定 | 明确口径（建议 403）；与 §1.4 一致 | 否（按 §7.1-R15） |
| **C-R8** | `database.md` §2 | 工单位置记为单一 `location` 字段；`api.md` §5.2 要求 `building`/`room`/`location_detail` 三字段 | 两文档不一致 | 更新 `database.md` 为三字段（或说明映射关系） | 否（实现按 `api.md` 三字段） |
| **C-R9** | `database.md` §2 / §7 | 报修分类/工单新增了 `campus_id`/`code`/`sort_order`/`client_request_id` 等字段（§7 索引未列 `client_request_id` 唯一约束） | 逻辑模型未含新字段 | 若确需新增字段，同步 `database.md` §2 与 §7 | 否（按 §7.1-R6/R7/R11） |
| **C-R10** | `api.md` §5.3 | "建议初赛状态转换"图含 `rejected`/`cancelled` 分支；本轮仅驱动 5 状态 | 实现面小于图 | 说明本轮仅覆盖主链 5 状态，P1 状态后置（无需改图，仅标注阶段范围） | 否 |
| **C-R11** | `api.md` §1.4 | 409 使用 `CONFLICT`/`INVALID_STATE_TRANSITION` 两码；报修场景未明确各用何处 | 映射未定 | 建议登记"非法状态迁移 → `INVALID_STATE_TRANSITION`；重复提交/通用冲突 → `CONFLICT`" | 否（按 §7.1-R13） |

> **提请方式：** 以上改点应作为独立评审项提交契约维护人（项目负责人/后端）；未评审通过前，实现侧按"最小一致 + §7.1 建议默认 + 如实标注"处理，**不得**单方面改变既有字段语义。

---

# 8. 本轮实施顺序与阶段验收判据

> 下列顺序为**交付顺序与验收判据**（需求层面可验证目标），具体任务分解由 design/tasks 阶段产出。

| 阶段 | 目标 | 主要产出 | 验收判据（可执行） | 风险点 |
|---|---|---|---|---|
| S1 | 分支与工作区 | 按 §7.1-R1 确认基线分支（建议沿用"主分支开发"） | `git status` 干净；分支基线已确认（**未确认则停下来报告**，不自行决定） | 基线分支未定 |
| S2 | 报修数据迁移（BE11 报修部分） | `migrations/0004_repair_entities.sql`（三张表 + 约束 + 必要索引 + 外键） | 干净库按序执行 `0001`→`0004` 成功；约束/外键/索引符合 §6；**无种子数据**；建表顺序正确（分类→工单→事件） | 误改既有迁移；外键/约束缺失 |
| S3 | 领域状态机纯规则 | `domain/repair.rs`（状态枚举 + 允许/禁止迁移 + 字段规则 + 端口定义） | 单测覆盖允许迁移矩阵、禁止迁移（跳级/终态回退/越权动作）、`ticket_id` 非法格式 | 状态矩阵遗漏；`domain` 误依赖 sqlx |
| S4 | 仓储与端口（含事务） | `infrastructure/repair_repo.rs` + `domain/ports.rs` 追加端口 | SQL 全参数绑定；`db=None`→`Unavailable`；事务内"条件更新状态 + 插入事件"按影响行数判定冲突 | 事务未包裹；非参数绑定 |
| S5 | 应用服务 | `application/repair.rs`（`RepairService`） | 用例编排；本人/范围隔离；错误映射（409/403/404/422/503）；不暴露 SQLx 实体 | 业务逻辑下沉到 Handler |
| S6 | API 与路由 | `api/repair.rs` + `router.rs`（受保护分组新增 11 条路由） | Handler ≤40 行且无业务状态机计算；路径/方法/权限/参数与 `api.md` §5 一致；既有路由与中间件顺序不变 | 误改公开路由/中间件顺序 |
| S7 | 状态装配 | `state.rs`（仅新增 `repair` 字段与端口/仓储装配） | 既有 `auth`/`schedule`/`captcha` 装配语义不变 | 过度改动 `state.rs` |
| S8 | API 测试（无库降级） | `tests/repair_api.rs` | 401（无令牌全部端点）、400（非法 `status`/非法 UUID/缺必填）、403/404（越权口径按 §7.1-R4）、503（数据库不可用）、既有 `health` 回归 | 伪报通过 |
| S9 | 真实数据库验证 | `#[ignore]` 用例 + fixture + 干净库迁移 | 对运行中 `campuslife-db` **实执行一次**并记录结果；覆盖 REP-01…REP-10（按 §7 口径可执行项）；`compose down -v` 后 `up -d`，`0001`→`0004` 成功、`/api/v1/health` 200、无回归 | 仅声称"应该能过"（**严禁**） |
| S10 | 质量门槛与交付汇报 | fmt/check/test 通过；文件清单/命令输出/契约逐条对照/diff 自检 | `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked` 全通过；`git diff --stat` 无越界改动 | 越界改动 |

**通用回滚原则：** 迁移 `0004` 与报修代码相对独立于既有 auth/schedule/health 能力；不得以改动既有路由/中间件/迁移换取"整合整齐"。**只能前进的关键点**：一旦 `0004` 在共享环境执行，不得改写（修正须新迁移）。

## 8.1 已知风险与应对

| 风险 | 影响 | 应对 |
|---|---|---|
| 基线分支未确认 | 无法确定开发分支 | **停下来报告**（按 §7.1-R1） |
| 契约字段缺失（分类/创建/详情/事件） | 前后端字段不一致 | 按 §7.1-R8 最小实现并列入 §7.2 提请；改契约前先评审 |
| 越权口径未定（403 vs 404） | 断言口径不一致 | 建议 403；在列表/详情/事件/动作间保持一致（§7.1-R4/R5） |
| 幂等键未定 | REP-10 无法确定断言 | 建议引入 `client_request_id`（§7.1-R3/R14） |
| 事务未包裹状态变更与事件 | 数据不一致/审计缺失 | 复用既有 `begin/commit` 范式；以 REP-05/REP-09 覆盖 |
| 并发竞争 | 重复受理/重复确认 | 条件更新 + 影响行数判定 409（§5.12） |
| 越权/伪造身份 | 数据泄露 | 身份仅来自认证上下文；覆盖 AUTH-05/REP-04/REP-03 |
| 迁移误改既有文件 | 干净库迁移失败 | 仅新增 `0004`；干净库按序验证 |
| 管理员范围用例缺数据 | 无法验证跨范围拒绝 | 自建 school 范围管理员 fixture（§6.6、§7.1-R11） |
| 伪报真实数据库结果 | 验收失真 | 如实记录；未执行标"阻塞/未执行" |

---

# 9. 测试与验证策略

> 对齐 `testing.md` §1：**未执行、被环境阻塞或仅降级（无库）的验证须分别标注，不得报告为真实通过。**
> 本节将验收项分为【可执行】（本轮即可实测）与【阻塞/待确认】（依赖 §7 决策或外部条件，明确标注）。

## 9.1 编译与格式门槛（Rust，对齐 `development-rules.md` §14、`task-board.md` §8.4）【可执行】

1. `cargo fmt --all --check` 应当通过。
2. `cargo check --locked` 应当通过。
3. `cargo test --locked` 应当通过。

## 9.2 单元测试（状态机与领域纯规则，无数据库）【可执行】

1. **受控状态集合**：仅接受七个受控取值；非法字符串被拒绝（对齐 §6.4）。
2. **允许迁移矩阵**：`null→submitted`（创建）、`submitted→accepted`、`accepted→processing`、`processing→pending_confirmation`、`pending_confirmation→completed` 全部通过。
3. **禁止迁移矩阵**：跳过中间状态（`submitted→processing` 等）、终态再变更（`completed→*`）、角色不符（学生执行管理员动作 / 管理员执行确认完成）全部拒绝，返回具名错误。
4. **字段校验规则**：`building`/`description`/`category_id` 必填；长度上限（按 §7.1-R10 默认）生效。
5. **`ticket_id` 格式**：非法 UUID 判定为参数错误（对齐 `testing.md`）。
6. **纯函数约束**：无需数据库即可运行（`domain` 不依赖 sqlx）。

## 9.3 无库降级 API 测试（照 `tests/schedule_api.rs` 的 `test_state` 死端口模式）【可执行】

> `test_state()` 的 `DATABASE_URL` 指向本机未监听端口（如 `127.0.0.1:59999`），验证受控错误路径，**不代表真实数据库连通**。

1. **未登录 401**：11 个端点无令牌 → 401 `UNAUTHORIZED`（含统一包络 + `request_id`）。
2. **参数错误 400**：非法 `status`、非法 `ticket_id`（非 UUID）、`created_from` 非日期、缺必填字段 → 400 `VALIDATION_ERROR`（含 `details`）。
3. **越权 403/404**：按 §7.1-R4 口径，覆盖"学生访问管理端端点"（403）与"访问不存在工单"（404/403）——断言以最终口径为准【口径待确认】。
4. **数据库不可用 503**：携带形态合法令牌访问 11 个端点 → 503 `SERVICE_UNAVAILABLE`，不 panic。
5. **回归**：既有 `/health`、`/auth/login`、课表端点行为不变。
6. **`PATCH status` 不存在**：不存在通用改状态接口（显式断言路由未注册，返回统一 404）【可执行】。

## 9.4 真实数据库验证项（`#[ignore]`，须对运行中 `campuslife-db` 实执行）

> 下列项以 `#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]` 标注，交付前**必须**对着正在运行的 `campuslife-db` 容器**实际执行一次**（`DATABASE_URL` 经环境变量传入），并把真实执行结果写进汇报（**不得只声称"应该能过"**）。用例需自建 fixture（含 school 范围管理员）并在结束时清理（沿用 `schedule_api.rs` 范式）。

| ID | 场景 | 预期（判据） | 状态 |
|---|---|---|---|
| REP-01 | 学生提交有效报修 | 201 + 工单编号；状态 `submitted`；事件表存在创建事件 | 【可执行】 |
| REP-02 | 必填位置缺失 | 400 `VALIDATION_ERROR`（`details` 含字段） | 【可执行】 |
| REP-03 | 学生查看本人列表 | 仅返回本人工单（不带他人工单） | 【可执行】 |
| REP-04 | 学生访问他人工单 | 拒绝（403/404，按 §7.1-R4） | 【口径待确认】 |
| REP-05 | 管理员受理 | 状态 `submitted→accepted`；新增事件（old/new/operator） | 【可执行】 |
| REP-06 | 管理员开始处理 | 状态 `accepted→processing`；新增事件 | 【可执行】 |
| REP-07 | 请求学生确认 | 状态 `processing→pending_confirmation`；新增事件 | 【可执行】 |
| REP-08 | 学生确认完成 | 状态 `pending_confirmation→completed`；新增事件 | 【可执行】 |
| REP-09 | 非法状态跳转 | 409 `INVALID_STATE_TRANSITION`；**状态与事件均不变** | 【可执行】 |
| REP-10 | 重复创建请求 | 幂等（返回已有工单）或明确 409；**不产生重复工单** | 【幂等键待确认】 |

补充真实库验证项【可执行】：

1. **分类隔离**：仅返回范围内的 `enabled` 分类（对齐 §5.1）。
2. **管理员范围隔离**：school 范围管理员不返回/不操作越范围工单（对齐 `testing.md` AUTH-06）【可执行，需自建 fixture】。
3. **事件不可变与升序**：多次迁移后事件集合单调增加、按 `created_at` 升序。
4. **事务原子性**：构造事件写入失败场景（或断言实现路径），确认状态未前进、无残留事件【可执行】。

## 9.5 干净库迁移验证【可执行】

1. `docker compose -f deploy/compose.yaml down -v` 后重新 `up -d`；
   a. 验收条件：当重建干净库时 → 容器健康。
2. `0001`→`0004` 依序执行成功；
   a. 验收条件：当执行迁移时 → 全部成功，无错误；三张表、外键、约束、索引均建立。
3. `GET /api/v1/health` 探活 200，既有功能无回归。

## 9.6 验收判据（本轮可交付的最低标准）

1. 迁移 `0004_repair_entities.sql`、报修四件套、`router.rs`/`state.rs` 最小改动、`tests/repair_api.rs` **均已产出**。
2. `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked` 全部通过。
3. 11 个端点行为与 `api.md` §5 逐字段一致（缺失示例字段按 §7.1-R8 实现并列入 §7.2 提请）。
4. 状态机：允许迁移成功且写事件；禁止迁移返回 409 且无副作用（对齐 REP-05…REP-09）。
5. 隔离：学生仅本人、管理员仅授权范围（对齐 REP-03/REP-04 与 AUTH-04/AUTH-06）。
6. 错误语义：401/403/404/409/400/503 与 §5.14 映射一致，错误体脱敏。
7. `#[ignore]` 真实数据库用例对运行中 `campuslife-db` 实执行一次并记录真实结果（区分可执行/口径待确认项）。
8. 干净库迁移验证通过、health 200、无回归。
9. 代码规模守则：Handler ≤40 行且不含业务计算；普通文件 ≤400 行；SQL 全参数绑定；注释解释"为什么"。

## 9.7 验收声明规则

1. 区分"单元测试通过""无库降级 API 测试通过""真实数据库验证通过""干净库迁移验证通过"四类结论，分别标注。
2. 未执行或被阻塞项不得使用"已验证/已通过"等表述。
3. 本轮不产生任何超出 B5-S1 范围（三张表 + 11 个受保护端点 + 状态机）的"业务功能已完成"声明；附件、取消/退回/分派/重开、Agent、首页聚合、前端均**未实现**。
4. 依赖未定稿决策的断言（越权口径、幂等键、响应字段）须标注"口径待确认"，不得默认按某一方案宣称已通过。

## 9.8 阻塞项与外部依赖

1. **D11（实际后勤工单对接）：BLOCKED** —— 本轮不涉及；不得声称已对接真实后勤系统。
2. **越权口径 / 幂等键 / 响应字段 / 分类粒度** 等属 §7 待确认项，相关断言在定稿前标注"口径待确认"。
3. **附件能力**：本轮不做，REP 中不涉及附件校验；`attachment_ids` 语义见 §7.1-R6。

---

# 10. 补充说明与变更记录

> 本规格以 `project/docs/` 当前文档与 `project/backend` 当前代码为契约基线；若实现与契约不一致，须**先更新契约并评审**，再调整实现（对齐 `development-rules.md` §13）。本轮仅产出需求规格 `spec.md`，**不产出** design.md/tasks.md，**不修改** `project/` 下任何代码或 `project/docs/` 契约文档。

**与上一阶段 `schedule_query` 规格的显式差异（以当前仓库为准）：**

1. 统一成功包络**已变更**：当前为 `{ code(HTTP 整数), message, data, request_id }`（**无 `success`**）；错误包络为 `{ code, error_code, message, data:null, [details], request_id }`。早期 `schedule_query` 规格中的 `success/code` 描述**已过时**，本规格一律以当前 `api.md` §1.2/§1.3 与 `src/error.rs` 为准。
2. `request_id` 服务端生成带 `req_` 前缀；客户端 `x-request-id` 合法则原样沿用并回显响应头。
3. `ErrorCode` 已含 `Conflict`/`InvalidStateTransition`（409）与 `Coded{code,message}` 变体；报修领域细分码（`REPAIR_NOT_FOUND` 等）**尚未定义**，见 §7.2-C-R1。
4. 当前仓库**无报修代码**（迁移/四件套/测试均为本轮新增）；当前在 `main` 分支，**不存在 `develop`**。
5. 既有 schedule 模块已提供同构分层与测试范式，本轮按同构落地。

| 版本 | 日期 | 说明 |
|---|---|---|
| V1.0 | 2026-11-01 | 重建"校园报修业务第一批（报修分类 / 工单 / 状态机）"需求规格（B5-S1，对应 BE22 + BE23 + BE24 + BE25 + BE26-P0）：界定本轮范围（`0004` 三张表 + 11 个受保护端点 + 状态机领域纯规则 + 分层落地）与不做清单（附件/取消/退回/分派/重开/Agent/首页聚合/BE19/BE20/B6/B7/前端）；定义三张表与隔离规则的逻辑约束、11 个端点的字段级契约（对齐当前 `api.md` §5）、状态机允许/禁止迁移与事务原子性/幂等/并发 409、分层与端口、错误语义与状态码、测试策略（单元 + 无库降级 + `#[ignore]` REP-01…REP-10 + 干净库迁移）、实施顺序与验收判据；并列出待确认决策点/缺失输入（§7.1）与拟修改契约点（§7.2，待评审、本轮不改文档）。以当前代码与当前 `api.md` 为准（包络已从 `success/code` 变更为 `code/error_code`，`request_id` 带 `req_` 前缀，仓库无报修代码、无 `develop` 分支）。 |