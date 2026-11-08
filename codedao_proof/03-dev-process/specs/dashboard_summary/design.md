# CampusLife 学生首页聚合（dashboard_summary）实现方案设计

> **特性标识：** dashboard_summary
> **任务编号：** B4-S2（对应 `project/docs/task-board.md` 的 BE21；衔接已完成 B4-S1 课表查询与 B5-S1 报修第一批）
> **文档类型：** 技术设计（Design，"怎么做"；架构、接口、数据模型与业务规则，不含逐行实现）
> **需求基线：** `.codeartsdoer/specs/dashboard_summary/spec.md`（V1.0，727 行，已核实存在）
> **契约基线（以当前仓库为准）：** `project/docs/api.md`（§1.1 基础规则、§1.2 统一成功响应、§1.3 统一错误响应、§1.4 状态码与业务错误码、§1.5 角色与数据权限、§3.2 `GET /me`、§3.3 首页聚合数据、§4.2/§4.4 课表响应、§14 交付清单）、`project/docs/database.md`（§2/§3/§5/§7/§8/§9）、`project/docs/architecture.md`（§4 依赖方向、§5.3 课表查询、§7 架构约束）、`project/docs/development-rules.md`（§2.1 分层、§3 文件与函数规模、§6/§8/§9/§10/§12/§14）、`project/docs/task-board.md`（BE21、§9.1 步骤 2、§9.2）、`project/docs/testing.md`（§1/§2/§3.1/§3.2/§6/§7）、`project/docs/open-decisions.md`（D03/D05/D06/D13）
> **存量代码基线（实测，2026-11-02）：** `backend_foundation`（B1 + 包络/错误/路由/`request_id` + 迁移机制 + `0001_core_entities.sql`）、`auth_and_permission`（`auth_guard`/`AuthContext`/`CurrentUser` + `0002_auth_sessions.sql` + 验证码）、`schedule_query`（`0003_schedule_entities.sql` + 课表三端点 + `ScheduleService` + 领域纯计算 + 测试范式）、`repair_ticket`（`0004_repair_entities.sql` + 11 受保护端点 + `RepairService` + 类型化仓储 + 测试范式）、`infra_hardening`（`request_id` 的 `req_` 前缀 + `seed_demo` 独立 bin + 容器 restart 策略）、`docker_configuration`（沙箱与全栈编排）
> **本轮结论（V1.0）：** 落地 BE21——**新增 1 个受保护端点 `GET /api/v1/me/dashboard`**，在单次请求内聚合"当前登录学生"的**真实**个人信息（含学校名）、**当日课表**（复用 `ScheduleService::today_schedule`）与**报修状态汇总**（按本人 `creator_id` 计数）；未实现模块（待办/未读公告/最近公告）按契约返回 `0`/`[]` 并**显式区分"真实聚合"与"空值占位"**。**零新增迁移**（不建 `0005`、不改 `0001`–`0004`）、**零新增 crate**、**零新增配置项**。
> **约束：** 本文只做设计，**不修改任何代码或 `project/docs/` 契约文档**；分支基线、权限口径、`date` 语义、`school_name` 空值语义等未决项一律保持"待确认"，**不擅自定稿**；如确需改契约，仅在 §2.6.3 列出拟改点并提请评审。

---

# 一、需求与存量功能关系分析

本章以 `project/backend` 的**真实代码现状**（非 spec 描述）为准，逐条比对需求与存量实现的匹配程度，作为增量设计的基础。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 判定依据：功能语义与存量代码**完全或高度**重合，无需改造或仅需接入即可复用。匹配度四档：100%（直接可用）/ 75%（主体可用，需小幅修正）/ 50%（机制在、语义待补）/ 25%（仅骨架）。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 统一成功响应包络（`code(HTTP整数)/message/data/request_id`，**无 `success`**） | `ApiResponse<T>` + `ApiResponse::ok` / `created` | `src/error.rs:123-155` | 100% |
| 统一错误响应包络（`code/error_code/message/data:null/[details]/request_id`） | `ApiErrorBody` + `impl IntoResponse for ApiError` | `src/error.rs:157-167,332-345` | 100% |
| `request_id` 生成（`req_` 前缀）/沿用/响应头回显 | `RequestId::generate/parse_or_generate/is_valid` + `request_id` 中间件 | `src/error.rs:92-120`、`src/api/middleware.rs:12-25` | 100% |
| 通用业务码枚举（400/401/403/404/409/422/500/503 等） | `ErrorCode` 通用变体 | `src/error.rs:17-40,42-66,69-89` | 100% |
| 领域细分码机制（可携带任意码、HTTP 码由码推导） | `AppError::Coded{code,message}` + `AppError::coded` | `src/error.rs:199-204,257-263` | 100%（**本轮不需要新增码**，见 1.1.3） |
| 受保护路由分组 + 鉴权中间件 | `protected` 子 Router + `route_layer(from_fn_with_state(auth_guard))` | `src/api/router.rs:25-31` | 100% |
| 前置参数校验中间件范式（非法参数在鉴权前 400） | `validate_schedule_query` + `validate_query` | `src/api/schedule.rs:127-165` | 100%（可同构复刻） |
| 可信认证上下文注入与提取 | `auth_guard` → `AuthContext{user,profile}`；`AuthContext: FromRequestParts`（缺失即 401） | `src/api/auth_middleware.rs:17-45,48-78` | 100% |
| 身份与范围判定能力 | `CurrentUser::is_admin/can_access_self/can_manage_scope` | `src/domain/user.rs:76-101` | 100% |
| 惰性连接池（DB 不可用仍可启动） | `create_lazy_pool` | `src/infrastructure/database.rs` | 100% |
| 迁移机制（唯一来源、启动执行、干净库可重复） | `run_migrations` + `main.rs` 调用 | `src/infrastructure/database.rs`、`src/main.rs` | 100% |
| 运行时 SQLx 仓储 + 连接层错误映射（`db=None`/Io → Unavailable） | `pool_or_unavailable` + `map_db_error` | `src/infrastructure/schedule_repo.rs:16-28`、`src/infrastructure/repair_repo.rs:22-33` | 100% |
| 端口 trait + 仓储错误类型 | `#[async_trait]` 端口 + `RepoError{Unavailable,Conflict,Database}` + `RepoResult` | `src/domain/ports.rs:55-64` | 100% |
| 仓储错误 → `AppError` 映射（`Unavailable`→503） | `map_repo_error` | `src/application/schedule.rs:246-256`、`src/application/repair.rs:250-260` | 100% |
| **当日课表领域视图与纯计算** | `ScheduleService::today_schedule` + `TodayView{date,teaching_week,semester,courses}` | `src/application/schedule.rs:117-139,56-63` | 100%（可直接复用） |
| 课表课程元素结构（§4.4 同构字段） | `CourseItemDto` + `to_course_item` | `src/api/schedule.rs:48-60,244-257` | 100%（可直接复用结构） |
| 课表响应 DTO 转换 | `TodayDataDto` | `src/api/schedule.rs:70-76,259-266` | 100% |
| 无当前学期错误语义（可识别用于降级） | `AppError::Coded(ErrorCode::ScheduleSemesterNotFound)` | `src/application/schedule.rs:181-189,258-275` | 100%（**错误码可识别**，支撑部分降级） |
| 学校/校区/用户/角色/学生资料表 | `0001_core_entities.sql`（含 `schools(id,name,code,timezone)`） | `migrations/0001_core_entities.sql:6-56` | 100% |
| 报修工单表与 `(creator_id,status,created_at)` 索引 | `repair_tickets` + `idx_repair_tickets_creator_status_created` | `migrations/0004_repair_entities.sql:29-64,56-58` | 100%（**计数可走既有索引**，见 1.2.6） |
| 报修受控状态枚举 | `RepairStatus`（七值） | `src/domain/repair.rs` | 100% |
| 报修仓储（按本人过滤、范围过滤） | `RepairTicketRepo::{list_by_creator,list_by_scope,...}` | `src/domain/ports.rs:130-149` | 75%（**无"按状态计数"能力**，见 1.1.2） |
| 学生资料读取 | `IdentityRepo::load_profile`（`campus_id` 固定 `None`） | `src/domain/ports.rs:83-87`、`src/infrastructure/auth_repo.rs:219-245` | 100%（经 `AuthContext.profile` 获得） |
| 应用共享状态装配 | `AppState{config,db,auth,schedule,repair,captcha}` + `AppState::new/with_captcha_issuer` | `src/state.rs:30-107` | 100% |
| 无库降级 HTTP 集成测试范式（死端口 + 随机端口 + `axum::serve` + `reqwest`） | `test_state()` / `spawn_server_with()` | `tests/schedule_api.rs:21-47` | 100%（可同构复刻） |
| 真实数据库用例标注范式（`#[ignore]` + `purge_fixtures` 自清理 + 自建 fixture + 合并单用例） | `schedule_contract_isolation_and_section_errors_with_real_database` | `tests/schedule_api.rs:170-198,386-518` | 100% |
| 演示种子（幂等 upsert；`demo_student`/`demo_service_admin`/`demo_knowledge_admin`） | `seed_demo` 独立 bin | `src/bin/seed_demo.rs` | 75%（学校 `DEMO`/学生 `demo_student` 可复用；**无学期/课表/报修数据**，真实库用例需自建 fixture） |

**结论：** dashboard 所需的**横切底座（包络 / `error_code` / `request_id` / 路由与鉴权 / 身份上下文 / 连接池与迁移 / 端口与仓储 / 测试范式）已全部就绪**；`0001` 提供 `schools`（含 `name`）、`0003` 提供课表查询路径与 `ScheduleService::today_schedule`、`0004` 提供 `repair_tickets` 与按本人过滤的索引。本轮**无需重构底座**，主要是**"1 个聚合端点 + 1 个聚合服务 + 2 项只读取数扩展 + 1 处路由与 `state.rs` 最小装配 + 测试"**。

### 1.1.2 需要扩展的功能

> 判定依据：存量已有机制主体，但需求语义尚未覆盖，需在**不破坏既有契约与中间件顺序**的前提下做增量改造。

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---|---|---|---|
| 按本人 + 状态的报修计数（一次聚合查询） | `RepairTicketRepo` 仅 `list_by_creator`（分页列表 + 单独 `COUNT(*)` 总数），**无按状态分组计数** | **差异**：现有端口只能"取某一状态的分页列表"，若以列表长度近似计数会产生 N+1 且受分页上限影响；无一次 `GROUP BY status` 能力 | 在 `domain/ports.rs` **追加只读方法/端口**：一次查询返回 `(status, count)` 集合（**不新增表、不新增迁移**）；具体归属见 §2.4 |
| 按 `school_id` 取学校名称 | `schools` 表存在；**当前无任何学校读取端口** | **差异**：无"按 id 取 name"的只读能力；`GET /me` 实现亦未返回 `school_name`（`src/api/auth.rs:76-88,239-255`），属既有差异 | 新增 1 个只读端口 + SQLx 实现（单表主键读取）；见 §2.4 |
| `state.rs` 装配首页聚合服务 | `AppState{config,db,auth,schedule,repair,captcha}`（`src/state.rs:30-39`） | **差异**：无 `DashboardService` 及其端口/仓储实例 | 在 `AppState` **新增**字段 `dashboard: Arc<DashboardService>`，装配新增只读仓储（持 `db` 克隆）+ 复用既有 `schedule`；既有字段语义不变 |
| 复用课表元素 DTO 与"校园本地今天" | `CourseItemDto`/`to_course_item`（`src/api/schedule.rs:48-60,244-257`）、`today_local`（`src/api/schedule.rs:25-27`，私有） | **差异**：`to_course_item`/`today_local` 为私有函数，跨模块不可达 | 将二者**提升可见性**为 `pub(crate)`（不改逻辑），供 dashboard 复用，**避免课表元素字段漂移**；属小范围公共文件改动（§2.5.1 逐文件声明） |
| 聚合错误语义与部分降级 | `map_repo_error`（各 application 文件各持一份，`db=None`→503）；`ScheduleService` 无学期→`SCHEDULE_SEMESTER_NOT_FOUND`（404） | **差异**：无"识别无学期并降级"的编排；无"数据库错误不得伪装空数据"的聚合级判定 | `DashboardService` 编排：识别 `ScheduleSemesterNotFound` → `today_schedule=[]`（200）；其余仓储错误照常上抛（503/500）；见 §2.7 |
| 首页聚合 API 集成测试 | `tests/schedule_api.rs`/`tests/repair_api.rs` 已建立无库降级 + `#[ignore]` 范式 | **差异**：无 dashboard 用例 | 新增 `tests/dashboard_api.rs`，复刻 `test_state()`/`spawn_server_with()` 范式（`tests/schedule_api.rs:21-47`） |
| 真实库 fixture（本人课表 + 本人/他人报修） | `seed_demo` 无学期/课表/报修数据（`src/bin/seed_demo.rs`） | **差异**：`demo_student` 无课表与工单，无法直接断言聚合结果 | 真实库用例**自建 fixture**（学期 + 节次 + 本人课程 + 本人/他人工单），结束时清理（§2.8） |

### 1.1.3 需要新增的功能或接口

> 判定依据：存量代码**完全没有**对应实现。按业务模块分组，标注输入 / 输出 / 核心逻辑与依赖关系。

**（A）领域值对象与投影纯规则（`domain` 层，无 SQL/HTTP 依赖）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 报修状态计数条目 | `status` + `count` | `RepairStatusCount` | 值对象，来自仓储只读查询 | `domain::repair::RepairStatus` |
| 报修状态汇总（三键） | `&[RepairStatusCount]` | `RepairSummary{submitted,processing,pending_confirmation}` | **纯函数**：仅提取 `submitted`/`processing`/`pending_confirmation`，其余状态（`accepted`/`completed`/`rejected`/`cancelled`）忽略；缺失键计 `0` | 无 |
| 首页资料值对象 | `display_name` / `school_name` | `DashboardProfile` | 值对象（均 `Option<String>`），承载空值语义 | 无 |

**（B）只读端口与 SQLx 实现（`domain/ports.rs` 追加端口；`infrastructure/dashboard_repo.rs` 实现）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 学校名只读端口 | `school_id: Uuid` | `RepoResult<Option<String>>` | 主键单表读取 `name`；不存在返回 `None`（不泄露存在性） | `pool_or_unavailable`/`map_db_error` |
| 本人报修计数只读端口 | `creator_id: Uuid` | `RepoResult<Vec<RepairStatusCount>>` | 一次 `GROUP BY status`；**恒以 `creator_id` 限定** | 同上 |

**（C）首页聚合应用服务（`application/dashboard.rs`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `DashboardService` | `CurrentUser` + `Option<Profile>` + `date` | `Result<DashboardView, AppError>` | 编排"学校名取数 → 复用 `ScheduleService::today_schedule` → 报修计数 → 汇总投影"；**部分降级**与错误映射 | 只读端口 + `ScheduleService` + `domain::dashboard` |

**（D）首页聚合 API（`api/dashboard.rs` + `router.rs`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 1 个薄 Handler | HTTP 请求 + `AuthContext` | 统一包络（DTO） | 参数解析/校验、调用服务、DTO 转换；**无聚合计算** | `DashboardService` |
| 请求/响应 DTO | — | 序列化结构 | 显式 DTO；`today_schedule` **复用** `CourseItemDto`；**禁止直接序列化 SQLx 实体** | `serde` |
| 查询串前置校验（可选） | 查询串 | 400 或放行 | 非法 `date` 在鉴权前 fail-fast（同构 `validate_schedule_query`） | `parse_iso_date` |
| 路由注册 | 子 Router | 1 条受保护路由 | 复用 `auth_guard` | `build_router` |

**（E）测试（`tests/dashboard_api.rs`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 领域投影单测 | 状态计数集合 | 三键断言 | 纯函数用例（`domain::dashboard` 内 `#[cfg(test)]`） | 无 |
| 无库降级用例 | 请求 + 死端口状态 | 401/400/503/404 断言 | 复刻 `schedule_api.rs` 范式 | `test_state`/`spawn_server_with` |
| `#[ignore]` 真实库用例 | 请求 + 真实库 | 字段级断言 | 自建 fixture + 自清理；覆盖真实聚合/隔离/降级/身份伪造 | `campuslife-db` |
| 干净库迁移回归 | 空库 + 迁移 | `0001`→`0004` 依序成功 | **本轮无新迁移**，为回归验证 | compose 沙箱 |

## 1.2 存量功能详细分析

> 本节对 1.1.1 的深入解读，聚焦"接口契约 / 业务规则 / 扩展点 / 约束"四个维度；不做逐行代码解读，不复述注释。

### 1.2.1 统一包络与错误模型（`src/error.rs`）——**对当前包络 / `error_code` / `request_id` 的核对结论**

- **接口契约（成功）**：`ApiResponse<T>{code:u16, message:String, data:T, request_id:String}`；`ok`→200、`created`→201（`src/error.rs:123-155`）。**无 `success` 字段**；**成功响应不含 `error_code`**（`src/error.rs:475-490` 测试断言）。
- **接口契约（错误）**：`ApiErrorBody{code:u16, error_code:String, message, data:Option<Value>=null, details(可选), request_id}`；`details` 仅参数校验错误出现（`src/error.rs:157-167,306-314`）；`ApiError::into_response` 由 `error.error_code().as_str()` 与 `error.status_code()` 产出（`src/error.rs:332-345`）。
- **`request_id`**：服务端 `generate()` 带 `req_` 前缀；客户端 `x-request-id` 非空、≤128、仅字母数字与 `-_` 时原样沿用；响应头回显（`src/error.rs:92-120`、`src/api/middleware.rs:12-25`）。
- **业务码核对结论**：`ErrorCode`（`src/error.rs:17-40`）已含通用码 `BadRequest/ValidationError/Unauthorized/Forbidden/NotFound/Conflict/InvalidStateTransition/BusinessRuleViolation/RateLimited/InternalError/ServiceUnavailable/UpstreamTimeout` 与领域码 `Auth*`/`Schedule*`。**无 `Dashboard*` 变体，且本轮不需要**——dashboard 的全部错误可复用既有通用码（400/401/403/404/500/503）。
- **错误表达扩展点**：`AppError::Coded{code,message}` 可携带任意 `ErrorCode` 且 HTTP 码由该码推导（`src/error.rs:199-204,265-276`）。**结论：dashboard 若不新增领域码，则仅用 `AppError::{validation,unauthorized,forbidden,service_unavailable,internal}` 即可；识别"无学期"时只读 `error.error_code()`（`Code::ScheduleSemesterNotFound`），不修改既有错误模型**。
- **约束**：`AppError::details` 仅对 `BadRequest`/`Validation` 返回 Some，其余一律 `None`（`src/error.rs:306-314`）——dashboard 的 401/403/503 响应**不得**携带 `details`；`date` 非法的 400 **可**携带 `details`（并应指明字段 `date`）。

### 1.2.2 认证上下文与受保护路由（`src/api/auth_middleware.rs`、`src/api/router.rs`）

- **接口契约**：`AuthContext{user:CurrentUser, profile:Option<Profile>}` 由 `auth_guard` 注入；实现 `FromRequestParts`，缺失即 401 `UNAUTHORIZED`（`src/api/auth_middleware.rs:17-45,48-78`）。
- **令牌解析**：仅接受 `Authorization: Bearer <token>`，空令牌即拒绝（`src/api/auth_middleware.rs:80-90`）。
- **路由现状**：`build_router`（`src/api/router.rs:21-111`）分四组经 `merge` 合并（`src/api/router.rs:98-101`）：
  - `public`（`src/api/router.rs:33-49`）：`/health`、`/health/database`、`/auth/login`、`/auth/captcha`、`/auth/register`、`PATCH /me` 显式 404、报修 PATCH 显式 404。
  - `protected`（`src/api/router.rs:25-31`）：`GET /me`、`POST /auth/logout`；叠加 `route_layer(from_fn_with_state(auth_guard))`。
  - `schedule_routes`（`src/api/router.rs:52-60`）：3 条课表路由；先 `auth_guard` 后 `validate_schedule_query`（后添加的层在外层、先执行 → **查询参数校验先于鉴权**）。
  - `repair_routes`（`src/api/router.rs:63-96`）：11 条报修路由；先 `auth_guard` 后 `validate_repair_request`。
  - `fallback(not_found)` → 统一 404 包络（`src/api/router.rs:130-133`）。
- **层序语义（关键）**：`route_layer` 多次调用时**后添加的层在外层、先执行**（`src/api/router.rs:56-60,92-96`）。**这是本设计新增"dashboard 查询参数前置校验层"可复用的机制**。
- **约束**：dashboard 必须受 `auth_guard` 保护；公开路由与既有分组行为**不变**；`PATCH /me` 仍显式 404。

### 1.2.3 身份与范围判定（`src/domain/user.rs`）

- **`CurrentUser`**：`user_id`/`username`/`roles:Vec<RoleAssignment>`/`school_id`/`campus_id`（`src/domain/user.rs:66-74`）。
- **`is_admin()`**：服务/知识库/系统管理员为真（`src/domain/user.rs:81-84`）——用于 §2.7 的权限口径（D-D1）。
- **`can_access_self(target)`**：学生本人隔离（`src/domain/user.rs:86-89`）——dashboard 本人隔离以 `user_id` 直接作过滤键即可。
- **`Profile`**：`student_no`/`display_name`/`school_id`/`campus_id`/`college`/`major`/`grade`（`src/domain/user.rs:104-113`）。
- **约束（重要）**：`CurrentUser.campus_id` 因 `student_profiles` 无 campus 列、`load_profile` 固定 `campus_id=None`（`src/infrastructure/auth_repo.rs:219-245`），**恒为 `None`**——故 dashboard 的学校名只依赖 `school_id`，不涉及校区粒度（与本轮"仅按 `school_id` 取学校名"一致）。

### 1.2.4 课表服务与响应 DTO（复用点）

- **`ScheduleService::today_schedule(student_id, date, week_type) -> Result<TodayView, AppError>`**（`src/application/schedule.rs:117-139`）：
  - `TodayView{date, teaching_week, semester: SemesterRef, courses: Vec<ScheduleCourse>}`（`src/application/schedule.rs:56-73`）。
  - `ScheduleCourse{id, course_name, weekday, start_section, end_section, start_time, end_time, classroom, teacher, week_type}`（`src/application/schedule.rs:42-54`），已按 `(weekday, start_section)` 升序排序（`src/application/schedule.rs:129`）。
  - 无当前学期时 `semester_on` 返回 `AppError::Coded(ErrorCode::ScheduleSemesterNotFound, "当前没有可用的学期")`（`src/application/schedule.rs:181-189`）；数据库不可用时 `find_current_on` 返回 `RepoError::Unavailable` → `AppError::service_unavailable`（`src/application/schedule.rs:185,246-256`）。
- **课表元素 DTO**：`CourseItemDto{id,course_name,weekday,start_section,end_section,start_time,end_time,classroom,teacher,week_type:&'static str}`（`src/api/schedule.rs:48-60`）与 `api.md` §4.4 `courses` 元素一致；`to_course_item` 为**私有**转换函数（`src/api/schedule.rs:244-257`）。
- **`today_local()`**：固定 `+08:00` 计算的"校园本地今天"，**私有**（`src/api/schedule.rs:25-27`）。
- **复用结论**：dashboard 直接以 `state.schedule.today_schedule(user.user_id, date, None)` 取当日课表；`today_schedule` 元素**复用 `CourseItemDto` 结构与 `to_course_item`**（提升为 `pub(crate)`）；"今天"复用 `today_local`（提升为 `pub(crate)`）。**不复制字段、不改课表逻辑。**

### 1.2.5 报修仓储与受控状态（计数取数）

- **受控状态**：`RepairStatus` 七值 `submitted/accepted/processing/pending_confirmation/completed/rejected/cancelled`（`src/domain/repair.rs`）；DB 侧有 `CHECK` 约束（`migrations/0004_repair_entities.sql:47-49`）。
- **现有端口**：`RepairTicketRepo::{create,find_by_id,list_by_creator,list_by_scope,apply_transition}`（`src/domain/ports.rs:130-149`）；`list_by_creator` 只支持"可按单个状态过滤的分页列表"，**无按状态分组计数**。
- **约束**：不得以"逐状态列表长度"实现计数（违反 `spec.md` §4.1 禁止 N+1 与"一次聚合查询"要求）；须新增一次 `GROUP BY status` 的只读能力（§2.4）。

### 1.2.6 迁移与索引现状（**不新增迁移的论证**）

- 现有迁移：`0001_core_entities.sql`（`schools`/`campuses`/`users`/`user_roles`/`student_profiles`）、`0002_auth_sessions.sql`、`0003_schedule_entities.sql`（`semesters`/`section_times`/`course_schedules`）、`0004_repair_entities.sql`（`repair_categories`/`repair_tickets`/`repair_ticket_events`）。
- **既有索引覆盖性核对（结论：已覆盖本轮全部查询模式）**：

| 本轮查询 | 依赖索引 | 迁移位置 |
|---|---|---|
| 取学校名（按 `schools.id`） | 主键索引（`id uuid PRIMARY KEY`） | `0001:6-13` |
| 取本人当日课表（`student_id`+`semester_id`+`weekday`） | `idx_course_schedules_student_semester_weekday` | `0003:59-60` |
| 取当前学期（`date BETWEEN start_date AND end_date`） | `idx_semesters_school_id`（范围扫描 + 排序，数据量小） | `0003:20` |
| 本人报修按状态计数（`creator_id` + `GROUP BY status`） | `idx_repair_tickets_creator_status_created(creator_id, status, created_at DESC)`（前缀列命中） | `0004:56-58` |

- **约束**：`0001`–`0004` **禁止改写**（迁移不可变）；本轮**不新增任何迁移**（不建 `0005`、不加表/列/约束）。若后续确需索引优化，编号顺延为 `0005_*.sql`，且须先更新 `database.md` 并评审（`database.md` §10 变更流程）——**本轮不触发此路径**。

### 1.2.7 状态装配、依赖与测试现状

- **`AppState`**：`#[derive(Clone)]` 只读共享状态，`AppState::new/with_captcha_issuer` 同步装配惰性连接池与各服务（`src/state.rs:30-107`）；`db=None` 时不 panic，调用期由仓储返回 `Unavailable`。
- **依赖（`Cargo.toml`）**：`axum 0.8.9`、`tokio`、`tower-http`、`sqlx 0.9`（**禁用 `sqlx::query!` 编译期宏**）、`pgvector`、`reqwest`、`uuid`、`chrono`、`serde/serde_json`、`thiserror`、`anyhow`、`tracing`、`dotenvy`、`argon2`、`image`/`imageproc`/`moka`/`base64`/`rand`/`ab_glyph`；edition 2024。**dashboard 所需 UUID/日期/serde 由既有依赖承担——本轮零新增 crate。**
- **测试范式**：`tests/schedule_api.rs`（`test_state()` 死端口 `127.0.0.1:59999` + `spawn_server_with()` 随机端口 + `reqwest`；`#[ignore]` 真实库合并用例含 `purge_fixtures`/`seed_fixture`/`login`），`tests/repair_api.rs` 同构。**约束**：无库用例用 `127.0.0.1:0` 随机端口，不复用固定端口；真实库用例合并为一个并自清理。

### 1.2.8 契约现状核对结论（`api.md` §3.3 缺口）

| 项 | 实测现状 | 对本轮影响 |
|---|---|---|
| `api.md` §1.2/§1.3/§1.4 包络 | 成功 `code(HTTP整数)/message/data/request_id`（无 `success`）；错误 `code/error_code/message/data:null/[details]/request_id`；`request_id` 带 `req_` 前缀（`project/docs/api.md:32-141`） | dashboard 响应**必须**遵循该包络，不得沿用旧 `success` 字段 |
| `api.md` §1.4 领域码表 | 仅登记 `AUTH_*`/`SCHEDULE_*`（`project/docs/api.md:132-141`）；**无 `DASHBOARD_*`** | 本轮全部错误复用通用码（400/401/403/500/503），**无需新增领域码** |
| `api.md` §3.3 字段结构 | 已给 `profile`/`today_schedule`/`todo_summary`/`repair_summary`/`unread_announcement_count`/`recent_announcements` 六部分建议（`project/docs/api.md:279-296`） | dashboard `data` 结构据此实现 |
| `api.md` §3.3 `today_schedule` 元素 | 仅写 `[]`，**未定义元素结构** | 与 `§4.4` 课表元素**同构**（C-D2 拟改点，见 §2.6.3） |
| `api.md` §3.3 `profile.school_name` 空值 | 未说明空值语义 | 按 C-D1 建议：无学校记录时 `null`；缺资料时 `display_name` 退化为用户名 |
| `api.md` §3.3 `date` 参数 | 示例 `?date=2026-10-30`，**未定义语义** | 按 C-D4 建议：可选、缺省本地当天、格式 `YYYY-MM-DD`、非法 400（D-D2） |
| `api.md` §3.3 权限列 | 表中标注"学生"（`project/docs/api.md:200`） | 管理员口径待定（D-D1），建议仅学生 + 管理员 403 |
| `api.md` §3.3 未实现模块 | 有"尚未实现的模块返回空数组/零值"总则（`project/docs/api.md:296`） | 字段级"空值占位"标注待评审（C-D3） |
| `api.md` §3.2 与实现差异 | §3.2 `GET /me` 契约含 `school_name`（`project/docs/api.md:268`），实现 `MeData` **未返回**（`src/api/auth.rs:76-88,239-255`） | 属**既有**差异，非本轮引入；本轮不为 dashboard 修复 `GET /me`（D-D10） |
| `api.md` §4.4 课表元素 | 已定义 `courses` 元素字段（`project/docs/api.md:398-420`） | dashboard `today_schedule` 直接对齐该结构 |
| `api.md` §4.2 `today` 语义 | `today` 允许可选 `date`，缺省当前日期（`project/docs/api.md:373`） | dashboard `date` 语义与之对齐（C-D4） |

**结论：** dashboard 契约存在多处"字段/结构/口径"缺口，均属**拟修改或待确认**；本轮按"最小一致实现 + 建议默认 + 如实标注"处理，**不擅自改文档、不擅自定稿**。

---
# 二、增量设计方案

本章将需求转化为可落地的技术方案，先整体后局部；每个方案决策附带选择理由；不罗列多方案而不做选择。

## 2.1 实现模型

### 2.1.1 上下文视图

dashboard 组件对上游仅暴露 1 个 HTTP 端点，对下游依赖 PostgreSQL 与既有认证/课表组件；不引入外部服务、消息队列或缓存。

```plantuml
@startuml
skinparam componentStyle rectangle
actor "学生" as STU
actor "运维/测试" as OPS

component "前端学生首页\n(FE04)" as FE
rectangle "首页聚合组件 DashboardService\n(application/domain)" as CORE
component "认证与权限\n(auth_guard + AuthContext)" as AUTH
component "课表业务组件\n(ScheduleService, B4-S1)" as SCH
database "PostgreSQL\nschools / repair_tickets /\nsemesters / course_schedules / section_times" as DB
component "cargo / compose 沙箱" as CI

STU --> FE : 打开首页
FE --> CORE : GET /me/dashboard?date= (Bearer)
CORE -> AUTH : 取可信 user_id / 角色 / 资料（只读）
CORE -> SCH : 复用 today_schedule(本人)
CORE --> DB : 只读（学校名 / 本人工单计数）
CORE ..> FE : 统一包络(code/message/data/request_id)
OPS --> CORE : 探活 / 排障
CI --> CORE : cargo check/test/fmt
@enduml
```

> 说明：聚合一律经服务端隔离过滤；认证组件以"身份来源"出现，课表组件以"被复用的应用服务"出现，均不展示内部结构；调用频率为"每次前端首页加载 1 次"，无跨进程通信与中间件。

### 2.1.2 服务/组件总体架构

采用既有**同构四件套**：`api`（薄 Handler + DTO）→ `application`（`DashboardService` 编排）→ `domain`（只读端口 + 汇总投影纯函数），`infrastructure` 实现端口；`state` 装配；`router` 仅追加 1 条受保护路由。

```plantuml
@startuml
skinparam componentStyle rectangle
skinparam packageStyle rectangle

package "api" {
  [dashboard::dashboard_handler] as H
  [dashboard::DashboardQuery/DTO] as DTO
  [schedule::CourseItemDto] as CID
  [router::dashboard_routes] as R
}
package "application" {
  [dashboard::DashboardService] as SVC
  [schedule::ScheduleService] as SSVC
}
package "domain" {
  [dashboard::project_repair_summary] as PROJ
  [dashboard::RepairSummary/DashboardProfile] as VO
  [ports::SchoolRepo] as P1
  [ports::RepairSummaryRepo] as P2
  [ports::RepairStatusCount] as V1
}
package "infrastructure" {
  [dashboard_repo::SqlxSchoolRepo] as I1
  [dashboard_repo::SqlxRepairSummaryRepo] as I2
}

R --> H
H --> SVC : 调用用例
H ..> DTO
DTO ..> CID : 复用课表元素结构
SVC --> P1
SVC --> P2
SVC --> SSVC : 复用当日课表
SVC --> PROJ
PROJ ..> VO
I1 ..|> P1 : 实现
I2 ..|> P2 : 实现
@enduml
```

**组件职责与依赖方向**（`api` → `application` → `domain`；`infrastructure` 实现 `domain` 端口）：

| 组件 | 职责 | 依赖 |
|---|---|---|
| `api/dashboard.rs::dashboard_handler` | 解析 `date`、调用 `DashboardService`、DTO 转换；**无聚合计算** | `DashboardService`、`AuthContext` |
| `api/dashboard.rs` 前后置校验 | `date` 前置校验（鉴权前 400）；DTO 定义 | `domain::schedule::parse_iso_date` |
| `application/dashboard::DashboardService` | 编排取数、部分降级、错误映射 | 只读端口 + `ScheduleService` + `domain::dashboard` |
| `domain/dashboard` | 三键汇总投影纯函数、资料/汇总值对象 | `domain::repair::RepairStatus`（无 sqlx/axum） |
| `domain/ports` | `SchoolRepo`、`RepairSummaryRepo` 只读端口 + `RepairStatusCount` | 无 |
| `infrastructure/dashboard_repo` | SQLx 运行时 API 实现只读端口 | `pool_or_unavailable`/`map_db_error` |

**不新增配置项**：校园本地日期沿用既有固定 `+08:00` 口径（D-D7），`AppConfig` 不变。

### 2.1.3 实现设计文档（流程分支 / 部分降级）

dashboard 为**无状态只读聚合**，无状态机；其核心是"三源取数 + 部分降级"的流程分支，且必须区分"无数据（降级）"与"数据库错误（失败）"。

```plantuml
@startuml
start
:auth_guard 注入 AuthContext(401 由此产生);
:(可选) 前置校验 date 非法 → 400 VALIDATION_ERROR;
:解析 date（缺省校园本地当天）;
group 权限口径(D-D1 建议：仅学生)
  if (is_admin?) then (是)
    :403 FORBIDDEN;
    stop
  endif
end
:取学校名(本人 school_id);
note right: school_id=None → 不查库，school_name=None
:today_schedule = ScheduleService.today_schedule(user_id,date,None);
if (课表结果) then (Ok)
  :courses 直接使用;
elseif (错误码 == SCHEDULE_SEMESTER_NOT_FOUND)
  :today_schedule = [] (部分降级, 仍 200);
else (其他错误: Unavailable/Internal)
  :上抛 503/500 (禁止伪装空数组);
  stop
endif
:repair_summary = project_repair_summary(count_by_creator(user_id));
note right: 一次 GROUP BY status；<—DB Unavailable → 503
:组装 DashboardView(profile/today_schedule/repair_summary
+ 未实现占位 todo=0/unread=0/recent=[]);
:200 + ApiResponse::ok;
stop
@enduml
```

**关键分支与处理策略：**

| 分支 | 触发条件 | 处理策略 | 结果 |
|---|---|---|---|
| 未认证 | 缺失/无效令牌 | `auth_guard` 拒绝 | 401 `UNAUTHORIZED` |
| `date` 非法 | 非 `YYYY-MM-DD`/越界 | 前置校验（鉴权前）或 Handler 内 | 400 `VALIDATION_ERROR`（`details.field=date`） |
| 非学生（若口径为仅学生） | `is_admin()` 为真 | 服务层拒绝 | 403 `FORBIDDEN` |
| 无当前学期 | 课表返回 `ScheduleSemesterNotFound` | **部分降级** `today_schedule=[]` | 200 |
| 缺学生资料/学校记录 | `profile=None` / 无 `schools` 行 | `display_name` 退化用户名 / `school_name=null` | 200 |
| 数据库不可用 | `db=None` 或连接层失败 | 照常上抛 | 503 `SERVICE_UNAVAILABLE` |
| 子查询内部错误 | SQL 执行异常（非"无数据"） | 记录脱敏日志后上抛 | 500 `INTERNAL_ERROR` |
| 未注册方法/路径 | `POST/PATCH /me/dashboard` | `fallback(not_found)` | 404 `NOT_FOUND` |

## 2.2 接口设计

### 2.2.1 总体设计

- **接口分类**：本轮仅 1 个**聚合查询**接口（GET），属"读接口"，无写接口。
- **稳定性等级**：**实验（Experimental）**——`today_schedule` 元素结构与"未实现占位"语义尚待契约评审（C-D2/C-D3），评审定稿后升为"稳定"。
- **版本策略**：沿用 `/api/v1` 前缀；字段语义破坏性变更须升级 `/api/v2`（`api.md` §1.1）。
- **接口继承体系**：无（单接口）。
- **变更策略**：`today_schedule` 元素一旦与 `GET /schedule/today` 对齐，任一方字段变更须同步（`api.md` §13；C-D2）。

| 序号 | 方法 | 路径 | 权限 | 稳定性 | 本轮 |
|---|---|---|---|---|---|
| 1 | GET | `/api/v1/me/dashboard` | 学生（口径见 D-D1） | 实验 | ✅ |

### 2.2.2 接口清单

#### 接口 1：`GET /api/v1/me/dashboard`

**接口签名（Rust 表达，供实现对照）**

```
#[derive(Deserialize)]
struct DashboardQuery { date: Option<String> }

async fn dashboard(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<DashboardQuery>,
    context: AuthContext,
) -> Result<Json<ApiResponse<DashboardDataDto>>, ApiError>

// 应用层（不依赖 axum）
impl DashboardService {
    async fn load(
        &self,
        user: &CurrentUser,
        profile: Option<&Profile>,
        date: NaiveDate,
    ) -> Result<DashboardView, AppError>;
}
```

**业务说明**：在单请求内聚合当前登录学生本人的 `profile`（含 `school_name`）、`today_schedule`（复用课表服务）、`repair_summary`（本人三键计数），并对未实现模块返回契约允许的空值/零值。**只读、幂等，无写入副作用。**

**请求参数**

| 参数 | 位置 | 类型 | 必填 | 语义（D-D2 建议默认） |
|---|---|---|:--:|---|
| `date` | query | string | 否 | `YYYY-MM-DD`；缺省取校园本地当天；非法 → 400 |

**前置条件**：携带有效 `Authorization: Bearer`；身份字段（`user_id`/`student_id`）**不得**经请求传入。

**后置条件**：无数据写入；返回 200 聚合视图（部分字段可能为降级空值）。

**异常映射**：见 §2.6.2。

**调用示例（真实调用形态）**

```http
GET /api/v1/me/dashboard?date=2026-10-30 HTTP/1.1
Host: api.campuslife.local
Authorization: Bearer <access_token>
x-request-id: trace-001
```

```json
{
  "code": 200,
  "message": "请求成功",
  "data": {
    "profile": { "display_name": "演示学生", "school_name": "示例学校" },
    "today_schedule": [
      { "id": "b1…", "course_name": "数据结构", "weekday": 1,
        "start_section": 1, "end_section": 2, "start_time": "08:00",
        "end_time": "09:40", "classroom": "教学楼 A101",
        "teacher": "张老师", "week_type": "every" }
    ],
    "todo_summary": { "incomplete_checklist_items": 0 },
    "repair_summary": { "submitted": 2, "processing": 1, "pending_confirmation": 0 },
    "unread_announcement_count": 0,
    "recent_announcements": []
  },
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

## 2.3 数据模型

### 2.3.1 设计目标

1. **非持久化视图**：`DashboardView` 为聚合过程产出的只读视图，**不落库**，`domain` 无对应表。
2. **领域对齐**：值对象术语与 `spec.md` §2/§6.1 一致（`RepairSummary`/`DashboardProfile`/`today_schedule` 元素与课表同构）。
3. **隔离约束**：全部数据以 `user_id`（课表 `student_id`、报修 `creator_id`）为过滤键；身份不进入 DTO。
4. **兼容策略**：不新增表/列/索引；复用 `schools`/`course_schedules`/`semesters`/`section_times`/`repair_tickets`。
5. **空值语义**：`profile.display_name`/`school_name` 为 `Option<String>`（可空），由 DTO 决定序列化为 `null` 或省略（D-D3）。

### 2.3.2 模型实现

```plantuml
@startuml
skinparam classAttributeIconSize 0
hide methods

class CurrentUser <<domain::user>> {
  user_id : Uuid
  username : String
  roles : Vec<RoleAssignment>
  school_id : Option<Uuid>
  campus_id : Option<Uuid>
}
class Profile <<domain::user>> {
  student_no : Option<String>
  display_name : Option<String>
  school_id : Option<Uuid>
  campus_id : Option<Uuid>
}
class RepairStatusCount <<domain::dashboard>> {
  status : RepairStatus
  count : i64
}
class RepairSummary <<domain::dashboard>> {
  submitted : i64
  processing : i64
  pending_confirmation : i64
}
class DashboardProfile <<domain::dashboard>> {
  display_name : Option<String>
  school_name : Option<String>
}
class ScheduleCourse <<application::schedule>> {
  id : Uuid
  course_name : String
  weekday : i16
  start_section : i32
  end_section : i32
  start_time : String
  end_time : String
  classroom : Option<String>
  teacher : Option<String>
  week_type : WeekType
}
class DashboardView <<application::dashboard>> {
  profile : DashboardProfile
  today_schedule : Vec<ScheduleCourse>
  repair_summary : RepairSummary
}

CurrentUser "1" --> "0..1" Profile : 认证上下文携带
RepairSummary "1" o-- "0..*" RepairStatusCount : 由投影函数汇总
DashboardView "1" *-- "1" DashboardProfile
DashboardView "1" *-- "1" RepairSummary
DashboardView "1" *-- "0..*" ScheduleCourse : 复用课表视图
@enduml
```

> 关系说明：`DashboardView` 组合 `DashboardProfile`（1）、`RepairSummary`（1）与 `ScheduleCourse`（0..*，当日无课则为空）；`RepairSummary` 由 `RepairStatusCount` 集合**投影**得到（不持有原始集合）。类图遵循模板要求：只列属性/方法签名，不含技术字段（如 `id`/`create_time` 之外的持久化字段）。

**创建与销毁**：`DashboardView` 每次请求由 `DashboardService::load` 构造、请求结束即释放（无生命周期管理）。
**持久化策略**：无（纯视图）。

## 2.4 数据与查询设计（两项只读取数）

> 结论先行：**本轮不新增任何迁移**；仅新增 **2 项只读取数能力**，二者均命中既有索引（§1.2.6）。

### 2.4.1 能力一：按 `school_id` 取学校名

- **端口归属**：**新增独立只读端口 `SchoolRepo`**（职责单一；不复用 `IdentityRepo`，避免资料读取与学校名读取耦合）。
- **SQL 要点**（字面量 SQL、全参数绑定、运行时 API，禁用 `query!` 宏）：

```
SELECT name FROM schools WHERE id = $1
```

  - 表/列均为字面量；`$1` 绑定 `school_id: Uuid`；走主键索引。
  - 返回 `Option<String>`：无行 → `None`（不泄露资源存在性，上层置 `school_name=null`）。
- **调用前置**：仅当 `CurrentUser.school_id.is_some()` 时调用；`None` 时不查库（避免无谓往返）。

### 2.4.2 能力二：本人报修按状态计数（一次聚合查询）

- **端口归属**：**新增独立只读端口 `RepairSummaryRepo`**（与 `RepairTicketRepo` 的"列表/事务"职责分离；spec §7.1.1a 建议新增独立只读端口，D-D8）。
- **SQL 要点**（一次 `GROUP BY`，禁止逐状态 N+1）：

```
SELECT status, COUNT(*)::bigint
FROM repair_tickets
WHERE creator_id = $1
GROUP BY status
```

  - `creator_id` 恒绑定认证上下文的 `user_id`；`COUNT(*)` 转 `int8` 后映射为 `i64`。
  - 命中既有索引 `idx_repair_tickets_creator_status_created(creator_id, status, created_at DESC)`（前缀列 `creator_id`）。
  - DB `CHECK` 已保证 `status` 属受控七值；仓储对非法值**忽略**（防御性 `filter_map`，与 `schedule_repo` 同构，见 `src/infrastructure/schedule_repo.rs:177-196`）。
- **返回**：`Vec<RepairStatusCount>`；**三键汇总在 `domain` 纯函数完成**（§2.5.2），仓储不承担投影语义。

### 2.4.3 不新增迁移的论证

| 论证点 | 依据 |
|---|---|
| 无新表/列/约束 | 全部数据来自既有 `schools`/`course_schedules`/`semesters`/`section_times`/`repair_tickets`（§1.2.6） |
| 既有索引覆盖查询模式 | 学校名走主键；课表走 `idx_course_schedules_student_semester_weekday`；报修计数走 `idx_repair_tickets_creator_status_created`；当前学期走 `idx_semesters_school_id` |
| 迁移不可变 | `0001`–`0004` 禁止改写（`database.md` §8）；本轮不新建 `0005` |
| 若确需索引优化 | 编号顺延 `0005_*.sql`，须先更新 `database.md` 并评审——**本轮不触发** |

## 2.5 分层与模块设计

### 2.5.1 模块与文件（同构四件套 + 测试）

**新增文件**

| 文件 | 内容 |
|---|---|
| `src/domain/dashboard.rs` | `RepairStatusCount`、`RepairSummary`、`DashboardProfile`、`project_repair_summary` 纯函数 + `#[cfg(test)]` 单测 |
| `src/application/dashboard.rs` | `DashboardView` + `DashboardService`（编排/降级/错误映射） |
| `src/infrastructure/dashboard_repo.rs` | `SqlxSchoolRepo`、`SqlxRepairSummaryRepo`（SQLx 运行时 API） |
| `src/api/dashboard.rs` | `DashboardQuery`、DTO（`DashboardDataDto`/`DashboardProfileDto`/`RepairSummaryDto`/`TodoSummaryDto`）、`dashboard` Handler、`validate_dashboard_query` + 前置校验中间件 |
| `tests/dashboard_api.rs` | 无库降级用例 + `#[ignore]` 真实库合并用例 |

**修改文件（公共/共享文件，须逐文件声明，对齐 `task-board.md` §8.3）**

| 文件 | 改动 | 理由 / 影响面 |
|---|---|---|
| `src/domain/ports.rs` | 追加 `SchoolRepo`、`RepairSummaryRepo` 两个只读端口 trait（+ 引用 `RepairStatusCount`） | 新增只读取数能力；不新增错误类型、复用 `RepoError`/`RepoResult`；对既有端口零影响 |
| `src/domain/mod.rs` | 追加 `pub mod dashboard;` | 声明新领域模块 |
| `src/application/mod.rs` | 追加 `pub mod dashboard;` | 声明新应用模块 |
| `src/infrastructure/mod.rs` | 追加 `pub mod dashboard_repo;` | 声明新仓储模块 |
| `src/api/mod.rs` | 追加 `pub mod dashboard;` | 声明新 API 模块 |
| `src/api/router.rs` | 新增 `dashboard_routes` 子 Router（1 条路由）并 `merge` 进 `api` | **仅新增**；不改 `public`/`protected`/`schedule_routes`/`repair_routes` 与其层序、不改 `fallback` |
| `src/state.rs` | `AppState` 新增字段 `dashboard: Arc<DashboardService>` + 装配 | **最小新增**；既有字段语义/构造顺序不变；`db=None` 不 panic |
| `src/api/schedule.rs` | `today_local()` 与 `to_course_item()` 提升可见性为 `pub(crate)`（**逻辑不变**） | 供 dashboard 复用"校园本地今天"与课表元素 DTO，避免两套字段漂移 |

### 2.5.2 `domain` 层（纯规则）

- **只读端口**（`domain/ports.rs`）：

```
#[async_trait]
pub trait SchoolRepo: Send + Sync {
    async fn find_name(&self, school_id: Uuid) -> RepoResult<Option<String>>;
}

#[async_trait]
pub trait RepairSummaryRepo: Send + Sync {
    async fn count_by_creator(&self, creator_id: Uuid) -> RepoResult<Vec<RepairStatusCount>>;
}
```

- **值对象与投影纯函数**（`domain/dashboard.rs`，**不依赖 sqlx/axum**）：

```
pub struct RepairStatusCount { pub status: RepairStatus, pub count: i64 }
pub struct RepairSummary { pub submitted: i64, pub processing: i64, pub pending_confirmation: i64 }
pub struct DashboardProfile { pub display_name: Option<String>, pub school_name: Option<String> }

/// 仅提取三键；accepted/completed/rejected/cancelled 忽略；缺失键计 0。
pub fn project_repair_summary(counts: &[RepairStatusCount]) -> RepairSummary
```

- **约束**：`domain` 仅依赖 `uuid`/`chrono`/`async-trait` 与 `domain::repair::RepairStatus`；不引用 `application`（`DashboardView` 因组合 `application::schedule::ScheduleCourse` 而置于 `application` 层，见 §2.5.3）。

### 2.5.3 `application` 层（用例编排 / 部分降级 / 错误映射）

- **`DashboardService`** 持有 `Arc<dyn SchoolRepo>`、`Arc<dyn RepairSummaryRepo>`、`Arc<ScheduleService>`。

```
pub struct DashboardView {
    pub profile: DashboardProfile,
    pub today_schedule: Vec<ScheduleCourse>,   // 复用 application::schedule::ScheduleCourse
    pub repair_summary: RepairSummary,
}

impl DashboardService {
    pub fn new(schools: Arc<dyn SchoolRepo>,
               summaries: Arc<dyn RepairSummaryRepo>,
               schedule: Arc<ScheduleService>) -> Self;

    pub async fn load(&self, user: &CurrentUser, profile: Option<&Profile>, date: NaiveDate)
        -> Result<DashboardView, AppError>;
}
```

- **编排步骤**（全部在服务层，Handler 不承载）：
  1. `display_name = profile.display_name.clone().or(Some(user.username))`（语义与 `GET /me` 一致，`src/api/auth.rs:242-245`）。
  2. `school_name`：`user.school_id` 有值 → `schools.find_name(id)`；无值 → `None`。
  3. `today_schedule`：`schedule.today_schedule(user.user_id, date, None)`：
     - `Ok(view)` → `view.courses`；
     - `Err(AppError::Coded{code: ErrorCode::ScheduleSemesterNotFound, ..})` → `Vec::new()`（**部分降级**）；
     - `Err(other)` → 原样 `return Err(other)`（503/500 透传，**不伪装空数组**）。
  4. `counts = summaries.count_by_creator(user.user_id)` → `project_repair_summary(&counts)`。
  5. 组装 `DashboardView`。
- **错误映射**：复用与 `schedule.rs`/`repair.rs` 同构的 `map_repo_error`（`Unavailable→503`、`Database→500`）；权限口径（D-D1）若定稿为"仅学生"，在 `load` 入口做 `if user.is_admin() { return Err(AppError::forbidden(...)) }`。
- **约束**：不依赖 axum 请求对象；不暴露 SQLx 实体；不产生写入。

### 2.5.4 `infrastructure` 层（SQLx 运行时仓储）

- `SqlxSchoolRepo`/`SqlxRepairSummaryRepo` 各持 `Option<PgPool>`（`db.clone()`），复用 `pool_or_unavailable`/`map_db_error`（`src/infrastructure/schedule_repo.rs:16-28`、`repair_repo.rs:22-33`）：
  - `db=None` → `RepoError::Unavailable`（映射 503）；
  - `PoolTimedOut`/`PoolClosed`/`Io` → `Unavailable`；其余 → `Database`。
- SQL 全部参数绑定、列名字面量、**禁用 `sqlx::query!`/`query_as!` 编译期宏**（§2.4）。
- 行结构（如 `RepairStatusCountRow`）仅基础设施内部使用，**绝不作 API 响应**；状态字符串经 `RepairStatus::from_str` 过滤非法值。
- **无事务、无写路径**（纯只读）。

### 2.5.5 `api` 层（DTO + 薄 Handler）

```
#[derive(Deserialize)] pub struct DashboardQuery { pub date: Option<String> }

#[derive(Serialize)] pub struct DashboardProfileDto { pub display_name: Option<String>, pub school_name: Option<String> }
#[derive(Serialize)] pub struct TodoSummaryDto { pub incomplete_checklist_items: i64 }
#[derive(Serialize)] pub struct RepairSummaryDto { pub submitted: i64, pub processing: i64, pub pending_confirmation: i64 }
#[derive(Serialize)] pub struct DashboardDataDto {
    pub profile: DashboardProfileDto,
    pub today_schedule: Vec<CourseItemDto>,           // 复用课表元素结构（避免漂移）
    pub todo_summary: TodoSummaryDto,                 // 未实现占位：0
    pub repair_summary: RepairSummaryDto,
    pub unread_announcement_count: i64,               // 未实现占位：0
    pub recent_announcements: Vec<serde_json::Value> // 未实现占位：[]
}
```

- **薄 Handler**（≤40 行、无业务计算）：解析 `date`（缺省 `today_local()`）→ 调 `state.dashboard.load(&context.user, context.profile.as_ref(), date)` → DTO 转换 → `ApiResponse::ok`。
- **前置校验**：`validate_dashboard_query` 仅校验 `date` 键（复用 `domain::schedule::parse_iso_date`），未知参数忽略；与 `schedule::validate_schedule_query` 同构（`src/api/schedule.rs:127-165`），供路由层在**鉴权前** fail-fast 400。
- **DTO 转换**：`to_course_item`（提升为 `pub(crate)`）复用；`week_type` 序列化为字符串。

### 2.5.6 `state` 装配与 `router` 注册

- **`state.rs`**：在 `with_captcha_issuer` 中，先建 `schedule`（既有），再建只读仓储 `SqlxSchoolRepo`/`SqlxRepairSummaryRepo`，装配 `DashboardService::new(schools, summaries, schedule.clone())`，写入新增字段 `dashboard`。
- **`router.rs`**：**设计选择（附理由）**——新增独立 `dashboard_routes` 子 Router（1 条路由），叠加 `route_layer(auth_guard)` + `route_layer(validate_dashboard_query)`，与 `schedule_routes`/`repair_routes` 同构：
  - 理由：①使非法 `date` 在**鉴权前** fail-fast 400（与既有课表/报修一致，§9.2 用例 2 可执行）；②**完全不触碰** `protected`/`public`/`schedule_routes`/`repair_routes` 及其层序，最严格满足"既有路由与中间件顺序零改动"（§4.5.4）。
  - 与 `spec.md` §1.4.2"注册进 protected 分组"表述的关系：`/me/dashboard` 仍受 `auth_guard` 保护（**功能等价**）；spec §7.1.6 已将"是否为 `date` 提供鉴权前校验"的决定权交给设计阶段。此选择作为**待确认项 D-D11（设计阶段新增）**提请评审（备选：退回 `protected` 并取消前置校验，则无库场景 `date` 非法返回 401 而非 400）。
  - **不改** `fallback`，`POST/PATCH /me/dashboard` 仍走统一 404。

```
let dashboard_routes = Router::new()
    .route("/me/dashboard", get(dashboard::dashboard))
    .route_layer(axum::middleware::from_fn_with_state(state.clone(), auth_guard))
    .route_layer(axum::middleware::from_fn(dashboard::validate_dashboard_query));
// merge 顺序：public → protected → schedule_routes → repair_routes → dashboard_routes
```

### 2.5.7 不变量（Invariants）

1. **身份隔离**：`student_id`/`creator_id` 恒等于 `AuthContext.user.user_id`；请求中的身份字段一律忽略。
2. **只读**：无 INSERT/UPDATE/DELETE；无事务；重复请求无副作用。
3. **降级边界**：仅"无当前学期"降级为 `[]`；"数据库不可用"必须 503，**不得**伪装空数据。
4. **未实现字段恒为占位**：`todo_summary.incomplete_checklist_items=0`、`unread_announcement_count=0`、`recent_announcements=[]`，**不得**返回固定假数据。
5. **DTO 与实体分离**：SQLx 行结构不出 `infrastructure` 边界。
6. **包络唯一**：成功/错误均经 `ApiResponse`/`AppError::into_api`，不绕过。
7. **零新增迁移/依赖/配置项**。

---
## 2.6 API 契约设计

### 2.6.1 响应字段逐字段对齐（`api.md` §3.3 与 §4.4）

`data` 顶层（对齐 `api.md:283-296`）：

| 字段 | 类型 | 来源 | 本轮真实性 |
|---|---|---|---|
| `profile` | object | 认证上下文 `profile` + `schools.name` | **真实聚合** |
| `today_schedule` | array | `ScheduleService::today_schedule`（本人） | **真实聚合**（无学期时降级 `[]`） |
| `todo_summary` | object | —（个人清单未实现） | **空值占位** |
| `repair_summary` | object | 本人 `repair_tickets` 按状态计数 | **真实聚合** |
| `unread_announcement_count` | integer | —（公告未实现） | **空值占位** |
| `recent_announcements` | array | —（公告未实现） | **空值占位** |

`profile` 子结构（对齐 `api.md:287`，补齐空值语义 D-D3/C-D1）：

| 字段 | 类型 | 说明 |
|---|---|---|
| `display_name` | string \| null | 本人展示名；无资料时退化为 `username`（语义同 `GET /me`） |
| `school_name` | string \| null | 本人所属 `school_id` 对应学校名；无记录时 `null` |

`today_schedule` 元素（**与 `api.md` §4.4 `courses` 元素同构**，C-D2；对齐 `api.md:398-420`）：

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | uuid | 课程安排 ID |
| `course_name` | string | 课程名 |
| `weekday` | integer | ISO 星期 1–7 |
| `start_section` / `end_section` | integer | 起止节次 |
| `start_time` / `end_time` | string `HH:mm` | 由节次配置推导 |
| `classroom` | string \| null | 教室 |
| `teacher` | string \| null | 教师 |
| `week_type` | string | `every`/`odd`/`even` |

排序：按 `(weekday, start_section)` 升序（`src/application/schedule.rs:129`）。

`todo_summary`：`{ "incomplete_checklist_items": 0 }`。
`repair_summary`：`{ "submitted": n, "processing": n, "pending_confirmation": n }`（仅三键，C-D6）。
`unread_announcement_count`：`0`。`recent_announcements`：`[]`。

### 2.6.2 状态码与 `error_code` 映射

| 场景 | HTTP | `error_code` | 备注 |
|---|---:|---|---|
| 成功聚合 | 200 | — | `ApiResponse::ok`，成功无 `error_code` |
| `date` 非法 | 400 | `VALIDATION_ERROR` | 前置校验或 Handler 内；可含 `details.field=date` |
| 未认证 / 令牌无效 | 401 | `UNAUTHORIZED` | `auth_guard` 统一出口 |
| 非学生角色（若口径为仅学生） | 403 | `FORBIDDEN` | 口径见 D-D1 |
| 未注册方法/路径 | 404 | `NOT_FOUND` | `fallback(not_found)` |
| 数据库不可用 / `db=None` | 503 | `SERVICE_UNAVAILABLE` | 不 panic、不伪装空数据 |
| 子查询内部错误 | 500 | `INTERNAL_ERROR` | 脱敏 |
| 无当前学期 | 200 | — | **部分降级**：`today_schedule=[]` |
| 缺资料/学校记录 | 200 | — | 对应 `profile` 字段为空 |

- 错误脱敏：不含 SQL/堆栈/连接串/内部路径；`details` 仅 400 参数校验出现（`src/error.rs:306-314`）。
- **本轮不新增 `ErrorCode` 变体**（复用通用码）。

### 2.6.3 契约拟改点（**待评审，本轮不改文档**）

> 以下为 spec §12（C-D1–C-D8）的落点归并；**本轮不实施**、不改 `project/docs/`。

| 编号 | 位置 | 现状 | 拟改点（建议） | 理由 |
|---|---|---|---|---|
| **C-D1** | `api.md` §3.3 `profile` | 未说明空值语义 | 明确 `school_name` 无学校记录时为 `null`；`display_name` 缺资料时退化为用户名 | 消除前端空状态歧义 |
| **C-D2** | `api.md` §3.3 `today_schedule` | 仅写 `[]`，无元素结构 | 明确元素与 §4.4 `courses` 同构（`id/course_name/.../week_type`） | 防止 dashboard 与课表字段漂移 |
| **C-D3** | `api.md` §3.3 未实现字段 | 仅有总则 | 字段级标注 `todo_summary`/`unread_announcement_count`/`recent_announcements` 为**未实现占位** | 验收需区分"真实聚合"与"空值占位" |
| **C-D4** | `api.md` §3.3 `date` 参数 | 仅给示例，无语义 | 明确可选、缺省校园本地当天、`YYYY-MM-DD`、非法 400 | 与 §4.2 `today` 一致 |
| **C-D5** | `api.md` §3.3 权限列 | 标注"学生" | 维持"学生"并明确管理员调用处理（建议 403） | 与 §1.5 一致（D-D1） |
| **C-D6** | `api.md` §3.3 `repair_summary` | 仅给三键示例 | 明确"仅统计本人创建工单；`accepted`/`completed`/`rejected`/`cancelled` 不进入三键" | 明确口径 |
| **C-D7** | `api.md` §3.3 无学期场景 | 未说明 | 明确"无可用学期时 `today_schedule=[]`，整体 200" | 首页可用性红线 |
| **C-D8**（旁证） | `api.md` §3.2 vs 实现 | 契约含 `school_name`，实现未返回 | 另行评审（契约去掉或实现补齐） | **既有差异**，本轮不修（D-D10） |

## 2.7 业务规则与降级

### 2.7.1 数据隔离（安全红线）

| 主体 | 隔离规则 | 复用能力 |
|---|---|---|
| 学生本人 | 课表以 `student_id = user_id`；报修以 `creator_id = user_id` | 直接以 `user_id` 作过滤键 |
| 伪造成员字段 | 请求体/查询参数中的 `user_id`/`student_id`/`creator_id`/`school_id` 一律忽略 | 身份仅取 `AuthContext` |

- 学校名按本人 `school_id` 读取，**不因参数读取他校/他校区数据**。

### 2.7.2 部分降级（首页可用性）

- **无当前学期**：`ScheduleService` 返回 `SCHEDULE_SEMESTER_NOT_FOUND` → 服务层识别并置 `today_schedule=[]`，**整体 200**（首页不得打不开）。
- **缺学生资料/学校记录**：`profile.display_name` 退化 `username`；`school_name=null`；整体 200。
- **部分数据源错误 vs 无数据（必须可区分）**：
  - "无数据"（无学期/无学校行/无工单）→ 降级为 `[]`/`null`/`0`；
  - "数据库错误"（`Unavailable`/`Database`）→ 503/500，**禁止伪装为空数据**。
- **降级识别方式**：在应用层以 `AppError::error_code() == ErrorCode::ScheduleSemesterNotFound` 精确识别；不修改 `ScheduleService` 的任何行为。

### 2.7.3 只读与幂等

- dashboard 为只读接口：无写入、无事务；重复请求除时间/数据变化外结果稳定。
- 不产生任何写库副作用（无 INSERT/UPDATE/DELETE）。

### 2.7.4 空值占位 vs 真实聚合（显式区分）

| 字段 | 类别 | 说明 |
|---|---|---|
| `profile` / `today_schedule` / `repair_summary` | **真实聚合** | 来自数据库/课表服务 |
| `todo_summary.incomplete_checklist_items` | **空值占位** | 个人清单未实现（BE46） |
| `unread_announcement_count` / `recent_announcements` | **空值占位** | 公告/通知未实现（BE44/BE45） |

> 汇报与验收中**不得**把"空值占位"表述为"模块已实现且结果为空"。

## 2.8 测试设计

> 对齐 `testing.md` §1：未执行/被阻塞/仅降级的验证**必须分别标注**，不得报告为真实通过。以下区分【可执行·无库】【可执行·真实库】【阻塞/待确认】。

### 2.8.1 领域纯规则单测（`src/domain/dashboard.rs` 内，无数据库）【可执行】

- **投影函数** `project_repair_summary`：
  - 给定 `[submitted=2, processing=1, completed=3]` → `{submitted:2, processing:1, pending_confirmation:0}`（`completed` 忽略）；
  - 空集合 → 三键均 `0`；
  - `accepted/rejected/cancelled` 一律不计入；
  - 重复状态条目按"取首个非零"或"求和"策略需在 design 定稿（建议**求和**，防御重复行）。
- **`date` 解析**：`parse_iso_date("2026-10-26")` 成功；`"2026-13-99"`/`"abc"`/`"2026/10/26"` 失败（复用既有 `domain::schedule::parse_iso_date`，`src/domain/schedule.rs:115-118,327-341`）。
- **验收判据**：`cargo test --locked` 通过。

### 2.8.2 无库降级 API 测试（`tests/dashboard_api.rs`，死端口 `127.0.0.1:59999`）【可执行】

复刻 `tests/schedule_api.rs:21-47` 的 `test_state()`（`DATABASE_URL` 指向 `127.0.0.1:59999`、`DATABASE_CONNECT_TIMEOUT_SECONDS=1`、`CAPTCHA_ENABLED=false`）+ `spawn_server_with()`（`127.0.0.1:0` + `axum::serve` + `reqwest`）。

| 用例 | 请求 | 判据 | 备注 |
|---|---|---|---|
| 未登录 401 | `GET /me/dashboard` 无 `Authorization` | 401 `UNAUTHORIZED`（含包络 + `request_id`） | — |
| `date` 非法 400 | `?date=2026-13-99`、`?date=abc` | 400 `VALIDATION_ERROR`（含 `details.field=date`） | 依赖**前置校验层**在鉴权前 400（方案 B） |
| 数据库不可用 503 | 64 位十六进制令牌访问 | 503 `SERVICE_UNAVAILABLE`，不 panic，含包络 + `request_id` | 复刻 `schedule_api.rs:112-132` |
| 未注册方法/路径 404 | `POST /me/dashboard`、`PATCH /me/dashboard` | fallback 统一 404 | — |
| 回归 | `/health` 200；`/me` 无令牌 401；`/schedule/today`、`/repairs`、`PATCH /me` 显式 404 等 | 既有行为不变 | 复刻 `schedule_api.rs:134-146` |

> **如实标注**：无数据库时**无法完成鉴权**，"真实聚合""本人隔离""部分降级""越权口径"**不能在无库场景断言**，须在真实库场景验证（§2.8.3）——**不得伪报为无库通过**。

### 2.8.3 真实数据库用例（`#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]`）【需真实容器/数据库】

**用例合并为一个**（避免并发互相干扰"当前学期"判定），`purge_fixtures` 自清理 + 自建 fixture：

- 学期（覆盖目标日期）+ 节次时间配置 + **本人**课程（含单双周边界）；
- **本人**报修工单（覆盖 `submitted`×N、`processing`×N、`pending_confirmation`×N，并含 `completed` 验证"不计入"）；
- **他人**报修工单（验证不计入本人汇总）；
- 管理员账号（角色口径断言，视 D-D1 定稿）。

| ID | 场景 | 判据 |
|---|---|---|
| DASH-01 | 学生登录 → `GET /me/dashboard` | 200；`profile.display_name`/`school_name` 为真实值 |
| DASH-02 | `today_schedule` 元素契约 | 字段与 `/schedule/today` 一致；仅含本人课程；单双周过滤正确 |
| DASH-03 | `repair_summary` 计数 | 三键正确；`completed` 不计入；他人工单不计入 |
| DASH-04 | 未实现占位 | `todo_summary.incomplete_checklist_items==0`、`unread_announcement_count==0`、`recent_announcements==[]` |
| DASH-05 | **部分降级** | 构造"无覆盖目标日期的学期" → 200 且 `today_schedule==[]`（其余字段正常） |
| DASH-06 | 身份伪造 | 查询串携带 `user_id`/`student_id` → 仍返回本人数据 |
| DASH-07 | 角色口径 | 按 D-D1 定稿断言（403 或按登录用户处理） |
| DASH-08 | 缺资料/学校记录 | `school_name` 为 `null`（按 D-D3 定稿） |

### 2.8.4 干净库迁移回归（需真实容器/数据库）

1. `docker compose -f deploy/compose.yaml down -v` 后 `up -d`，容器 `healthy`；启动后端触发 `run_migrations`。
2. 断言：`0001`→`0004` 依序成功（**本轮无新迁移**，为回归验证）；`/api/v1/health` 200；既有端点无回归。
3. `docker exec campuslife-db psql ... -c "\dt"` 确认既有表未被破坏（**不新增表**）。

### 2.8.5 可靠执行路径与阻塞标注（**当前环境：Docker daemon 不可达**）

> **关键约束**：不得在宿主经 `127.0.0.1:5432` 直连（存在连到宿主 PostgreSQL 18 而非容器的风险）；须让**测试进程与数据库处于同一容器网络**，或改用容器内取证通道。

**A. 编译与格式【可执行】**（宿主 `git-bash`，工作目录 `project/backend`）

```bash
cargo fmt --all --check
cargo check --locked
cargo test --locked
```

**B. 无库降级 API 测试【可执行】**

```bash
cargo test --locked --test dashboard_api
```

**C. 真实库用例【可执行但需 Docker 可达】**——方式 A（容器网络内运行测试进程，服务名 `db` 寻址）：

```bash
docker network ls | grep deploy
DOCKER_BUILDKIT=0 docker run --rm --network deploy_default \
  -e DATABASE_URL="postgres://campuslife:change_me@db:5432/campuslife" \
  -v "$PWD/project/backend:/work" -w /work rust:1.90-bookworm \
  cargo test --locked --test dashboard_api -- --ignored
```

方式 B（容器内取证通道，独立核对）：

```bash
docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT current_database(), inet_server_port(), version();"
docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT creator_id, status, COUNT(*) FROM repair_tickets GROUP BY 1,2;"
docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT version FROM _sqlx_migrations ORDER BY version;"
```

**D. 干净库迁移回归【可执行，需 daemon】**

```bash
docker compose -f deploy/compose.yaml down -v
docker compose -f deploy/compose.yaml up -d
docker exec campuslife-db psql -U campuslife -d campuslife -c "\dt"
docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT version FROM _sqlx_migrations ORDER BY version;"
curl -fsS http://127.0.0.1:8080/api/v1/health
```

**E. 验证分层总表**

| 类别 | 状态（当前环境） | 命令 |
|---|---|---|
| 编译与格式 | **可执行** | `cargo fmt --all --check` / `cargo check --locked` |
| 领域纯规则单测 | **可执行** | `cargo test --locked` |
| 无库降级 API 测试 | **可执行** | `cargo test --locked --test dashboard_api` |
| 真实库 `#[ignore]` 用例 | **阻塞**（Docker daemon 当前不可达） | 见 C（方式 A/B） |
| 干净库迁移回归 | **阻塞** | 见 D |
| 容器编排静态校验 | **可执行** | `docker compose -f deploy/compose.yaml config` |
| 越界改动自检 | **可执行** | `git diff --stat` / `git status --short` |

> **阻塞标注：** 当前 agent 沙箱内 Docker daemon 不可达（`desktop-linux`/`default` 命名管道缺失；宿主→Docker 端口映射被拦截）。§2.8.3/§2.8.4 的**真实库项标记为"阻塞/未执行"**，待 Docker 恢复后按 C/D 执行，**不得伪报**。

## 2.9 安全与合规

1. **身份唯一来源**：Handler 仅从 `AuthContext`（`auth_guard` 注入）取 `user_id`/角色/资料；**禁止**读取请求体/查询参数身份字段（`api.md` §1.5）。
2. **服务端隔离**：课表以 `student_id`、报修以 `creator_id` 限定；隔离在 `application`/SQL 绑定参数层完成，前端隐藏不作为安全措施。
3. **SQL 参数绑定**：全部运行时参数绑定；禁止字符串拼接与编译期宏；禁止在错误中泄露 SQL/堆栈/连接串/内部路径。
4. **不泄露内部信息**：越权/不存在采用不可区分语义；401/403/503 不带 `details`。
5. **日志脱敏**：记录聚合完成（`request_id` + 子查询摘要）、部分降级（无学期）、越权拒绝、数据库异常（错误摘要）；**不记录**完整令牌、密码、`DATABASE_URL`、敏感个人字段明文。
6. **配置与迁移安全**：凭据仅经后端环境变量；不新增配置项；`0001`–`0004` 不改写；不在迁移写入种子数据。
7. **禁止项**：禁止 Handler 承载业务/直接拼 SQL；禁止把 SQLx 实体直接作为响应；禁止 `todo!()`/`panic!()` 占位；禁止返回固定假数据冒充实时数据。

## 2.10 实施步骤、验收判据与风险回滚

| 步骤 | 目标 | 主要产出 | 验收判据（可执行） | 风险 |
|---|---|---|---|---|
| **A1** | 基线确认（分支/工作区） | 按 D-D9 裁定"直接在主分支开发" | `git branch --show-current`=`main`；`git status --short` 无输出 | 基线未定 |
| **A2** | 端口与领域视图 | `src/domain/dashboard.rs`、`src/domain/ports.rs` 追加 | `cargo test --locked` 通过；`grep -nE "axum|sqlx" src/domain/dashboard.rs` 无匹配 | 投影规则遗漏 |
| **A3** | 只读仓储实现 | `src/infrastructure/dashboard_repo.rs` | `cargo check --locked` 通过；字面量 SQL + 参数绑定；`grep -nE "query!\|query_as!"` 无匹配；`db=None`→`Unavailable` | 拼接 SQL/误用宏 |
| **A4** | `DashboardService` | `src/application/dashboard.rs` | `cargo check --locked` 通过；降级与错误映射正确；业务逻辑不在 Handler | 降级误判为 500 |
| **A5** | API 层 | `src/api/dashboard.rs`（Query/DTO/Handler/前置校验） | `cargo check --locked` 通过；Handler ≤40 行；`today_schedule` 复用课表元素 | 字段漂移 |
| **A6** | 路由与装配 | `src/api/router.rs`、`src/state.rs`、各 `mod.rs`、`src/api/schedule.rs`（可见性） | `git diff` 仅新增 1 条 route 与 `dashboard` 字段；既有路由/层序零改动 | 过度改动 |
| **A7** | 无库降级测试 | `tests/dashboard_api.rs`（默认用例） | `cargo test --locked --test dashboard_api` 通过；随机端口；含 `#[ignore]` 标注 | 伪报通过 |
| **A8** | 真实库用例 | `#[ignore]` 合并用例 + fixture + 自清理 | 对运行中 `campuslife-db` **实执行一次**并记录；或**如实标注"阻塞/未执行"** | 仅声称"应该能过"（**严禁**） |
| **A9** | 干净库迁移回归 | 迁移日志 | `0001`→`0004` 依序成功；`/health` 200；无回归；或标注阻塞 | 多实例混淆 |
| **A10** | 质量门槛与汇报 | fmt/check/test + 文件清单 | `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked` 全通过；`git diff --stat` 无越界；未新增 crate；未改 `project/docs/`、前端、`Dockerfile`/compose、`0001`–`0004`；公共文件扩展**逐文件披露** | 验收失真 |

**通用回滚原则**：dashboard 代码与装配相对独立于既有 auth/schedule/repair/health 能力；不得以改动既有路由/中间件/迁移换取"整合整齐"。**不新增迁移**，故无迁移层面回滚；代码层面回退新增文件与 `router.rs`/`state.rs` 的最小新增即可。

**已知风险与应对**：契约字段缺失→按 §2.6.1 最小实现并提请；权限口径未定→建议"仅学生 + 403"并保持一致；`date` 语义未定→沿用 `today_local()`；降级边界→仅对 `SCHEDULE_SEMESTER_NOT_FOUND` 降级，库错误必 503；字段漂移→复用 `CourseItemDto`/`to_course_item`；误改既有迁移→仅新增只读代码；伪报→如实记录。

## 2.11 待确认决策点与缺失输入清单

> 以下均保持"待确认"，**禁止擅自定稿**；缺失时采用"对齐契约 + 安全默认 + 如实标注"。详见 spec §11（D-D1–D-D10）与 §2.6.3（C-D1–C-D8）。

**待确认决策点（继承 spec §11）**

| 编号 | 事项 | 建议默认（待用户确认） | 对本设计的影响 |
|---|---|---|---|
| **D-D1** | dashboard 权限口径 | **仅学生**；管理员 → 403 `FORBIDDEN` | §2.7.2 权限判定；DASH-07 |
| **D-D2** | `date` 参数语义 | 与 `GET /schedule/today` 一致（可选、缺省本地当天、允许合法日期） | §2.2.2、§2.6.1 |
| **D-D3** | `profile.school_name` 缺失语义 | 返回 `null`（字段存在、值为空） | §2.3.1、§2.6.1 |
| **D-D4** | `today_schedule` 元素契约 | 与 §4.4 `courses` 同构 | §2.6.1（C-D2） |
| **D-D5** | 空值占位是否显式标注 | 契约显式标注"未实现模块返回空/零值" | §2.7.4 |
| **D-D6** | 无学期：降级 `[]` vs 整体 404 | **降级 `[]` + 200** | §2.7.2 |
| **D-D7** | "校园本地日期"来源 | 沿用既有 `today_local()`（固定 `+08:00`） | §2.5.1、§2.6.1 |
| **D-D8** | 复用 `RepairTicketRepo` vs 新增独立只读端口 | **新增独立只读端口** | §2.4.2 |
| **D-D9** | 特性分支基线 | **直接在主分支 `main` 开发**（沿用） | A1 |
| **D-D10** | 是否一并修正 `GET /me` 的 `school_name` 差异 | **本轮不动 `GET /me`** | §2.6.3（C-D8） |

**设计阶段新增待确认项（供评审）**

| 编号 | 事项 | 建议默认 | 说明 |
|---|---|---|---|
| **D-D11** | `date` 前置校验层落位：独立 `dashboard_routes`（鉴权前 400） vs `protected` 分组（无库时 401） | **独立 `dashboard_routes`**（与 `schedule_routes`/`repair_routes` 同构） | §2.5.6；功能等价受 `auth_guard` 保护，但更严格满足"既有层序零改动" |

**缺失输入 / 依赖项**

1. **零新增依赖**：全部能力由既有 crate 承担；若实施中发现确需新增（如时区解析），须**先停下**并标注"需用户授权"。
2. **环境依赖（阻塞项）**：真实库验证（DASH-01…DASH-08）与干净库迁移回归依赖 Docker daemon 可达（当前**阻塞**）；须待 `campuslife-db` 可用后执行 §2.8.5 C/D。
3. **Docker 可达后需补跑的真实库项**：DASH-01…DASH-08 全量断言、干净库 `0001`→`0004` 迁移回归、`docker exec psql` 独立取证。
4. **契约评审项（不阻塞实现，但 C-D1/C-D2/C-D7 建议先评审）**：见 §2.6.3。

**本轮明确不做（Out of Scope）**：课程 CRUD/导入（BE19/BE20）、报修 P1（取消/退回/分派/重开）、公告/通知（BE44/BE45）与个人清单（BE46）、管理端 dashboard/统计、B6 AI Provider/B7 RAG/Agent、前端学生首页与 Mock、`PATCH /me`（保持 404）、通知推送、新迁移与既有迁移改写、`project/docs/` 实际改写、前端/`Dockerfile`/compose 改动、实际教务/后勤系统对接。