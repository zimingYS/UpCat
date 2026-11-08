# CampusLife 学生首页聚合（Dashboard Summary）需求规格

> **特性标识：** dashboard_summary
> **任务编号：** B4-S2（对应 `project/docs/task-board.md` 的 BE21；衔接已完成 B4-S1 课表查询与 B5-S1 报修第一批）
> **文档类型：** 需求规格（Spec，"做什么"，不含实现细节；物理表结构、字段类型、索引实现、类与函数签名属设计阶段）
> **契约基线（以当前仓库为准）：** `project/docs/api.md`（§1.1 基础规则、§1.2 统一成功响应、§1.3 统一错误响应、§1.4 状态码与业务错误码、§1.5 角色与数据权限、§3.3 首页聚合数据、§4.4 周课表响应、§14 最小 API 交付清单）、`project/docs/database.md`（§2 核心实体、§3 主要关系、§7 索引与约束建议、§8 migration 规范、§9 数据种子与隐私）、`project/docs/architecture.md`（§4 后端依赖方向、§5.3 课表查询、§7 架构约束）、`project/docs/development-rules.md`（§2.1 Rust 后端分层、§3 文件与函数规模、§5 注释、§6 Rust 代码规范、§8 API 规范、§9 数据库规范、§10 安全规范、§12 测试要求、§14 DoD）、`project/docs/task-board.md`（B4 BE21、§2.2 DoD、§8.3/§8.4、§9.1 P0 主流程步骤 2、§9.2 权限测试）、`project/docs/testing.md`（§2 测试层级、§3.1 INF/AUTH、§3.2 SCH、§6 PR 门槛、§7 发布前验收）、`project/docs/open-decisions.md`（D03 数据范围、D05 课表数据来源、D06 节次时间表、D13 部署平台）
> **上一阶段基线（均已合入 `main`）：** `backend_foundation`（B1：包络/错误模型/路由/`request_id`/迁移机制 + `0001_core_entities.sql`）、`auth_and_permission`（B3/B3.5：`auth_guard` + `AuthContext` + 角色与范围判定 + `0002_auth_sessions.sql` + 图形验证码 + 注册）、`docker_configuration`（容器编排）、`schedule_query`（B4-S1：`0003_schedule_entities.sql` + `semesters/current`、`schedule/today`、`schedule/week` 三个只读端点 + 教学周/单双周领域纯计算）、`repair_ticket`（B5-S1：`0004_repair_entities.sql` + 11 个受保护端点 + 工单状态机领域纯规则）、`infra_hardening`（`request_id` 的 `req_` 前缀、`seed_demo` 独立种子 bin、容器 restart 策略）
> **本轮结论（V1.0）：** 落地 BE21——**新增 1 个受保护端点 `GET /api/v1/me/dashboard`**，在单次请求内聚合"当前登录学生"的**真实**个人信息、**当日课表**（复用 B4-S1 课表服务）与**报修状态汇总**（复用 B5-S1 工单数据），形成 §9.1 P0 主流程步骤 2 所缺的首页数据。**本轮不新增数据库迁移**（不新增 `0005`，不改写 `0001`–`0004`）、**不新增任何 crate**、**不新增配置项**；对尚未实现模块（个人清单、公告/通知）对应的字段**按契约返回空数组/零值**，不使用固定假数据。课程 CRUD/导入（BE19/BE20）、报修 P1（取消/退回/分派/重开）、管理端 dashboard/统计、B6 AI Provider、B7 RAG/Agent、B8 公告清单、前端页面**均不在本轮**。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责聚合当前登录学生的个人信息、当日课表与报修状态汇总，形成"首页仪表盘"只读数据，实现学生首页在单个请求内展示真实个人数据与待办概览。

## 1.2 核心输入

1. 首页聚合请求：`GET /api/v1/me/dashboard`（来源：前端学生首页 FE04 / 测试脚本；内容：可选 `date` 查询参数，**不含身份**）。
2. 当前用户上下文：可信的 `user_id`、`roles`、`school_id`、`campus_id`（来源：既有认证中间件 `auth_guard` 注入的 `AuthContext`；内容：身份与授权范围）。
3. 学生资料：`display_name`、`student_no`、`school_id` 等（来源：既有 `IdentityRepo::load_profile`，读取 `student_profiles`/`users`）。
4. 学校名称：`display_name` 展示所需的学校名（来源：既有 `schools` 表，需新增只读取数能力）。
5. 当日课表数据：当日生效课程及其节次起止时间（来源：既有 `ScheduleService::today_schedule`，读取 `semesters`/`course_schedules`/`section_times`）。
6. 报修状态汇总数据：本人各状态工单数量（来源：既有 `repair_tickets` 表，`0004_repair_entities.sql` 建立）。
7. 后端运行配置：数据库连接与超时、校园本地时区偏移、演示种子凭据等（来源：既有 `AppConfig` / 部署环境变量；内容：运行参数；密钥不进入源码）。
8. 干净库迁移与沙箱输入：`deploy/compose.yaml` 编排下的 PostgreSQL + pgvector 实例（来源：`docker_configuration` 交付物；内容：真实执行迁移与端到端验证的环境）。
9. 演示种子：`src/bin/seed_demo.rs` 提供的学校 `DEMO`、校区 `MAIN`、学生 `demo_student`、管理员 `demo_service_admin`/`demo_knowledge_admin`（来源：`infra_hardening`；内容：真实库验证所需账号与范围）。

## 1.3 核心输出

1. 聚合数据 `data`：`profile`（展示名 + 学校名）、`today_schedule`（当日课程数组）、`todo_summary`（未完成清单条目数）、`repair_summary`（`submitted`/`processing`/`pending_confirmation` 三键计数）、`unread_announcement_count`、`recent_announcements`（目标：前端学生首页 / 调用方）。
2. 统一 JSON 响应与错误包络：成功 `{ code(HTTP 整数), message, data, request_id }`；错误 `{ code, error_code, message, data:null, [details], request_id }`，含 400 / 401 / 403 / 500 / 503（目标：所有调用方）。
3. 结构化操作日志：聚合完成、子查询降级（无学期）、越权拒绝、数据库异常等事件（含 `request_id`，脱敏；目标：运维与审计）。

## 1.4 职责边界

**本轮明确负责（In Scope）：**

1. **首页聚合端点**（BE21）：`GET /api/v1/me/dashboard`，仅返回"当前登录用户本人"的聚合数据。
2. **真实个人信息聚合**：`profile.display_name` 与 `profile.school_name` 来自真实数据（学生资料 / `schools` 表）；缺失时按 §5.1 语义返回空/`null`，不伪造。
3. **真实当日课表聚合**：复用 B4-S1 的当日课表能力（`today` 语义：日期、教学周、学期引用、课程项），课程项的**语义与字段**与 `GET /api/v1/schedule/today` 的 `courses` 元素保持一致。
4. **真实报修状态汇总聚合**：对"本人创建的工单"按状态计数，投影为 `submitted`/`processing`/`pending_confirmation` 三键（其余状态不计入该三键）。
5. **未实现模块的合规空值**：`todo_summary.incomplete_checklist_items` 返回 `0`、`unread_announcement_count` 返回 `0`、`recent_announcements` 返回 `[]`（对齐 `api.md` §3.3"尚未实现的模块返回空数组/零值，不允许使用固定假数据冒充实时数据"）。
6. **数据访问能力扩展**（新增只读取数，非新表）：①按"本人 + 状态"的报修计数；②按 `school_id` 取学校名称。落地于 `domain` 端口 + `infrastructure` SQLx 实现。
7. **数据隔离规则**（安全红线）：所有子查询恒以当前 `user_id` 限定（课表按 `student_id`、报修按 `creator_id`）；身份一律来自认证上下文。
8. **部分降级语义**：任一"可选数据源"缺失（如无当前学期、无学生资料）时，对应字段降级为空/零值，**不使整体请求失败**（细则见 §5.1、§8）。
9. **路由注册**：仅在 `api/router.rs` 的既有**受保护分组**新增该路由，复用既有 `auth_guard`，不改动既有 `health`/`auth`/`schedule`/`repair` 路由与中间件顺序。
10. **最小状态装配**：`state.rs` 仅新增 `dashboard` 服务装配（最小改动）。
11. **测试**：领域/应用层纯规则单测 + 无库降级 API 测试（401/400/503/404/回归）+ `#[ignore]` 真实数据库用例 + 干净库迁移回归验证（`0001`→`0004` 不变）。

**本轮明确不负责（Out of Scope，延后）：**

1. **课程 CRUD / 课表导入**（BE19/BE20，`api.md` §4.3/§4.5）→ 交付其他批次；本轮仅**读取**当日课表。
2. **报修 P1 第二批**（`cancel`/`reject`/`assign`/`reopen`，`api.md` §5.1、§14 P1）→ 延后。
3. **公告与通知**（`api.md` §9，BE44/BE45）与**个人清单**（`api.md` §8，BE46）→ 延后 B8；本轮对应字段返回空/零值。
4. **管理端工作台/统计聚合**（`GET /api/v1/admin/dashboard`、`/admin/statistics/overview`，`api.md` §10）→ 延后（P1）。
5. **B6 AI Provider、B7 RAG/Agent**（`api.md` §6/§7）→ 延后；本轮不依赖模型服务。
6. **前端学生首页（FE04）页面实现** → 前端负责；本轮仅保证后端契约可用。
7. **`PATCH /me`**（`api.md` §3，P1，当前显式 404）→ 本轮不改。
8. **通知/消息推送**（工单/公告变更提醒）→ 延后。
9. **`0001`–`0004` 既有迁移的改写、任何新迁移的引入**；`project/docs/` 任何契约文档的**实际**改写（本轮仅在 §12 列出拟改点并提请评审）。
10. **实际教务/后勤系统对接**（D05/D11/D12）→ 本轮以可运行原型为准，不声称已对接。
11. **任何种子数据写入 migration**（对齐 `database.md` §9：种子独立脚本、标注 demo）。

**禁止项（防止职责蔓延与安全退化）：**

1. 禁止在 Handler 中承载业务聚合逻辑或直接拼接 SQL；聚合编排在 `application`。
2. 禁止信任请求体/查询参数中的 `user_id`/`student_id`/`creator_id`/角色/`school_id`/`campus_id`；身份与范围只能来自认证上下文（对齐 `api.md` §1.5 关键约束 1、`development-rules.md` §8/§10）。
3. 禁止返回固定假数据（mock 课表、mock 工单数、mock 公告）冒充真实聚合结果（对齐 `api.md` §3.3、`task-board.md` §2.1 原则 6）。
4. 禁止把 SQLx 数据库实体直接作为 API 响应（必须显式 DTO 转换，参考既有 `MeData`/`TodayDataDto`）。
5. 禁止 `todo!()`/`unimplemented!()`/`panic!()` 作为未完成占位；数据库不可用等应返回可理解错误而非崩溃。
6. 禁止新增任何 crate（BE21 预计**零新增依赖**；如确需新增，必须标注为**需用户授权**的缺失输入）。
7. 禁止伪造迁移/测试/真实数据库执行结果（对齐 `testing.md` §1）；未执行项须标注"阻塞/未执行"。
8. 禁止修改 `project/docs/api.md` 等契约文档：实现与契约不一致时必须**停下来报告**，不得静默偏离（本轮拟改点仅在 §12 列出并提请评审，**不在本轮实际改写**）。
9. 禁止把"子查询降级为空/零值"表述为"功能已完整实现"（必须区分"真实聚合"与"未实现模块的空值占位"）。

### 1.4.1 本轮范围取舍与理由（"下一步"如何确定）

> 依据 `task-board.md` §3 后端路线（B0 → B1 → B2 → B3 → B4/B5 → B6 → B7 → …）、§7 冲刺节奏、§9.1 P0 主流程与 §9.2 权限测试，对候选范围做如下取舍。

| 候选 | 结论 | 理由 |
|---|---|---|
| **BE21 首页聚合（本轮选定）** | **选为本轮主线** | ①是 §9.1 P0 主流程**步骤 2**（首页展示本人课表/待办/通知）的唯一缺口，紧随已完成的步骤 1 登录与步骤 3 课表；②其依赖**已 100% 就绪**（B1 包络/路由/装配 + B3 身份上下文 + B4-S1 课表服务 + B5-S1 工单数据 + `0001`/`0003`/`0004`），**零新迁移、零新依赖、零外部服务**；③可在"无库降级"与"真实库"两层完整验证，符合"优先小而完整可运行"；④直接解除前端 FE04 对 P0 接口的阻塞（`task-board.md` §6.1）；⑤`repair_ticket` 上轮已把 BE21 明确列为延后项，本轮正是其自然衔接。 |
| B5-S2 报修 P1（取消/退回/分派/重开） | 不选 | 属 **P1**（`api.md` §14）；§9.1 步骤 7–10 的主流程闭环在 B5-S1 已达成，P1 状态分支（争议/退回/重开）不属当前 P0 缺口；延后无前置阻塞，可随时启动。 |
| B6 AI Provider / 文档入库（BE09 + BE27–BE34） | 不选 | **关键输入未决且可能引入未授权依赖**：D01（Chat 供应商）/D02（Embedding 维度）为 `OPEN`、D09（文件存储）为 `OPEN`；PDF 解析很可能需新增 crate（**需用户授权**）；真实模型服务可用性未知。若本轮强推，将产生大量"阻塞/未验证"项，违反"优先小而完整可运行"与"不伪报"。其启动条件已列入 §11。 |
| B7 RAG / Agent（BE35–BE43） | 不选 | 依赖 B6，无法先行。 |
| B2 其余业务表（BE09/BE10/BE12 等） | 不选为唯一主线 | 仅建表无端到端可验证价值（对照 B4/B5 经验：端点是确定查询模式与索引的依据，`database.md` §7 要求索引在真实查询模式确定后创建）。 |

**依赖关系：**

```text
backend_foundation（0001：schools/campuses/users/user_roles/student_profiles + 包络/错误/路由/request_id）
        + auth_and_permission（auth_guard + AuthContext + CurrentUser.can_access_self + 0002 会话）
        + schedule_query（B4-S1：ScheduleService.today_schedule + 0003 + 端点/测试范式）
        + repair_ticket（B5-S1：repair_tickets + RepairTicketRepo.list_by_creator + 0004）
                          ↓
本轮 BE21（dashboard_summary）
   = 1 个受保护端点 GET /me/dashboard
   + DashboardService 聚合（复用 ScheduleService + 报修计数 + 学校名）
   + 2 项只读取数能力扩展（无新表、无新迁移）
                          ↓
前端 FE04 学生首页 / 后续 admin dashboard（§10 P1）  （后续批次）
```

- 上行依赖（已满足）：鉴权中间件与可信用户上下文就绪；`ScheduleService::today_schedule` 就绪；`repair_tickets` 与按本人过滤的查询路径就绪；`schools` 表在 `0001` 已存在。
- 本轮**不依赖** D01/D02/D09（模型与存储）、不依赖 D11/D12（系统对接，`BLOCKED`）。
- 本轮不新增依赖、不新增配置项；沿用既有 `AppConfig` 与既有 `ErrorCode`/`AppError` 机制。

### 1.4.2 已确认的现状事实（实测基线，以当前代码与 `project/docs` 为准）

> 以下为**以当前仓库为准**的实测结论，替换任何早期假设；与旧描述冲突处一律以现状为准。本轮据此判定范围与可行性。

| 项 | 实测现状 | 对本轮影响 |
|---|---|---|
| Git 分支 | 当前 `main`，工作区干净；最近提交 `3a3171e 后端：增加保修接口`；仓库**不存在 `develop`**（仅 `main`/`origin/main` 及若干 `origin/feature/*`） | 特性分支基线**待确认**；建议沿用 B4-S1/B5-S1 的用户裁定"**直接在主分支开发**"（见 §11） |
| 首页聚合相关代码 | `grep dashboard` 于 `project/backend` **零命中**：`src/` 无 dashboard 模块，`router.rs` 无 `/me/dashboard` 路由，`tests/` 无相关用例 | 端点 + 服务 + 测试均为本轮**全新新增** |
| 迁移现状 | `migrations/` 为 `0001_core_entities.sql`、`0002_auth_sessions.sql`、`0003_schedule_entities.sql`、`0004_repair_entities.sql` | **本轮不新增迁移**；`0001`–`0004` 禁止改写；若后续确需索引优化，编号顺延为 `0005`（见 §6.3） |
| 统一成功包络 | `ApiResponse<T>`：`{ code: u16(HTTP), message, data, request_id }`；**无 `success` 字段**；`ApiResponse::ok`（200）/`created`（201）（`src/error.rs:122-155`） | dashboard 用 `200` + `ApiResponse::ok` |
| 统一错误包络 | `ApiErrorBody`：`{ code: u16, error_code: string, message, data: null, [details], request_id }`；`details` 仅在参数校验错误出现（`src/error.rs:157-167,332-345`） | dashboard 错误须经 `AppError::into_api(request_id)`；不得绕过 |
| 业务错误码 | `ErrorCode` 已含通用码 `BadRequest/ValidationError/Unauthorized/Forbidden/NotFound/Conflict/InvalidStateTransition/BusinessRuleViolation/RateLimited/InternalError/ModelProviderError/ServiceUnavailable/UpstreamTimeout` 与领域码 `Auth*/Schedule*`（`src/error.rs:17-90`）；**无 dashboard 专属码，且本轮不需要** | dashboard 全部错误可复用既有通用码（400/401/403/500/503）；**无需扩展 `ErrorCode`** |
| `request_id` | 服务端生成带 `req_` 前缀；客户端 `x-request-id` 合法则沿用并回显（`src/error.rs:92-120`、`src/api/middleware.rs`） | dashboard 响应回显 `request_id`；`details` 仅在参数校验错误出现 |
| 受保护路由分组 | `router.rs`：`protected` 含 `GET /me`、`POST /auth/logout`（叠加 `auth_guard`）；`public` 含 `/health*`、`/auth/login`、`/auth/captcha`、`/auth/register`、`PATCH /me`（显式 404）、报修 PATCH 显式 404；`schedule_routes`/`repair_routes` 各自叠加 `auth_guard` + 前置校验；`fallback(not_found)` 统一 404 | `/me/dashboard` 注册进 **`protected` 分组**并入既有 `auth_guard`；不改公开路由与中间件顺序 |
| 认证上下文 | `AuthContext{user: CurrentUser, profile: Option<Profile>}` 由 `auth_guard` 注入；`AuthContext: FromRequestParts`（缺失即 401）（`src/api/auth_middleware.rs`） | dashboard Handler 以 `context: AuthContext` 取身份与资料；**禁止**读取请求体身份字段 |
| 身份与范围判定 | `CurrentUser{user_id, username, roles, school_id: Option<Uuid>, campus_id: Option<Uuid>}`；`can_access_self(target)`；`is_admin()`（`src/domain/user.rs`） | 学生隔离用 `user_id` 直接作为过滤键；管理员口径见 §11 D-D1 |
| 学生资料 | `Profile{student_no, display_name, school_id, campus_id, college, major, grade}`；`load_profile` 将 `campus_id` 固定为 `None`（`src/infrastructure/auth_repo.rs:219-245`） | `profile.display_name` 可来自 `AuthContext.profile`；`campus_id` 恒为 `None`（见 §11） |
| 课表服务 | `ScheduleService::today_schedule(student_id, date, week_type) -> TodayView{date, teaching_week, semester, courses}`；`courses: Vec<ScheduleCourse{id, course_name, weekday, start_section, end_section, start_time, end_time, classroom, teacher, week_type}>`（`src/application/schedule.rs`） | `today_schedule` 可直接复用；**无当前学期时返回 `SCHEDULE_SEMESTER_NOT_FOUND`（404）**，dashboard 必须**降级**而非整体 404（见 §5.1） |
| 课表响应 DTO | `api/schedule.rs` 已定义 `CourseItemDto`（与 `api.md` §4.4 courses 元素一致）与 `TodayDataDto` | dashboard 的 `today_schedule` **复用同构元素结构**（避免契约漂移），见 §5.1 与 §12 拟改点 |
| 报修仓储 | `RepairTicketRepo{create, find_by_id, list_by_creator(creator_id, status, page), list_by_scope(...), apply_transition}`（`src/domain/ports.rs`）；`PageResult{items, total}`（`src/domain/repair.rs`） | **现有端口无"按状态计数"能力**，本轮需扩展 1 个只读方法（不新增表），见 §7 |
| 工单状态 | `RepairStatus` 七值受控（`src/domain/repair.rs`）；`repair_tickets` 有 `CHECK(status IN (...七值))` 与索引 `idx_repair_tickets_creator_status_created(creator_id, status, created_at DESC)`（`0004`） | 按 `(creator_id, status)` 计数可**走既有索引**，无需新索引（见 §6.3） |
| 学校表 | `schools(id, name, code, timezone DEFAULT 'Asia/Shanghai', ...)`（`0001`）；当前**无学校读取端口** | 取 `school_name` 需新增 1 个只读取数能力（端口 + SQLx 实现），见 §7 |
| 分层与端口 | `domain`（`ports.rs` 端口 trait + `RepoError{Unavailable,Conflict,Database}` + `RepoResult`）→ `application`（`AuthService`/`ScheduleService`/`RepairService`）→ `infrastructure`（SQLx 运行时 API，`pool_or_unavailable`/`map_db_error`：`db=None`→`Unavailable`）→ `api`（薄 Handler + DTO）；`domain` 不依赖 axum/sqlx/argon2 | dashboard 按**同构四件套**落地；`domain` 纯规则不含 SQL |
| 状态装配 | `AppState{config, db:Option<PgPool>, auth, schedule, repair, captcha}`（`src/state.rs`） | 新增 `dashboard: Arc<DashboardService>` 字段与装配，最小改动 |
| 配置项 | `AppConfig` 含 `database_*`、`auth_*`、`captcha_*`、`max_document_size_mb`、`max_image_size_mb`、`storage_root`、`cors_allowed_origins`（`src/config.rs`）；**无校园时区配置项** | 本轮**不新增**配置项；"校园本地日期"沿用 `api/schedule.rs::today_local()`（固定 `+08:00`，见 §11 D-D7） |
| 依赖 | `axum 0.8.9`、`tokio`、`tower-http`、`sqlx 0.9`（**禁用 `sqlx::query!` 编译期宏**）、`pgvector 0.4`、`reqwest 0.13`、`uuid 1`、`chrono 0.4`、`serde/serde_json`、`thiserror 2`、`anyhow 1`、`tracing`、`dotenvy`、`argon2 0.6`、`image`/`imageproc`/`moka`/`base64`/`rand`/`ab_glyph`；edition 2024（`Cargo.toml`） | dashboard 所需的 UUID/日期/时间/serde 由既有依赖承担；**本轮零新增 crate** |
| 既有测试范式 | `tests/schedule_api.rs` 与 `tests/repair_api.rs`：`test_state()`（`DATABASE_URL` 指向本机未监听端口 `127.0.0.1:59999` → 无库降级）+ `spawn_server()`（`127.0.0.1:0` 随机端口 + `axum::serve` + `reqwest`）+ `#[ignore = "requires real PostgreSQL ..."]` 真实库用例（含 `purge_fixtures` 自清理、`seed_fixture`、`login`）；真实库用例**合并为一个**避免并发用例互相干扰 | dashboard API 测试照此复刻（`tests/dashboard_api.rs`） |
| 演示种子 | `seed_demo.rs`（`ON CONFLICT` 幂等）：学校 `DEMO`、校区 `MAIN`、账号 `demo_student`（student/self）、`demo_service_admin`（service_admin/**global**）、`demo_knowledge_admin`（knowledge_admin/global），初始口令 `Demo@2026`，学号 `2024DEMO001`；**无学期/课表/报修数据** | dashboard 真实库验证需**自建 fixture**（学期 + 节次 + 本人课程 + 本人/他人报修工单），见 §9 |
| `api.md` §3.3 缺口 | §3.3 已给 dashboard 字段**建议**结构（`profile`/`today_schedule`/`todo_summary`/`repair_summary`/`unread_announcement_count`/`recent_announcements`）；**但缺少**：`today_schedule` 元素字段定义、`school_name` 缺失时语义、`date` 参数语义、权限口径、"空值占位"是否需显式标注 | 上述须与契约对齐；本轮按"最小一致实现 + §11 待确认 + §12 提请评审"处理，**不擅自改文档** |
| `api.md` §3.2 与实现的既有差异 | §3.2 `GET /me` 契约含 `school_name`，但实现 `MeData` **未返回** `school_name`（`src/api/auth.rs:77-88,239-255`） | 属**既有**差异，非本轮引入；本轮 dashboard 需要 `school_name`，故需新增取数能力（§7），并在 §12 提请评审 `school_name` 的来源与空值语义 |
| 环境约束 | Docker daemon 当前从 agent 沙箱**不可达**（命名管道缺失）；宿主经 `127.0.0.1:5432` 直连存在连到宿主 PostgreSQL 的风险 | 真实库用例须走"容器网络内运行测试进程（服务名 `db`）"或"`docker exec campuslife-db psql` 独立取证"；**当前为阻塞项**，见 §9/§10 |

**关键事实：** dashboard 所需横切底座（包络 / `error_code` / `request_id` / 路由与鉴权 / 身份上下文 / 课表服务 / 工单查询路径 / 学校表）**已全部就绪**，本轮主要是"1 个聚合端点 + 1 个聚合服务 + 2 项只读取数扩展 + 1 处路由与 `state.rs` 最小装配 + 测试"。**无需重构底座，无需新增迁移或依赖。**

---

# 2. 领域术语

**首页聚合（Dashboard Summary）**
: 指把"当前登录学生"的多个业务数据源（个人资料、当日课表、报修状态计数、待办、公告）在**单次请求**内组合成一个只读视图的能力；本组件以其为对象。

**聚合视图（Dashboard View）**
: 指首页聚合接口 `data` 中的整体结构，含 `profile`、`today_schedule`、`todo_summary`、`repair_summary`、`unread_announcement_count`、`recent_announcements` 六部分。

**今日课表（Today Schedule）**
: 指当前学生在其所在学期、指定（或校园本地当天）日期**实际生效**的课程集合；其元素语义与 `GET /api/v1/schedule/today` 的 `courses` 一致，由 B4-S1 领域纯计算（教学周、单双周、节次时间）产出。

**报修状态汇总（Repair Summary）**
: 指对"当前学生本人创建的报修工单"按状态聚合得到的计数视图，仅暴露三键 `submitted`（待受理）、`processing`（处理中）、`pending_confirmation`（待学生确认）；其余状态不进入该三键。

**待办汇总（Todo Summary）**
: 指个人清单中未完成条目的数量概览；本组件对应字段 `incomplete_checklist_items`。

**空值占位（Empty Placeholder）**
: 指某模块尚未实现时，聚合视图对该模块字段返回的**契约允许的空数组或零值**（如 `0`、`[]`）；它**不等于**"该模块已实现且结果为空"，须在验收与汇报中显式区分。

**部分降级（Partial Degradation）**
: 指聚合过程中某个**可选数据源**不可用或无数据（例如当前无学期）时，仅将对应字段降级为空/零值，而**不使整体请求失败**的语义。

**校园本地日期（Campus Local Date）**
: 指以校园所在时区（当前实现固定 `+08:00`，对应 `schools.timezone` 缺省 `Asia/Shanghai`）计算的"今天"日期；`date` 参数缺省时取该值。

**数据隔离（Data Isolation）**
: 指服务端自动将聚合范围限定为当前认证用户本人，不依赖前端隐藏或请求参数声明。

**只读取数（Read-only Data Access）**
: 指为完成聚合而新增的、只执行查询、不写库、不修改业务状态的仓储能力。

---

# 3. 角色与边界

## 3.1 核心角色

1. 学生（`student`）：首页聚合的**主要使用者**；查看本人信息、当日课表与报修概览。
2. 服务管理员（`service_admin`）/ 系统管理员（`system_admin`）：**非目标角色**；其访问口径待确认（见 §11 D-D1），本轮默认按"仅学生"处理。
3. 测试员：验证真实聚合（课表/报修计数来自数据库）、本人隔离（他人数据不计入）、部分降级（无学期）、错误语义；区分无库降级验证与真实数据库验证。
4. 运维/部署人员：启动 `campuslife-db` 沙箱、执行干净库迁移回归、装载演示种子、探活与排障。
5. 项目负责人/后端：维护 `router.rs`、`state.rs`、端口、公共 DTO 与错误映射，审核公共文件变更（对齐 `task-board.md` §8.3）。

## 3.2 外部系统

1. PostgreSQL（+pgvector，由 `campuslife-db`/compose 提供）：提供个人资料、学校名称、学期/课程/节次与报修工单数据；本组件执行只读查询。
2. 认证与权限组件（既有 `auth_guard` + `AuthContext` + `CurrentUser`）：为受保护路由注入可信身份与用户资料。
3. 课表业务组件（既有 `ScheduleService`）：提供当日课表领域视图（本轮以**应用服务复用**方式调用，非新增外部系统）。
4. 报修业务数据（既有 `repair_tickets`）：提供本人工单状态分布。
5. 前端应用（学生首页 FE04）：作为能力消费方；不承担权限判定与聚合计算。
6. 上游构建/检查工具链（cargo、rustfmt）与 Docker/Compose：触发编译、格式检查、测试与干净库迁移回归验证。

## 3.3 交互上下文

```plantuml
@startuml
skinparam componentStyle rectangle

actor "学生" as STU
actor "运维/部署人员" as OPS
actor "测试员" as QA

rectangle "CampusLife 学生首页聚合\n(Dashboard Summary)" as CORE

component "认证与权限组件\n(auth_guard + AuthContext)" as AUTH
component "课表业务组件\n(ScheduleService, B4-S1)" as SCH
component "前端学生首页\n(FE04)" as FE
database "PostgreSQL\n(schools / student_profiles /\nsemesters / course_schedules /\nsection_times / repair_tickets)" as DB
component "构建/检查工具链\n(cargo / rustfmt)" as CI
component "Docker 沙箱\n(campuslife-db)" as SBX

STU --> FE : 打开首页（查看课表/报修概览）
FE --> CORE : GET /me/dashboard?date= (Bearer)
CORE -> AUTH : 取可信 user_id / 角色 / 资料
CORE -> SCH : 复用当日课表视图（本人）
OPS --> SBX : 启动沙箱 / 干净库迁移回归 / 种子
OPS --> CORE : 部署 / 探活 / 排障
QA --> CORE : 验证真实聚合 / 本人隔离 / 部分降级
CI --> CORE : cargo check / test / fmt
CORE --> DB : 只读查询（学校名 / 本人课表 / 本人工单计数）
CORE ..> FE : 统一包络\n(code/message/data/request_id) 与错误包络
@enduml
```

> 说明：聚合一律经服务端隔离过滤；认证组件以"身份来源"出现，不展示其内部结构；课表组件以"被复用的应用服务"出现，不展示其内部计算细节；沙箱仅用于本地开发/验证。

---

# 4. DFX 约束

> 验收条件采用"当[场景]时 → 系统应[行为]"表述。

## 4.1 性能

1. 单个聚合请求在数据库正常时的 P95 响应时间应当 ≤ 500ms（本地开发机基线）。
2. 聚合应当以**固定上限的子查询次数**完成（建议 ≤ 4 次：学校名、当日课表、报修计数、可选资料），**不得**对课表/工单列表逐条查询（禁止 N+1）。
3. 报修计数应当**一次聚合查询**返回各状态计数，而非按状态逐个查询。

## 4.2 可靠性

1. 数据库不可用时：dashboard 应当返回受控错误（503 `SERVICE_UNAVAILABLE`），禁止 panic 或崩溃（对齐 `testing.md` §3.1 INF-03 精神）。
2. **部分降级**：任一可选数据源无数据（典型为"当前无学期"）时，系统应当返回 200 并将对应字段置为空/零值，**不得**整体失败（对齐 `api.md` §3.3"空状态"精神）。
3. 子查询失败与"无数据"必须可区分：无数据走降级；数据库错误走 500/503，**不得**把数据库错误伪装成"空数据"。
4. 聚合为**只读**操作：不得因 dashboard 请求产生任何写入副作用。

## 4.3 安全性

1. dashboard 为受保护接口；未认证请求一律返回 401 `UNAUTHORIZED`（对齐 `api.md` §1.5、`testing.md` §3.1 AUTH-03）。
2. `user_id`/`student_id`/`creator_id`/角色/`school_id` 只能来自认证上下文；即使请求携带伪造身份字段，服务端仍按令牌用户过滤（对齐 `testing.md` AUTH-05、§3.2）。
3. 学生只能看到**本人**数据：当日课表限定本人、报修计数限定本人创建；不得因查询参数而读到他人数据。
4. 错误响应不得泄露 SQL、堆栈、连接串、内部路径或资源存在性细节（对齐 `api.md` §1.3）。
5. 不得返回其他学校/校区的聚合数据（对齐 `api.md` §1.5 关键约束 3/4、`testing.md` AUTH-06）。

## 4.4 可维护性

1. 聚合完成、部分降级、越权拒绝、数据库异常等事件应当记录结构化日志（含 `request_id`，脱敏）。
2. `today_schedule` 与 `GET /schedule/today` 的课程元素必须**同构**（复用领域视图/DTO），避免两套字段定义漂移。
3. Handler 保持薄层（≤40 行且不含业务计算），聚合编排在 `application`（对齐 `development-rules.md` §3/§6）。
4. 普通 Rust 源文件建议 ≤400 行，超出需拆分或说明。

## 4.5 兼容性

1. API 前缀固定 `/api/v1`；端点路径、方法、权限、请求参数与响应字段必须与 `api.md` §3.3 一致；契约变更须先更新文档并评审（对齐 `development-rules.md` §8）。
2. 成功包络为 `code(HTTP 整数)/message/data/request_id`，错误包络含 `error_code`；dashboard 响应必须遵循**当前**包络，不得沿用旧的 `success` 字段。
3. **不新增迁移**：本轮不得改写 `0001`–`0004`；干净库仍按 `0001`→`0004` 依序执行（对齐 `database.md` §8）。
4. 路由与中间件顺序保持既有约束：公开路由（`/health*`、`/auth/login`、`/auth/captcha`、`/auth/register`）与既有受保护路由（`/me`、`/auth/logout`、3 条课表路由、11 条报修路由）行为不变；`PATCH /me` 仍显式 404。
5. `today_schedule` 元素结构一旦与 `GET /schedule/today` 对齐，后续任一方的字段变更须双方同步（见 §12 C-D2）。

## 4.6 运行与验证环境

1. 真实读写验证须在**正在运行的 `campuslife-db` 容器**上执行，`DATABASE_URL` 经环境变量传入（不得硬编码）。
2. 干净库回归：`docker compose -f deploy/compose.yaml down -v` 后重新 `up -d`，`0001`→`0004` 依序执行成功、`/api/v1/health` 探活 200、既有功能无回归（本轮**无新迁移**，故为回归验证）。
3. 真实库用例须自行 `purge_fixtures` / 自建 fixture 并在结束时清理，避免污染"当前学期"等既有判定（沿用 `tests/schedule_api.rs`/`tests/repair_api.rs` 范式）。

---

# 5. 核心能力

> 所有验收条件采用"当[场景]时 → 系统应[行为]"表述。
> 本轮端点清单（严格对齐当前 `api.md` §3.3）：

| # | 方法 | 路径 | 权限 | 优先级 | 本轮 |
|---|---|---|---|---|---|
| 1 | GET | `/api/v1/me/dashboard` | 学生（口径见 §11 D-D1） | P0 | ✅ |
| — | GET | `/api/v1/admin/dashboard` | 对应管理员 | P1 | ❌ 延后 |
| — | GET | `/api/v1/admin/statistics/overview` | 对应管理员 | P1 | ❌ 延后 |

**统一响应包络（对齐当前 `api.md` §1.2/§1.3）：**

成功（200）——`code` 为 HTTP 状态码整数，**无 `error_code`**：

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
  "code": 400,
  "error_code": "VALIDATION_ERROR",
  "message": "请求参数不合法",
  "data": null,
  "details": { "field": "date", "reason": "日期格式必须为 YYYY-MM-DD" },
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

## 5.1 学生首页聚合（`GET /api/v1/me/dashboard`）

### 5.1.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/me/dashboard`，方法 `GET`，权限"学生"（口径见 §11 D-D1），与 `api.md` §3.3 一致；受保护路由，复用既有 `auth_guard`。
   a. 验收条件：当未携带有效令牌访问时 → 返回 401 `UNAUTHORIZED`（含统一错误包络与 `request_id`）。
2. **请求参数**：可选查询参数 `date`（`YYYY-MM-DD`）；缺省取**校园本地当天**。
   a. 验收条件：当不传 `date` 时 → 使用校园本地当天日期；当 `date` 为合法 `YYYY-MM-DD` 时 → 使用该日期；当 `date` 非法（如 `2026-13-99`、`abc`）时 → 400 `VALIDATION_ERROR`（`details` 指明 `date`）。
3. **身份来源**：聚合范围恒为当前认证用户本人；禁止请求体/查询参数传入 `user_id`/`student_id`/`creator_id`/角色/`school_id`。
   a. 验收条件：当请求伪造 `user_id` 参数时 → 服务端仍以令牌用户聚合本人数据（对齐 `testing.md` AUTH-05）。
4. **`profile` 字段**：`profile.display_name` 取本人学生资料展示名（缺失时退化为用户名，语义与 `GET /me` 的 `display_name` 一致）；`profile.school_name` 取本人所属 `school_id` 对应学校名称。
   a. 验收条件：当本人资料与学校记录存在时 → `profile.display_name`/`profile.school_name` 为真实值。
   b. 验收条件：当缺少学生资料或学校记录时 → 对应字段返回 `null`（或按 §11 D-D3 定稿的语义），**不伪造**。
5. **`today_schedule` 字段**：返回本人**指定日期实际生效**的课程数组，元素字段与 `GET /api/v1/schedule/today` 的 `courses` **同构**（`id`、`course_name`、`weekday`、`start_section`、`end_section`、`start_time`、`end_time`、`classroom`、`teacher`、`week_type`），排序规则同当日课表（按 `weekday`、`start_section` 升序）。
   a. 验收条件：当本人当日有效课程存在时 → 数组元素字段与当日课表接口一致，且教学周/单双周过滤正确（对齐 `testing.md` SCH-01/SCH-03）。
   b. 验收条件：当本人当日无课程时 → 返回空数组 `[]`（不报错）。
6. **`today_schedule` 部分降级**：当**当前无可用学期**（课表服务返回 `SCHEDULE_SEMESTER_NOT_FOUND`）时，`today_schedule` 应当降级为 `[]`，且**整体仍返回 200**；不得因课表缺失使首页不可打开。
   a. 验收条件：当数据库存在但无当前学期时 → 响应 200 且 `today_schedule = []`。
   b. 验收条件：当课表子查询因数据库不可用失败时 → 返回 503（**不得**伪装为空数组，见规则 7）。
7. **`repair_summary` 字段**：对本人创建的报修工单按状态计数，仅暴露三键 `submitted`、`processing`、`pending_confirmation`。
   a. 验收条件：当本人有 `submitted`×2、`processing`×1、`completed`×3 时 → `repair_summary = { submitted: 2, processing: 1, pending_confirmation: 0 }`（`completed` 不计入）。
   b. 验收条件：当本人无任何工单时 → 三键均为 `0`。
   c. 验收条件：当他人工单存在时 → **不计入**本人 `repair_summary`（对齐 `testing.md` REP-03）。
8. **未实现模块字段**：`todo_summary.incomplete_checklist_items` 返回 `0`、`unread_announcement_count` 返回 `0`、`recent_announcements` 返回 `[]`（对齐 `api.md` §3.3）。
   a. 验收条件：当个人清单/公告模块尚未实现时 → 上述字段返回空值/零值，**不得**用固定假数据冒充实时数据。
   b. 验收条件：当审查响应时 → 上述字段与"真实聚合字段"在文档与汇报中**显式区分**（不表述为已实现模块）。
9. **响应结构**（对齐 `api.md` §3.3，`data`）：
   a. 验收条件：当请求成功时 → `data` 至少包含 `profile`、`today_schedule`、`todo_summary`、`repair_summary`、`unread_announcement_count`、`recent_announcements` 六部分。
10. **幂等与只读**：dashboard 为只读接口，重复请求结果稳定（除随时间/数据变化外），**不产生写入副作用**。
    a. 验收条件：当同一请求重复提交时 → 不产生任何写库操作。
11. **禁止项**：禁止在 Handler 中承载聚合逻辑或拼 SQL；禁止信任请求体身份；禁止把 SQLx 实体直接作为响应；禁止返回固定假数据。

**响应示例（`data` 结构，对齐 `api.md` §3.3）：**

```json
{
  "code": 200,
  "message": "请求成功",
  "data": {
    "profile": { "display_name": "演示学生", "school_name": "示例学校" },
    "today_schedule": [
      {
        "id": "uuid",
        "course_name": "数据结构",
        "weekday": 1,
        "start_section": 1,
        "end_section": 2,
        "start_time": "08:00",
        "end_time": "09:40",
        "classroom": "教学楼 A101",
        "teacher": "张老师",
        "week_type": "every"
      }
    ],
    "todo_summary": { "incomplete_checklist_items": 0 },
    "repair_summary": { "submitted": 0, "processing": 0, "pending_confirmation": 0 },
    "unread_announcement_count": 0,
    "recent_announcements": []
  },
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

> 说明：`today_schedule` 元素结构以 §11 D-D4/§12 C-D2 定稿为准；示例采用与 `GET /schedule/today` 同构的字段。

### 5.1.2 交互流程

```plantuml
@startuml
actor "学生" as U
participant "首页聚合组件" as APP
participant "认证上下文" as AUTH
participant "课表服务(ScheduleService)" as SCH
participant "PostgreSQL" as DB

U -> AUTH : Bearer 令牌（受保护路由）
AUTH --> APP : 可信 user_id + 资料
U -> APP : GET /me/dashboard?date=
APP -> APP : 校验 date（非法 → 400）
APP -> DB : 取学校名称（按本人 school_id）
APP -> SCH : 取本人当日课表
alt 无当前学期
    SCH --> APP : SCHEDULE_SEMESTER_NOT_FOUND
    APP -> APP : 降级 today_schedule = []
else 正常
    SCH --> APP : 当日课程视图
end
APP -> DB : 聚合本人各状态工单计数
alt 全部成功
    APP --> U : 200 + 聚合视图（真实字段 + 空值占位字段）
else 数据库不可用
    APP --> U : 503 SERVICE_UNAVAILABLE
end
@enduml
```

### 5.1.3 异常场景

1. **未认证**
   a. 触发条件：无有效令牌。
   b. 系统行为：鉴权中间件拒绝，业务逻辑不执行。
   c. 用户感知：401 + `UNAUTHORIZED`。
2. **`date` 非法**
   a. 触发条件：`date` 不符合 `YYYY-MM-DD` 或为非法日期。
   b. 系统行为：参数校验失败，不访问数据库。
   c. 用户感知：400 + `VALIDATION_ERROR`（`details` 含 `date` 原因）。
3. **当前无学期（部分降级）**
   a. 触发条件：数据库正常但无覆盖目标日期的学期。
   b. 系统行为：`today_schedule` 降级为 `[]`，其余字段正常聚合。
   c. 用户感知：200 + `today_schedule: []`。
4. **缺少学生资料/学校记录**
   a. 触发条件：本人无 `student_profiles` 记录或无对应 `schools` 记录。
   b. 系统行为：对应 `profile` 字段为空（`null`），不伪造。
   c. 用户感知：200 + `profile` 的相应字段为 `null`（按 §11 D-D3 定稿）。
5. **数据库不可用**
   a. 触发条件：数据库不可达（含 `db=None` 降级态）。
   b. 系统行为：返回受控错误，不崩溃、不伪装空数据。
   c. 用户感知：503 + `SERVICE_UNAVAILABLE`。
6. **子查询内部错误**
   a. 触发条件：SQL 执行异常（非"无数据"）。
   b. 系统行为：记录脱敏日志，返回内部错误。
   c. 用户感知：500 + `INTERNAL_ERROR`（不泄露 SQL/堆栈）。
7. **非学生角色访问（口径待 §11 D-D1）**
   a. 触发条件：管理员令牌调用 dashboard。
   b. 系统行为：按定稿口径处理（建议 403 `FORBIDDEN`，或与 `/me` 一致按登录用户处理）。
   c. 用户感知：403 + `FORBIDDEN`（若定稿为拒绝）。

---

# 6. 数据约束

> 本章定义**逻辑约束**（字段业务含义、取值范围、格式、关联、唯一/必填），不含数据库字段类型、存储方式、索引实现细节。

## 6.1 首页聚合视图（DashboardView，逻辑对象）

对应 §5.1 响应 `data`；非持久化对象，由聚合过程产出。

1. **profile**：对象；含 **display_name**（字符串或 `null`；本人展示名，缺失时语义与 `GET /me` 一致）、**school_name**（字符串或 `null`；本人所属学校名称）。
2. **today_schedule**：数组；元素字段与 `GET /api/v1/schedule/today` 的 `courses` 元素**同构**；本人指定日期实际生效课程，按 `weekday`、`start_section` 升序；无课程时为空数组。
3. **todo_summary**：对象；含 **incomplete_checklist_items**（非负整数；未实现时 `0`）。
4. **repair_summary**：对象；含 **submitted**、**processing**、**pending_confirmation**（均为非负整数）；仅统计本人创建的工单；其余状态不进入该三键。
5. **unread_announcement_count**：非负整数；未实现时 `0`。
6. **recent_announcements**：数组；未实现时 `[]`。

## 6.2 既有领域对象（本轮只读复用）

> 以下为已存在对象，本轮**不新增字段、不修改结构**；列出以确保聚合约束与来源一致。

1. **学生资料（`student_profiles` + `users`）**：**school_id** 用于确定学校名与聚合范围；**display_name** 用于 `profile.display_name`；**campus_id** 当前恒为 `null`（`load_profile` 固定，见 §11）。
2. **学校（`schools`）**：**id**、**name**、**code**、**timezone**（缺省 `Asia/Shanghai`）；本轮仅按 **id** 读取 **name**。
3. **课程安排（`course_schedules`）**：**student_id**（隔离键）、**semester_id**、**weekday**、**start_section**、**end_section**、**start_week**、**end_week**、**week_type**（`every`/`odd`/`even`）；当日生效由 B4-S1 纯计算判定。
4. **报修工单（`repair_tickets`）**：**creator_id**（隔离键）、**status**（受控七值）；本轮仅按 `creator_id` 分组计数 `status`。

## 6.3 迁移与索引约束（本轮）

1. **本轮不新增任何迁移**：不创建 `0005_*.sql`，不改写 `0001`–`0004`（对齐 `database.md` §8 与迁移不可变原则）。
2. **不新增表、不新增列、不新增约束**：dashboard 完全复用既有表结构。
3. **索引充分性（结论：既有索引已覆盖本轮查询模式）**：
   a. 报修计数走 `repair_tickets(creator_id, status, ...)`（`0004` 已有 `idx_repair_tickets_creator_status_created(creator_id, status, created_at DESC)`）。
   b. 课表查询走 `course_schedules(student_id, semester_id, weekday)`（`0003` 已有 `idx_course_schedules_student_semester_weekday`）。
   c. 学校名按 `schools.id` 主键读取。
   d. 验收条件：当审查本轮 SQL 时 → 上述查询均命中既有索引路径，**不得**引入全表扫描的新查询模式。
4. **若后续确需新索引/新表/新列**：编号顺延为 **`0005_*.sql`**（由后端负责人统一分配，命名 `0005_<简短描述>.sql`），且**必须先**更新 `database.md` 逻辑模型并评审（对齐 `database.md` §10 变更流程）；本轮不触发此路径。
5. **禁止在迁移中写种子数据**（对齐 `database.md` §9）。

---

# 7. 分层落地与模块设计（约束性要求，具体签名由设计阶段确定）

> 本章为**约束性落地要求**（边界与职责），不含具体函数签名/字段类型；具体设计由 spec-design 阶段细化。

## 7.1 分层职责（沿用既有四件套）

1. **`domain`（纯规则，不含 axum/sqlx/argon2）**：
   a. 新增**只读端口**（在 `domain/ports.rs` 追加，不新建错误类型，复用 `RepoError`/`RepoResult`）：①"按本人 + 状态"的报修计数查询；②"按 `school_id` 取学校名"查询。具体端口拆分/命名由设计阶段确定（可扩展既有 `RepairTicketRepo` 或新增独立只读端口；建议新增独立只读端口以保持职责单一）。
   b. 新增领域值对象：报修状态汇总（三键结构）与首页聚合视图（供 `api` 层 DTO 转换；**不暴露 SQLx 实体**）。
   c. 若涉及"仅计三键"的投影规则（从状态计数到 `repair_summary` 的映射），应在 `domain` 以纯函数表达并可独立单测。
2. **`application`**：
   a. 新增 `DashboardService`：编排"学校名取数 → 复用 `ScheduleService::today_schedule` → 报修计数 → 汇总投影"；持有 `Arc<ScheduleService>` 与上述只读端口。
   b. 统一错误语义与**部分降级**判定（识别"无当前学期"并降级；识别"数据库不可用"并向上映射 503）。
   c. 返回领域视图，不返回 SQLx 实体。
3. **`infrastructure`**：
   a. 以 SQLx **运行时 API** 实现新增只读端口；复用既有 `pool_or_unavailable`/`map_db_error`（`db=None` → `Unavailable`）。
   b. SQL 全参数绑定，**禁用 `sqlx::query!`/`query_as!` 编译期宏**；行结构**绝不用作 API 响应**。
4. **`api`**：
   a. 新增薄 Handler（≤40 行且不含业务计算）+ 响应 DTO；请求查询参数仅 `date`。
   b. `today_schedule` 元素 DTO **复用**课表端点既有元素 DTO 的结构（避免字段漂移）。
5. **`state`**：`AppState` 新增 `dashboard: Arc<DashboardService>` 字段并装配（最小改动；`db=None` 时不 panic，调用期返回 `Unavailable`）。
6. **`router`**：在既有 **`protected`** 分组新增 `GET /me/dashboard`（复用既有 `auth_guard`）；**不新增**前置校验中间件（若为 `date` 提供鉴权前 fail-fast 400，须与既有 `schedule_routes` 的层序语义一致，具体由设计阶段确定）。

## 7.2 依赖方向约束

1. `api` → `application` → `domain`；`infrastructure` 实现 `domain` 端口。
2. `domain` 不得依赖 axum/sqlx/argon2/reqwest。
3. `application` 不依赖 axum 请求对象，不暴露数据库实体。
4. 业务聚合逻辑不得出现在 Handler 与 `main.rs`。

## 7.3 代码规模与公共文件

1. Handler ≤40 行且无业务计算；普通 Rust 源文件建议 ≤400 行。
2. 若改动 `src/api/router.rs`、`src/state.rs`、各 `mod.rs`、`src/error.rs`（预期不改）等**公共/共享文件**，须在交付汇报中**逐文件显式声明**（改了什么、为什么、影响面）（对齐 `task-board.md` §8.3）。

---

# 8. 错误语义与状态码、安全与日志脱敏

## 8.1 状态码与错误码映射（本轮全部复用既有通用码，不新增领域码）

| 场景 | HTTP | error_code | 说明 |
|---|---:|---|---|
| 成功聚合 | 200 | ——（成功无 `error_code`） | `data` 含六部分字段 |
| `date` 非法 | 400 | `VALIDATION_ERROR` | 携带 `details`（字段级原因） |
| 未认证 / 令牌无效 | 401 | `UNAUTHORIZED` | 鉴权中间件统一出口 |
| 非学生角色访问（若定稿为拒绝） | 403 | `FORBIDDEN` | 口径见 §11 D-D1 |
| 未注册路径（如 `POST /me/dashboard`） | 404 | `NOT_FOUND` | `fallback(not_found)` 统一出口 |
| 数据库不可用 / `db=None` | 503 | `SERVICE_UNAVAILABLE` | 不得 panic、不得伪装空数据 |
| 子查询内部错误 | 500 | `INTERNAL_ERROR` | 脱敏，不泄露 SQL/堆栈 |
| 无当前学期 | 200 | —— | **部分降级**：`today_schedule = []`（非错误） |
| 缺少资料/学校记录 | 200 | —— | 对应 `profile` 字段为空（非错误） |

## 8.2 安全约束（红线）

1. 身份与范围只来自 `AuthContext`；请求体/查询参数中的身份字段一律忽略。
2. 聚合范围恒为本人（课表 `student_id`、报修 `creator_id`）；不得因参数读取他人数据或跨校数据。
3. 错误响应不携带 SQL、堆栈、连接串、内部路径、资源存在性细节（对齐 `api.md` §1.3）。
4. 密钥/凭据只走后端环境变量，不进入源码、日志、响应（对齐 `development-rules.md` §10）。

## 8.3 日志与脱敏

1. 记录：聚合完成（含 `request_id`、子查询次数摘要）、部分降级（无学期）、越权拒绝、数据库异常（含错误摘要）。
2. 不记录：完整令牌、密码、`DATABASE_URL`、敏感个人字段明文。
3. 日志格式与既有 `tracing` 使用方式一致，便于链路追踪。

---

# 9. 测试策略与可执行验收判据

> 区分**可执行（无需真实库）**与**需真实容器/数据库**（须给出容器网络内或 `docker exec` 的可靠执行路径）。Docker 不可达导致的阻塞项须**如实标注**（对齐 `testing.md` §1）。

## 9.1 单元测试（可执行，无需数据库）

1. **报修汇总投影纯规则**：given 状态计数集合 → 仅提取 `submitted`/`processing`/`pending_confirmation`，其余状态被忽略；缺失状态计 `0`。
2. **`date` 参数解析**：合法 `YYYY-MM-DD` 解析成功；非法值（日期越界/格式错误）被拒绝。
3. **验收条件**：当运行 `cargo test --locked` 时 → 上述纯函数用例通过。

## 9.2 无库降级 API 测试（可执行，`tests/dashboard_api.rs`）

> 复刻 `tests/schedule_api.rs`/`tests/repair_api.rs` 的 `test_state()`（`DATABASE_URL` 指向 `127.0.0.1:59999` 未监听端口、`DATABASE_CONNECT_TIMEOUT_SECONDS=1`、`CAPTCHA_ENABLED=false`）+ `spawn_server()`（`127.0.0.1:0` + `axum::serve` + `reqwest`）。

1. **未登录 401**：无 `Authorization` 访问 `/me/dashboard` → 401 `UNAUTHORIZED`（含统一包络 + `request_id`）。
2. **`date` 非法 400**（若实现鉴权前 fail-fast 校验）：`?date=2026-13-99` / `?date=abc` → 400 `VALIDATION_ERROR`（含 `details`）。
3. **数据库不可用 503**：携带形态合法令牌（如 64 位十六进制）访问 → 503 `SERVICE_UNAVAILABLE`，**不 panic**，含统一包络 + `request_id`。
4. **未注册方法/路径 404**：`POST /me/dashboard`、`PATCH /me/dashboard` 等 → fallback 统一 404。
5. **回归**：`/health` 200；`/me`、`/auth/logout`、`/semesters/current`、`/schedule/today`、`/schedule/week`、`/repairs*`、`PATCH /me` 显式 404 等既有行为不变。
6. **验收条件**：当运行 `cargo test --locked --test dashboard_api` 时 → 上述用例全部通过。

> **如实标注：** 无数据库时**无法完成鉴权**，故"真实聚合""本人隔离""部分降级""越权口径"**不能在无库场景断言**，须在真实库场景验证（§9.3）——**不得伪报为无库通过**。

## 9.3 真实数据库用例（`#[ignore]`，需真实容器/数据库）

1. **用例合并为一个**（避免并发用例互相干扰），含 `purge_fixtures` 自清理 + 自建 fixture：
   - 学期（覆盖目标日期）+ 节次时间配置 + 本人课程（含单双周边界）；
   - 本人报修工单（覆盖 `submitted`×N、`processing`×N、`pending_confirmation`×N，并含 `completed` 验证"不计入"）；
   - **他人**报修工单（验证不计入本人汇总）；
   - 管理员账号（用于角色口径断言，视 §11 D-D1 定稿）。
2. **断言清单**：
   a. 学生登录 → `GET /me/dashboard` → 200；`profile.display_name`/`school_name` 为真实值。
   b. `today_schedule` 元素字段与 `/schedule/today` 一致，且仅含本人课程；单双周过滤正确。
   c. `repair_summary` 三键计数正确，`completed` 等不计入，他人工单不计入。
   d. `todo_summary.incomplete_checklist_items == 0`、`unread_announcement_count == 0`、`recent_announcements == []`（未实现占位）。
   e. **部分降级**：构造"无覆盖目标日期的学期"场景 → 200 且 `today_schedule == []`（其余字段正常）。
   f. 身份伪造：查询串携带 `user_id`/`student_id` → 仍返回本人数据。
   g. 角色口径：按 §11 D-D1 定稿断言（403 或按登录用户处理）。
3. **验收条件**：当对运行中的 `campuslife-db` 执行 `--ignored` 用例时 → 上述断言全部通过并记录真实输出。

## 9.4 可靠执行路径（真实库）

> **关键约束：** 不得在宿主经 `127.0.0.1:5432` 直连（既有 B4-S1 方式存在连到宿主 PostgreSQL 18 而非容器的风险）。须让**测试进程与数据库处于同一容器网络**，或改用容器内取证通道。

- **方式 A（首选，容器网络内运行测试进程）**：
  ```bash
  docker network ls | grep deploy
  DOCKER_BUILDKIT=0 docker run --rm --network deploy_default \
    -e DATABASE_URL="postgres://campuslife:change_me@db:5432/campuslife" \
    -v "$PWD/project/backend:/work" -w /work rust:1.90-bookworm \
    cargo test --locked --test dashboard_api -- --ignored
  ```
  > 若 `campuslife-backend` 镜像内含 Rust 工具链，亦可用 `docker exec ... cargo test ...`；执行前先确认镜像是否含 cargo。

- **方式 B（容器内取证通道，独立核对）**：
  ```bash
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT current_database(), inet_server_port(), version();"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT creator_id, status, COUNT(*) FROM repair_tickets GROUP BY 1,2;"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT version FROM _sqlx_migrations ORDER BY version;"
  ```

## 9.5 干净库迁移回归（需真实容器/数据库）

1. `docker compose -f deploy/compose.yaml down -v` 后 `up -d`，确认容器 `healthy`；启动后端触发 `run_migrations`。
2. 断言：`0001`→`0004` 依序成功（**本轮无新迁移**，为回归验证）；`/api/v1/health` 200；既有端点无回归。
3. `docker exec campuslife-db psql ... -c "\dt"` 确认既有表未被破坏。

## 9.6 验证分层总表

| 类别 | 状态（当前环境） | 命令 |
|---|---|---|
| 编译与格式 | **可执行** | `cargo fmt --all --check` / `cargo check --locked` |
| 领域纯规则单测 | **可执行** | `cargo test --locked` |
| 无库降级 API 测试 | **可执行** | `cargo test --locked --test dashboard_api` |
| 真实库 `#[ignore]` 用例 | **需真实容器/数据库**（当前 Docker 不可达 → **阻塞**，待恢复后执行） | 见 §9.4 方式 A/B |
| 干净库迁移回归 | **需真实容器/数据库**（当前 **阻塞**） | `docker compose -f deploy/compose.yaml down -v && up -d` |
| 容器编排静态校验 | **可执行** | `docker compose -f deploy/compose.yaml config` |
| 越界改动自检 | **可执行** | `git diff --stat` / `git status --short` |

> **阻塞标注：** 当前 agent 沙箱内 Docker daemon 不可达（`desktop-linux`/`default` 命名管道缺失），§9.3/§9.5 的**真实库项标记为"阻塞/未执行"**，待 Docker 恢复后按 §9.4 执行，**不得伪报**。

---

# 10. 分阶段实施顺序与每步验收判据

```text
S1 基线确认（分支/工作区）      → S2 端口与领域视图 → S3 只读仓储实现
        → S4 DashboardService → S5 API 层(DTO+Handler) → S6 路由与 state 装配
        → S7 无库降级测试 → S8 真实库 #[ignore] 用例 → S9 干净库迁移回归
        → S10 质量门槛与交付汇报
```

1. **S1 基线确认**：确认 `main` 分支、工作区干净，记录"直接在主分支开发"的裁定。
   - 判据：`git branch --show-current` = `main`；`git status --short` 无输出。
2. **S2 端口与领域视图**：在 `domain` 追加 2 个只读端口与聚合视图值对象；补充投影纯函数与单测。
   - 判据：`cargo test --locked` 通过；`grep -rnE "axum|sqlx" src/domain/dashboard*.rs` 无匹配（`domain` 保持纯粹）。
3. **S3 只读仓储实现**：SQLx 运行时 API 实现"学校名""本人报修计数"；SQL 全绑定；`db=None` → `Unavailable`。
   - 判据：`cargo check --locked` 通过；`grep -nE "query!|query_as!" src/infrastructure/<新增文件>` 无匹配。
4. **S4 `DashboardService`**：编排取数与复用 `ScheduleService`；实现部分降级与错误映射。
   - 判据：`cargo check --locked` 通过；业务逻辑不在 Handler。
5. **S5 API 层**：查询参数解析（`date`）、响应 DTO（`today_schedule` 复用课表元素结构）、薄 Handler。
   - 判据：`cargo check --locked` 通过；Handler ≤40 行。
6. **S6 路由与 state 装配**：`protected` 分组新增 `GET /me/dashboard`；`AppState` 新增 `dashboard` 装配；补 `mod.rs` 声明。
   - 判据：`git diff -- src/api/router.rs` 仅新增一条路由；`git diff --stat -- src/state.rs` 小范围新增；既有路由与层序零改动。
7. **S7 无库降级测试**（§9.2）。
   - 判据：`cargo test --locked --test dashboard_api` 通过；随机端口；含 `#[ignore]` 标注。
8. **S8 真实库用例**（§9.3，`#[ignore]`）。
   - 判据：对运行中 `campuslife-db` **实执行一次**并记录真实结果；或**如实标注"阻塞/未执行"**。
9. **S9 干净库迁移回归**（§9.5）。
   - 判据：`0001`→`0004` 依序成功；health 200；无回归；或标注阻塞。
10. **S10 质量门槛与交付汇报**：
    - `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked` 全通过；
    - `git diff --stat` 确认改动仅限允许范围；未新增 crate；未改 `project/docs/`、前端、`Dockerfile`/compose、`0001`–`0004`；
    - 公共文件扩展逐文件披露；四类验证结论（编译/格式、无库测试、真实库测试、干净库迁移）**分别标注**。

---

# 11. 待确认决策点与缺失输入清单

> 以下一律保持"待确认"，**不得擅自定稿**；给出建议默认供评审。

| 编号 | 事项 | 状态 | 对本轮的影响 | 建议默认（待用户确认） |
|---|---|---|---|---|
| **D-D1** | dashboard 权限口径（仅学生 vs 任意登录用户；管理员调用是否 403） | **待确认** | 决定权限校验与 403 断言 | 建议**仅学生**（对齐 `api.md` §3.3 标注"学生"），管理员 → 403 `FORBIDDEN` |
| **D-D2** | `date` 参数语义（是否允许任意/历史日期；默认取本地当天） | **待确认** | 决定校验规则与降级判定 | 建议与 `GET /schedule/today` 完全一致（可选 `date`，缺省本地当天，允许合法日期） |
| **D-D3** | `profile.school_name` 缺失（无学生资料/无学校记录）时的语义 | **待确认** | 决定响应字段是否 `null` 或省略 | 建议返回 `null`（字段存在、值为空），并在 `api.md` §3.3 明确"可空" |
| **D-D4** | `today_schedule` 元素字段契约（`api.md` §3.3 未定义元素结构） | **缺失输入** | 决定响应字段与前端类型 | 建议**与 `GET /schedule/today` 的 `courses` 元素同构**（见 §12 C-D2） |
| **D-D5** | `todo_summary`/`unread_announcement_count`/`recent_announcements` 空值占位是否需在契约中显式标注"未实现" | **待确认** | 影响验收措辞与前端空状态 | 建议在 `api.md` §3.3 明确"未实现模块返回空/零值"，验收时显式区分 |
| **D-D6** | 无当前学期时是"降级空数组"还是"整体 404" | **待确认** | 决定异常语义与断言 | 建议**降级空数组 + 200**（首页不应因无学期不可打开） |
| **D-D7** | "校园本地日期"来源：固定 `+08:00` vs `schools.timezone` | **待确认** | 决定"今天"口径 | 本轮沿用既有 `today_local()`（固定 `+08:00`），与 B4-S1 一致；后续统一时区再改 |
| **D-D8** | 是否复用/扩展既有 `RepairTicketRepo` 或新增独立只读端口 | **待确认** | 决定端口边界 | 建议新增独立只读端口（职责单一）；设计阶段定稿 |
| **D-D9** | 特性分支基线（仓库无 `develop`） | **已裁定（沿用）** | 决定开发分支 | 沿用 B4-S1/B5-S1 裁定"**直接在主分支 `main` 开发**"；若改判 `feature/*` 须重新裁定 |
| **D-D10** | `school_name` 与 `api.md` §3.2 `GET /me` 契约的既有差异是否一并修正 | **待确认** | 影响是否改动 `GET /me` | 建议**本轮不动 `GET /me`**，仅在 §12 提请评审；如需一致化，另开批次 |

**缺失输入 / 需新增依赖授权项：**

1. **无需新增依赖**：本轮全部能力由既有依赖（`axum`/`sqlx`/`chrono`/`uuid`/`serde`）承担；预计**零新增 crate**。若实施中发现确需新增（例如时区解析），必须**先停下**并标注"需用户授权"。
2. **依赖恢复项（环境）**：真实库验证依赖 Docker daemon 可达（当前**阻塞**）；须待 `campuslife-db` 可用后执行 §9.3/§9.5。
3. **与前序批次无关的未决项**：D01/D02（模型供应商与向量维度）、D05（课表数据来源）、D09（文件存储）等**本轮不涉及**，但其状态影响 B6/B7 的启动（见 §1.4.1）。

---

# 12. 契约拟改点（仅供评审，本轮**不实际改写** `project/docs/`）

> 依据"契约文档允许优先修改以对齐实现，但须显式列出拟改点并提请评审"的规则。以下为**建议改动**，须经评审后另行实施。

| 编号 | 位置 | 现状 | 拟改点（建议） | 理由 |
|---|---|---|---|---|
| **C-D1** | `api.md` §3.3 `profile` | 给了 `{ display_name, school_name }` 但未说明空值语义 | 明确"`school_name` 在缺少学校记录时为 `null`；`display_name` 缺失时退化为用户名" | 使实现与契约一致，避免前端空状态歧义 |
| **C-D2** | `api.md` §3.3 `today_schedule` | 仅写 `[]`，**未定义元素结构** | 明确"元素字段与 §4.4 周课表 `courses` 元素一致（id/course_name/weekday/start_section/end_section/start_time/end_time/classroom/teacher/week_type）" | 防止 dashboard 与课表接口字段漂移（§4.4 已定义同构元素） |
| **C-D3** | `api.md` §3.3 未实现字段 | 有"尚未实现的模块返回空数组/零值"总则 | 在字段级标注 `todo_summary`/`unread_announcement_count`/`recent_announcements` 当前为**未实现占位** | 验收与汇报需显式区分"真实聚合"与"空值占位"（防误报） |
| **C-D4** | `api.md` §3.3 `date` 参数 | 示例仅给 `?date=2026-10-30`，未定义语义 | 明确"`date` 可选，缺省为校园本地当天，格式 `YYYY-MM-DD`，非法返回 400" | 与 §4.2 `today` 参数语义一致 |
| **C-D5** | `api.md` §3.3 权限列 | 表中标注"学生" | 维持"学生"，并明确管理员调用的处理（建议 403） | 与 §1.5 角色权限原则一致 |
| **C-D6** | `api.md` §3.3 `repair_summary` | 给了三键示例 | 明确"仅统计本人创建工单；其余状态（`accepted`/`completed`/`rejected`/`cancelled`）不进入三键" | 明确口径，避免"为什么 completed 不出现"的歧义 |
| **C-D7** | `api.md` §3.3 无学期场景 | 未说明 | 明确"无可用学期时 `today_schedule` 返回 `[]`，整体 200" | 首页可用性红线（§5.1 规则 6） |
| **C-D8**（旁证） | `api.md` §3.2 `GET /me` vs 实现 | 契约含 `school_name`，实现未返回 | 另行评审：要么契约去掉 `school_name`，要么实现补齐 | 属**既有差异**，本轮不引入也不修复（见 §11 D-D10） |

> 上述改动**本轮不实施**；实施前须同步前端类型与测试（对齐 `api.md` §13、`development-rules.md` §8）。

---

# 13. 本轮不做项（Out of Scope，汇总）

1. 课程 CRUD / 课表导入（BE19/BE20）。
2. 报修 P1：`cancel`/`reject`/`assign`/`reopen`（BE26 剩余）。
3. 公告/通知（BE44/BE45）与个人清单（BE46）；本轮仅作空值占位。
4. 管理端 dashboard / 统计（`api.md` §10）。
5. B6 AI Provider / 文档入库、B7 RAG / Agent（`api.md` §6/§7）。
6. 前端学生首页与 Mock（前端负责）。
7. `PATCH /me`（保持显式 404）。
8. 通知/消息推送。
9. 新迁移、既有迁移改写、`project/docs/` 实际改写、前端/`Dockerfile`/compose 改动。
10. 实际教务/后勤系统对接；任何种子数据写入迁移。