# CampusLife 课表查询（schedule_query）实现方案设计

> **特性标识：** schedule_query
> **任务编号：** B4-S1（对应 `task-board.md` 的 BE08 + BE17 + BE18）
> **文档类型：** 技术设计（Design，"怎么做"；架构、接口、数据模型与算法规则，不含逐行实现）
> **需求基线：** `.codeartsdoer/specs/schedule_query/spec.md`（V1.0，855 行）
> **契约基线：** `project/docs/api.md`（§1.5 关键约束、§4.1/§4.2/§4.4）、`architecture.md`（§4 依赖方向、§5.3 课表查询、§7 架构约束）、`database.md`（§1/§2/§3/§4/§7/§8/§9）、`development-rules.md`（§2.1/§3/§5/§6/§8/§9/§10/§12/§14）、`task-board.md`（B2 BE08、B4 BE17/BE18、§8.3/§8.4、§9.2）、`testing.md`（§1/§2/§3.2 SCH-01…SCH-08、§6/§7）、`open-decisions.md`（D03/D05/D06）
> **存量基线：** `backend_foundation`（B1 + 迁移机制 + `0001_core_entities.sql`）、`auth_and_permission`（认证/鉴权/`AuthContext` + `0002_auth_sessions.sql`）、`docker_configuration`（沙箱与全栈编排）
> **本轮结论：** 新增迁移 `0003_*.sql`（学期 / 节次时间配置 / 课程安排三张表，无种子数据），按既有四层分层实现**三个只读端点**（`GET /api/v1/semesters/current`、`GET /api/v1/schedule/today`、`GET /api/v1/schedule/week`）与**领域纯计算**（教学周 / 单双周 / 节次时间推导）；用户身份一律取自认证上下文，节次时间一律取自数据库配置。
> **约束：** 本文只做设计，**不修改任何代码或 `project/docs/` 契约文档**；涉及命名、粒度、错误码、当前学期规则、契约缺失字段、`develop` 基分支等未决项一律保持"待确认"，**不擅自定稿**。

---

# 一、需求与存量功能关系分析

本章以 `project/backend` 的**真实代码现状**为准（非 spec 描述），逐条比对需求与存量实现的匹配程度，作为增量设计的基础。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 判定依据：功能语义与存量代码**完全或高度**重合，无需改造或仅需接入即可复用。匹配度四档：100%（直接可用）/ 75%（主体可用，需小幅修正）/ 50%（机制在、语义待补）/ 25%（仅骨架）。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 统一成功响应包络（`success/code/message/data/request_id`） | `ApiResponse<T>` + `ApiResponse::ok` | `src/error.rs:90-110` | 100% |
| 统一错误响应包络（含可选 `details`） | `ApiErrorBody` + `AppError::into_api` + `impl IntoResponse for ApiError` | `src/error.rs:112-121,242-269` | 100% |
| 业务码枚举（本轮所需 400/401/404/422/503） | `ErrorCode` 已含 `BadRequest`/`ValidationError`/`Unauthorized`/`NotFound`/`BusinessRuleViolation`/`ServiceUnavailable` | `src/error.rs:13-58` | 100% |
| 状态码 ↔ 业务码映射（400/401/403/404/503/500 子集） | `AppError::status_code`/`error_code` | `src/error.rs:196-217` | 75%（缺 422 产出路径，见 1.1.2） |
| 请求追踪标识生成/沿用/回显 | `RequestId` + `request_id` 中间件 | `src/error.rs:60-88`、`src/api/middleware.rs:12-25` | 100% |
| `/api/v1` 前缀 + 统一 404 包络 | `build_router` + `fallback(not_found)` | `src/api/router.rs:42-49,70-72` | 100% |
| 受保护路由分组 + 鉴权中间件 | `protected` 子 Router + `route_layer(from_fn_with_state(auth_guard))` | `src/api/router.rs:25-31` | 100% |
| 可信用户上下文注入 | `auth_guard` 注入 `AuthContext{user, profile}` | `src/api/auth_middleware.rs:48-78` | 100% |
| 认证上下文提取器（Handler 取身份） | `AuthContext: FromRequestParts`（缺失即 401） | `src/api/auth_middleware.rs:17-45` | 100% |
| 身份仅来自认证上下文（禁请求体身份） | `AuthContext.user.user_id`（`CurrentUser`） | `src/domain/user.rs:66-74`、`src/api/auth_middleware.rs:68-73` | 100% |
| 学生本人隔离规则 | `CurrentUser::can_access_self` | `src/domain/user.rs:87-89` | 100% |
| 惰性连接池（DB 不可用仍可启动） | `create_lazy_pool` | `src/infrastructure/database.rs:11-17` | 100% |
| 迁移机制唯一来源（启动执行） | `run_migrations`（`sqlx::migrate!("./migrations")`）+ `main.rs` 调用 | `src/infrastructure/database.rs:22-24`、`src/main.rs:26-35` | 100% |
| 运行时 SQLx 仓储 + 连接层错误映射 | `SqlxAccountRepo` + `pool_or_unavailable` + `map_db_error` | `src/infrastructure/auth_repo.rs:14-26,39-74` | 100% |
| 仓储端口 trait 模式（`async_trait`） | `AccountRepo`/`SessionRepo`/`IdentityRepo` + `RepoError`/`RepoResult` | `src/domain/ports.rs:24-61` | 100% |
| 端口错误 → `AppError` 映射（Unavailable→503） | `map_repo_error` | `src/application/auth.rs:222-230` | 100% |
| 学校/校区/用户/角色/学生资料表 | `0001_core_entities.sql`（`schools`/`campuses`/`users`/`user_roles`/`student_profiles`） | `migrations/0001_core_entities.sql:6-59` | 100% |
| 服务端会话表 | `0002_auth_sessions.sql` | `migrations/0002_auth_sessions.sql:5-16` | 100% |
| 应用共享状态装配 | `AppState{config, db, auth}` + `AppState::new` | `src/state.rs:17-50` | 100% |
| 无库降级 HTTP 集成测试范式（真实回环 + reqwest） | `test_state()` 死端口 + `spawn_server` | `tests/auth_api.rs:11-33` | 75%（骨架可复用，需为课表新建文件） |
| 真实数据库用例标注范式 | `#[ignore = "requires real PostgreSQL ..."]` | `tests/auth_api.rs:147-179` | 100% |

**结论：** 课表查询所需的**横切底座（包络 / 错误码 / 追踪 / 路由与鉴权 / 状态装配 / 连接池与迁移 / 仓储与端口模式 / 测试范式）已全部就绪**；`0001` 提供用户/学校归属，`0002` 提供会话与鉴权链路。本轮**无需重构底座**，主要是**补齐课表四件套 + `0003` 迁移 + 三个路由注册 + `state.rs` 最小装配 + 课表测试**。

### 1.1.2 需要扩展的功能

> 判定依据：存量已有机制主体，但需求语义尚未覆盖，需在**不破坏既有契约与中间件顺序**的前提下做增量改造。

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---|---|---|---|
| 三个课表路由注册（受保护） | `protected` 子 Router 已有 `route_layer(auth_guard)`，仅含 `/me`、`/auth/logout` | **差异**：无课表路由 | 仅在 `protected` 内追加 `GET /semesters/current`、`GET /schedule/today`、`GET /schedule/week` 三条 `.route(...)`；**不改动** `public` 分组、`route_layer` 位置与 `build_router` 其余层序（`src/api/router.rs:25-31`） |
| `state.rs` 装配课表服务 | `AppState{config, db, auth}` | **差异**：无 `ScheduleService` 及其端口/仓储实例 | 在 `AppState` **新增**只读字段 `schedule: Arc<ScheduleService>`，装配 `SqlxScheduleRepo`（持 `db` 克隆）；既有 `auth` 装配语义不变（`src/state.rs:26-49`） |
| 模块声明 | `api/mod.rs`、`application/mod.rs`、`domain/mod.rs`、`infrastructure/mod.rs` 各声明既有模块 | **差异**：无课表模块 | 各 `mod.rs` 各追加一行模块声明；`domain` 不引入新依赖（`src/domain/mod.rs:3`） |
| `AppError` 表达 422 业务规则 | `ErrorCode::BusinessRuleViolation` **已定义但无对应 `AppError` 变体** | **差异**：若"未配置节次"定稿 422，则当前无法产出，且 `status_code`/`error_code`/`message`/`details` 五处需同步分支（Rust 强制穷尽） | **若确认 422**：新增 `AppError::BusinessRuleViolation{message}` 并补齐 4 处分支与构造方法；**否则**改用既有 `NotFound`/`Validation` 语义（错误码取舍**待确认**，见 2.10 新增-S8） |
| 课表 API 集成测试 | `tests/auth_api.rs` 已建立无库降级 + `#[ignore]` 范式 | **差异**：无课表用例 | 新增 `tests/schedule_api.rs`，复刻 `test_state()`（死端口）/`spawn_server()` 范式（`tests/auth_api.rs:11-33`） |

### 1.1.3 需要新增的功能或接口

> 判定依据：存量代码**完全没有**对应实现。按业务模块分组，标注输入 / 输出 / 核心逻辑与依赖关系。

**（A）数据迁移 `0003_*.sql`（对应 BE08，`database.md` §2/§4/§7/§8）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 学期表 `semesters` | DDL | 学期结构（名称/起止/教学周配置/学校归属） | 建表 + `end_date ≥ start_date` 约束 + 学校索引 | `schools`（`0001`） |
| 节次时间配置表 `section_times` | DDL | 节次→起止本地时间映射 | 建表 + `end_time > start_time` 约束 + `(归属, section_no)` 唯一 | `semesters`（本轮） |
| 课程安排表 `course_schedules` | DDL | 归属用户的课程安排 | 建表 + 星期/节次范围/周次范围/`week_type` 检查约束 + 查询索引 | `users`（`0001`）、`semesters`（本轮） |
| 索引 `course_schedules(student_id, semester_id, weekday)` | DDL | 查询路径索引 | 对齐 `database.md` §7 查询模式 | — |

> **无种子数据**（`database.md` §9）；**不改写** `0001`/`0002`（`database.md` §8）。

**（B）`domain` 层（新实体 + 纯函数，不依赖 axum/sqlx/reqwest）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 学期实体 `Semester` | 学期行 | 领域对象 | 承载起止日期与教学周配置 | 无 |
| 节次时间实体 `SectionTime` | 节次配置行 | 领域对象 | 节次→`start_time`/`end_time`（`HH:mm`） | 无 |
| 课程安排实体 `CourseSchedule` | 课程行 | 领域对象 | 承载星期/节次/周次/单双周/快照字段 | 无 |
| 单双周值对象 `WeekType` | 字符串 | 受控枚举 | 仅 `every`/`odd`/`even`，非法值判定 | 无 |
| **教学周推导纯函数** `teaching_week_of` | 查询日期 + 学期起止 | `Option<u32>`/`Result` | 以学期第一周为第 1 周，跨月/跨年安全 | 无 |
| **周起始推导纯函数** `week_start_of` | 日期 | 周一日期 | 归一化到所在周周一 | 无 |
| **单双周匹配纯函数** `matches_week_type` | `WeekType` + 教学周 | `bool` | `odd`=奇、`even`=偶、`every`=恒真；**第 1 周为奇** | 无 |
| **生效判定纯函数** `is_active_in_week` | 教学周 + `[start_week,end_week]` + `WeekType` | `bool` | 起止周与奇偶**同时**成立 | 无 |
| **节次时间推导纯函数** `resolve_section_time` | 节次配置集合 + `start_section`/`end_section` | `Result<(HH:mm,HH:mm)>` | 未配置节次返回可理解错误（不 panic） | 无 |
| 日期解析纯函数 `parse_iso_date` | 字符串 | `Date`/错误 | `YYYY-MM-DD` 校验（含非法月/日） | `chrono` |

**（C）`application` 层（用例编排，经端口调用存储）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `ScheduleService`（服务） | 仓储端口 | 用例结果 | 编排学期/节次/课程取数与纯计算，统一错误语义 | 端口 trait |
| 用例 `current_semester` | `user_id` + 查询日期 | 当前学期 + 教学周配置 | 判定当前学期（规则见 2.6 / 待确认） | 学期仓储 |
| 用例 `today_schedule` | `user_id` + 可选 `date` | 当日课表 | 判定学期→推导教学周→过滤当日生效课程→推导节次时间 | 学期/节次/课程仓储 |
| 用例 `week_schedule` | `user_id` + 可选 `week_start`/`semester_id` | 周课表 | 解析学期→推导 `week_start`→`teaching_week`→过滤生效课程→推导节次时间 | 学期/节次/课程仓储 |
| 授权/隔离 | `user_id` | 仅本人 | 所有查询按 `user_id` 过滤（不归属班级） | 课程仓储 |

**（D）`infrastructure` 层（外部能力适配）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `SqlxScheduleRepo`（学期） | 查询条件 | `Semester` | 运行时 API 查询（按日期/按 id）；`db=None`→`Unavailable` | `sqlx` |
| `SqlxScheduleRepo`（节次配置） | `semester_id` | `Vec<SectionTime>` | 一次查询取全部节次配置 | `sqlx` |
| `SqlxScheduleRepo`（课程） | `user_id`+`semester_id`+`weekday` | `Vec<CourseSchedule>` | 按 `(student_id, semester_id, weekday)` 查询；一次取数完成周课表 | `sqlx` |

**（E）`api` 层（HTTP 适配）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `GET /semesters/current` Handler | `AuthContext` + 可用查询参数 | 当前学期包络 | 取身份→调用用例→DTO 转换→包络（≤40 行，无业务计算） | `application` |
| `GET /schedule/today` Handler | `AuthContext` + `date?` | 今日课表包络 | 解析/校验 `date`→调用用例→DTO | `application` |
| `GET /schedule/week` Handler | `AuthContext` + `week_start?`/`semester_id?` | 周课表包络 | 解析/校验参数→调用用例→DTO | `application` |
| 响应 DTO（`SemesterData`/`TodayData`/`WeekData`/`CourseItem`） | 用例结果 | JSON | 与 `api.md` §4 逐字段对齐；SQLx 实体**不直接序列化** | 无 |
| 查询参数 DTO（`TodayQuery`/`WeekQuery`） | 查询串 | 结构体 | `serde` 反序列化 + 格式校验 | 无 |

**（F）测试（`tests/schedule_api.rs` + `domain` 内联单测）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 领域纯函数单测 | 日期/周次/`WeekType` | 断言 | 第 1 周 / 奇偶周 / 跨月跨年 / 非法 `week_start` | 无 DB |
| 无库降级 API 测试 | 请求 | 状态码/包络 | 成功（降级）/401/400/非法 `week_type` 400 | 死端口 |
| `#[ignore]` 真实库用例 | 请求 + 真实库 | 字段级断言 | SCH-01…SCH-04、SCH-08、未配置节次 | `campuslife-db` |

## 1.2 存量功能详细分析

> 仅分析与本轮设计强相关的存量约束、扩展点与边界，不复述代码逻辑。

### 1.2.1 统一包络与错误模型（`src/error.rs`）

- **接口契约**：成功出口 `ApiResponse::ok(data, &request_id, message)`；错误出口 `AppError::into_api(RequestId) -> ApiError`（`impl IntoResponse`）。`AppError` 当前变体为 `BadRequest/Validation/Unauthorized/Forbidden/NotFound/ServiceUnavailable/Internal`（`src/error.rs:124-149`）。
- **约束（关键）**：`AppError` 是**封闭枚举**，`status_code`/`error_code`/`message`/`details` 四处 `match` 必须穷尽；新增变体（如需 422）编译器会强制补齐，属正向约束。`ErrorCode::BusinessRuleViolation` **已定义但当前无产出路径**（`src/error.rs:50,616` 语义预留）。
- **脱敏边界**：`ApiErrorBody` 在 `details=None` 时跳过序列化；认证/授权错误不携带 `details`（`src/error.rs:231-239`）——课表错误应沿用"不含 SQL/堆栈/连接串/内部路径"的既有边界。
- **扩展点**：`into_api` 是唯一错误出口，课表用例/Handler 的具名错误**必须**经此绑定 `request_id`，不得绕过。

### 1.2.2 认证上下文与受保护路由（`src/api/auth_middleware.rs`、`src/api/router.rs`）

- **接口契约**：`AuthContext: FromRequestParts`（`src/api/auth_middleware.rs:27-45`），Handler 以 `context: AuthContext` 参数提取；`auth_guard` 解析 `Authorization: Bearer` → 校验会话 → `extensions_mut().insert(AuthContext)`（`src/api/auth_middleware.rs:48-78`）。
- **约束（安全红线）**：身份只能来自 `AuthContext.user.user_id`；课表 Handler **禁止**读取请求体/查询参数中的 `student_id`/`user_id`（`api.md` §1.5、`development-rules.md` §10）。
- **扩展点**：`protected` 子 Router 已叠加 `route_layer(auth_guard)`（`src/api/router.rs:25-31`），课表路由**只需注册进该分组**即可复用鉴权，**不得**再叠加第二层鉴权或调整层序（`spec` 5.6.1-6）。
- **约束（公开路由不变）**：`public` 分组含 `/health*`、`/auth/login`、`PATCH /me`（显式 404），课表改动**不得**触碰（`src/api/router.rs:33-38`）。

### 1.2.3 仓储与端口模式（`src/domain/ports.rs`、`src/infrastructure/auth_repo.rs`）

- **接口契约**：`#[async_trait]` 端口 trait + `RepoResult<T> = Result<T, RepoError>`（`RepoError::Unavailable | Database(String)`）；实现位于 `infrastructure`。
- **约束（数据库降级）**：`pool_or_unavailable(&Option<PgPool>)` 在 `db=None` 时返回 `Unavailable`；`map_db_error` 将 `PoolTimedOut`/`PoolClosed`/`Io` 归为 `Unavailable`（`src/infrastructure/auth_repo.rs:14-26`）。课表仓储**必须**复用同一模式，避免在 `db=None` 时 panic。
- **约束（运行时 API）**：仓库无 `.sqlx` 离线数据，**禁用** `sqlx::query!` 编译期宏，一律 `sqlx::query_as::<_, (..)>` 等运行时 API（`src/infrastructure/auth_repo.rs:1-3`、`development-rules.md` §6）。
- **扩展点**：`map_repo_error`（`src/application/auth.rs:222-230`）把 `Unavailable→503`、`Database→日志+500`；课表用例应复用同一映射策略。

### 1.2.4 迁移与数据（`migrations/0001`、`0002`）

- **接口契约**：`sqlx::migrate!("./migrations")` 编译期嵌入，按文件名前缀**字典序**执行（`src/infrastructure/database.rs:22-24`）。
- **约束**：`0001`/`0002` **已执行/已共享，不得改写**（`database.md:140`、`spec` 1.4-8）；新表一律进 `0003`。
- **现状差距**：现有迁移**没有** `semesters`、节次配置表、`course_schedules`（`0001` 仅建立 `schools/campuses/users/user_roles/student_profiles`，`0002` 仅 `auth_sessions`）——三张表均为本轮新增。
- **可复用点**：`0001` 的 `users(id)`（课程归属）、`schools(id)`（学期归属）、`schools.timezone`（默认 `Asia/Shanghai`，用于本地日期判定，D06/新增-S11）。
- **关键边界**：`student_profiles` 提供学生学校归属（`src/infrastructure/auth_repo.rs:180-206`），可用于学期/课程的学校范围校验（D03 待确认，默认严格隔离）。

### 1.2.5 状态装配与启动（`src/state.rs`、`src/main.rs`）

- **接口契约**：`AppState` 为 `#[derive(Clone)]` 只读共享状态；`AppState::new(config)` 同步装配惰性连接池与各服务（`src/state.rs:26-49`）。
- **约束**：Handler 不得自行建池/读环境变量（`src/state.rs:1-4` 模块注释、`development-rules.md` §2.1）；`db` 为 `Option<PgPool>`，`None` 是合法状态。
- **扩展点**：新增 `schedule` 服务字段与装配**最小改动**，既有 `auth` 字段语义与构造顺序不变（`spec` 5.6.1-7）。
- **启动边界**：`main.rs` 在库可达时执行迁移、失败仅告警不退出（`src/main.rs:26-35`）；干净库迁移验证依赖该路径 + `campuslife-db` 容器。

### 1.2.6 依赖与测试现状（`Cargo.toml`、`tests/`）

- **约束（依赖冻结）**：当前依赖含 `axum 0.8.9`、`tokio`、`tower-http`、`sqlx 0.9`、`pgvector`、`reqwest 0.13`、`uuid`、`chrono`、`serde`/`serde_json`、`thiserror`、`anyhow`、`tracing`、`dotenvy`、`argon2`；**本轮不得新增任何 crate**（`spec` 1.4-7）。课表所需日期计算由已在依赖的 `chrono` 承担。
- **约束（edition 2024）**：`Cargo.toml:4`，遵 `rustfmt`；门槛命令 `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked`（`task-board.md` §8.4）。
- **测试约束**：用 `127.0.0.1:0` 随机端口（`tests/auth_api.rs:25-31`），不复用固定端口；真实库/沙箱用例标 `#[ignore]` 并注明原因（`testing.md` §1）。
- **环境现状（复核）**：`.codeartsdoer/specs/schedule_query/` 仅 `spec.md`、无 `design.md`；`migrations/` 仅 `0001`/`0002`、无 `0003`；git 当前在 `main`，**不存在 `develop` 分支**（仅 `main`/`origin/main`/`origin/feature/wsy-front`）。沙箱 `campuslife-db` 在设计阶段复核为 `Up (healthy)`，`docker ps` 可达——真实库验证与干净库迁移验证具备执行条件（细节见 2.7/2.9）。
---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

展示课表查询模块与外部的交互边界（节点只到接口级，标注协议与调用频率）。

```plantuml
@startuml
skinparam componentStyle rectangle

actor "学生" as STU
component "前端课表页 / Agent\n(get_schedule 只读工具, 后续接入)" as FE
component "认证与权限组件\n(auth_guard + AuthContext)" as AUTH

rectangle "CampusLife 后端（Rust + Axum）" as BE {
  component "课表查询 HTTP 入口\n/api/v1/semesters/current\n/api/v1/schedule/{today,week}" as HTTP
}

database "PostgreSQL(+pgvector)\nsemesters /\nsection_times /\ncourse_schedules" as DB
component "cargo / rustfmt 工具链" as CI
component "Docker 沙箱\ncampuslife-db" as SBX

STU --> FE : 查看今日/周课表
FE --> HTTP : GET (Authorization: Bearer)\nfreq: 每次打开课表页
HTTP --> AUTH : 取可信 user_id (经 auth_guard)
HTTP --> DB : SQLx 运行时只读查询\ntimeout ≤ DATABASE_CONNECT_TIMEOUT_SECONDS
HTTP ..> FE : 统一包络(200/400/401/404/422/503) + request_id
SBX --> DB : 容器内 PostgreSQL 实例
CI --> BE : cargo fmt/check/test --locked
@enduml
```

> 说明：三个端点均为**受保护只读**接口，身份经既有 `auth_guard` 注入；不新增中间件、不引入 Redis/Kafka/独立向量库（`architecture.md` §7.2）。数据库访问一律经 `AppState.db` 连接池，超时受既有 `database_connect_timeout_seconds` 约束。Agent 工具接入（BE39/BE40）本轮不做，仅保证服务能力可被复用（`architecture.md` §5.3）。

### 2.1.2 服务/组件总体架构

模块划分与依赖方向（**单向**：`api → application → domain`；`infrastructure` 实现 `domain` 定义的端口）。

```plantuml
@startuml
skinparam componentStyle rectangle

package "api（HTTP 适配）" {
  [schedule_handlers\ncurrent/today/week] as H
  [query DTO\nTodayQuery/WeekQuery] as QDTO
  [response DTO\nSemesterData/TodayData/\nWeekData/CourseItem] as RDTO
}

package "application（用例编排）" {
  [ScheduleService] as SVC
  [current_semester] as UC1
  [today_schedule] as UC2
  [week_schedule] as UC3
}

package "domain（纯业务规则）" {
  [Semester/SectionTime/\nCourseSchedule] as ENT
  [WeekType] as WT
  [teaching_week_of /\nweek_start_of] as FUNC1
  [matches_week_type /\nis_active_in_week] as FUNC2
  [resolve_section_time] as FUNC3
  [parse_iso_date] as FUNC4
  interface "SemesterRepo" as P1
  interface "SectionTimeRepo" as P2
  interface "CourseScheduleRepo" as P3
}

package "infrastructure（外部适配）" {
  [SqlxSemesterRepo] as I1
  [SqlxSectionTimeRepo] as I2
  [SqlxCourseScheduleRepo] as I3
}

H --> SVC : 调用(每请求1次)
H ..> QDTO
H ..> RDTO
SVC --> UC1
SVC --> UC2
SVC --> UC3
UC1 --> P1
UC2 --> P1
UC2 --> P2
UC2 --> P3
UC3 --> P1
UC3 --> P2
UC3 --> P3
UC2 ..> FUNC1
UC2 ..> FUNC2
UC2 ..> FUNC3
UC3 ..> FUNC2
UC2 ..> FUNC4
UC1 ..> FUNC4
I1 ..|> P1 : 实现
I2 ..|> P2
I3 ..|> P3
FUNC1 ..> ENT
FUNC2 ..> WT
@enduml
```

**职责与约束：**

| 组件 | 职责 | 关键约束 |
|---|---|---|
| `schedule_handlers` | HTTP 适配、参数解析/校验、DTO 转换、包络 | ≤40 行且**不含业务计算**（`development-rules.md` §3） |
| `query/response DTO` | 请求/响应类型安全映射 | 与 `api.md` §4 逐字段对齐；**禁止**直接序列化 SQLx 实体（`api.md` §13.3） |
| `ScheduleService` + 三个用例 | 编排：取学期→推导教学周→取课程/节次→推导时间 | 依赖端口 trait，不依赖 axum；统一错误语义 |
| `domain` 实体 + 纯函数 | 教学周/单双周/节次时间/日期解析 | 不依赖 axum/sqlx/reqwest，可独立单测（`architecture.md` §4） |
| 三个端口 trait + SQLx 实现 | 学期/节次/课程取数 | 运行时 API；`db=None`→`Unavailable`；SQL 全参数绑定 |

**配置项（不新增，复用既有 `AppConfig`）：**

| 配置项 | 来源 | 用途 |
|---|---|---|
| `DATABASE_URL` / `DATABASE_CONNECT_TIMEOUT_SECONDS` / `DATABASE_MAX_CONNECTIONS` | 环境变量 | 只读查询连接与超时 |
| `schools.timezone`（库内，缺省 `Asia/Shanghai`） | 数据库 | "今日/本周"本地日期判定（D06/新增-S11，**待确认**） |

> 本轮**不新增**配置项与依赖（`spec` 1.4-7）；时区来源复用 `schools.timezone`（`0001` 已就绪）。

### 2.1.3 实现设计文档

**（1）今日课表查询流程（`GET /schedule/today`）**

```plantuml
@startuml
start
:受保护请求(auth_guard 注入 AuthContext);
:解析可选 date=YYYY-MM-DD;
if (date 缺失?) then (是)
  :使用按学校时区的当前日期;
else (否)
  :校验 YYYY-MM-DD 格式;
  if (格式非法?) then (是)
    :400 VALIDATION_ERROR/BAD_REQUEST(不查库);
    stop
  endif
endif
:按日期判定当前学期;
if (无当前学期?) then (是)
  :404 NOT_FOUND 或 明确空语义(待确认 S9);
  stop
endif
:推导 teaching_week (第 1 周起算);
:按 (user_id, semester_id, weekday=当日) 取本人课程;
:按 [start_week,end_week] + week_type 过筛;
:读取该学期节次配置;
if (涉及节次未配置?) then (是)
  :422 BUSINESS_RULE_VIOLATION 等可理解错误(不 panic, 待确认 S8);
  stop
endif
:推导每节 start_time/end_time;
:DTO 转换 + 200 统一包络;
stop
@enduml
```

**（2）周课表查询流程（`GET /schedule/week`）**

```plantuml
@startuml
start
:受保护请求(取可信 user_id);
if (week_start 提供?) then (是)
  :校验 YYYY-MM-DD(非法→400);
  :归一/校验为周一(语义待确认 S7);
else (否)
  :按当前日期计算所在周周一;
endif
if (semester_id 提供?) then (是)
  :校验 UUID 格式(非法→400);
  :按 id 取学期(不存在/不可见→404);
else (否)
  :按 week_start 判定当前学期;
endif
:推导 teaching_week;
:按 (user_id, semester_id) 取该周覆盖课程;
:按 [start_week,end_week] + week_type 过筛;
:读取节次配置 → 推导 start_time/end_time;
if (未配置节次?) then (是)
  :可理解错误(非 500/非 panic);
  stop
endif
:组装 semester{id,name}/week_start/\nteaching_week/courses[] → 200;
stop
@enduml
```

**（3）当前学期查询流程（`GET /semesters/current`）**

```plantuml
@startuml
start
:受保护请求;
:按学校时区取当前日期;
:查询日期 ∈ [start_date,end_date] 的学期;
if (唯一命中?) then (是)
  :返回 semester{id,name} + 教学周配置;
  stop
elseif (重叠?) then (是)
  :按重叠规则择一或报歧义(待确认 S2);
  stop
else (无命中)
  :404 NOT_FOUND 或 200 + data:null(待确认 S9);
  stop
endif
@enduml
```

> 三个流程的分支均标注了触发条件与处理策略；**无当前学期**、**未配置节次**、**参数非法**、**数据库不可用**的语义见 2.5/2.6，最终错误码取舍**待确认**（2.10 新增-S8/S9）。

## 2.2 接口设计

### 2.2.1 总体设计

**接口分类：** ①对外 HTTP（三个只读端点）——稳定；②内部 Rust 端口 trait（学期/节次/课程仓储）——稳定，供 `ScheduleService` 注入；③领域纯函数（教学周/单双周/节次时间判定）——稳定，可独立单测。

**接口清单总览：**

| 类型 | 名称 | 契约来源 | 稳定性 |
|---|---|---|---|
| HTTP | `GET /api/v1/semesters/current` | `api.md` §4.1 | 稳定（响应字段**契约缺失**，待确认 S4） |
| HTTP | `GET /api/v1/schedule/today` | `api.md` §4.1/§4.2 | 稳定（响应结构**契约缺失**，待确认 S5） |
| HTTP | `GET /api/v1/schedule/week` | `api.md` §4.1/§4.2/§4.4 | 稳定（响应字段完整） |
| Rust trait | `SemesterRepo` / `SectionTimeRepo` / `CourseScheduleRepo` | 本设计 | 稳定 |
| Rust 纯函数 | `teaching_week_of` / `week_start_of` / `matches_week_type` / `is_active_in_week` / `resolve_section_time` / `parse_iso_date` | 本设计 | 稳定 |

**变更策略：** 破坏性 HTTP 变更升级 `/api/v2`（`api.md` §1.1）；端口 trait 变更须同步用例与实现；**不得**因实现便利偏离 `api.md` §4 已给出的字段（偏离须**先提请更新契约并评审**，`spec` 1.4-9）。

### 2.2.2 接口清单

**（1）HTTP：`GET /api/v1/semesters/current`（学生，P0）**

- 请求：无查询参数（身份由 Bearer 提供）。
- 成功 `200`：`data` = 当前学期 + 教学周配置（**最小实现建议**，待确认 S4）：
  - `semester: { id: Uuid, name: String }`
  - `teaching_week_config: { current_week: u32, total_weeks: u32, start_date: "YYYY-MM-DD", end_date: "YYYY-MM-DD" }`
- 前置条件：有效令牌（受保护）。
- 后置条件：无副作用（只读）。
- 异常映射：`401 UNAUTHORIZED`（未认证）；`404 NOT_FOUND`（无当前学期，语义**待确认** S9）；`503 SERVICE_UNAVAILABLE`（数据库不可用）。

**（2）HTTP：`GET /api/v1/schedule/today`（学生，P0）**

- 请求查询参数：

| 参数 | 类型 | 必填 | 默认 | 校验 |
|---|---|---|---|---|
| `date` | string | 否 | 按学校时区的当前日期 | `YYYY-MM-DD`；非法 → 400 |

- 成功 `200`：`data` = 本人当日课表（**结构待确认** S5，建议复用周课表语义 + 日期）：
  - `date: "YYYY-MM-DD"`；`teaching_week: u32`；`semester: { id, name }`；`courses: CourseItem[]`。
- 前置条件：有效令牌。
- 后置条件：只读；仅返回 `user_id` 本人的当日生效课程。
- 异常映射：`400 VALIDATION_ERROR/BAD_REQUEST`（`date` 非法）；`401 UNAUTHORIZED`；`422`/`404`（未配置节次，**待确认** S8）；`503`。

**（3）HTTP：`GET /api/v1/schedule/week`（学生，P0）**

- 请求查询参数（对齐 `api.md` §4.2）：

| 参数 | 类型 | 必填 | 默认 | 校验 |
|---|---|---|---|---|
| `week_start` | string | 否 | 按当前日期计算该周周一 | `YYYY-MM-DD`；非法 → 400；是否强制周一**待确认** S7 |
| `semester_id` | UUID | 否 | 当前学期 | UUID 格式；非法 → 400；不存在/不可见 → 404 |

- 成功 `200`：`data` **严格对齐 `api.md` §4.4**：
  - `semester: { id, name }`、`week_start: "YYYY-MM-DD"`、`teaching_week: u32`、`courses: CourseItem[]`。
  - `CourseItem: { id, course_name, weekday, start_section, end_section, start_time, end_time, classroom, teacher, week_type }`（`week_type` 仅 `every`/`odd`/`even`）。
- 前置条件：有效令牌。
- 后置条件：只读；仅返回 `user_id` 本人在该学期的生效课程。
- 异常映射：`400`（`week_start`/`semester_id` 非法、非法 `week_type` 过滤值）；`401`；`404`（`semester_id` 不存在/不可见，不泄露存在性）；`422`/`404`（未配置节次）；`503`。

**（4）Rust 端口 trait（签名级，不含实现体）**

```rust
// domain：学期端口（实现在 infrastructure，运行时 SQLx API）
#[async_trait]
pub trait SemesterRepo: Send + Sync {
    /// 按查询日期判定当前学期（含端点；重叠规则见 2.6 / 待确认）。
    async fn find_current_on(&self, date: NaiveDate) -> RepoResult<Option<Semester>>;
    /// 按 id 取学期；不存在或不可见返回 None（不泄露存在性）。
    async fn find_by_id(&self, semester_id: Uuid) -> RepoResult<Option<Semester>>;
}

// domain：节次时间配置端口
#[async_trait]
pub trait SectionTimeRepo: Send + Sync {
    /// 一次取该学期全部节次配置（用于推导 start_time/end_time）。
    async fn list_by_semester(&self, semester_id: Uuid) -> RepoResult<Vec<SectionTime>>;
}

// domain：课程安排端口（归属用户，按本人过滤）
#[async_trait]
pub trait CourseScheduleRepo: Send + Sync {
    /// 取本人在该学期、指定星期集合的课程行（一次取数支撑周课表）。
    async fn list_by_student_semester(
        &self,
        student_id: Uuid,
        semester_id: Uuid,
        weekdays: &[u8],
    ) -> RepoResult<Vec<CourseSchedule>>;
}
```

**（5）领域纯函数（签名级）**

```rust
// domain：日期解析（YYYY-MM-DD）
pub fn parse_iso_date(raw: &str) -> Result<NaiveDate, ScheduleError>;

// domain：某日期所在周的周一（跨月/跨年安全）
pub fn week_start_of(date: NaiveDate) -> NaiveDate;

// domain：教学周推导（学期首周为第 1 周；跨月/跨年安全）
pub fn teaching_week_of(semester: &Semester, date: NaiveDate) -> Result<u32, ScheduleError>;

// domain：单双周匹配（第 1 周视为奇数周）
pub fn matches_week_type(week_type: WeekType, teaching_week: u32) -> bool;

// domain：生效判定（起止周与奇偶同时成立）
pub fn is_active_in_week(schedule: &CourseSchedule, teaching_week: u32) -> bool;

// domain：节次时间推导（未配置 → 可理解错误，不 panic）
pub fn resolve_section_time(
    times: &[SectionTime],
    start_section: u32,
    end_section: u32,
) -> Result<(SectionTimeValue, SectionTimeValue), ScheduleError>;
```

> 类型安全约束：`WeekType` 为受控枚举（非 `String`）；`ScheduleError` 为具名领域错误，向上映射统一 `AppError`；DTO 与数据库实体分离；不使用字符串 Map 承载业务字段（`development-rules.md` §6）。

## 2.3 数据模型

### 2.3.1 设计目标

1. 支持"学期归属可判定、教学周与单双周可推导、节次时间取自可配置数据"（`spec` 1.1）。
2. 与领域术语一致（Semester / Teaching Week / Section Time / Course Schedule / Week Type）；课程**归属用户**、**不归属班级**（`database.md` §3、§4）。
3. 性能目标：周课表**一次取数**完成（`(student_id, semester_id, weekday)` 命中）；P95 ≤ 500ms（本地基线）（`spec` 4.1）。
4. 兼容：**仅新增**三张表与 `0003` 迁移，不改写 `0001`/`0002`，不动既有 API 结构（`database.md` §8）。
5. 与存量数据兼容：`school_id`←`schools`、`student_id`←`users`；不建向量列（D02 未决）。
6. **不写种子数据**（`database.md` §9）；演示数据若提供则用独立 fixture 并标注 demo（待确认 S10）。

### 2.3.2 模型实现

**领域对象类图（仅属性/方法签名；关系标注多重性；技术字段如 id/created_at 不出现在领域类图）：**

```plantuml
@startuml
class Semester {
  school_id : SchoolId
  name : String
  start_date : Date
  end_date : Date
  teaching_week_config : TeachingWeekConfig
  contains(date) : bool
}
class TeachingWeekConfig {
  total_weeks : u32
}
class SectionTime {
  section_no : u32
  start_time : LocalTime
  end_time : LocalTime
}
class CourseSchedule {
  student_id : UserId
  semester_id : SemesterId
  course_name : String
  course_code : Option<String>
  teacher : Option<String>
  weekday : Weekday
  start_section : u32
  end_section : u32
  start_week : u32
  end_week : u32
  week_type : WeekType
  classroom : Option<String>
}
class WeekType <<enumeration>> {
  Every
  Odd
  Even
}
Semester "1" *-- "1" TeachingWeekConfig
Semester "1" --> "0..*" SectionTime : 配置
Semester "1" --> "0..*" CourseSchedule : 包含
CourseSchedule "1" *-- "1" WeekType
@enduml
```

**持久化：`migrations/0003_<描述>.sql`（编号按 `database.md` §8 递增；内容要点如下，完整 DDL 实现阶段落地）：**

**表 1：`semesters`（学期）**

| 字段 | 类型（建议） | 约束 | 说明 |
|---|---|---|---|
| `id` | uuid | PK, default `gen_random_uuid()` | 学期标识 |
| `school_id` | uuid | NOT NULL, FK→`schools(id)` ON DELETE CASCADE | 学校归属（`database.md` §2） |
| `name` | text | NOT NULL | 用于 `semester.name` |
| `start_date` | date | NOT NULL | 判定当前学期与教学周起点 |
| `end_date` | date | NOT NULL, CHECK `end_date >= start_date` | 结束日期 |
| `teaching_week_config` | jsonb | NOT NULL default `'{}'` | 教学周配置（承载 `total_weeks` 等，`database.md` §2） |
| `created_at`/`updated_at` | timestamptz | NOT NULL default `now()` | 审计时间 |

- 索引：`idx_semesters_school_id(school_id)`；判定当前学期用 `(school_id, start_date, end_date)`。
- **待确认影响**：`teaching_week_config` 采用 `jsonb`（可扩展）或拆 `total_weeks integer`——粒度**待确认**（2.10 新增-S1/S4）。

**表 2：`section_times`（节次时间配置）**

| 字段 | 类型（建议） | 约束 | 说明 |
|---|---|---|---|
| `id` | uuid | PK, default `gen_random_uuid()` | 配置标识 |
| `semester_id` | uuid | NOT NULL, FK→`semesters(id)` ON DELETE CASCADE | **建议按学期归属**（待确认 S1） |
| `section_no` | integer | NOT NULL, CHECK `section_no >= 1` | 节次序号（对应 `start_section`/`end_section`） |
| `start_time` | time | NOT NULL | 本地 `HH:mm`；**禁止写死**（D06） |
| `end_time` | time | NOT NULL, CHECK `end_time > start_time` | 本地 `HH:mm` |
| `created_at`/`updated_at` | timestamptz | NOT NULL default `now()` | 审计时间 |

- 唯一：`UNIQUE(semester_id, section_no)`（同归属内节次唯一，`database.md` §2 精神）。
- 索引：`idx_section_times_semester_id(semester_id)`。
- **"可配置"落地方式**：节次起止时间仅存于本表，接口 `start_time`/`end_time` 一律由此推导；未配置即返回可理解错误（`spec` 4.2.2、D06）。
- **待确认影响**：若确认按学校/校区归属，则改为 `school_id`/`campus_id` 并调整唯一约束与查询（2.10 新增-S1）。

**表 3：`course_schedules`（课程安排，归属用户）**

| 字段 | 类型（建议） | 约束 | 说明 |
|---|---|---|---|
| `id` | uuid | PK, default `gen_random_uuid()` | 用于 `courses[].id` |
| `student_id` | uuid | NOT NULL, FK→`users(id)` ON DELETE CASCADE | **归属用户，不归属班级**（`database.md` §3/§4） |
| `semester_id` | uuid | NOT NULL, FK→`semesters(id)` ON DELETE CASCADE | 所属学期 |
| `course_name` | text | NOT NULL | 用于 `course_name` |
| `course_code` | text | NULL | 承载 `api.md` §4.3 字段（本轮只读，可不作响应字段） |
| `teacher` | text | NULL | 用于 `teacher` |
| `weekday` | smallint | NOT NULL, CHECK `weekday BETWEEN 1 AND 7` | 1=周一（`database.md` §4） |
| `start_section` | integer | NOT NULL, CHECK `start_section >= 1` | 起节次 |
| `end_section` | integer | NOT NULL, CHECK `end_section >= start_section` | 止节次 |
| `start_week` | integer | NOT NULL, CHECK `start_week >= 1` | 起教学周 |
| `end_week` | integer | NOT NULL, CHECK `end_week >= start_week` | 止教学周 |
| `week_type` | text | NOT NULL, CHECK `week_type IN ('every','odd','even')` | 单双周（`database.md` §4） |
| `classroom` | text | NULL | 用于 `classroom`（空值按契约处理） |
| `note` | text | NULL | 备注（`api.md` §4.3） |
| `created_at`/`updated_at` | timestamptz | NOT NULL default `now()` | 审计时间 |

- 索引：`idx_course_schedules_student_semester_weekday(student_id, semester_id, weekday)`（对齐 `database.md` §7，支撑今日/周课表查询路径）。
- **约束策略**：`weekday`/`week_type`/节次范围/周次范围以**数据库 CHECK 约束 + 业务校验双重保证**（`spec` 5.5.1-5）。

**`0003_*.sql` 内容要点（不含种子）：**

1. 依序创建 `semesters` → `section_times` → `course_schedules`（后表外键引用前表）；学校/用户外键引用 `0001` 既有表。
2. 每个 `CREATE TABLE IF NOT EXISTS` + `CHECK` 约束 + `FOREIGN KEY`；`CREATE INDEX IF NOT EXISTS` 建上述索引。
3. **不写任何 `INSERT`**；不创建本轮未使用的空表（`spec` 5.5.1-7）。
4. 文件命名与 `0001`/`0002` 风格一致（描述性后缀，如 `0003_schedule_entities.sql`；**编号由后端负责人统一分配**，`database.md` §8）。

**与 `database.md` 一致性：**

| `database.md` 条目 | 本轮落地 | 一致性 |
|---|---|---|
| §2 `semesters(id, school_id, name, start_date, end_date, teaching_week_config)` | 表 1 字段一一对应 | 一致 |
| §4 `course_schedules` 表达 `student_id/semester_id/weekday/start_section/end_section/start_week/end_week/week_type/classroom/teacher` | 表 3 逐字段覆盖 | 一致 |
| §7 索引建议 `course_schedules(student_id, semester_id, weekday)` | 表 3 索引 | 一致 |
| §4 `course_schedules.course_id`（引用 `courses`） | 本轮**不建** `courses` 表，课程名/教师/教室以**安排快照**表达 | **阶段性差异**：`spec` 1.4 Out of Scope 5 明确 `courses` 表延后；须提请契约评审（**不改 `database.md`**，见 2.10） |
| §2 节次时间（`database.md` §4"每节课起止时间通过学校/校区课时配置提供"） | 新增 `section_times` 表，**建议按学期归属** | 方向一致，粒度**待确认**（S1） |
| §9 种子独立、不混入 migration | `0003` **无种子** | 一致 |

> **契约偏差提请（单独评审，本轮不改文档）：** `database.md` §3 记 `courses 1---N course_schedules` 与 §4 的 `course_id` 在本轮**暂不落地**（`courses` 表延后）；`database.md` §2 未列 `section_times` 表。上述属"阶段性建模差异/补充"，须**先提请更新契约并评审**，本轮**不修改** `project/docs/database.md`。
## 2.4 分层与模块设计

> **命名约定（待确认 S12）：** 课表业务模块在 `schedule` 与 `course` 之间**二选一**，全仓一致（迁移文件名、模块名、DTO 名）。本设计**建议采用 `schedule`**（与端点路径 `/schedule/*`、`/semesters/current` 语义一致）；若确认 `course`，则同步调整文件名与模块名，**其余结构不变**。

**模块清单（在既有 `src/{api,application,domain,infrastructure}` 模块内新增文件，不拆额外 crate，符合 `architecture.md` §4；仅允许修改任务书列明的文件）：**

| 层 | 新增/修改文件 | 内容 | 依赖方向 |
|---|---|---|---|
| `domain` | 新增 `domain/schedule.rs`（或 `course.rs`） | `Semester`/`SectionTime`/`CourseSchedule`/`WeekType` 实体与端口无关的纯函数（日期解析、教学周、单双周、生效判定、节次时间推导） | 仅依赖 `uuid`/`chrono`，**不依赖** axum/sqlx/reqwest |
| `domain` | 修改 `domain/ports.rs` | 追加 `SemesterRepo`/`SectionTimeRepo`/`CourseScheduleRepo` trait 与所需 `RepoError` 复用 | 无新依赖 |
| `application` | 新增 `application/schedule.rs` | `ScheduleService` 与三个用例（`current_semester`/`today_schedule`/`week_schedule`）；编排 + 授权/隔离 + 错误映射 | 依赖 `domain` 端口 |
| `infrastructure` | 新增 `infrastructure/schedule_repo.rs` | `SqlxSemesterRepo`/`SqlxSectionTimeRepo`/`SqlxCourseScheduleRepo`（运行时 API + `Repository 错误映射`） | 实现 `domain` 端口 |
| `api` | 新增 `api/schedule.rs` | 三个 Handler + 请求/响应 DTO | 依赖 `application` |
| 基础 | 修改 `src/api/router.rs` | **仅**在 `protected` 分组追加三个 `.route(...)` | — |
| 基础 | 修改 `src/state.rs` | **仅**新增 `schedule: Arc<ScheduleService>` 字段与装配 | — |
| 基础 | 修改 `src/{api,application,domain,infrastructure}/mod.rs` | 各追加一行模块声明 | — |
| 迁移 | 新增 `migrations/0003_*.sql` | 三张表 + 约束 + 索引（无种子） | — |
| 测试 | 新增 `tests/schedule_api.rs` | 无库降级 + `#[ignore]` 真实库用例 | — |

**不变量（Invariants）：**

1. **Handler 薄层**：Handler ≤40 行且**不含业务计算**（教学周/单双周/节次时间推导一律在 `domain`；编排在 `application`）（`development-rules.md` §3、`spec` 5.6.1-3）。
2. **依赖单向**：`api → application → domain`；`infrastructure` 实现端口；`domain` 不引用 axum/sqlx（`architecture.md` §4）。
3. **身份唯一来源**：Handler 只从 `AuthContext.user.user_id` 取身份；**禁止**读取请求体/查询参数中的 `student_id`/`user_id`/角色（`api.md` §1.5、`development-rules.md` §10）。
4. **DTO 隔离**：响应必须经 DTO 转换，**禁止**直接序列化 SQLx 实体（`api.md` §13.3、`spec` 1.4-4）。
5. **节次时间不写死**：`start_time`/`end_time` 只能由 `section_times` 推导，不得为代码常量（D06）。
6. **数据库访问运行时 API**：禁用 `sqlx::query!` 编译期宏；SQL 全参数绑定（`development-rules.md` §6/§9）。
7. **最小改动**：`router.rs` 不改公开路由与中间件顺序；`state.rs` 不改既有 `auth` 装配语义（`spec` 5.6.1-6/7）。
8. **文件规模**：普通文件 ≤400 行（超出需拆分或说明）（`development-rules.md` §3、`spec` 4.4.4）。

**（A）`domain/schedule.rs`（纯计算，无 I/O）**

- 实体：`Semester`（含 `start_date`/`end_date`/`teaching_week_config`）、`SectionTime`（`section_no`/`start_time`/`end_time`）、`CourseSchedule`（星期/节次/周次/`week_type`/快照字段）。
- 值对象：`WeekType`（受控枚举，`FromStr` 仅接受 `every`/`odd`/`even`，非法值→错误）。
- 纯函数：`parse_iso_date`、`week_start_of`、`teaching_week_of`、`matches_week_type`、`is_active_in_week`、`resolve_section_time`（签名见 2.2.2-5）。
- 错误：`ScheduleError` 具名枚举（`InvalidDate`/`NoCurrentSemester`/`SectionTimeNotConfigured`/`InvalidSemesterRange`），由 `application` 映射为 `AppError`。

**（B）`application/schedule.rs`（用例编排）**

- `ScheduleService`（持三个端口 trait 的 `Arc`，`Clone`/`Send`/`Sync`）。
- `current_semester(user_id, now_local) -> Result<CurrentSemesterView, AppError>`。
- `today_schedule(user_id, date: Option<NaiveDate>, now_local) -> Result<TodayView, AppError>`：判定学期 → `teaching_week_of` → 取本人当日课程 → `is_active_in_week` 过筛 → `resolve_section_time`。
- `week_schedule(user_id, week_start: Option<NaiveDate>, semester_id: Option<Uuid>, now_local) -> Result<WeekView, AppError>`：解析学期 → 推导 `week_start` 与 `teaching_week` → 取本人该周课程 → 过筛 → 推导时间。
- 授权/隔离：所有取数按 `user_id` 过滤（`isolation by identity`），不因参数读到他人数据；`RepoError::Unavailable → AppError::service_unavailable`，`Database → 日志 + internal`（复用 `map_repo_error` 策略，`src/application/auth.rs:222-230`）。
- 只返回领域视图（`CurrentSemesterView`/`TodayView`/`WeekView`），**不返回 SQLx 实体**。

**（C）`infrastructure/schedule_repo.rs`（SQLx 运行时 API）**

- 复用既有 `pool_or_unavailable`/`map_db_error` 语义（`db=None → Unavailable`；`Io`/`PoolTimedOut`/`PoolClosed → Unavailable`）（`src/infrastructure/auth_repo.rs:14-26`）。
- 查询：学期按日期/按 id；节次按 `semester_id` 一次取全；课程按 `(student_id, semester_id, weekdays[])` 一次取数（`weekdays` 为 `$3 = ANY(...)` 参数绑定）。
- 行→实体映射用 `sqlx::query_as::<_, (..)>` 元组；`week_type` 文本经 `WeekType::from_str` 解析（非法值忽略或报错，遵循 DB CHECK 已保证）。

**（D）`api/schedule.rs`（DTO + 薄 Handler）**

- 请求 DTO：`TodayQuery { date: Option<String> }`、`WeekQuery { week_start: Option<String>, semester_id: Option<Uuid> }`（`serde` 反序列化 + 格式校验；`semester_id` 靠 `Uuid` 类型天然校验）。
- 响应 DTO：`SemesterData`/`TodayData`/`WeekData`/`CourseItem`（字段对齐 `api.md` §4）。
- Handler：解析参数 → 调用用例 → DTO 转换 → `ApiResponse::ok`（或 `AppError::into_api`）。
- 非法 `week_type` 校验：**若**提供 `week_type` 查询过滤参数（`spec` 5.7.1-3），在 Handler 用 `WeekType::from_str` 校验，非法 → 400；否则以 DB CHECK + 单测断言覆盖（**位置待确认** S3）。

**（E）`state.rs` 装配（最小改动）**

```text
AppState {
  config   : Arc<AppConfig>          // 既有
  db       : Option<PgPool>          // 既有
  auth     : Arc<AuthService>        // 既有
  schedule : Arc<ScheduleService>    // 新增（装配 SqlxSemesterRepo/SqlxSectionTimeRepo/SqlxCourseScheduleRepo）
}
```

> `db=None` 时三个 SQLx 仓储在调用期返回 `Unavailable`，由用例映射 503，不 panic（沿用 `auth` 装配范式）。

**（F）`router.rs` 注册（复用现有 `auth_guard`，不改顺序）**

```text
let protected = Router::new()
    .route("/me", get(auth::me))
    .route("/auth/logout", post(auth::logout))
    .route("/semesters/current", get(schedule::current_semester))   // 新增
    .route("/schedule/today", get(schedule::today))                 // 新增
    .route("/schedule/week", get(schedule::week))                   // 新增
    .route_layer(axum::middleware::from_fn_with_state(state.clone(), auth_guard)); // 顺序不变
```

> **仅新增三条路由**；`public` 分组（`/health*`、`/auth/login`、`PATCH /me`）、`nest("/api/v1", api)` 与 `fallback`/`layer` 顺序均不变（`src/api/router.rs:25-49`）。

## 2.5 API 契约设计

> 逐字段对齐 `api.md` §4；`api.md` 未给响应的端点标注"契约缺失、待确认"，并**提请更新契约**（本轮不改契约）。

**请求参数设计（名称/类型/默认/校验）：**

| 端点 | 参数 | 类型 | 必填 | 默认 | 校验与失败语义 |
|---|---|---|---|---|---|
| `/semesters/current` | — | — | — | — | 无参数 |
| `/schedule/today` | `date` | string | 否 | 学校时区当前日期 | `YYYY-MM-DD`（`parse_iso_date`）；非法 → **400** `VALIDATION_ERROR`（或 `BAD_REQUEST`，**须一致**，`spec` 5.7.1-2） |
| `/schedule/week` | `week_start` | string | 否 | 当前日期所在周周一 | `YYYY-MM-DD`；非法 → **400**；是否强制周一**待确认** S7 |
| `/schedule/week` | `semester_id` | UUID | 否 | 当前学期 | `Uuid` 类型校验；非法格式 → **400**；不存在/不可见 → **404** |
| （可选） | `week_type` | string | 否 | 不过滤 | `every`/`odd`/`even`；非法 → **400**（是否暴露为过滤参数**待确认** S3） |

> **身份参数（`student_id`/`user_id`）禁止**出现在上表：一律来自认证上下文（`api.md` §1.5）。即使请求伪造该字段，服务端仍按令牌用户过滤（`testing.md` AUTH-05/SCH-08）。

**响应 DTO 字段（对齐 `api.md` §4.4）：**

| 端点 | `data` 字段 | 类型 | 契约来源 |
|---|---|---|---|
| `/schedule/week` | `semester.id` / `semester.name` | Uuid / String | `api.md` §4.4 |
| `/schedule/week` | `week_start` | `"YYYY-MM-DD"` | `api.md` §4.4 |
| `/schedule/week` | `teaching_week` | integer | `api.md` §4.4 |
| `/schedule/week` | `courses[]` | `CourseItem[]` | `api.md` §4.4 |
| `/schedule/week` | `CourseItem.id`/`course_name`/`weekday`/`start_section`/`end_section`/`start_time`/`end_time`/`classroom`/`teacher`/`week_type` | Uuid/String/int/`"HH:mm"`/String/枚举 | `api.md` §4.4 |
| `/schedule/today` | `date` / `teaching_week` / `semester` / `courses[]` | — | **契约缺失**（`api.md` §4.2 无示例）→ 待确认 S5（建议复用周结构 + `date`） |
| `/semesters/current` | `semester{id,name}` / `teaching_week_config{...}` | — | **契约缺失**（`api.md` §4.1 无示例）→ 待确认 S4 |

**`week_type` 取值受控**：响应中仅 `every`/`odd`/`even`；`CourseItem.week_type` 由 `WeekType` 枚举序列化为固定三值之一（`spec` 5.3.1-4）。

**状态码与错误语义：**

| 场景 | HTTP | 业务码 | 备注 |
|---|---|---|---|
| 成功 | 200 | `OK` | 统一包络 + `request_id` |
| 未认证（无/无效令牌） | 401 | `UNAUTHORIZED` | 由 `auth_guard` 产出，业务逻辑不执行 |
| `date`/`week_start` 非法、`semester_id` 非 UUID、非法 `week_type` | 400 | `VALIDATION_ERROR`（或 `BAD_REQUEST`） | 校验失败不查库 |
| `semester_id` 不存在或不可见 | 404 | `NOT_FOUND` | 不泄露资源存在性 |
| 无当前学期（`/semesters/current`、`today`/`week` 缺省学期） | 404 | `NOT_FOUND`（**或 200 + `data:null`，待确认** S9） | 不伪造学期数据 |
| 学期未配置对应节次时间 | 422 | `BUSINESS_RULE_VIOLATION`（**或 404，待确认** S8） | **禁止**空 `start_time` 冒充成功；不 panic |
| 数据库不可用 | 503 | `SERVICE_UNAVAILABLE` | `RepoError::Unavailable` → 503 |

**`api.md` §4 缺示例之处与契约提请：**

1. `api.md` §4.1 对 `GET /semesters/current` **未给响应字段示例**——须确认字段名与结构（S4）。
2. `api.md` §4.2 对 `GET /schedule/today` **未给响应示例**——须确认是否复用周结构（S5）。
3. `api.md` §4.2 明确 `today` 的"是否允许查询历史日期由产品规则决定"——**待确认** S6。

> 上述均为**契约缺失**，按 `spec` 1.4-9：**待确认契约提请，不改契约**；实现前须先就字段达成一致再落地。

## 2.6 关键算法与边界

**（1）教学周推导（`teaching_week_of`）**

- 规则：以学期第一周为**第 1 周**；学期第一周定义为"含 `start_date` 的那一周"（该周周一为教学年第 1 周起点）。
- 推导：`teaching_week = ((date - first_week_monday).num_days() / 7) + 1`，其中 `first_week_monday = week_start_of(start_date)`。
- 边界：`date < start_date` 或 `date > end_date` → 判定不属于该学期（`NoCurrentSemester`/空结果，**待确认** S2/S6）；`end_date < start_date` → `InvalidSemesterRange`（不 panic，`spec` 5.4.3-1）。

**（2）周起始推导（`week_start_of`）**

- 规则：返回该日期所在周的**周一**（`date - (weekday_from_monday)` 天）。
- **跨月/跨年安全**：直接使用 `chrono` 日期算术，不依赖月份/年份边界；跨年周（如 12/29→1/04）返回同一周的周一，不因年份切换错位（`spec` 5.4.1-4）。

**（3）单双周匹配（`matches_week_type`）**

- `every` → 恒 `true`；`odd` → 教学周为**奇数**时为 `true`；`even` → 教学周为**偶数**时为 `true`。
- **第 1 周视为奇数周**（`odd` 在第 1 周生效）（`spec` 2 术语、5.4.1-2）。
- `week_type` 非法值（非三值）在入口拒绝（DB CHECK + `WeekType::from_str`）。

**（4）生效判定（`is_active_in_week`）**

- 条件：`teaching_week ∈ [start_week, end_week]` **且** `matches_week_type(week_type, teaching_week)` **同时**成立（`spec` 5.4.1-3）。
- 验证示例：第 8 周（偶）→ 仅返回 `every` 与 `even` 且周次覆盖第 8 周的课程（`spec` 5.3.1-5）。

**（5）节次时间推导（`resolve_section_time`）**

- 输入：该学期 `section_times` 集合 + `start_section`/`end_section`。
- 规则：取 `section_no = start_section` 的 `start_time` 作为课程 `start_time`；取 `section_no = end_section` 的 `end_time` 作为 `end_time`。
- 边界：任一节次未配置 → 返回 `SectionTimeNotConfigured`（可理解错误，**非 500、非 panic、不返回空时间**）（`spec` 5.2.1-5、5.7.3-2）。

**（6）非法日期格式（`parse_iso_date`）**

- 仅接受 `YYYY-MM-DD`；`"2026-13-99"`、非日期字符串 → `InvalidDate` → Handler 映射 400（`spec` 5.4.1-6）。

**（7）课程不属本人**

- 所有查询按 `user_id` 过滤；伪造 `student_id`/`user_id` 参数无效（身份仅来自 `AuthContext`）；跨用户查询不返回他人数据（`testing.md` SCH-08）。

**（8）无当前学期 / 未配置节次**

- 无当前学期：`/semesters/current` 与 `today`/`week` 缺省学期场景返回 404（或 200 空语义，**待确认** S9），不伪造数据。
- 未配置节次：返回 422（或 404，**待确认** S8），**不**返回空 `start_time` 冒充成功。

> 上述纯函数均**不依赖 HTTP/SQLx**，可独立单测覆盖第 1 周 / 奇偶周 / 跨月跨年 / 非法 `week_start`（`development-rules.md` §12、`spec` 5.4.1-7）。
## 2.7 测试设计

> 对齐 `testing.md` §1：**未执行、被环境阻塞或仅降级（无库）的验证须分别标注，不得报告为真实通过**。

**统一验证命令（工作目录 `project/backend`）：**

```powershell
cargo fmt --all --check
cargo check --locked
cargo test --locked
# 真实数据库用例（需 campuslife-db 可达）
cargo test --locked --test schedule_api -- --ignored
```

**（1）单元测试（`domain/schedule.rs` 内联，无数据库、无沙箱依赖）**

| 对象 | 用例 | 验收断言 | 状态 |
|---|---|---|---|
| `teaching_week_of` | 学期首周内日期 | `teaching_week == 1` | 可执行 |
| `teaching_week_of` | 学期中间周（含第 8 周） | 序号正确 | 可执行 |
| `teaching_week_of` | 跨月（月末→月初）、跨年（12 月末→次年 1 月初） | 周次与 `week_start` 不错位 | 可执行 |
| `week_start_of` | 任意日期（含周日） | 返回该周周一 | 可执行 |
| `matches_week_type` | `odd`@奇周 / `odd`@偶周 / `even`@偶周 / `even`@奇周 / `every` | 生效/不生效符合规则；第 1 周为奇 | 可执行 |
| `is_active_in_week` | 教学周超出 `[start_week,end_week]` | 不生效 | 可执行 |
| `parse_iso_date` | `"2026-13-99"`、非日期串 | 返回错误 | 可执行 |
| `resolve_section_time` | 节次缺失 | 返回 `SectionTimeNotConfigured`，不 panic | 可执行 |
| `WeekType::from_str` | `weekly`/`monthly` 等 | `None`/错误 | 可执行 |

**（2）无库降级 API 集成测试（`tests/schedule_api.rs`，死端口 `test_state()` 模式）**

| 场景 | 请求 | 预期 | 状态 |
|---|---|---|---|
| 无库降级成功路径 | 携带形态合法令牌访问三端点 | 受控响应（503 或按降级语义），含统一包络 + `request_id`；**不 panic** | 可执行（标注降级） |
| 未登录 401 | 三端点无 `Authorization` | 401 `UNAUTHORIZED` | 可执行 |
| 参数错误 400 | `date=2026-13-99`、`week_start=abc`、`semester_id=not-uuid` | 400 `VALIDATION_ERROR`/`BAD_REQUEST` | 可执行 |
| 非法 `week_type` 400 | `week_type=monthly`（若暴露为过滤参数） | 400 | 可执行（**依赖 S3 定稿**） |
| 数据库不可用 | 三端点（死端口） | 503 `SERVICE_UNAVAILABLE`，不 panic | 可执行 |

> 复刻 `tests/auth_api.rs:11-33` 的 `test_state()`（`DATABASE_URL` 指向 `127.0.0.1:59999` 未监听端口）与 `spawn_server()`（`127.0.0.1:0` + `tokio::spawn` + `reqwest`）。

**（3）`#[ignore]` 真实数据库用例（对运行中 `campuslife-db` 实执行，`DATABASE_URL` 经环境变量传入）**

> 标注 `#[ignore = "requires real PostgreSQL (campuslife-db) with demo fixture"]`；交付前**必须实际执行一次**并把真实结果写进汇报（**不得只声称"应该能过"**）。

| 用例 | 场景 | 预期 | 依赖 |
|---|---|---|---|
| SCH-01 | 查询本人今日课程 | 仅本人且当日有效课程 | 真实库 + 节次/学期/课程 fixture |
| SCH-02 | 查询本人周课表 | 周次与星期正确 | 同上 |
| SCH-03 | 单周/双周课程 | 只在对应教学周出现 | 同上 |
| SCH-04 | 学期边界 | 不返回其他学期课程 | 同上 |
| SCH-08 | 查询他人课表（伪造身份参数） | 仍按令牌用户过滤 | 同上 |
| 未配置节次 | 学期无节次配置 | 返回可理解错误（非 500、非 panic） | 同上（缺 `section_times` 的学期） |
| 字段级契约 | 周课表响应 | 含 `semester/week_start/teaching_week/courses[]`；`CourseItem` 各字段；`week_type` 仅三值 | 同上 |

**（4）干净库迁移验证**

1. `docker compose --env-file project/backend/database/.env -f project/backend/database/compose.yaml down -v` 后 `up -d`；
   a. 验收条件：容器 `healthy`。
2. 启动后端（`cargo run`）触发 `run_migrations`，`0001`→`0002`→`0003` 依序成功；
   a. 验收条件：无迁移错误；三张表与约束/索引存在。
3. `GET /api/v1/health` 探活 200，既有功能（`/me`、`/auth/login` 等）无回归。

**（5）可执行 / 阻塞区分**

| 类别 | 状态（设计阶段复核） | 说明 |
|---|---|---|
| `cargo fmt/check/test --locked`（无库降级部分） | **可执行** | 不依赖沙箱 |
| 领域纯函数单测 | **可执行** | 无需数据库 |
| `#[ignore]` 真实数据库用例 | **可执行**（沙箱 `campuslife-db` `healthy`） | 需先具备 demo fixture（**待确认** S10） |
| 干净库迁移验证 | **可执行** | `down -v` 重建后执行；若 daemon 不可达则**标阻塞** |

> **恢复条件**：若 Docker daemon 再次不可达（`dockerDesktopLinuxEngine`），则 (4) 与 (3) 中依赖真实库的用例**阻塞**，须如实标注"阻塞/未执行"，不得伪报（`testing.md` §1）。**演示 fixture（S10）未提供时**，(3) 全部用例阻塞于"缺演示数据"。

## 2.8 安全与合规

| 主题 | 设计 | 依据 |
|---|---|---|
| 身份来源 | 三个端点均为受保护路由，经既有 `auth_guard` 注入 `AuthContext`；Handler 仅取 `user_id` | `api.md` §1.5、`spec` 4.3.2 |
| 禁止请求体身份 | 不读取 `student_id`/`user_id`/角色/`school_id` 参数；伪造参数无效 | `testing.md` AUTH-05/SCH-08 |
| 数据隔离 | 所有课程查询按 `student_id = user_id` 过滤；不归属班级，不因参数读他人 | `database.md` §3、`spec` 4.3.3 |
| SQL 参数绑定 | 全部查询使用 `bind`（含 `weekdays = ANY($3)`）；禁用编译期宏 | `development-rules.md` §6/§9 |
| 错误脱敏 | 错误体不含 SQL/堆栈/连接串/内部路径；404 不泄露资源存在性 | `api.md` §1.3、`spec` 4.3.4 |
| DTO 转换 | 响应经显式 DTO 映射；不序列化 SQLx 实体 | `api.md` §13.3 |
| 节次时间不写死 | `start_time`/`end_time` 仅来自 `section_times`；未配置返回可理解错误 | D06、`spec` 4.2.2 |
| 日志脱敏 | 结构化日志记录查询成功/参数非法/未配置节次/库不可用（含 `request_id`），不含敏感内容 | `spec` 4.4.1 |
| 只读约束 | 本轮三端点为只读，无写操作、无事务副作用 | `spec` 1.3 |

## 2.9 实施步骤、验收判据与风险回滚

> **前置阻塞（A0，必须先处理）：** 任务要求"从 `develop` 切 `feature/schedule-query`"，但**当前仓库无 `develop` 分支**（仅有 `main`/`origin/main`/`origin/feature/wsy-front`）。按 `spec` 8.1 与任务书，须**停下来报告**，由用户/负责人指定基线分支（或先创建 `develop`）；**不得自行假定基分支**。A0 未确认前，后续步骤不应开始（设计与文档产出不受此阻塞）。

| 阶段 | 目标 | 主要产出 | 验收判据（可执行） | 风险 / 回滚 |
|---|---|---|---|---|
| **A0** | 基分支确认 | `feature/schedule-query` 从**确认后的**基线切出 | `git status` 干净；基线分支存在 | **`develop` 缺失 → 停下来报告**；不得自选基线 |
| **A1** | 课表数据迁移（BE08） | `migrations/0003_*.sql`（三张表 + 约束 + 索引） | 干净库按序 `0001`→`0003` 成功；约束/索引符合 §2.3；**无种子** | 误改 `0001`/`0002`；回滚：删除 `0003`（若未在共享环境执行） |
| **A2** | 领域纯计算（BE17） | `domain/schedule.rs` + 端口 | 单测覆盖第 1 周/奇偶周/跨月跨年/非法 `week_start` | 跨年错位；回滚：独立文件，删除即可 |
| **A3** | 端口定义 | `domain/ports.rs` 追加三个 trait | `cargo check --locked` 通过；`domain` 无 axum/sqlx 依赖 | 端口变更影响用例；编译器强制 |
| **A4** | 仓储（BE17） | `infrastructure/schedule_repo.rs` | SQL 全参数绑定；只读；`db=None`→`Unavailable` | 非参数绑定；回滚：删除文件 |
| **A5** | 应用服务（BE17） | `application/schedule.rs` | 用例编排；未配置节次/无学期错误语义；`RepoError`→`AppError` | 业务逻辑下沉到 Handler；评审拦截 |
| **A6** | API 与路由（BE18） | `api/schedule.rs` + `router.rs`（三路由） | Handler ≤40 行且无业务计算；路径/参数/响应与 `api.md` §4 一致；既有路由与中间件顺序不变 | 误改公开路由；回滚：撤销三行 `.route` |
| **A7** | 状态装配 | `state.rs`（仅新增 `ScheduleService`） | 既有 `auth` 装配语义不变；`cargo check` 通过 | 过度改动；最小 diff 自检 |
| **A8** | API 测试 | `tests/schedule_api.rs` | 成功（无库降级）/401/400/非法 `week_type` 400 通过 | 伪报通过；实执行 |
| **A9** | 真实数据库验证 | `#[ignore]` 用例执行记录 | 对运行中 `campuslife-db` 实执行一次并记录（SCH-01…04、08、未配置节次、字段契约） | **缺 fixture 或 daemon 不可达 → 标阻塞**；严禁伪报 |
| **A10** | 质量门槛与交付 | fmt/check/test + 文件清单/命令输出/契约逐条对照/diff 自检 | `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked` 全通过；`git diff --stat` 无越界改动 | 越界改动；`.env`/`target/` 不得提交 |

**通用回滚原则：** `0003` 与课表代码**相互独立于既有 auth/health 能力**，不得以改动既有路由/中间件/迁移换取"整合整齐"。**只能前进的关键点**：一旦 `0003` 在共享环境执行，**不得改写**（修正须新迁移，`database.md` §8）。

**风险清单：**

| 风险 | 影响 | 应对 |
|---|---|---|
| `develop` 分支不存在 | 无法确定基线分支 | **停下来报告**，不自行选择基线（A0） |
| 契约字段缺失（`semesters/current`、`today`） | 前后端字段不一致 | 按 §2.5 最小实现并提请评审；改动契约前先评审（S4/S5） |
| 节次配置粒度未定（S1） | 表结构与"未配置"判定 | 建议按学期归属；未配置 → 可理解错误（不 panic） |
| 跨月/跨年教学周计算 | 周次错位 | 领域纯函数单测覆盖边界（A2） |
| 越权/伪造身份 | 数据泄露 | 身份仅来自认证上下文；覆盖 SCH-08（A8/A9） |
| 迁移误改既有文件 | 干净库迁移失败 | 仅新增 `0003`；干净库按序验证（A1，`database.md` §8） |
| 真实库验证环境（daemon/fixture） | 无法实测 | 具备条件则实执行；否则如实标"阻塞/未执行"（A9） |

## 2.10 待确认决策点与缺失输入

> 以下项**保持"待确认"**，**不得**由本设计擅自定稿。缺失时采用"对齐契约 + 安全默认 + 如实标注"策略，但**不得**以不完整替代冒充完成。

| 编号 | 事项 | 状态 | 对本设计的影响 | 建议默认（待确认） |
|---|---|---|---|---|
| **新增-S12** | 课表模块命名（`schedule` vs `course`） | **缺失输入** | 文件名/模块名/DTO 名 | 建议 `schedule`（与端点路径一致）；二选一须全仓一致 |
| **D06** | 学校/校区节次时间表（可配置节次） | OPEN → **本轮方向：可配置节次表** | `start_time`/`end_time` 来源与"未配置节次"错误 | 按学期归属 `section_times`；具体节数与时间值待用户提供 |
| **新增-S1** | 节次配置归属粒度（学期/学校/校区） | **缺失输入** | 表结构与"未配置"判定 | 建议按学期归属（`semester_id`） |
| **新增-S2** | 当前学期判定规则（重叠/边界） | **缺失输入** | `/semesters/current` 与缺省学期 | 建议日期 ∈ `[start_date,end_date]`（含端点）；重叠取最近开始或报歧义 |
| **新增-S3** | `week_type` 非法值校验位置（是否暴露为查询参数） | OPEN | 400 触发点 | 若暴露则非法值 → 400；否则以 DB CHECK + 单测覆盖 |
| **新增-S4** | `GET /semesters/current` 响应字段 | **契约缺失**（`api.md` §4.1 无示例） | 端点输出 | 建议"当前学期 `{id,name}` + 教学周配置（当前周/总周数/起止）"最小实现 |
| **新增-S5** | `GET /schedule/today` 响应结构 | **契约缺失**（`api.md` §4.2 无示例） | 今日课表输出 | 建议复用周课表结构 + `date` 语义 |
| **新增-S6** | 是否允许查询历史/未来日期（`today.date`） | OPEN（`api.md` §4.2） | `date` 越界语义 | 建议本轮允许（只读本人）；越界返回空列表或 404（须一致） |
| **新增-S7** | `week_start` 是否强制为周一 | **缺失输入** | 非周一输入语义 | 建议按该周周一归一或返回 400（须一致；验收仅要求非法格式 400） |
| **新增-S8** | "未配置节次"错误码（422 vs 404 vs 400） | **缺失输入** | 异常语义 | 建议 422 `BUSINESS_RULE_VIOLATION`（对齐 `api.md` §1.4） |
| **新增-S9** | 无当前学期语义（404 vs 200 空语义） | **缺失输入** | `/semesters/current` 与缺省学期 | 建议 404 `NOT_FOUND`（或 200 + `data:null`，须与前端一致） |
| **新增-S10** | 是否本轮提供演示学期/节次/课程 fixture | **缺失输入** | 影响 `#[ignore]` 端到端验证 | 建议提供独立 demo fixture（标注 demo、真实节次时间） |
| **新增-S11** | 学校时区来源与日期计算时区 | 依赖 `schools.timezone`（默认 `Asia/Shanghai`） | "今日/本周"按哪个时区计算 | 建议按学校时区（缺省 `Asia/Shanghai`） |
| **D03** | 单校/双校数据范围 | OPEN | 学期/课程学校归属与隔离测试 | 默认严格隔离；fixture 若提供可覆盖多学校 |
| **D05** | 课表数据来源（手动 vs 导入） | OPEN | 本轮不涉及导入；影响后续演示数据来源 | 保持 OPEN；本轮仅"查询"，数据由 fixture/后续写接口提供 |
| **`0003` 编号** | migration 序号与文件名 | 需求为 `0003_*.sql`（**编号由后端负责人分配**） | 新增迁移命名 | `0003_<描述>.sql`（如 `0003_schedule_entities.sql`） |
| **A0 基分支** | `develop` 是否存在 | **阻塞** | 编码前置条件 | **停下来报告**，由用户/负责人指定基线（不得自选） |

**缺失输入清单（需用户提供）：** ①节次配置归属粒度与具体节次时间值；②当前学期判定与重叠规则；③`semesters/current` 与 `today` 的响应字段；④历史日期查询策略；⑤"未配置节次"与"无当前学期"错误码取舍；⑥是否提供演示 fixture；⑦课表模块命名；⑧`week_start` 是否强制周一；⑨`week_type` 是否暴露为过滤参数；⑩`develop` 基分支处理。

**契约偏差提请（单独评审，本轮不改文档）：** ①`api.md` §4.1（`semesters/current`）、§4.2（`today`）**缺响应示例**，实现字段需补充并评审；②`database.md` §3/§4 的 `courses`/`course_id` 本轮**暂不落地**，§2 未列 `section_times` 表，属阶段性差异/补充。按 `spec` 1.4-9，须**先提请更新契约并评审**，本轮**不修改** `project/docs/` 任何文档。

---

> **本设计只输出实现方案，不修改任何代码或 `project/docs/` 契约。** 课表模块命名（S12）、节次配置归属粒度（S1）、当前学期判定（S2）、`semesters/current`/`today` 响应字段（S4/S5）、`week_start` 归一语义（S7）、"未配置节次"/"无当前学期"错误码（S8/S9）、演示 fixture（S10）、时区（S11）、`develop` 基分支（A0）等仍为未决项，须经用户确认后方可定稿实现。下一步的 `tasks.md` 由 **spec-task-agent** 负责。