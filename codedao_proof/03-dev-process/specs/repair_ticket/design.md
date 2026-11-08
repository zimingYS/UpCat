# CampusLife 校园报修业务第一批（repair_ticket）实现方案设计

> **特性标识：** repair_ticket
> **任务编号：** B5-S1（对应 `project/docs/task-board.md` 的 BE22 + BE23 + BE24 + BE25 + BE26 之 P0 部分；含 BE11 的报修部分）
> **文档类型：** 技术设计（Design，"怎么做"；架构、接口、数据模型与业务规则，不含逐行实现）
> **需求基线：** `.codeartsdoer/specs/repair_ticket/spec.md`（V1.0，1451 行，已核实存在）
> **契约基线（以当前仓库为准）：** `project/docs/api.md`（§1.1/§1.2/§1.3/§1.4/§1.5、§3.2、§3.3、§5.1–§5.5、§13、§14）、`project/docs/database.md`（§1/§2/§3/§5/§7/§8/§9）、`project/docs/architecture.md`（§4/§5.4/§7）、`project/docs/development-rules.md`（§2.1/§3/§5/§6/§8/§9/§10/§12/§14）、`project/docs/task-board.md`（B5、§2.2、§8.3/§8.4、§9.1 步骤 7–10、§9.2）、`project/docs/testing.md`（§1/§2/§3.3 REP-01…REP-10/§6/§7）、`project/docs/open-decisions.md`（D03/D11）
> **存量代码基线（实测，2026-11-01）：** `backend_foundation`（B1 + 迁移机制 + `0001_core_entities.sql`）、`auth_and_permission`（`auth_guard`/`AuthContext`/`CurrentUser` + `0002_auth_sessions.sql` + 验证码）、`schedule_query`（`0003_schedule_entities.sql` + 课表三端点 + 领域纯计算 + 测试范式，已合入 `main`）、`infra_hardening`（`request_id` 的 `req_` 前缀 + `seed_demo` 独立 bin + 容器 restart 策略）、`docker_configuration`（沙箱与全栈编排）
> **本轮结论（V1.0）：** 新增迁移 `0004_repair_entities.sql`（报修分类 / 工单 / 工单事件三张表，无种子数据），按既有分层（`api` → `application` → `domain`，`infrastructure` 实现端口；`state` 装配；`api/router.rs` 复用既有 `auth_guard`）实现**11 个受保护端点**与**工单状态机领域纯规则**；用户身份一律取自认证上下文，状态变更一律在事务内"改状态 + 写事件"。
> **约束：** 本文只做设计，**不修改任何代码或 `project/docs/` 契约文档**；分支基线、`ticket_no` 格式、幂等键、越权口径、响应字段等未决项一律保持"待确认"，**不擅自定稿**；如确需改契约，仅在 §2.5.3 列出拟改点并提请评审。

---

# 一、需求与存量功能关系分析

本章以 `project/backend` 的**真实代码现状**（非 spec 描述）为准，逐条比对需求与存量实现的匹配程度，作为增量设计的基础。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 判定依据：功能语义与存量代码**完全或高度**重合，无需改造或仅需接入即可复用。匹配度四档：100%（直接可用）/ 75%（主体可用，需小幅修正）/ 50%（机制在、语义待补）/ 25%（仅骨架）。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 统一成功响应包络（`code(HTTP整数)/message/data/request_id`，**无 `success`**） | `ApiResponse<T>` + `ApiResponse::ok` / `created` | `src/error.rs:123-155` | 100% |
| 统一错误响应包络（`code/error_code/message/data:null/[details]/request_id`） | `ApiErrorBody` + `impl IntoResponse for ApiError` | `src/error.rs:158-167,332-345` | 100% |
| `request_id` 生成（`req_` 前缀）/沿用/响应头回显 | `RequestId::generate/parse_or_generate/is_valid` + `request_id` 中间件 | `src/error.rs:92-120`、`src/api/middleware.rs:12-25` | 100% |
| 通用业务码枚举（400/401/403/404/409/422/429/500/503 等） | `ErrorCode` 通用变体（含 `Conflict`/`InvalidStateTransition`/`BusinessRuleViolation`） | `src/error.rs:17-40,42-66,69-89` | 100% |
| 领域细分码机制（可携带任意码、HTTP 码由码推导） | 领域变体 + `AppError::Coded{code,message}` + `AppError::coded` | `src/error.rs:34-40,199-204,258-263` | 100%（**但无 `REPAIR_*` 变体**，见 1.1.2） |
| 受保护路由分组 + 鉴权中间件 | `protected` 子 Router + `route_layer(from_fn_with_state(auth_guard))` | `src/api/router.rs:25-31` | 100% |
| 前置参数校验中间件范式（非法参数在鉴权前 400） | `validate_schedule_query` + `validate_query` | `src/api/schedule.rs:127-165` | 100%（可同构复刻） |
| 可信认证上下文注入与提取 | `auth_guard` → `AuthContext{user,profile}`；`AuthContext: FromRequestParts`（缺失即 401） | `src/api/auth_middleware.rs:17-45,48-78` | 100% |
| 身份/范围判定能力 | `CurrentUser::is_admin/can_access_self/can_manage_scope` + `Scope::covers` | `src/domain/user.rs:76-100,49-58` | 100% |
| 惰性连接池（DB 不可用仍可启动） | `create_lazy_pool` | `src/infrastructure/database.rs:11-17` | 100% |
| 迁移机制（唯一来源、启动执行、干净库可重复） | `run_migrations`（`sqlx::migrate!("./migrations")`）+ `main.rs` 调用 | `src/infrastructure/database.rs:22-24`、`src/main.rs:26-35` | 100% |
| 运行时 SQLx 仓储 + 连接层错误映射（`db=None`/Io → Unavailable） | `pool_or_unavailable` + `map_db_error` | `src/infrastructure/schedule_repo.rs:16-28`、`src/infrastructure/auth_repo.rs:14-26` | 100% |
| **事务范式**（`pool.begin()` + 多语句 + `commit()`） | `SqlxAccountRepo::create` | `src/infrastructure/auth_repo.rs:80-112` | 100%（报修"改状态+写事件"可复用同范式） |
| 端口 trait + 仓储错误类型 | `#[async_trait]` 端口 + `RepoError{Unavailable,Conflict,Database}` + `RepoResult` | `src/domain/ports.rs:51-60,62-107` | 100% |
| 仓储错误 → `AppError` 映射（`Unavailable`→503） | `map_repo_error` | `src/application/schedule.rs:246-256`、`src/application/auth.rs` | 75%（缺 409 冲突分支，见 1.1.2） |
| 唯一约束冲突识别（SQLSTATE 23505 → Conflict） | `is_unique_violation` | `src/infrastructure/auth_repo.rs:28-31` | 100% |
| 学校/校区/用户/角色/学生资料表 | `0001_core_entities.sql` | `migrations/0001_core_entities.sql:6-59` | 100% |
| 服务端会话表 | `0002_auth_sessions.sql` | `migrations/0002_auth_sessions.sql:5-16` | 100% |
| 应用共享状态装配 | `AppState{config,db,auth,schedule,captcha}` + `AppState::new/with_captcha_issuer` | `src/state.rs:26-88` | 100% |
| 无库降级 HTTP 集成测试范式（死端口 + `TcpListener::bind("127.0.0.1:0")` + `axum::serve` + `reqwest`） | `test_state()` / `spawn_server()` | `tests/schedule_api.rs:21-47` | 100% |
| 真实数据库用例标注范式（`#[ignore]` + `purge_fixtures` 自清理 + 自建 fixture） | `schedule_contract_isolation_and_section_errors_with_real_database` | `tests/schedule_api.rs:170-198,338-365,386-518` | 100% |
| 演示种子（幂等 upsert；`demo_student`/`demo_service_admin`/`demo_knowledge_admin`） | `seed_demo` 独立 bin | `src/bin/seed_demo.rs:33-146` | 75%（**无报修分类/工单**；`demo_service_admin` 为 `global`，见 1.1.2） |
| 契约端点清单（11 个报修端点 + P1 清单） | `api.md` §5.1 | `project/docs/api.md:441-459` | 100%（仅文字清单，**字段示例缺失**，见 1.1.2 / 1.2.8） |

**结论：** 报修第一批所需的**横切底座（包络 / `error_code` / `request_id` / 路由与鉴权 / 身份范围判定 / 连接池与迁移 / 仓储与端口 / 事务范式 / 测试范式）已全部就绪**，`0001` 提供学校/校区/用户/角色/学生资料归属，`0002` 提供会话与鉴权链路，`0003` 提供同构分层与测试范本。本轮**无需重构底座**，主要是**新增 `0004` 三张表 + 报修四件套 + 11 条路由 + `state.rs` 最小装配 + 报修测试**。

### 1.1.2 需要扩展的功能

> 判定依据：存量已有机制主体，但需求语义尚未覆盖，需在**不破坏既有契约与中间件顺序**的前提下做增量改造。

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---|---|---|---|
| 11 条报修路由注册（受保护） | `protected` 子 Router 仅含 `/me`、`/auth/logout`（`src/api/router.rs:25-31`） | **差异**：无报修路由；报修需"分类查询对所有登录用户开放"与"学生/管理员差异化权限" | 新增 `repair_routes` 子 Router（11 条 `.route(...)`），叠加 `route_layer(auth_guard)`，并（可选）叠加最外层"查询串/路径参数前置校验"层（同构 `validate_schedule_query`）；**不改动** `public` 分组、既有 `protected`/`schedule_routes` 层序（`src/api/router.rs:33-55`） |
| `state.rs` 装配报修服务 | `AppState{config,db,auth,schedule,captcha}`（`src/state.rs:26-33`） | **差异**：无 `RepairService` 及其端口/仓储实例 | 在 `AppState` **新增**只读字段 `repair: Arc<RepairService>`，装配 `SqlxRepair*Repo`（持 `db` 克隆）；既有 `auth`/`schedule`/`captcha` 装配语义不变（`src/state.rs:50-88`） |
| 模块声明（4 个 `mod.rs`） | `api/mod.rs:3-8`、`application/mod.rs:5-6`、`infrastructure/mod.rs:3-8`、`domain/mod.rs:5-9` | **差异**：无报修模块 | 各 `mod.rs` 各追加一行 `pub mod repair;`（`domain`/`application`/`infrastructure`/`api`）；`domain` 不引入新依赖（`src/domain/mod.rs:3` 注释约束） |
| `ErrorCode` 领域细分码（404 报修语义） | `ErrorCode` 无 `REPAIR_*` 变体；但 `api.md` §1.3 错误**示例已使用** `"error_code": "REPAIR_NOT_FOUND"`（`project/docs/api.md:77`） | **差异**：契约示例与 `ErrorCode`（`src/error.rs:17-40`）不一致，代码无法产出该码 | **待评审**（见 §2.5.3 C-R1）：评审通过后新增 `ErrorCode::RepairNotFound` 变体（`as_str`→`"REPAIR_NOT_FOUND"`、`status_code`→404）；评审前**暂以通用 `NotFound`（404）实现**，不多引入未登记码 |
| 409 状态冲突的错误码表达 | `ErrorCode::InvalidStateTransition`/`Conflict` 已存在；`AppError::Coded` 可携带任意码（`src/error.rs:199-204,258-263`） | **差异**：既有应用层未产出 409 分支 | **零新增变体**：以 `AppError::coded(ErrorCode::InvalidStateTransition, ...)` 表达非法迁移（409），以 `ErrorCode::Conflict` 表达幂等/重复冲突（409）；`map_repo_error` 需补 409 分支 |
| 事务内"条件更新 + 行数判定"范式 | 既有 `create` 事务仅"多语句 + commit"，未按影响行数判定冲突（`src/infrastructure/auth_repo.rs:80-112`） | **差异**：需在事务内 `UPDATE ... WHERE status = 原状态` 并以 `rows_affected()` 判定乐观并发 | 端口新增"状态迁移 + 事件写入"复合方法，返回可区分 `Applied` / `Conflict` / `NotFound` 的结果枚举（见 §2.4.3） |
| 报修 API 集成测试 | `tests/schedule_api.rs` 已建立无库降级 + `#[ignore]` 范式 | **差异**：无报修用例 | 新增 `tests/repair_api.rs`，复刻 `test_state()`（死端口）/`spawn_server()` 范式（`tests/schedule_api.rs:21-47`） |
| 管理员范围隔离用例数据 | `seed_demo` 的 `demo_service_admin` 为 `global` 范围（`src/bin/seed_demo.rs:67`） | **差异**：global 管理员**无法**触发"跨范围拒绝"用例；且 `CurrentUser.campus_id` 因 `student_profiles` 无 campus 列而恒为 `None`（`src/infrastructure/auth_repo.rs:236-243`） | 真实库用例**自建 school 范围管理员 fixture**；本轮**以学校粒度**做范围隔离（校区粒度见 §2.10 R7） |

### 1.1.3 需要新增的功能或接口

> 判定依据：存量代码**完全没有**对应实现。按业务模块分组，标注输入 / 输出 / 核心逻辑与依赖关系。

**（A）数据迁移 `0004_repair_entities.sql`（对应 BE11 报修部分，`database.md` §2/§3/§5/§7/§8）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 报修分类表 `repair_categories` | DDL | 分类结构（归属学校/可选校区、名称、可用开关、排序） | 建表 + `school_id` 外键 + `enabled` 默认可用 + 学校索引 | `schools`/`campuses`（`0001`） |
| 报修工单表 `repair_tickets` | DDL | 工单结构（编号、归属创建者/学校/校区、分类、位置三字段、描述、状态、可选分派人/幂等键） | 建表 + 外键 + `status` 受控检查 + 两个查询索引 + `ticket_no` 唯一 | 分类表、`users`/`schools`/`campuses` |
| 工单事件表 `repair_ticket_events` | DDL | 事件结构（归属工单、操作者、原/新状态、备注、时间） | 建表 + 外键 + `new_status`/`old_status` 受控检查 + 事件索引；只追加语义 | 工单表、`users` |
| 工单编号序列 | DDL | 单调自增序号 | 为 `REP-YYYYMMDD-XXXX` 提供日序号来源（零新增 crate，`sequence` 由 DB 提供） | 无（DB 内置） |

**（B）工单状态机领域纯规则（`domain` 层，无 SQL/HTTP 依赖）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 受控状态枚举 | 字符串 | `RepairStatus` 或 `None` | 仅接受七值 `submitted/accepted/processing/pending_confirmation/completed/rejected/cancelled` | 无 |
| 允许迁移判定 | 当前状态、目标动作、操作者角色/归属 | `Ok(新状态)` 或具名错误 | 纯函数表达允许/禁止迁移矩阵（含越权动作、跳级、终态再变更） | 状态枚举 |
| 字段规则校验 | 创建请求字段 | `Ok(命令)` 或具名参数错误 | 必填/长度/枚举校验（`description`/`building`/`room` 等） | 无 |

**（C）报修端口与 SQLx 仓储（`domain/ports.rs` 追加端口；`infrastructure/repair_repo.rs` 实现）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 分类仓储 | 用户可见范围 | `Vec<RepairCategory>` | 仅返回 `enabled` 且属范围的分类 | `pool_or_unavailable`/`map_db_error` |
| 工单读取仓储 | `id` / `creator_id`+筛选 / 范围+筛选 | `Option<RepairTicket>` / 分页 `Vec<RepairTicket>` | 参数绑定查询；分页 + 白名单排序 | 同上 |
| 工单创建仓储 | 新工单 | 工单编号 | 事务内插入工单 + 创建事件；编号冲突/幂等键冲突可区分 | 事务范式 |
| 状态迁移仓储 | `ticket_id`、原状态、目标动作、操作者、备注 | `Applied`/`Conflict`/`NotFound` | 事务内 `UPDATE ... WHERE status=原状态` + 插入事件；按 `rows_affected()` 判定 | 事务范式 |
| 事件仓储 | `ticket_id` | `Vec<RepairTicketEvent>` | 按 `created_at` 升序返回 | 同上 |

**（D）报修应用服务（`application/repair.rs`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `RepairService` | 端口集合 | 用例结果（领域视图） | 编排：创建/列表/详情/事件/确认完成/管理员受理-开始-请求确认；隔离与授权；错误映射（400/403/404/409/503） | 端口 + `domain::repair` |

**（E）报修 API（`api/repair.rs` + `router.rs`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 11 个薄 Handler | HTTP 请求 + `AuthContext` | 统一包络（DTO） | 参数解析/校验、调用服务、DTO 转换；**无业务状态机计算** | `RepairService` |
| 请求/响应 DTO | — | 序列化结构 | 显式 DTO；**禁止直接序列化 SQLx 实体** | `serde` |
| 前置参数校验（可选） | 查询串/路径段 | 400 或放行 | 非法 `status`/分页/日期/UUID 在鉴权前 fail-fast | 同构 `validate_schedule_query` |
| 路由注册 | 子 Router | 11 条路由 | 受保护分组复用 `auth_guard` | `build_router` |

**（F）测试（`tests/repair_api.rs`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 无库降级用例 | 请求 + 死端口状态 | 401/400/503 断言 | 复刻 `schedule_api.rs` 范式 | `test_state`/`spawn_server` |
| `#[ignore]` 真实库用例 | 请求 + 真实库 | 字段级断言 | 自建 fixture + 自清理；覆盖 REP-01…REP-10 | `campuslife-db` |
| 干净库迁移验证 | 空库 + 迁移 | 表/外键/约束/索引建立 | 依序 `0001`→`0004` | compose 沙箱 |

## 1.2 存量功能详细分析

> 本节对 1.1.1 的深入解读，聚焦"接口契约 / 业务规则 / 扩展点 / 约束"四个维度；不做逐行代码解读，不复述注释。

### 1.2.1 统一包络与错误模型（`src/error.rs`）——**对当前包络 / 错误码 / `error_code` / `request_id` 的核对结论**

- **接口契约（成功）**：`ApiResponse<T>{code:u16, message:String, data:T, request_id:String}`；`ok`→200、`created`→201（`src/error.rs:123-155`）。**无 `success` 字段**；**成功响应不含 `error_code`**（`src/error.rs:487-489` 测试断言 `success`/`error_code` 均不出现）。
- **接口契约（错误）**：`ApiErrorBody{code:u16, error_code:String, message, data:Option<Value>=null, details(可选), request_id}`；`details` 仅参数校验错误出现（`src/error.rs:158-167,306-314`）；`ApiError::into_response` 由 `error.error_code().as_str()` 与 `error.status_code()` 产出（`src/error.rs:332-345`）。
- **`request_id`**：服务端 `generate()` 带 `req_` 前缀；客户端 `x-request-id` 非空、≤128、仅字母数字与 `-_` 时原样沿用；响应头回显（`src/error.rs:92-120`、`src/api/middleware.rs:12-25`）。
- **业务码**：`ErrorCode`（`src/error.rs:17-40`）已含通用码 `BadRequest/ValidationError/Unauthorized/Forbidden/NotFound/Conflict/InvalidStateTransition/BusinessRuleViolation/RateLimited/InternalError/ServiceUnavailable/...` 与领域码 `Auth*/Schedule*`。**核对结论：`REPAIR_NOT_FOUND` 未登记、无对应变体**（与 `api.md:77` 示例不一致，见 §2.5.3 C-R1）。
- **错误表达扩展点**：`AppError::Coded{code,message}` 可携带任意 `ErrorCode` 且 HTTP 码由该码推导（`src/error.rs:199-204,265-276`）。**结论：新增报修领域码只需在 `ErrorCode` 增变体 + 用 `coded`，不必新增 `AppError` 变体**。
- **约束**：`AppError::details` 仅对 `BadRequest`/`Validation` 返回 Some，认证/授权/领域错误一律 `None`（`src/error.rs:306-314`）——报修的 401/403/404/409 响应**不得**携带 `details`。

### 1.2.2 认证上下文与受保护路由（`src/api/auth_middleware.rs`、`src/api/router.rs`）

- **接口契约**：`AuthContext{user:CurrentUser, profile:Option<Profile>}` 由 `auth_guard` 注入；实现 `FromRequestParts`，缺失即 401 `UNAUTHORIZED`（`src/api/auth_middleware.rs:17-45,48-78`）。
- **令牌解析**：仅接受 `Authorization: Bearer <token>`，空令牌即拒绝（`src/api/auth_middleware.rs:80-90`）。
- **路由**：`build_router`（`src/api/router.rs:21-65`）分 `public`（`/health*`、`/auth/login`、`/auth/captcha`、`/auth/register`、`PATCH /me` 显式 404）、`protected`（`/me`、`/auth/logout` + `auth_guard`）、`schedule_routes`（3 条 + `auth_guard` + 前置 `validate_schedule_query`），`fallback(not_found)` → 统一 404 包络（`src/api/router.rs:84-87`）。
- **层序语义**：`route_layer` 多次调用时，**后添加的层在外层、先执行**——`schedule_routes` 先 `auth_guard` 后 `validate_schedule_query`，故查询参数校验先于鉴权（`src/api/router.rs:45-53`）。**这是本设计新增"报修前置校验层"可复用的关键机制**。
- **约束**：报修路由必须注册进**受保护分组**并复用 `auth_guard`，不改动公开路由与既有层序。

### 1.2.3 身份与范围判定（`src/domain/user.rs`）

- **`CurrentUser`**：`user_id`/`username`/`roles:Vec<RoleAssignment>`/`school_id`/`campus_id`（`src/domain/user.rs:66-74`）。
- **`can_access_self(target)`**：学生本人隔离（`src/domain/user.rs:87-89`）——报修学生路径以 `creator_id == user_id` 判定。
- **`can_manage_scope(school_id, campus_id)`**：`SystemAdmin => true`；`ServiceAdmin|KnowledgeAdmin => scope.covers(...)`；`Student => false`（`src/domain/user.rs:92-100`）；`Scope::covers` 支持 `global`/`school`/`campus`（`src/domain/user.rs:49-58`）。
- **`Role::is_admin()`**：服务/知识库/系统管理员为真（`src/domain/user.rs:34-39`）。
- **约束（重要）**：`CurrentUser.campus_id` 因 `student_profiles` 无 campus 列、`load_profile` 固定 `campus_id=None`（`src/infrastructure/auth_repo.rs:219-245`），**恒为 `None`**——故**管理员"校区范围"判定当前缺少可用数据源，本轮以学校粒度为主**（见 §2.10 R7）。
- **权限粒度差异**：`api.md` §5.1 报修管理端要求"服务管理员"，而 `can_manage_scope` 把 `KnowledgeAdmin` 也纳入范围判定；设计上**先做"是否管理员"粗判（`is_admin`）再复校范围**，具体"仅 service/system_admin 可操作报修管理端"的口径列入 §2.5.3 待评审。

### 1.2.4 仓储与端口 / 事务范式（`src/domain/ports.rs`、`src/infrastructure/*`）

- **端口模式**：`#[async_trait]` trait + `RepoResult<T>=Result<T,RepoError>`；`RepoError{Unavailable,Conflict,Database(String)}`（`src/domain/ports.rs:43-60`）。
- **实现模式**：`pool_or_unavailable(pool:&Option<PgPool>)`（`db=None`→`Unavailable`）+ `map_db_error`（`PoolTimedOut/PoolClosed/Io`→`Unavailable`，其余→`Database`）（`src/infrastructure/schedule_repo.rs:16-28`、`src/infrastructure/auth_repo.rs:14-26`）。
- **事务范式**：`pool.begin()` → 多条 `sqlx::query(...).execute(&mut *tx)` → `tx.commit()`（`src/infrastructure/auth_repo.rs:80-112`）。
- **唯一冲突识别**：`is_unique_violation`（SQLSTATE `23505`）（`src/infrastructure/auth_repo.rs:28-31`）——报修幂等键/编号唯一冲突可复用。
- **约束**：禁用 `sqlx::query!` 编译期宏；SQL 全参数绑定（`src/infrastructure/schedule_repo.rs:1-4`）。

### 1.2.5 迁移与数据现状（`migrations/`）

- 现有迁移：`0001_core_entities.sql`（`schools`/`campuses`/`users`/`user_roles`/`student_profiles` + 索引）、`0002_auth_sessions.sql`、`0003_schedule_entities.sql`（`semesters`/`section_times`/`course_schedules`）。**无 `0004`**。
- 关键现有结构（报修外键与隔离依赖）：`schools(id, code UNIQUE, timezone)`（`0001:6-13`）、`campuses(id, school_id FK, code, UNIQUE(school_id,code))`（`0001:15-23`）、`users(id, username UNIQUE, status)`（`0001:25-32`）、`user_roles(user_id, role, scope_type, scope_id)`（`0001:34-42`）、`student_profiles(user_id UNIQUE, student_no, school_id FK)`（`0001:44-56`）。
- **约束**：`0001`/`0002`/`0003` **禁止改写**（迁移不可变）；本轮仅新增 `0004`；迁移须能在干净库按序执行（`database.md` §8）。

### 1.2.6 状态装配与启动（`src/state.rs`、`src/main.rs`）

- `AppState` 为 `#[derive(Clone)]` 只读共享状态，`AppState::new(config)` 同步装配惰性连接池与各服务（`src/state.rs:26-88`）。
- 迁移在启动时经 `run_migrations` 执行，失败仅告警并继续启动（`src/main.rs:26-35`）。
- **约束**：`state.rs` 仅新增 `repair` 字段与装配，既有字段语义/构造顺序不变。

### 1.2.7 依赖与测试现状（`Cargo.toml`、`tests/`）

- 依赖（`Cargo.toml`）：`axum 0.8`、`tokio`、`tower-http`、`sqlx`（运行时 API）、`uuid`、`chrono`、`serde/serde_json`、`thiserror`、`anyhow`、`tracing`、`argon2` 等；edition 2024。**报修所需 UUID/时间戳/serde 均由既有依赖承担——本轮零新增 crate**。
- 测试：`tests/auth_api.rs`、`captcha_api.rs`、`health_api.rs`、`register_api.rs`、`schedule_api.rs`；无报修用例。真实库/沙箱用例标 `#[ignore]` 并注明原因（`testing.md` §1）。
- **约束**：无库降级用例用 `127.0.0.1:0` 随机端口，不复用固定端口。

### 1.2.8 契约现状核对结论（`api.md` §5 缺口、`database.md` 差异、前端路径分歧）

| 项 | 实测现状 | 对本轮影响 |
|---|---|---|
| `api.md` §1.2/§1.3/§1.4 包络 | 成功 `code/message/data/request_id`（无 `success`）；错误 `code/error_code/message/data:null/[details]/request_id`；`request_id` 带 `req_` 前缀 | 报修响应**必须**遵循该包络，不得沿用旧 `success` 字段 |
| `api.md` §1.3 错误示例 | 使用 `"error_code": "REPAIR_NOT_FOUND"`（404，"未找到该报修工单"） | 与 §1.4 领域码表、`ErrorCode` 均不一致（见 §2.5.3 C-R1） |
| `api.md` §1.4 领域码表 | 仅登记 `AUTH_*`/`SCHEDULE_*`；**未登记 `REPAIR_*`** | 404 码口径待评审 |
| `api.md` §5.2 创建请求 | 已给出字段：`category_id/campus_id/building/room/location_detail/description/attachment_ids`；仅文字"返回 201 和工单编号" | **无响应示例、无编号字段名** → 列入 §2.10 R8 / §2.5.3 C-R2 |
| `api.md` §5 | `GET /repair-categories`、`GET /repairs/{ticket_id}`、`.../events` **均无响应示例** | 字段须最小一致实现并提请补契约（C-R3/C-R4/C-R5） |
| `api.md` §5.3 | 状态集合七值与"建议初赛状态转换"图（含 `rejected`/`cancelled`） | 本轮仅驱动主链 5 状态（C-R10） |
| `api.md` §5.4 | 管理员筛选参数已列；**越权口径未明确** | 口径待评审（R15/C-R7） |
| `api.md` §13.7 | 原则性要求"对创建报修等写操作处理重复提交"，**未规定幂等键名** | 幂等键待确认（R3/C-R6） |
| `database.md` §2 | 工单位置记为单一 `location` 字段 | 与 `api.md` §5.2 三字段（`building`/`room`/`location_detail`）**不一致** → 实现按 `api.md` 三字段，提请更新 `database.md`（C-R8，本轮不改文档） |
| `database.md` §7 | 已列出三条报修索引建议 | 与本设计 §2.3 一致，直接对齐 |
| 前端契约分歧 | `project/frontend/src/api/repair.ts` 使用 `/repairs/categories`、`/repairs/tickets`、`/repairs/tickets/mine`，字段为 `title/location/contact/priority` | 与 `api.md` §5.1/§5.2（`/repair-categories`、`/repairs`；`building/room/location_detail/description`）**不一致**；本轮**不改前端**，仅作为"前端需对齐后端契约"的证据记录（见 §2.10 R18） |

**结论：** 报修契约存在多处"字段/结构/口径"缺口，均属**拟修改或待确认**；本轮按"最小一致实现 + §2.10 建议默认 + 如实标注"处理，**不擅自改文档、不擅自定稿**；实现前须先评审 §2.5.3 的 C-R1（否则 404 无法与 §1.3 示例一致）。
---

# 二、增量设计方案

本章将需求转化为可落地的技术方案，先整体后局部；每个方案决策附带选择理由；不罗列多方案而不做选择。

## 2.1 实现模型

### 2.1.1 上下文视图

报修组件对上游仅暴露 HTTP 端点，对下游仅依赖 PostgreSQL 与既有认证组件；后续 Agent 工具为虚线（本轮不接入）。

```plantuml
@startuml
skinparam componentStyle rectangle
actor "学生" as STU
actor "服务/系统管理员" as ADM
actor "运维/测试" as OPS

component "前端应用\n(学生报修页 / 管理端工单页)" as FE
rectangle "报修组件 RepairService\n(application/domain)" as CORE
component "认证与权限\n(auth_guard + AuthContext)" as AUTH
component "Agent 工具(后续)\nget_repair_tickets /\ncreate_repair_ticket" as AGT
database "PostgreSQL\nrepair_categories\ntickets / events" as DB
component "cargo / compose 沙箱" as CI

STU --> FE : 提交/查询/确认(Bearer)
ADM --> FE : 受理/开始/请求确认(Bearer)
FE --> CORE : /api/v1/repair-categories\n/repairs* /admin/repairs*
CORE -> AUTH : 取可信 user_id / roles / school_id（复用既有中间件）
AGT ..> CORE : 后续复用服务能力（本轮不接入）
CORE --> DB : 参数绑定事务读写（建单 / 改状态+写事件 / 查询）
OPS --> CI : cargo check/test；compose 干净库迁移
CI --> CORE : 编译/格式/测试
CORE ..> FE : 统一包络 code/message/data/request_id
@enduml
```

- **上游调用方**：HTTP 客户端（前端 / 测试脚本），一律经 `Authorization: Bearer`，无内部特有协议。
- **下游依赖**：PostgreSQL（同步事务读写，请求级）；认证组件（既有中间件，进程内调用）。
- **中间件依赖**：无新增消息队列/缓存；`request_id`、CORS、请求体限制均为既有全局层。
- **通信协议**：REST/JSON（`/api/v1` 前缀）；数据库为 SQL 参数绑定。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "api 层" {
  [repair handlers x11] as H
  [repair DTOs] as DTO
  [validate_repair_query\n(可选前置校验层)] as PRE
}
package "application 层" {
  [RepairService] as SVC
}
package "domain 层" {
  [RepairStatus / 迁移规则] as SM
  [实体: RepairCategory/Ticket/Event] as ENT
  [端口 trait:\nRepairCategoryRepo/TicketRepo/EventRepo] as PORT
}
package "infrastructure 层" {
  [SqlxRepairCategoryRepo] as CR
  [SqlxRepairTicketRepo\n(事务: 条件更新+写事件)] as TR
  [SqlxRepairEventRepo] as ER
}
database "PostgreSQL" as DB

H --> SVC
H --> DTO
PRE ..> H : 非法参数在鉴权前 400
SVC --> SM
SVC --> ENT
SVC --> PORT
PORT <|.. CR
PORT <|.. TR
PORT <|.. ER
CR --> DB
TR --> DB
ER --> DB
H ..> AUTH : 取 AuthContext
SVC --> ERR : 领域错误 → AppError(400/403/404/409/422/503)
@enduml
```

- **模块划分与职责**：`api`（HTTP 契约）→ `application`（用例编排/事务/授权）→ `domain`（状态机纯规则/实体/端口）；`infrastructure` 实现端口。
- **核心类型**：`RepairService`（编排）；`RepairStatus`/`TransitionAction`（状态机）；`SqlxRepairTicketRepo`（事务）。
- **依赖方向**：单向 `api → application → domain`；`infrastructure → domain::ports`；`domain` 不引用 axum/sqlx（对齐 `architecture.md` §4）。
- **配置项**：本轮**不新增**配置（沿用 `AppConfig`；`max_image_size_mb` 供后续附件，本轮不用）。

### 2.1.3 实现设计文档

**（1）工单状态机（有状态流转场景）**

```plantuml
@startuml
[*] --> submitted : 创建报修（学生本人）\nold=null
submitted --> accepted : 受理（授权管理员）
accepted --> processing : 开始处理（授权管理员）
processing --> pending_confirmation : 请求确认（授权管理员）
pending_confirmation --> completed : 确认完成（工单本人）
completed --> [*]
submitted --> rejected : 退回（P1，本轮不驱动）
submitted --> cancelled : 取消（P1，本轮不驱动）
accepted --> cancelled : 取消（P1，本轮不驱动）
note right of completed
  终态：completed -> * 一律禁止（409）
  跳级（如 submitted -> processing）一律禁止（409）
end note
@enduml
```

- **触发条件与处理**：仅"当前状态 == 该动作期望的原状态"时允许；否则 `INVALID_STATE_TRANSITION`(409)。
- **操作者角色约束**：创建=学生本人；受理/开始/请求确认=授权管理员；确认完成=工单本人（管理员不得代确认）。
- **扩展点**：`TransitionAction` 枚举集中承载"动作→(原状态,新状态,操作者类别)"映射，后续 P1（取消/退回/分派/重开）仅新增枚举分支与迁移规则，不改动既有 5 条主链。

**（2）状态迁移流程（复杂业务逻辑 / 事务）**

```plantuml
@startuml
participant "api(Handler)" as API
participant "application(RepairService)" as APP
participant "domain(状态机)" as DOM
participant "infrastructure(仓储, 事务)" as INF
participant "PostgreSQL" as DB

API -> API : 解析参数/取 AuthContext
API -> APP : transition(ticket_id, action, actor)
APP -> DOM : 计算 (允许? 目标状态)
DOM --> APP : 允许 / 具名错误
alt 允许
  APP -> INF : apply_transition(tx): 条件更新 + 写事件
  INF -> DB : BEGIN
  INF -> DB : SELECT 工单(含归属/范围) 判可见性
  INF -> DB : UPDATE status SET ... WHERE id=$1 AND status=$2
  INF -> DB : INSERT repair_ticket_events(...)
  INF -> DB : COMMIT
  DB --> INF : rows_affected / ok
  INF --> APP : Applied / Conflict / NotFound
  APP --> API : 最新状态视图
  API --> API : 200 + 统一包络(DTO)
else 拒绝 或 0 行(并发)
  APP --> API : 409 INVALID_STATE_TRANSITION（无副作用）
end
@enduml
```

- **事务边界**：状态变更与事件写入**同事务**（`BEGIN`…`COMMIT`）；任一步失败 → 回滚（无"改状态无事件"或"有事件无状态"）。
- **并发控制**：`UPDATE ... WHERE id=$1 AND status=$2`（期望原状态）；`rows_affected()` 为 0 时区分"资源不存在"与"状态已被并发改变"。

**（3）创建工单流程（含幂等）**

```plantuml
@startuml
participant "Handler" as H
participant "RepairService" as S
participant "仓储(事务)" as R
participant "PostgreSQL" as DB
H -> S : create(cmd: 分类/位置/描述, actor 身份/范围)
S -> S : 域字段校验（必填/长度/枚举）
S -> R : 分类可用性校验（存在+enabled+范围）
alt 分类不可用
  S --> H : 400/404/422（按 §2.10 R12 口径）
else 可用
  S -> R : insert_ticket(+创建事件) ON CONFLICT(client_request_id)
  R -> DB : BEGIN; INSERT ticket; INSERT event; COMMIT
  DB --> R : ticket_no / 唯一冲突
  R --> S : Created(ticket_no) / Conflict（幂等命中）
  S --> H : 201 Created / 200 命中已有 / 409（按 R14）
end
@enduml
```

## 2.2 接口设计

### 2.2.1 总体设计

- **分类依据**：按"权限主体"分为三类——①登录用户通用（分类查询）；②学生侧（创建/列表/详情/事件/确认完成）；③管理端（列表/详情/受理/开始/请求确认）。
- **接口继承体系**：无接口继承；统一以 axum `Router` 的 `.route()` 注册，复用 `auth_guard`。
- **稳定性等级**：全部为**稳定**（P0）；路径/方法/权限严格对齐 `api.md` §5.1（`project/docs/api.md:441-459`）。
- **命名一致性**：路径使用资源式命名（`/repairs`、`/admin/repairs/{ticket_id}/accept`），动作端点为子资源式动词。

| # | 方法 | 路径 | 权限 | Handler（概念） | 服务方法（概念） |
|---|---|---|---|---|---|
| 1 | GET | `/api/v1/repair-categories` | 登录用户 | `list_repair_categories` | `list_categories(scope)` |
| 2 | POST | `/api/v1/repairs` | 学生 | `create_repair` | `create(cmd, actor)` |
| 3 | GET | `/api/v1/repairs` | 学生 | `list_my_repairs` | `list_mine(actor, filter)` |
| 4 | GET | `/api/v1/repairs/{ticket_id}` | 工单本人/授权管理员 | `get_repair` | `get_one(ticket_id, actor)` |
| 5 | GET | `/api/v1/repairs/{ticket_id}/events` | 工单本人/授权管理员 | `list_repair_events` | `list_events(ticket_id, actor)` |
| 6 | POST | `/api/v1/repairs/{ticket_id}/confirm-completion` | 工单本人 | `confirm_completion` | `transition(ConfirmCompletion, actor)` |
| 7 | GET | `/api/v1/admin/repairs` | 服务管理员 | `admin_list_repairs` | `list_scope(actor, filter)` |
| 8 | GET | `/api/v1/admin/repairs/{ticket_id}` | 服务管理员 | `admin_get_repair` | `get_one(ticket_id, actor)` |
| 9 | POST | `/api/v1/admin/repairs/{ticket_id}/accept` | 服务管理员 | `accept_repair` | `transition(Accept, actor)` |
| 10 | POST | `/api/v1/admin/repairs/{ticket_id}/start` | 服务管理员 | `start_repair` | `transition(Start, actor)` |
| 11 | POST | `/api/v1/admin/repairs/{ticket_id}/request-confirmation` | 服务管理员 | `request_confirmation` | `transition(RequestConfirmation, actor)` |

> 说明：端点 4/5 由"学生或管理员"访问，需在服务层按角色分派隔离规则（学生→`creator_id==user_id`；管理员→`can_manage_scope`）。

### 2.2.2 接口清单

> 统一约定：成功响应为 `{code(HTTP整数), message, data, request_id}`；错误为 `{code, error_code, message, data:null, [details], request_id}`；下列"响应 data"仅取 `data` 主体。字段命名以 §2.5.1 待确认最小集合为准。

**（A）报修分类查询**

```rust
// GET /api/v1/repair-categories  （登录用户）
async fn list_repair_categories(
    State(AppState), Extension<RequestId>, AuthContext,
) -> Result<Json<ApiResponse<Vec<RepairCategoryDto>>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 返回当前用户可见范围内 `enabled` 的报修分类 |
| 前置条件 | 已认证（`auth_guard`）；身份来自 `AuthContext` |
| 后置条件 | 无副作用；不返回停用/越范围分类 |
| 请求参数 | 无（**不接受** `school_id` 等范围参数） |
| 响应 `data` | `RepairCategoryDto[]`：`{id, name, code?, sort_order?}`（待确认 R8） |
| 状态码 | 200；401（未认证）；503（数据库不可用） |
| 异常映射 | 未认证→401 `UNAUTHORIZED`；DB 不可用→503 `SERVICE_UNAVAILABLE`；空结果→200 + `[]` |
| 调用示例 | `curl -H "Authorization: Bearer <token>" $BASE/api/v1/repair-categories` |

**（B）学生创建报修工单**

```rust
// POST /api/v1/repairs  （学生）
#[derive(Debug, Deserialize)]
struct RepairCreateRequest {
    category_id: Uuid,
    campus_id: Option<Uuid>,
    building: String,
    room: String,
    location_detail: Option<String>,
    description: String,
    attachment_ids: Option<Vec<Uuid>>, // 本轮不落库（见 R6）
}
async fn create_repair(
    State(AppState), Extension<RequestId>, AuthContext, ApiJson<RepairCreateRequest>,
) -> Result<(StatusCode, Json<ApiResponse<RepairCreatedDto>>), ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 学生提交报修；`creator_id` 与 `school_id`/`campus_id` 取自认证上下文 |
| 前置条件 | 已认证且为可提交报修的主体（学生口径见 §2.10 R5/R19） |
| 后置条件 | 事务内插入工单（`submitted`）+ 创建事件（`old_status=null`） |
| 请求字段 | 见上；`building`/`room`/`description`/`category_id` 必填（`room` 必填性 R10）；长度上限 R10 |
| 响应 `data` | `{id, ticket_no, status, category_id, building, room, created_at}`（R8/C-R2） |
| 状态码 | **201**（`ApiResponse::created`）；400/404（分类不可用口径）/409（幂等冲突）/401/503 |
| 异常映射 | 缺字段→400 `VALIDATION_ERROR`（含 `details`）；分类无效→404/422（R12）；重复→200/409（R14） |
| 调用示例 | `curl -X POST -H "Authorization: Bearer <t>" -H "Content-Type: application/json" -d '{...}' $BASE/api/v1/repairs` |

**（C）学生工单列表**

```rust
// GET /api/v1/repairs?status=&page=&page_size=  （学生）
async fn list_my_repairs(State, Extension<RequestId>, Query<RepairListQuery>, AuthContext)
    -> Result<Json<ApiResponse<PageDto<RepairTicketDto>>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 仅返回 `creator_id = 当前 user_id` 的工单，支持 `status` 筛选 |
| 参数 | `status`（受控集合，非法→400）、`page`（≥1）、`page_size`（默认 20、上限 100） |
| 响应 `data` | `{items:[RepairTicketDto], page, page_size, total}`（列表外层结构） |
| 状态码 | 200/400/401/503 |
| 异常 | 非法 `status`/分页→400（前置校验层可在鉴权前 400）；无数据→200 + 空 `items` |
| 排序 | 服务端白名单：`created_at` 倒序（不接受任意排序表达式） |

**（D）工单详情 /（E）工单事件（本人或授权管理员）**

```rust
// GET /api/v1/repairs/{ticket_id}
async fn get_repair(State, Extension<RequestId>, Path<Uuid>, AuthContext)
    -> Result<Json<ApiResponse<RepairTicketDetailDto>>, ApiError>;
// GET /api/v1/repairs/{ticket_id}/events
async fn list_repair_events(State, Extension<RequestId>, Path<Uuid>, AuthContext)
    -> Result<Json<ApiResponse<RepairEventsDto>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 工单本人或授权管理员可读；事件按 `created_at` 升序 |
| 路径参数 | `ticket_id` 必为合法 UUID；非法→400（或 404，口径 R4） |
| 响应 `data`（详情） | `{id, ticket_no, status, category, school_id, campus_id, creator_id, building, room, location_detail, description, assignee_id?, created_at, updated_at}`（R8/C-R4） |
| 响应 `data`（事件） | `{items:[{id, operator_id, old_status, new_status, remark, created_at}]}`（R8/C-R5） |
| 状态码 | 200/400/401/403或404（可见性口径 R4）/503 |
| 异常 | 他人工单/越范围→403 或 404（**须与列表/动作一致**）；空事件→200 + `items:[]` |

**（F）学生确认完成**

```rust
// POST /api/v1/repairs/{ticket_id}/confirm-completion  （工单本人）
async fn confirm_completion(State, Extension<RequestId>, Path<Uuid>, AuthContext)
    -> Result<Json<ApiResponse<RepairTicketDto>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 仅本人且 `pending_confirmation → completed` |
| 前置条件 | 请求者 `user_id == creator_id`；当前状态 `pending_confirmation` |
| 后置条件 | 事务内改状态 + 写事件（`old=pending_confirmation`、`new=completed`、操作者=本人） |
| 状态码 | 200/401/403或404/409 `INVALID_STATE_TRANSITION`/503 |
| 异常 | 非本人→403（R4）；状态不符→409（无副作用，REP-09）；重复确认→幂等 200 或 409（R14） |

**（G）管理员工单列表**

```rust
// GET /api/v1/admin/repairs?status=&school_id=&campus_id=&category_id=&created_from=&created_to=&page=&page_size=
async fn admin_list_repairs(State, Extension<RequestId>, Query<AdminRepairListQuery>, AuthContext)
    -> Result<Json<ApiResponse<PageDto<RepairTicketDto>>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 统计授权范围内的工单；筛选在范围约束内生效 |
| 前置条件 | 请求者具备管理角色（`is_admin`）；范围来自认证上下文 |
| 参数 | `status`（受控）、`school_id`/`campus_id`/`category_id`（UUID）、`created_from`/`created_to`（`YYYY-MM-DD`）、`page`/`page_size` |
| 响应 `data` | 同上列表外层结构 |
| 状态码 | 200/400/401/403（学生访问）/503 |
| 异常 | 非管理员→403 `FORBIDDEN`；越范围 `school_id`→403 或空（R15）；非日期→400 |
| 时区 | `created_from`/`created_to` 边界口径待确认（R16） |

**（H）管理员工单详情**

```rust
// GET /api/v1/admin/repairs/{ticket_id}
async fn admin_get_repair(State, Extension<RequestId>, Path<Uuid>, AuthContext)
    -> Result<Json<ApiResponse<RepairTicketDetailDto>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 授权管理员读取范围内工单详情（语义同 D，可含 `assignee_id`；本轮不驱动分派） |
| 状态码 | 200/400/401/403/404/503；越范围→403/404 |

**（I）管理员受理 /（J）开始处理 /（K）请求确认**

```rust
// POST /api/v1/admin/repairs/{ticket_id}/accept | /start | /request-confirmation  （服务管理员）
async fn accept_repair(State, Extension<RequestId>, Path<Uuid>, AuthContext)
    -> Result<Json<ApiResponse<RepairTicketDto>>, ApiError>;
```

| 端点 | 期望原状态 | 目标状态 | 备注 |
|---|---|---|---|
| `/accept` | `submitted` | `accepted` | 并发受理：一方 200，其余 409（条件更新） |
| `/start` | `accepted` | `processing` | — |
| `/request-confirmation` | `processing` | `pending_confirmation` | **不等于完成**；`completed` 仅由学生确认产生 |

| 项目 | 内容 |
|---|---|
| 业务说明 | 授权管理员推进状态；每次变更新增事件 |
| 前置条件 | 具备管理角色；工单在授权范围内；当前状态符合上表 |
| 后置条件 | 事务内"改状态 + 写事件"（操作者=管理员） |
| 状态码 | 200/401/403（非管理员/越范围，或 404）/409（状态不符/并发）/503 |
| 异常 | 跳过前置状态→409；越范围→403/404 |

> 不含 `/cancel`、`/reject`、`/assign`、`/reopen`（P1，本轮不注册）——不存在通用 `PATCH /repairs/{id}` 改状态接口（fallback 统一 404）。

## 2.3 数据模型

### 2.3.1 设计目标

1. **支持的业务场景**：分类按范围可见；工单归属创建者与学校/校区；工单状态受控流转；事件只追加、可审计。
2. **性能/容量/扩展性**：列表按 `(creator_id,status,created_at)` 与 `(school_id,campus_id,status,created_at)` 收敛，详情/事件走主键与复合索引；单表量级为校园原型；预留 `assignee_id`/`client_request_id`/`campus_id`/`code`/`sort_order` 供后续扩展。
3. **与存量数据兼容**：外键指向 `0001` 的 `schools`/`campuses`/`users`；不改写既有迁移；`0004` 可干净库按序执行。
4. **不写种子数据**：迁移只建结构（对齐 `database.md` §9）。

### 2.3.2 模型实现

**领域对象类图（仅业务属性/方法，不含技术字段如 id/created_at 的访问修饰符）**

```plantuml
@startuml
class RepairCategory {
  +name
  +code
  +enabled
  +sort_order
  +is_available_scope(school, campus)
}
class RepairTicket {
  +ticket_no
  +status: RepairStatus
  +building
  +room
  +location_detail
  +description
  +created_at
  +updated_at
}
class RepairTicketEvent {
  +operator_id
  +old_status: RepairStatus?
  +new_status: RepairStatus
  +remark
  +created_at
}
enum RepairStatus {
  submitted
  accepted
  processing
  pending_confirmation
  completed
  rejected
  cancelled
}
enum TransitionAction {
  Accept
  Start
  RequestConfirmation
  ConfirmCompletion
}
RepairCategory "1" o-- "0..*" RepairTicket : 分类归属（同一学校/校区范围）
RepairTicket "1" *-- "1..*" RepairTicketEvent : 只追加事件轨迹
RepairTicket --> RepairStatus : 受控状态
TransitionAction --> RepairStatus : 推导目标状态
@enduml
```

**迁移 `0004_repair_entities.sql`（设计草案，非最终实现；建表顺序 分类 → 工单 → 事件）**

```sql
-- 0004_repair_entities.sql
-- 说明：仅建立结构，不写入任何种子数据（database.md §9）；不改写既有迁移。
--      建表顺序：repair_categories → repair_tickets → repair_ticket_events（后表外键引用前表）。

-- 工单编号日序号来源（零新增应用依赖；编号格式待确认 R2）
CREATE SEQUENCE IF NOT EXISTS repair_ticket_no_seq;

CREATE TABLE IF NOT EXISTS repair_categories (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id uuid NOT NULL REFERENCES schools (id) ON DELETE RESTRICT,
    campus_id uuid REFERENCES campuses (id) ON DELETE RESTRICT,
    name text NOT NULL,
    code text,
    enabled boolean NOT NULL DEFAULT true,
    sort_order integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_repair_categories_school_enabled
    ON repair_categories (school_id, enabled, sort_order);
-- 名称唯一（学校范围）：分类粒度（学校/校区）确认后定稿（R7）
CREATE UNIQUE INDEX IF NOT EXISTS uq_repair_categories_school_name
    ON repair_categories (school_id, name);

CREATE TABLE IF NOT EXISTS repair_tickets (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    ticket_no text NOT NULL UNIQUE,
    school_id uuid NOT NULL REFERENCES schools (id) ON DELETE RESTRICT,
    campus_id uuid REFERENCES campuses (id) ON DELETE RESTRICT,
    creator_id uuid NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    category_id uuid NOT NULL REFERENCES repair_categories (id) ON DELETE RESTRICT,
    building text NOT NULL CHECK (char_length(building) BETWEEN 1 AND 200),
    room text NOT NULL CHECK (char_length(room) BETWEEN 1 AND 200),
    location_detail text CHECK (location_detail IS NULL OR char_length(location_detail) <= 200),
    description text NOT NULL CHECK (char_length(description) BETWEEN 1 AND 2000),
    status text NOT NULL DEFAULT 'submitted'
        CHECK (status IN ('submitted','accepted','processing',
                          'pending_confirmation','completed','rejected','cancelled')),
    assignee_id uuid REFERENCES users (id) ON DELETE SET NULL,
    client_request_id text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_repair_tickets_creator_status_created
    ON repair_tickets (creator_id, status, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_repair_tickets_scope_status_created
    ON repair_tickets (school_id, campus_id, status, created_at DESC);
-- 幂等键（仅非空时唯一）：是否本轮引入待确认（R3）
CREATE UNIQUE INDEX IF NOT EXISTS uq_repair_tickets_client_request_id
    ON repair_tickets (client_request_id) WHERE client_request_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS repair_ticket_events (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    ticket_id uuid NOT NULL REFERENCES repair_tickets (id) ON DELETE RESTRICT,
    operator_id uuid NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    old_status text CHECK (old_status IS NULL OR old_status IN
        ('submitted','accepted','processing','pending_confirmation','completed','rejected','cancelled')),
    new_status text NOT NULL CHECK (new_status IN
        ('submitted','accepted','processing','pending_confirmation','completed','rejected','cancelled')),
    remark text,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_repair_ticket_events_ticket_created
    ON repair_ticket_events (ticket_id, created_at);
```

**设计说明与取舍（"为什么"）**

| 决策 | 选择 | 理由 |
|---|---|---|
| 位置字段 | 拆为 `building`/`room`/`location_detail` | 对齐 `api.md` §5.2；与 `database.md` §2 单字段 `location` 不一致 → 提请 C-R8，**实现按 §5.2** |
| 状态受控 | DB `CHECK IN (...)` + 领域枚举双保证 | 对齐 §5.15.5 与 `database.md` §5；防自由字符串 |
| 外键删除策略 | 报修侧多为 `ON DELETE RESTRICT`；`assignee_id` 用 `SET NULL` | 对齐 `database.md` §1"不随意级联删除…工单事件"，保护审计；**与 `0003` 的 CASCADE 风格不同，属有意选择**，提请评审（不影响本轮功能，本轮无删除路径） |
| 事件不可变 | 应用层只 INSERT；`events` 无 UPDATE/DELETE 路径 | 对齐 §6.3.8；`RESTRICT` 亦阻止级联删除 |
| 索引 | 覆盖 §4.1 两条列表 + 事件升序 | 对齐 `database.md` §7；列表不产生 N+1 |
| 编号 | `repair_ticket_no_seq` 提供单调序号，格式 `REP-{YYYYMMDD}-{seq:04}` | 零新增 crate；唯一性由 `ticket_no UNIQUE` 保证；格式待确认 R2 |
| 幂等键 | 部分唯一索引（`WHERE client_request_id IS NOT NULL`） | 支持"同一幂等键重复提交去重"；是否引入待确认 R3 |
| 分类唯一 | 学校范围 `name` 唯一 | 对齐 §6.1 建议；校区粒度待确认 R7 |
| 表范围 | 仅三张表 | 禁止创建未使用空表（附件/通知延后） |
| 不写种子 | 迁移无 INSERT | 对齐 §6.6 与 `database.md` §9 |

> 字段长度取值（`building`/`room`/`location_detail` ≤200、`description` ≤2000）为 §2.10 R10 建议默认，DB 与领域双层校验保持一致，最终以评审为准。

## 2.4 分层与模块设计

### 2.4.1 模块与文件（同构四件套 + 迁移 + 测试）

| 层 | 文件 | 职责 | 约束 |
|---|---|---|---|
| `domain` | `src/domain/repair.rs`（新增） | `RepairStatus`/`TransitionAction`、允许/禁止迁移纯规则、实体、字段规则、领域错误 | 不引用 axum/sqlx；纯函数可独立单测 |
| `domain` | `src/domain/ports.rs`（追加） | `RepairCategoryRepo`/`RepairTicketRepo`/`RepairEventRepo` 端口 + 迁移结果枚举 | 复用 `RepoError`/`RepoResult` |
| `application` | `src/application/repair.rs`（新增） | `RepairService` 用例编排、事务边界、隔离与授权、错误映射 | 依赖 axum 请求对象禁止；不暴露 SQLx 实体 |
| `infrastructure` | `src/infrastructure/repair_repo.rs`（新增） | SQLx 运行时仓储：分类查询、工单查询/分页、事务内条件更新+写事件、事件查询 | 全参数绑定；`db=None`→`Unavailable` |
| `api` | `src/api/repair.rs`（新增） | 11 Handler、请求/响应 DTO、参数解析、（可选）前置校验层 | Handler ≤40 行、无业务状态机计算 |
| `api` | `src/api/router.rs`（追加） | `repair_routes` 注册进受保护分组 | 不改公开/既有路由与层序 |
| `state` | `src/state.rs`（追加） | `repair: Arc<RepairService>` 装配 | 既有字段语义不变 |
| 迁移 | `migrations/0004_repair_entities.sql`（新增） | 三张表 + 约束 + 索引 + 序列 | 不改写 `0001`/`0002`/`0003` |
| 测试 | `tests/repair_api.rs`（新增） | 无库降级 + `#[ignore]` 真实库用例 | 复刻 `schedule_api.rs` 范式 |

### 2.4.2 domain 层（纯规则）

- **`RepairStatus`**：七值受控枚举，`from_str`（非法→`None`）、`as_str`；`is_terminal()`（`completed`）。
- **`TransitionAction`**：`Accept`/`Start`/`RequestConfirmation`/`ConfirmCompletion`（本轮）；集中映射"动作 → (期望原状态, 目标状态, 操作者类别)"。
- **迁移判定（纯函数）**：`fn next_status(current: RepairStatus, action: TransitionAction, actor: ActorKind) -> Result<RepairStatus, RepairTransitionError>`；错误枚举 `RepairTransitionError::{NotAllowed{from,to}, WrongActor, TerminalState}`。
- **字段规则（纯函数）**：`fn validate_create(cmd: &NewRepairTicket) -> Result<(), RepairFieldError>`；长度/必填集中在此（与 DB CHECK 对齐）。
- **实体**：`RepairCategory`、`RepairTicket`、`NewRepairTicket`、`RepairTicketEvent`（领域数据，非 SQLx 行）。
- **`ActorKind`**：`StudentSelf`/`Admin`/`NonOwner` 等由 `application` 依据 `AuthContext` 归约。

### 2.4.3 application 层（用例编排 / 事务 / 授权）

- **`RepairService` 端口依赖**：`Arc<dyn RepairCategoryRepo>`、`Arc<dyn RepairTicketRepo>`、`Arc<dyn RepairEventRepo>`。
- **用例方法（概念签名）**：
  - `list_categories(actor) -> Result<Vec<CategoryView>, AppError>`
  - `create(cmd, actor) -> Result<CreatedView, AppError>`
  - `list_mine(actor, filter) -> Result<Page<RepairView>, AppError>`
  - `list_scope(actor, filter) -> Result<Page<RepairView>, AppError>`
  - `get_one(ticket_id, actor) -> Result<RepairDetailView, AppError>`
  - `list_events(ticket_id, actor) -> Result<Vec<EventView>, AppError>`
  - `transition(ticket_id, action, actor) -> Result<RepairView, AppError>`
- **授权与隔离（CLAUDE 不变量）**：
  1. 身份仅取 `actor.user_id`/`roles`/`school_id`/`campus_id`；**禁止**从请求体/查询参数取身份。
  2. 学生路径：以 `can_access_self`/`creator_id==user_id` 判定（列表查询直接以 `creator_id` 过滤）。
  3. 管理端：先判角色（`is_admin`），再判 `can_manage_scope(ticket.school_id, ticket.campus_id)`；越范围拒。
  4. 详情/事件：按角色分派——学生判本人，管理员判范围。
- **事务边界**：创建与状态迁移的事务**下沉到仓储方法**（同一 `pool.begin()`），`application` 负责编排与错误映射（沿用 §1.2.4 范式）。
- **错误映射**（`map_repo_error` 扩展）：

| 端口结果 | AppError | HTTP / error_code |
|---|---|---|
| `RepoError::Unavailable` | `service_unavailable` | 503 `SERVICE_UNAVAILABLE` |
| `RepoError::Conflict` | `coded(Conflict)`（幂等/重复） | 409 `CONFLICT` |
| `RepoError::Database` | `internal`（记 `tracing::error!`，脱敏） | 500 `INTERNAL_ERROR` |
| `TransitionOutcome::Conflict` | `coded(InvalidStateTransition)` | 409 `INVALID_STATE_TRANSITION` |
| `TransitionOutcome::NotFound` | `not_found` | 404 `NOT_FOUND` |
| 越权（非本人/越范围/非管理员） | `forbidden` | 403 `FORBIDDEN` |
| 字段规则失败 | `validation`（含 `details`） | 400 `VALIDATION_ERROR` |

### 2.4.4 infrastructure 层（SQLx 运行时仓储 / `0004` 执行）

- 分类仓储：`SELECT ... FROM repair_categories WHERE enabled AND (school_id=$1) [AND (campus_id=$1 OR campus_id IS NULL)] ORDER BY sort_order, name`（范围以学校为主；校区粒度见 R7）。
- 工单读取仓储：按 `id` 取单（含 `school_id`/`campus_id`/`creator_id` 用于隔离）；按 `(creator_id[,status])` 与 `(school_id[,campus_id][,status][,created_from/to])` 分页（`LIMIT/OFFSET`，`total` 另查 `COUNT(*)`）；排序白名单 `created_at DESC`。
- 工单写入仓储（事务）：
  - `insert_ticket`：`INSERT INTO repair_tickets(...) VALUES(...) ON CONFLICT (client_request_id) DO NOTHING`（引入幂等键时；无键则普通插入）+ `INSERT INTO repair_ticket_events(ticket_id,operator_id,old_status,new_status,remark)`（`old_status=NULL`）；`ticket_no` 由序列 + 日期生成；唯一冲突 → 可区分"编号冲突/幂等命中"。
  - `apply_transition`：事务内先 `SELECT ... FOR UPDATE`（或依赖条件更新的原子性）取工单判可见性，再 `UPDATE repair_tickets SET status=$3, updated_at=now() WHERE id=$1 AND status=$2`；`rows_affected()==0` → 再查是否存在以区分 `NotFound`/`Conflict`；命中则 `INSERT event`；两者同事务 `COMMIT`。
- 事件仓储：`SELECT ... WHERE ticket_id=$1 ORDER BY created_at ASC`。
- `map_db_error`/`pool_or_unavailable` 复用既有实现（`Unavailable`→503）；`is_unique_violation` 复用于幂等/编号冲突。
- 迁移执行：由既有 `run_migrations` 在启动时统一执行（`src/infrastructure/database.rs:22-24`），**无需新增迁移调用**。

### 2.4.5 api 层（DTO + 薄 Handler + 路由）

- **DTO（显式映射，禁止直接序列化 SQLx 实体）**：`RepairCategoryDto`、`RepairCreatedDto`、`RepairTicketDto`、`RepairTicketDetailDto`、`RepairEventDto`、`RepairEventsDto`、`PageDto<T>`。
- **Handler 薄层**：仅"解析参数 → 调服务 → DTO 转换 → 统一包络"（≤40 行，无状态机计算）。
- **前置校验层（可选，同构 `validate_schedule_query`）**：对报修的查询串（`status`/`page`/`page_size`/`created_from`/`created_to`/`school_id`/`campus_id`/`category_id`）与路径段（`ticket_id` UUID）做**鉴权前** fail-fast 校验，使非法参数在无数据库时也能返回 400（可测试性对齐 §2.7）。仅作用于报修子 Router，不影响既有层序。
- **路由注册（`router.rs` 最小改动）**：

```rust
// 新增子 Router（示意）：先 auth_guard，再最外层前置校验（与 schedule_routes 层序语义一致）
let repair_routes = Router::new()
    .route("/repair-categories", get(repair::list_repair_categories))
    .route("/repairs", get(repair::list_my_repairs).post(repair::create_repair))
    .route("/repairs/{ticket_id}", get(repair::get_repair))
    .route("/repairs/{ticket_id}/events", get(repair::list_repair_events))
    .route("/repairs/{ticket_id}/confirm-completion", post(repair::confirm_completion))
    .route("/admin/repairs", get(repair::admin_list_repairs))
    .route("/admin/repairs/{ticket_id}", get(repair::admin_get_repair))
    .route("/admin/repairs/{ticket_id}/accept", post(repair::accept_repair))
    .route("/admin/repairs/{ticket_id}/start", post(repair::start_repair))
    .route("/admin/repairs/{ticket_id}/request-confirmation", post(repair::request_confirmation))
    .route_layer(axum::middleware::from_fn_with_state(state.clone(), auth_guard))
    .route_layer(axum::middleware::from_fn(repair::validate_repair_request));
// api = public.merge(protected).merge(schedule_routes).merge(repair_routes)
```

- **请求体校验**：建议引入自定义提取器 `ApiJson<T>`（`FromRequest`），把 axum 的 `JsonRejection` 映射为 `AppError::validation`（400 + `details`），避免 axum 默认拒绝体破坏统一包络（设计要点，非逐行实现）。

### 2.4.6 不变量（Invariants）

1. Handler ≤40 行且无业务计算；状态机与校验在 `domain`/`application`。
2. 依赖单向 `api → application → domain`；`infrastructure` 实现端口；`domain` 不引用 axum/sqlx。
3. 身份唯一来源：Handler 仅从 `AuthContext` 取 `user_id`/角色/范围；禁止请求体/查询参数身份。
4. DTO 隔离：禁止直接序列化 SQLx 实体。
5. 状态受控：受控枚举 + DB CHECK 双保证；禁止字符串魔法值散落。
6. 数据库访问运行时 API：禁用 `sqlx::query!`；SQL 全参数绑定。
7. 事务原子：状态变更与事件写入同事务。
8. 最小改动：`router.rs` 不改公开/既有路由与中间件顺序；`state.rs` 不改既有装配语义；不改写既有迁移。
9. 零新增 crate；文件规模：普通文件 ≤400 行。
## 2.5 API 契约设计

### 2.5.1 响应字段最小集合（对齐 `api.md` §1.2 列表结构；字段名待评审 R8）

> `api.md` §5 缺少四个端点的响应示例，以下为**最小一致实现**的字段建议，均不新增契约外含义；须与前端/契约对齐后定稿。

| 端点 | `data` 结构（建议） |
|---|---|
| 分类查询 | `[{ "id", "name", "code"?, "sort_order"? }]` |
| 创建成功（201） | `{ "id", "ticket_no", "status", "category_id", "building", "room", "created_at" }` |
| 详情 | `{ "id", "ticket_no", "status", "category", "school_id", "campus_id", "creator_id", "building", "room", "location_detail", "description", "assignee_id"?, "created_at", "updated_at" }` |
| 事件 | `{ "items": [ { "id", "operator_id", "old_status", "new_status", "remark", "created_at" } ] }` |
| 列表（学生/管理员） | `{ "items": [...], "page", "page_size", "total" }` |

- 分页：`page` 从 1 开始；`page_size` 默认 20、上限 100；排序白名单 `created_at` 倒序（对齐 `api.md` §1.1）。
- 状态字段一律为受控字符串（`submitted` 等七值）。

### 2.5.2 状态码与 `error_code` 映射

| 场景 | HTTP | `error_code` | 备注 |
|---|---|---|---|
| 查询/状态迁移成功 | 200 | — | `ApiResponse::ok` |
| 创建成功 | 201 | — | `ApiResponse::created` |
| 未认证 | 401 | `UNAUTHORIZED` | 由 `auth_guard` 产出 |
| 无权限（学生访问管理端 / 非本人 / 越范围） | 403 | `FORBIDDEN` | 或不可见 404（口径 R4/R5/R15） |
| 资源不存在或不可见 | 404 | `NOT_FOUND`（或 `REPAIR_NOT_FOUND`，见 C-R1） | 不泄露存在性 |
| 状态冲突/非法迁移/并发/重复提交 | 409 | `INVALID_STATE_TRANSITION`（非法迁移）/`CONFLICT`（重复/通用） | 无副作用（R13） |
| 参数/格式错误 | 400 | `VALIDATION_ERROR` / `BAD_REQUEST` | 可含 `details` |
| 业务规则无法满足（如分类不可用，若采用） | 422 | `BUSINESS_RULE_VIOLATION` | 待定稿 R12 |
| 数据库不可用 | 503 | `SERVICE_UNAVAILABLE` | 不 panic |

- 错误脱敏：不含 SQL/堆栈/连接串/内部路径；`details` 仅 400 参数校验出现，401/403/404/409 不带 `details`。

### 2.5.3 契约拟改点（**待评审，本轮不改文档**）

> 以下为 spec §7.1（R1–R17）与 §7.2（C-R1–C-R11）的落点归并；实现前须先评审。**本轮在开口径确定前，一律按"建议默认 + 如实标注"处理，不单方面改变既有字段语义。**

| 编号 | 事项 | 现状（实测） | 建议默认（待确认） | 是否须先落地 |
|---|---|---|---|---|
| **C-R1** | `REPAIR_NOT_FOUND` | `api.md:77` 示例已用；`api.md` §1.4 未登记；`ErrorCode` 无变体（`src/error.rs:17-40`） | 评审通过后新增 `ErrorCode::RepairNotFound`（404）；否则统一用 `NotFound` | **是**（否则 404 无法与示例一致） |
| **C-R2** | 创建成功响应示例/编号字段名 | §5.2 仅文字"201 + 工单编号" | 补 201 示例，编号字段 `ticket_no` | 否 |
| **C-R3/C-R4/C-R5** | 分类/详情/事件响应示例 | §5 均无示例 | 按 §2.5.1 补 | 否 |
| **C-R6** | 创建幂等键 | §5.2/§13.7 未登记键名 | 明确是否用 `client_request_id` 及重复语义 | 否 |
| **C-R7** | 管理员筛选越权口径 | §5.4 未明确 | 越范围 `school_id` → 403 | 否 |
| **C-R8** | `database.md` 工单位置单字段 vs `api.md` 三字段 | 两文档不一致 | 更新 `database.md` 为三字段 | 否 |
| **C-R9** | `database.md` 新增字段（`campus_id`/`code`/`sort_order`/`client_request_id`） | 逻辑模型未含 | 若确需，同步 §2/§7 | 否 |
| **C-R10** | §5.3 状态图含 `rejected`/`cancelled` | 实现面小于图 | 仅标注"本轮覆盖主链 5 状态，P1 后置" | 否 |
| **C-R11** | 409 两码分工 | §1.4 未明确 | 非法迁移→`INVALID_STATE_TRANSITION`；重复/通用→`CONFLICT` | 否 |
| **R1** | 特性分支基线（仓库无 `develop`） | 仅 `main`/`origin/main` 等 | **沿用"直接在主分支开发"**；如要 `feature/repair` 由用户明确 | 是（未确认则停下报告） |
| **R2** | `ticket_no` 格式 | 未定 | `REP-YYYYMMDD-XXXX`（日期 + 序列），DB 唯一 | 否 |
| **R3** | 是否引入 `client_request_id` 幂等键 | 未定 | 建议**引入**（对齐 `api.md` §13.7 与 §7.2 用法） | 否 |
| **R4/R5** | 越权 403 vs 404；学生访问管理端口径 | 未定 | 已认证但无权→403；不存在/不可见→404；**列表/详情/事件/动作一致** | 否 |
| **R6** | `attachment_ids` 是否预留 | 未定 | 保留字段但不落库（不校验/不落库，不错误接受为"已存储"） | 否 |
| **R7** | 分类范围粒度（学校/校区） | `CurrentUser.campus_id` 恒 `None` | **以学校为主**（`school_id` 必填，`campus_id` 可选） | 否 |
| **R8** | 四端点响应字段 | §5 缺示例 | 按 §2.5.1 最小实现 | 否 |
| **R9** | 列表外层结构 | §1.2 已定型 | 直接采用 `items/page/page_size/total` | 否 |
| **R10** | `room` 必填性与字段长度 | 未定 | `room` 必填；`building`/`room`/`location_detail` ≤200、`description` ≤2000 | 否 |
| **R11** | 是否扩展 `seed_demo` 提供报修 demo 数据 | 现无报修数据 | 建议独立 fixture / 扩展 `seed_demo`（标注 demo、可重复装载） | 否 |
| **R12** | 分类不可用错误码 | 未定 | 404（与"不可见"一致）或 422；**须一致** | 否 |
| **R13** | 状态冲突码分工 | 两者已在 `ErrorCode` | 非法迁移→`INVALID_STATE_TRANSITION`；重复→`CONFLICT` | 否 |
| **R14** | 幂等/重复提交语义 | 未定 | 重复创建→返回已有工单（200/201）；重复迁移→409 或幂等 200（**须一致**） | 否 |
| **R15** | 管理员列表越范围 `school_id` | 未定 | 403 `FORBIDDEN` | 否 |
| **R16** | `created_from/to` 时区口径 | 未定 | 按学校时区（`schools.timezone`，默认 `Asia/Shanghai`）或 UTC；须一致并说明 | 否 |
| **R17** | 是否新增 `REPAIR_*` 细分码 | 未定 | 至少 `REPAIR_NOT_FOUND`（C-R1），其余按需 | 否 |
| **R18** | 前端契约分歧 | `repair.ts` 路径/字段与 `api.md` §5 不一致 | 前端后续对齐后端契约（**本轮不改前端**） | 否 |
| **R19** | 管理端权限精确角色 | `can_manage_scope` 纳入 `KnowledgeAdmin` | 报修管理端建议仅 `service_admin`/`system_admin` 可操作（待确认） | 否 |
| **D11** | 实际后勤对接 | BLOCKED | 本轮不涉及；不声称已对接 | — |

## 2.6 业务规则与边界

### 2.6.1 状态机允许/禁止转换表

**允许（本轮驱动）**

| 触发动作 | 触发者 | 原状态 | 新状态 |
|---|---|---|---|
| 创建报修 | 学生本人 | `null` | `submitted` |
| 受理 | 授权管理员 | `submitted` | `accepted` |
| 开始处理 | 授权管理员 | `accepted` | `processing` |
| 请求确认 | 授权管理员 | `processing` | `pending_confirmation` |
| 确认完成 | 工单本人 | `pending_confirmation` | `completed` |

**禁止（一律 409，无副作用）**

| 类别 | 示例 | 结果 |
|---|---|---|
| 跳级 | `submitted → processing`、`accepted → pending_confirmation` | 409 `INVALID_STATE_TRANSITION` |
| 终态再变更 | `completed → *` | 409 |
| 倒退 | `processing → accepted`、`pending_confirmation → processing` | 409 |
| 角色不符 | 学生执行受理；管理员执行确认完成 | 403（越权）或 409（不驱动）——口径 R4 |
| P1 未驱动 | `* → rejected`、`* → cancelled` | 本轮不提供端点（fallback 404） |

- 校验顺序：**先判可见性/权限（403/404）→ 再判状态迁移（409）**，避免向无权者泄露状态信息。

### 2.6.2 事务内"改状态 + 写事件"原子性

- 仓储 `apply_transition` 在**单个事务**内：`SELECT 工单` → 判可见性 → `UPDATE ... WHERE id=$1 AND status=$2` → `INSERT event` → `COMMIT`。
- 任一步失败（含事件插入失败）→ 事务回滚：**不得出现"状态已改但无事件"或"有事件但状态未改"**（对齐 REP-09/§4.2.2）。
- 创建路径同样事务内写"工单 + 创建事件"（`old_status=NULL`）。

### 2.6.3 幂等策略

- **创建**：若引入 `client_request_id`（R3/R14），`INSERT ... ON CONFLICT (client_request_id) DO NOTHING`；命中已有 → 返回已有工单（200/201）或 409（**须一致**）。未引入时以"短时间窗口重复内容去重"或 409 兜底。
- **状态迁移**：条件更新天然幂等——已处于目标状态时 `rows_affected()==0` → 按 R14 返回幂等 200 或 409，**不得重复写事件**。
- 幂等实现不得依赖前端；重复请求不得产生额外事件/工单。

### 2.6.4 学生本人与管理员范围隔离

| 主体 | 隔离规则 | 复用能力 |
|---|---|---|
| 学生 | 列表以 `creator_id = user_id` 过滤；详情/事件/确认完成为本人 | `CurrentUser::can_access_self`（`src/domain/user.rs:87-89`） |
| 管理员 | 列表以授权学校（本轮）/校区范围过滤；详情/动作校验工单归属在范围内 | `CurrentUser::can_manage_scope`（`src/domain/user.rs:92-100`） |
| 伪造成员字段 | 请求体/查询参数中的 `user_id`/`creator_id`/`school_id` 一律忽略 | 身份仅取 `AuthContext` |

- **口径一致性**：越权/不可见在**列表/详情/事件/动作**之间必须同一口径（R4）。

### 2.6.5 并发冲突（409）

- 乐观控制：`UPDATE ... WHERE status=期望原状态`；`rows_affected()==0` 时区分 `NotFound`（工单不存在）与 `Conflict`（状态已被并发改变）。
- 典型：两名管理员并发受理 → 一方 200、另一方 409；并发确认完成同理（REP-05…REP-09）。
- 冲突一律**不修改数据、不写事件**。

### 2.6.6 字段校验（领域 + DB 双保证）

| 字段 | 规则 | 违反结果 |
|---|---|---|
| `category_id` | 必填、合法 UUID、存在且 `enabled` 且在可见范围 | 400（缺失/非法格式）；404/422（不可用，R12） |
| `campus_id` | 可选、UUID | 400（非法格式） |
| `building` | 必填、1–200 字符 | 400 `VALIDATION_ERROR`（`details` 指明字段） |
| `room` | 必填（R10）、1–200 字符 | 400 |
| `location_detail` | 可选、≤200 字符 | 400 |
| `description` | 必填、1–2000 字符 | 400 |
| `attachment_ids` | 本轮不校验/不落库（R6） | 不因附件失败而误判成功 |
| `status`（查询） | 受控七值 | 400 |
| `page`/`page_size` | `page≥1`；`page_size` 1–100（超限拒绝或收敛，须一致） | 400 |
| `created_from/to` | `YYYY-MM-DD` | 400 |
| `ticket_id` | 合法 UUID | 400（或 404，R4） |

## 2.7 测试设计

> 对齐 `testing.md` §1：未执行/被阻塞/仅降级的验证**必须分别标注**，不得报告为真实通过。以下区分【可执行·无库】【可执行·真实库】【阻塞/待确认】。

### 2.7.1 领域状态机单测（无数据库）【可执行】

`src/domain/repair.rs` 内 `#[cfg(test)]`：受控状态集合（7 值，非法拒绝）；允许迁移矩阵（5 条主链）；禁止迁移矩阵（跳级/终态/倒退/角色不符）；字段规则（必填/长度）；`ticket_id` 非法 UUID 判定；**纯函数**（不依赖 sqlx）。

### 2.7.2 无库降级 API 测试（`tests/repair_api.rs`，死端口 `127.0.0.1:59999`）【可执行】

| 用例 | 判据 | 备注 |
|---|---|---|
| 未认证 401 | 11 端点无令牌 → 401 `UNAUTHORIZED`（含统一包络 + `request_id`） | 全部端点 |
| 参数 400 | 非法 `status` / 非法 `ticket_id`（非 UUID） / 非法 `page` / `page_size>100` / `created_from` 非日期 | 依赖**前置校验层**在鉴权前 400 |
| 数据库不可用 503 | 形态合法令牌 + 无库 → 11 端点 503 `SERVICE_UNAVAILABLE`，不 panic | 复刻 `schedule_api.rs:112-132` |
| 不存在通用 `PATCH` | 未注册路径 → fallback 统一 404（无 401） | 对齐 §5.3 禁止项 |
| 回归 | `/health` 200、（可选）`/auth/login`、课表端点行为不变 | `tests/schedule_api.rs:134-146` |

> **说明（如实标注）**：无数据库时无法完成鉴权，故"缺必填字段 400"、"越权 403/404"、"状态冲突 409"**不能在无库场景断言**，须在真实库场景验证（见 2.7.3）——不得伪报为无库通过。

### 2.7.3 真实数据库验证（`#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]`）【可执行，需沙箱】

用例合并为一个，`purge_fixtures` 自清理，自建 fixture（含 **school 范围管理员**，因 `demo_service_admin` 为 global）。

| ID | 场景 | 判据 |
|---|---|---|
| REP-01 | 学生提交有效报修 | 201 + 工单编号；状态 `submitted`；事件表有创建事件 |
| REP-02 | 必填位置缺失 | 400 `VALIDATION_ERROR`（`details` 含字段） |
| REP-03 | 学生查看本人列表 | 仅本人工单 |
| REP-04 | 学生访问他人工单 | 403/404（口径 R4）【口径待确认】 |
| REP-05 | 管理员受理 | `submitted→accepted`；新增事件 |
| REP-06 | 管理员开始处理 | `accepted→processing`；新增事件 |
| REP-07 | 请求学生确认 | `processing→pending_confirmation`；新增事件 |
| REP-08 | 学生确认完成 | `pending_confirmation→completed`；新增事件 |
| REP-09 | 非法状态跳转 | 409 `INVALID_STATE_TRANSITION`；状态与事件均不变 |
| REP-10 | 重复创建 | 幂等（返回已有）或明确 409；不产生重复工单【幂等键待确认】 |

补充：分类隔离（仅范围内 `enabled`）；管理员范围隔离（school 范围管理员不返回/不越范围操作）；事件不可变且升序；事务原子性（事件写入失败即回滚）。

### 2.7.4 干净库迁移验证【可执行】

1. `docker compose -f deploy/compose.yaml down -v` 后 `up -d`，容器健康。
2. `0001`→`0004` 依序执行成功；三张表、外键、约束（`status` 受控）、索引（三条）均建立。
3. `GET /api/v1/health` 200，既有功能无回归。

### 2.7.5 可执行 / 阻塞分类与命令

**A. 编译与格式【可执行】**（宿主 `git-bash`，工作目录 `project/backend`）
```bash
cargo fmt --all --check
cargo check --locked
cargo test --locked
```

**B. 无库降级 API 测试【可执行】**
```bash
cargo test --locked --test repair_api
```

**C. 真实数据库用例【可执行但需沙箱可达】** —— 注意宿主→Docker 端口映射被沙箱拦截，**不应经宿主端口直连**；可行方式：在容器网络内执行，或经 `docker exec` 取库通道后再运行：

```bash
# 方式一：容器内执行（容器网络内以服务名寻址 db）
docker exec -e DATABASE_URL="postgres://campuslife:change_me@db:5432/campuslife" \
  campuslife-backend cargo test --locked --test repair_api -- --ignored

# 方式二：宿主进程内集成范式 + 容器内数据库通道（既有 schedule_api.rs 范式）
#   （若宿主可经 127.0.0.1:5432 连库则：
DATABASE_URL="postgres://campuslife:change_me@127.0.0.1:5432/campuslife" \
  cargo test --locked --test repair_api -- --ignored
# 注意：宿主可能另装 PostgreSQL 18，抽查数据前须确认目标实例，避免多实例混淆）
```

判据：真实执行并记录输出（贴测试输出/迁移日志），**严禁只声称"应该能过"**。

**D. 干净库迁移验证【可执行，需 daemon】**
```bash
docker compose -f deploy/compose.yaml down -v
docker compose -f deploy/compose.yaml up -d
docker exec campuslife-db psql -U campuslife -d campuslife -c "\dt"          # 期望含三张 repair_* 表
docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT version FROM _sqlx_migrations ORDER BY version;"  # 期望含 0004
curl -fsS http://127.0.0.1:8080/api/v1/health
```
> 构建若走 buildx 因锁文件权限失败，改用 legacy builder：`DOCKER_BUILDKIT=0 docker compose ... build`。

**E. 阻塞/待确认项【阻塞】**
- 基线分支未确认（R1）→ 停下报告。
- 越权口径/幂等键/四端点响应字段/分类粒度未定稿 → 相关断言标"口径待确认"。
- 真实库 fixture 若无法在容器网络内执行 → 标"环境受限/未执行"。
- `REPAIR_NOT_FOUND` 未评审（C-R1）→ 404 码暂用 `NOT_FOUND`，标"契约待评审"。

## 2.8 安全与合规

1. **身份唯一来源**：Handler 仅从 `AuthContext`（既有 `auth_guard` 注入）取 `user_id`/角色/范围；**禁止**读取请求体/查询参数身份字段（对齐 `api.md` §1.5）。
2. **越权判定在服务端**：学生本人隔离与管理员范围隔离均在 `application` 层判定；前端隐藏不作为安全措施。
3. **SQL 参数绑定**：全部使用运行时参数绑定，禁止字符串拼接与编译期宏；禁止在错误中泄露 SQL。
4. **不泄露内部信息**：错误体脱敏（不含堆栈/连接串/路径/存在性细节）；`details` 仅参数校验错误出现；越权与不存在采用不可区分语义（403/404 一致口径）。
5. **审计事件**：每次状态迁移写 `repair_ticket_events`（操作者/原状态/新状态/时间）；结构化日志含 `request_id`，脱敏，不记录不必要敏感内容。
6. **密钥与配置**：数据库凭据仅经后端环境变量；不新增配置项；不把密钥写入源码/日志。
7. **迁移安全**：`0004` 不改写既有迁移；不写种子数据；干净库可重复执行。
8. **禁止项**：禁止通用 `PATCH status`；禁止 Handler 承载业务/直接拼 SQL；禁止 `todo!`/`panic!` 占位（非法迁移须返回可理解错误）。

## 2.9 实施步骤、验收判据与风险回滚

| 步骤 | 目标 | 主要产出 | 验收判据（可执行） | 风险 |
|---|---|---|---|---|
| **A1** | 分支与工作区 | 按 R1 确认基线（建议 `main`） | `git status` 干净；基线已确认（**未确认则停下报告**） | 基线未定 |
| **A2** | 报修数据迁移 | `migrations/0004_repair_entities.sql` | 干净库按序 `0001`→`0004` 成功；约束/外键/索引齐全；无种子；顺序 分类→工单→事件 | 误改既有迁移；外键缺失 |
| **A3** | 领域状态机纯规则 | `src/domain/repair.rs` + 单测 | 覆盖允许/禁止迁移矩阵、字段规则、非法 UUID；`domain` 不引用 sqlx | 矩阵遗漏 |
| **A4** | 端口与仓储（含事务） | `src/domain/ports.rs` 追加 + `src/infrastructure/repair_repo.rs` | SQL 全参数绑定；`db=None`→`Unavailable`；事务内条件更新按行数判冲突 | 事务未包裹 |
| **A5** | 应用服务 | `src/application/repair.rs` | 用例编排；本人/范围隔离；错误映射（400/403/404/409/503）；不暴露 SQLx 实体 | 逻辑下沉 Handler |
| **A6** | API 与 DTO | `src/api/repair.rs`（11 Handler + DTO + 前置校验） | Handler ≤40 行无业务计算；路径/方法/权限/参数对齐 `api.md` §5 | 破坏统一包络 |
| **A7** | 路由与装配 | `src/api/router.rs`、`src/state.rs`、各 `mod.rs` | 仅新增报修路由与 `repair` 字段；既有路由/中间件顺序与字段语义不变 | 过度改动 |
| **A8** | 无库降级测试 | `tests/repair_api.rs`（默认用例） | 401/400/503、fallback 404、`/health` 回归 | 伪报通过 |
| **A9** | 真实库验证 | `#[ignore]` 用例 + fixture + 自清理 | 对运行中 `campuslife-db` **实执行一次**并记录；覆盖 REP-01…REP-10（按口径可执行项） | 仅声称"应该能过"（**严禁**） |
| **A10** | 干净库迁移验证 | 迁移日志 | `down -v`→`up -d` 后 `0001`→`0004` 成功、`/health` 200、无回归 | 多实例混淆 |
| **A11** | 质量门槛 | fmt/check/test | `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked` 全通过；`git diff --stat` 无越界 | 越界改动 |
| **A12** | 交付汇报 | 文件清单/命令输出/契约逐条对照/diff 自检 | 明确列出改动文件与实测输出；未执行项标"阻塞/未执行" | 验收失真 |

**通用回滚原则**：`0004` 与报修代码相对独立于既有 auth/schedule/health 能力；不得以改动既有路由/中间件/迁移换取"整合整齐"。**只能前进**：一旦 `0004` 在共享环境执行，不得改写（修正须新迁移）。

**已知风险与应对**：基线未确认→停下报告；契约字段缺失→按 §2.5.1 最小实现并提请；越权口径未定→403 建议并保持一致；幂等键未定→建议引入 `client_request_id`；事务未包裹→条件更新 + REP-05/REP-09 覆盖；并发竞争→条件更新判 409；伪造身份→身份仅取认证上下文；误改既有迁移→仅新增 `0004`；管理员范围用例缺数据→自建 school 范围管理员 fixture；伪报→如实记录。

## 2.10 待确认决策点与缺失输入清单

> 以下均保持"待确认"，**禁止擅自定稿**；缺失时采用"对齐契约 + 安全默认 + 如实标注"。详见 §2.5.3（含 C-R1–C-R11 与 R1–R19 的落点）。

**缺失输入（需用户提供）**
1. **分支基线**：沿用主分支 / 新建 `feature/repair`（建议沿用，R1）。
2. **`ticket_no` 格式**：`REP-YYYYMMDD-XXXX`（建议）或其他（R2）。
3. **是否引入 `client_request_id` 幂等键**（建议引入，R3）。
4. **越权 403/404 口径**（含学生访问管理端、管理员越范围、访问他人工单）（R4/R5/R15）。
5. **`attachment_ids` 是否在创建请求预留**（建议保留字段不落库，R6）。
6. **分类范围粒度**（建议以学校为主，校区后置；因 `CurrentUser.campus_id` 恒 `None`，R7）。
7. **四端点响应字段**（分类/创建/详情/事件，建议见 §2.5.1，R8）。
8. **`room` 必填性与各字段长度上限**（建议见 §2.6.6，R10）。
9. **是否扩展 `seed_demo`/独立 fixture 提供报修演示数据**（建议独立 fixture 并标注 demo，R11）。
10. **`created_from`/`created_to` 时区口径**（R16）。
11. **分类不可用错误码**（404 vs 422，R12）。
12. **管理端精确角色**（仅 service/system_admin 还是含 knowledge_admin，R19）。
13. **`0004` 编号由后端负责人最终确认**（当前 spec 定为 `0004_repair_entities.sql`）。

**契约评审项（不阻塞实现，但 C-R1 须先评审）**：见 §2.5.3 的 C-R1–C-R11。

**本轮明确不做（Out of Scope）**：附件落库与校验、取消/退回/分派/重开、Agent 待确认动作与 `create_repair_ticket`、`GET /me/dashboard` 首页聚合（`repair_summary`）、BE19/BE20 课程与导入、B6/B7 AI Provider/RAG、公告/清单/评测、前端页面、`project/docs/` 契约文档改写、既有迁移改写、新增 crate。