# CampusLife 课表业务第一批（学期/课表查询）需求规格

> **特性标识：** schedule_query
> **任务编号：** B4-S1（对应 `task-board.md` 的 BE08 + BE17 + BE18）
> **文档类型：** 需求规格（Spec，"做什么"，不含实现细节；物理表结构/索引实现/类与函数签名属设计阶段）
> **契约基线：** `project/docs/api.md`（§4 课程与日程：4.1/4.2/4.3/4.4）、`project/docs/database.md`（§2 核心实体、§3 主要关系、§4 课表数据约束、§7 索引与约束建议、§8 migration 规范、§9 种子与隐私）、`project/docs/architecture.md`（§4 后端依赖方向、§5.3 课表查询 Agent、§7 架构约束）、`project/docs/development-rules.md`（§2.1 Rust 后端分层、§3 文件与函数规模、§5 注释、§6 Rust 代码规范、§8 API 规范、§9 数据库规范、§10 安全规范、§12 测试要求、§14 DoD）、`project/docs/task-board.md`（B2 BE08、B4 BE17/BE18、§2.2 DoD、§8.4 每日集成检查、§9.2 权限测试）、`project/docs/testing.md`（§2 测试层级、§3.2 课表 SCH-01…SCH-08、§6 PR 门槛、§7 发布前验收）、`project/docs/open-decisions.md`（D06 学校/校区节次时间表、D05 课表数据来源、D03 数据范围）
> **上一阶段基线：** `backend_foundation`（B1 + 迁移机制 + `0001_core_entities.sql`）、`auth_and_permission`（认证/鉴权/`0002_auth_sessions.sql` + 沙箱）、`docker_configuration`（容器化编排）
> **本轮结论：** 落地 B4 的第一批——**新增迁移 `0003_*.sql`（学期、节次时间配置、课程安排三张表）**，并按既有分层实现**三个课表只读端点**（`GET /api/v1/semesters/current`、`GET /api/v1/schedule/today`、`GET /api/v1/schedule/week`）与**领域纯计算**（教学周 / 单双周）；用户身份一律取自认证上下文。课程写操作（POST/PATCH/DELETE）与导入（CSV/Excel）不在本轮。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责按认证身份查询本人学期与课表，实现"学期归属可判定、教学周与单双周可推导、节次时间取自可配置数据"的课表读取能力。

## 1.2 核心输入

1. 学生本人的课表查询请求：`GET /api/v1/semesters/current`、`GET /api/v1/schedule/today?date=`、`GET /api/v1/schedule/week?week_start=&semester_id=`（来源：前端课表页 / Agent 的 `get_schedule` 只读工具 / 测试脚本；内容：受保护请求与可选查询参数）。
2. 当前用户上下文：可信的 `user_id`（及角色、学校范围）（来源：既有认证中间件 `auth_guard` + 请求 `Extension`；内容：身份与范围）。
3. 课表领域数据：学期、节次时间配置、课程安排（来源：PostgreSQL，由本轮 `0003_*.sql` 建立；内容：学期起止、教学周配置、节次起止时间、课程安排的星期/节次/周次/单双周归属）。
4. 后端运行配置：数据库连接、学校时区等（来源：部署环境变量 / `.env`；内容：运行参数）。
5. 干净库迁移与沙箱输入：`deploy/compose.yaml` 编排下的 PostgreSQL + pgvector 实例（来源：`docker_configuration` 交付物；内容：真实执行迁移与端到端验证的环境）。

## 1.3 核心输出

1. 当前学期及教学周配置（目标：课表页与 Agent）。含当前学期标识与教学周配置（响应为统一成功包络 `data`）。
2. 本人今日课表（目标：学生首页 / 课表页）：当日有效课程列表。
3. 本人某周课表（目标：周视图）：`semester{ id, name }`、`week_start`、`teaching_week` 与 `courses[]`（每节含 `id/course_name/weekday/start_section/end_section/start_time/end_time/classroom/teacher/week_type`）。
4. 统一 JSON 响应与错误包络：`success / code / message /（可选 details）/ request_id`，含 400 / 401 / 503 等（目标：所有调用方）。
5. 结构化查询日志：查询成功、参数非法、未配置节次、数据库不可用等事件（含 `request_id`，脱敏；目标：运维与审计）。

## 1.4 职责边界

**本轮明确负责（In Scope）：**

1. **课表数据迁移**（对应 BE08，`database.md` §2/§4/§7/§8）：新增 `0003_*.sql`（序号由后端负责人统一分配），建立**学期**、**节次时间配置**、**课程安排**三张表；支持星期、节次范围、起止周、单双周、学期归属与"课程归属到用户（不归属班级）"；不含种子数据。
2. **课程 Repository 与课表领域计算**（对应 BE17）：`domain` 层纯计算（教学周、单双周、节次时间推导）；`application` 层用例编排；`infrastructure` 层 SQLx 仓储。
3. **今日/周课表查询**（对应 BE18）：三个只读端点，行为与 `api.md` §4 逐字段一致；只查询本人。
4. **用户身份来自认证上下文**（安全红线）：禁止请求体/查询参数传入 `student_id`/`user_id`；受保护路由复用既有鉴权中间件。
5. **节次时间取自数据库配置**（D06）：`start_time`/`end_time` 由节次时间配置推导，不得在代码或前端写死。
6. **路由注册**：仅在 `api/router.rs` 受保护分组注册上述三个路由，不改动既有 `health`/`auth` 路由与中间件顺序。
7. **最小状态装配**：`state.rs` 仅新增 `ScheduleService` 装配（最小改动）。
8. **测试**：单元测试（领域纯计算）+ 无库降级 API 测试 + `#[ignore]` 真实数据库用例 + 干净库迁移验证。

**本轮明确不负责（Out of Scope，延后）：**

1. `GET /api/v1/courses`、`POST /api/v1/courses`、`PATCH/DELETE /api/v1/courses/{course_schedule_id}`（BE19 课程增删改查）→ 延后下一批。
2. `POST /api/v1/schedule/import`、`GET /api/v1/schedule/import-jobs/{job_id}`（BE20 CSV/Excel 导入）→ 延后（D05 课表数据来源仍未决；导入库属下一批，本轮**不新增** CSV/Excel 解析 crate）。
3. `GET /api/v1/admin/semesters`、`POST /api/v1/admin/semesters`（学期与节次配置管理端写接口，P1）→ 延后。
4. `GET /api/v1/me/dashboard` 首页聚合（BE21，依赖 B4/B5/B8 真实数据）→ 延后。
5. 独立 `courses` 课程基本资料表与课程冲突检测（BE19 范围）→ 延后（本轮课程名/教师/教室以安排快照表达）。
6. Agent 工具 `get_schedule` 的实际接入与编排（BE39/BE40）→ 延后；本轮仅保证服务能力可被其复用。
7. 前端课表页面、类型与 Mock（FE06）→ 前端负责。
8. `0001_core_entities.sql`、`0002_auth_sessions.sql` 的改写，`project/docs/` 任何契约文档、`Dockerfile`/compose 的修改。
9. 任何种子数据写入 migration（对齐 `database.md` §9：种子独立脚本、标注 demo）。

**禁止项（防止职责蔓延与安全退化）：**

1. 禁止在 Handler 中承载业务计算或直接拼接 SQL；业务逻辑须在 `application`/`domain`。
2. 禁止信任请求体/查询参数中的 `user_id`/`student_id`/角色/`school_id`；身份只能来自认证上下文（对齐 `api.md` §1.5 关键约束 1、`development-rules.md` §8/§10）。
3. 禁止在代码、前端或 SQL 中**写死节次起止时间**（D06：必须来自可配置数据）。
4. 禁止把 SQLx 数据库实体直接作为 API 响应（必须做 DTO 转换，参考既有 `LoginData`/`MeData`）。
5. 禁止 `todo!()`/`unimplemented!()`/`panic!()` 作为未完成占位；未配置节次等应返回可理解错误而非崩溃。
6. 禁止在迁移中写种子数据；禁止改写既有迁移；禁止使用非参数绑定 SQL。
7. 禁止在本轮新增任何 crate（对齐 `auth_and_permission` 的"仅授权 argon2"边界）。
8. 禁止伪造迁移/测试/真实数据库执行结果（对齐 `testing.md` §1）；未执行项须标注"阻塞/未执行"。
9. 禁止修改 `project/docs/api.md`：实现与契约不一致时必须**停下来报告**，不得静默偏离契约。

### 1.4.1 本轮范围与依赖关系（B4 分批）

| 选项 | 结论 | 理由 |
|---|---|---|
| 一次性完成 B4 全部（BE17–BE21） | **不选** | 课程写操作、导入、冲突检测彼此强耦合且依赖 D05/D06 决策；一次交付面过大，违反"优先小而完整可运行"。 |
| 仅"建表"（BE08） | **不选为唯一主线** | 仅建表无法机器验证端到端价值；`database.md` §7 要求索引在真实查询模式确定后创建，本轮查询正是确定该模式的依据。 |
| **建表 + 查询（BE08 + BE17 + BE18）** | **选为本轮主线** | ①形成可机器验证的最小闭环（干净库迁移 → 真实查询 → 契约一致）；②B4 查询是 BE19/BE20/BE21 与 Agent `get_schedule` 的前置；③符合 `task-board.md` §7 排期（11/01–11/02"课表 API"）。 |

**依赖关系：**

```text
backend_foundation（0001 核心主体） + auth_and_permission（鉴权中间件 + 认证上下文 + 0002 会话）
                          ↓
本轮 B4-S1（BE08 + BE17 + BE18）：0003 三张表 + domain 纯计算 + Repository + 三个只读端点
                          ↓
BE19 课程增删改查 / BE20 CSV-Excel 导入 / BE21 首页聚合 / BE39-BE40 Agent get_schedule（后续批次）
```

- 上行依赖（已满足）：鉴权中间件与可信用户上下文已就绪；`student_profiles` 提供学校归属。
- 本轮不依赖 D05（导入来源）与 D06 的"最终节次时间具体值"（以可配置 + 未配置时可理解错误处理，见第 7 章）。

### 1.4.2 已确认的现状事实（作为范围与可行性依据）

| 项 | 实测现状 | 对本轮影响 |
|---|---|---|
| 迁移现状 | `migrations/` 仅有 `0001_core_entities.sql`、`0002_auth_sessions.sql`；**无 `0003`** | `0003_*.sql` 为本轮新增；编号由后端负责人分配 |
| 课表相关表 | `0001` 未建 `semesters`/节次配置/`course_schedules` | 三张表均为本轮新增 |
| 分层模块 | 已有 `src/{api,application,domain,infrastructure}` 与 `auth` 四件套（`api/auth.rs`、`application/auth.rs`、`domain/auth.rs` + `ports.rs`、`infrastructure/auth_repo.rs`） | 课表按同构分层落地，命名二选一须一致（`schedule` 或 `course`） |
| 路由装配 | `api/router.rs` 已有 `public`/`protected` 分组与 `route_layer(auth_guard)`；`not_found` 统一 404 | 三个路由注册进 `protected` 分组，不改动公开路由与中间件顺序 |
| 状态装配 | `state.rs` 已装配 `AppState{ config, db, auth }`，惰性连接池 | 新增 `ScheduleService`（及其端口/仓储）装配，最小改动 |
| 错误模型 | `error.rs` 已有 `BadRequest/Validation/Unauthorized/Forbidden/NotFound/ServiceUnavailable/Internal` 与统一包络 | 复用既有变体，无需新增 404/400/401/503 语义 |
| 测试模式 | `tests/auth_api.rs` 使用 `test_state()`（指向未监听端口 → 无库降级）与 `#[ignore = "requires real PostgreSQL ..."]` | 课表 API 测试照此复刻（`tests/schedule_api.rs`） |
| 数据库沙箱 | `project/backend/database/compose.yaml`（`campuslife-db`，`pgvector/pgvector:pg16`）已可用；`docker_configuration` 补充了 `deploy/compose.yaml` | 迁移与真实查询可**真实执行验证** |

---

# 2. 领域术语

**学期（Semester）**
: 指学校划分的一段教学周期，具有名称、起止日期与教学周配置；课程安排必须归属某个学期。

**教学周（Teaching Week）**
: 指学期内以"周（周一至周日）"为单位的序号，自学期第一周起算为第 1 周；用于判定课程在某一周是否生效。

**当前学期（Current Semester）**
: 指依据查询日期落在某学期起止范围内而判定出的学期；同一时间应能唯一判定，重叠等歧义规则见第 7 章。

**节次（Section / Class Period）**
: 指一天内课程的时段序号（如第 1–2 节）；课程安排以起止节次表达占用时段范围。

**节次时间配置（Section Time Configuration）**
: 指将"节次"映射到具体起止本地时间（`HH:mm`）的可配置数据；`start_time`/`end_time` 必须由该配置推导，禁止在代码或前端写死（对应 D06）。

**课程安排（Course Schedule）**
: 指某位学生在某学期中一门课程的具体上课安排，包含课程名、星期、起止节次、起止周、单双周、教室与教师快照。

**单双周（Week Type）**
: 指课程生效周次的奇偶约束，取值仅允许 `every`（每周）、`odd`（单周）、`even`（双周）。
: 备注：`odd`/`even` 以教学周序号的奇偶为准，第 1 周为奇数周。

**周起始（week_start）**
: 指某一周的周一对应日期（格式 `YYYY-MM-DD`）；周课表以该日期定位教学周。

**今日课表（Today Schedule）**
: 指查询日期当天的本人有效课程；查询日期可由 `date=YYYY-MM-DD` 指定，缺省为当前日期。

**课程归属（Course Ownership）**
: 指课程安排归属于特定用户（`student_id`），**不归属班级**；学生只能查询本人课表。
: 备注：`database.md` §3 记为 `users 1---N course_schedules`。

**数据隔离（Data Isolation）**
: 指服务端自动将课表查询限定为当前认证用户，不依赖前端隐藏或请求参数声明。

**（本轮命名约定）** 课表业务模块在 `schedule` 与 `course` 两个命名之间二选一，全仓保持一致（迁移文件名、模块名、DTO 名一致）；具体选择见第 7 章待确认项。

---

# 3. 角色与边界

## 3.1 核心角色

1. 学生（`student`）：登录后查询本人学期与课表；本轮唯一业务角色。
2. 测试员：验证查询成功、未登录、参数错误、单双周/教学周边界、越权与干净库迁移；区分无库降级验证与真实数据库验证。
3. 运维/部署人员：启动 `campuslife-db` 沙箱、执行干净库迁移验证、探活与排障。
4. 项目负责人/后端：维护 `router.rs`、`state.rs`、迁移与公共 DTO，审核公共文件变更（对齐 `task-board.md` §8.3）。

## 3.2 外部系统

1. PostgreSQL（+pgvector，由 `campuslife-db`/compose 提供）：提供学期、节次时间配置与课程安排数据；本组件执行只读查询与迁移。
2. 认证与权限组件（既有 `auth_guard` + 认证上下文）：为受保护路由注入可信 `user_id`。
3. 前端应用 / Agent（`get_schedule` 只读工具，后续接入）：作为查询能力消费方；不承担权限判定。
4. 上游构建/检查工具链（cargo、rustfmt）与 Docker/Compose：触发编译、格式检查、测试与干净库迁移验证。

## 3.3 交互上下文

```plantuml
@startuml
skinparam componentStyle rectangle

actor "学生" as STU
actor "运维/部署人员" as OPS
actor "测试员" as QA

rectangle "CampusLife 课表查询\n(Schedule Query)" as CORE

component "认证与权限组件\n(auth_guard + 认证上下文)" as AUTH
component "前端应用 / Agent\n(get_schedule 只读工具, 后续接入)" as FE
database "PostgreSQL\n(semesters / 节次配置 /\ncourse_schedules)" as DB
component "构建/检查工具链\n(cargo / rustfmt)" as CI
component "Docker 沙箱\n(campuslife-db)" as SBX

STU --> FE : 查看今日/周课表
FE --> CORE : GET /semesters/current\nGET /schedule/today\nGET /schedule/week (Bearer)
CORE -> AUTH : 取可信 user_id
OPS --> SBX : 启动沙箱 / 干净库迁移
OPS --> CORE : 部署 / 探活 / 排障
QA --> CORE : 验证查询/未登录/参数错误/边界/隔离
CI --> CORE : cargo check / test / fmt
CORE --> DB : 只读查询（本人课表 / 学期 / 节次配置）
CORE ..> FE : 统一包络\n(semester/week_start/teaching_week/courses[])
@enduml
```

> 说明：本轮不提供课程写操作、导入与管理端学期配置写接口；认证组件以"身份来源"出现，不展示其内部结构；沙箱仅用于本地开发/验证。

---

# 4. DFX 约束

## 4.1 性能

1. 三个只读端点在数据库正常时的 P95 响应时间应当 ≤ 500ms（本地开发机基线）；单次查询不应当产生多次冗余往返（一次查询可完成周课表取数）。
2. 周课表按 `(student_id, semester_id, weekday)` 等真实查询模式建立必要查询索引（对齐 `database.md` §7）；索引设计属设计阶段，但必须覆盖本轮查询路径。

## 4.2 可靠性

1. 数据库不可用时：查询接口应当返回受控错误（503 `SERVICE_UNAVAILABLE`），禁止 panic 或崩溃（对齐 `testing.md` §3.1 INF-03 精神）。
2. 学期**未配置对应节次时间**时，必须返回**可理解**的业务错误（不得 panic、不得返回空 `start_time` 冒充成功）；错误码取舍见第 7 章。
3. 无当前学期可判定时，应返回明确语义（404 或 200 + 空语义按第 7 章确定），不得伪造学期数据。
4. 迁移执行失败时必须记录编号与原因，不进入"假装成功"状态（沿用既有策略）。

## 4.3 安全性

1. 三个端点均为受保护接口；未认证请求一律返回 401 `UNAUTHORIZED`（对齐 `api.md` §1.5、`testing.md` §3.2）。
2. `user_id`/`student_id` 只能来自认证上下文；即使请求携带伪造身份字段，服务端仍按令牌用户过滤（对齐 `testing.md` AUTH-05、§3.2 SCH-08）。
3. 学生只能读取本人课表；不得因查询参数而读到他人数据。
4. 错误响应不得泄露 SQL、堆栈、连接串或内部路径（对齐 `api.md` §1.3）。

## 4.4 可维护性

1. 查询、参数非法、未配置节次、数据库不可用等事件应记录结构化日志（含 `request_id`，脱敏）。
2. 单双周与教学周的推导依据必须以注释说明"为什么"（对齐 `development-rules.md` §5）。
3. Handler 保持薄层（≤40 行且不含业务计算），业务逻辑进入 `application`/`domain`（对齐 `development-rules.md` §3、§6）。
4. 普通 Rust 源文件建议 ≤400 行，超出需拆分或说明。

## 4.5 兼容性

1. API 前缀固定 `/api/v1`；三个端点的路径、查询参数与响应字段必须与 `api.md` §4 一致；契约变更须先更新文档并评审（对齐 `development-rules.md` §8）。
2. 新增迁移不得改写 `0001`/`0002`；迁移须能在干净库按序执行（对齐 `database.md` §8）。
3. 路由与中间件顺序保持既有约束：公开路由（`/health*`、`/auth/login`）与既有受保护路由行为不变。

## 4.6 运行与验证环境

1. 迁移与真实查询验证须在**正在运行的 `campuslife-db` 容器**上执行，`DATABASE_URL` 经环境变量传入（不得硬编码）。
2. 干净库验证：`docker compose -f deploy/compose.yaml down -v` 后重新 `up -d`，`0001`→`0003` 依序执行成功、`/api/v1/health` 探活 200、既有功能无回归。

---

# 5. 核心能力

> 所有验收条件采用"当[场景]时 → 系统应[行为]"表述。

## 5.1 当前学期与教学周配置查询（`GET /api/v1/semesters/current`）

### 5.1.1 业务规则

1. **契约路径与权限**：路径为 `/api/v1/semesters/current`，受保护（学生），与 `api.md` §4.1 一致。
   a. 验收条件：当未携带有效令牌访问时 → 返回 401 `UNAUTHORIZED`。
2. **返回当前学期**：系统必须依据查询日期判定当前学期并返回其标识与名称。
   a. 验收条件：当查询日期落在某学期起止范围内时 → 返回该学期 `id` 与 `name`。
3. **返回教学周配置**：响应必须包含教学周配置（至少含当前教学周；总教学周数/学期起止等由契约与设计确定）。
   a. 验收条件：当访问该接口时 → `data` 含当前学期标识与教学周配置字段。
4. **响应字段待契约确认**：`api.md` §4.1 未给出该端点响应字段示例，具体字段名与结构须与契约对齐；缺失时按周课表 `semester{id,name}` 语义与"教学周配置"最小字段实现，并列入第 7 章待确认项。
   a. 验收条件：当审查响应时 → 字段语义为"当前学期 + 教学周配置"，且不新增契约外字段含义。
5. **禁止项**：禁止返回非当前学期的数据；禁止使用固定假数据冒充当前学期（对齐 `api.md` §3.3 精神）。

### 5.1.2 交互流程

```plantuml
@startuml
actor "学生" as U
participant "课表查询组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(学期/节次配置)" as DB

U -> AUTH : Bearer 令牌（受保护路由）
AUTH --> APP : 可信 user_id
APP -> DB : 按当前日期查询学期与教学周配置
alt 命中当前学期
    APP --> U : 200 + 当前学期 + 教学周配置
else 无匹配学期
    APP --> U : 受控错误/明确语义（404 或 200 空语义，见第 7 章）
end
@enduml
```

### 5.1.3 异常场景

1. **未认证**
   a. 触发条件：无有效令牌。
   b. 系统行为：鉴权中间件拒绝，业务逻辑不执行。
   c. 用户感知：401 + `UNAUTHORIZED`。
2. **无当前学期可判定**
   a. 触发条件：查询日期不在任何学期范围内（或学期数据为空）。
   b. 系统行为：按第 7 章确定的语义返回，不伪造数据。
   c. 用户感知：404 `NOT_FOUND` 或 200 + 明确空语义（待确认，须一致）。
3. **数据库不可用**
   a. 触发条件：数据库不可达。
   b. 系统行为：返回受控错误，不崩溃。
   c. 用户感知：503 + `SERVICE_UNAVAILABLE`。

## 5.2 今日课表查询（`GET /api/v1/schedule/today`）

### 5.2.1 业务规则

1. **契约路径、参数与权限**：路径 `/api/v1/schedule/today`，受保护（学生），可选参数 `date=YYYY-MM-DD`（对齐 `api.md` §4.1、§4.2）。
   a. 验收条件：当不传 `date` 时 → 使用当前日期；当传合法 `date` 时 → 使用该日期。
2. **仅查询本人**：课表必须限定为当前认证用户（不归属班级、不接受他人身份参数）。
   a. 验收条件：当请求体/参数伪造 `student_id`/`user_id` 时 → 服务端仍按令牌用户返回本人数据（对齐 `testing.md` AUTH-05）。
3. **返回当日有效课程**：仅返回查询日期当天、且在该日所属教学周与单双周条件下生效的课程。
   a. 验收条件：当查询某日时 → 仅返回本人且当日有效课程（对齐 `testing.md` SCH-01）。
4. **节次时间取自配置**：每节课程的 `start_time`/`end_time` 必须由节次时间配置推导（`HH:mm`），禁止写死。
   a. 验收条件：当返回课程时 → `start_time`/`end_time` 与该学期节次配置一致。
5. **未配置节次的可理解错误**：当该学期未配置对应节次时间时，必须返回可理解错误，不得 panic 或返回空时间。
   a. 验收条件：当学期无节次配置且查询会涉及节次时间时 → 返回受控业务错误（非 500、非崩溃）。
6. **响应结构**：今日课表 `data` 至少含当日课程列表与日期语义；是否复用周课表结构（含 `semester`/`teaching_week`）见第 7 章（`api.md` §4.2 未给 `today` 响应示例）。
   a. 验收条件：当访问该接口时 → `data` 含本人当日课程列表，字段与课程条目契约一致。
7. **日期范围**：是否允许查询历史日期由产品规则决定（`api.md` §4.2）；缺省行为与越界语义见第 7 章。
8. **禁止项**：禁止在 Handler 内做教学周/单双周计算。

### 5.2.2 交互流程

```plantuml
@startuml
actor "学生" as U
participant "课表查询组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(学期/节次/课程)" as DB

U -> AUTH : Bearer + date=YYYY-MM-DD（可选）
AUTH --> APP : 可信 user_id
APP -> APP : 解析日期，推导教学周与单双周
APP -> DB : 查询本人在该日的课程与节次配置
alt 学期已配置节次
    APP --> U : 200 + 当日课程（含 start_time/end_time）
else 学期未配置节次
    APP --> U : 受控业务错误（可理解，非 panic）
end
@enduml
```

### 5.2.3 异常场景

1. **未认证**
   a. 触发条件：无有效令牌。
   b. 系统行为：拒绝。
   c. 用户感知：401 + `UNAUTHORIZED`。
2. **`date` 格式非法**
   a. 触发条件：`date` 非 `YYYY-MM-DD`。
   b. 系统行为：参数校验失败，不查询数据库。
   c. 用户感知：400 + `VALIDATION_ERROR`（或 `BAD_REQUEST`，须一致）。
3. **学期未配置节次**
   a. 触发条件：命中课程的学期未配置节次时间。
   b. 系统行为：返回可理解错误，不 panic、不返回空时间。
   c. 用户感知：受控业务错误（具体码见第 7 章）。
4. **数据库不可用**
   a. 触发条件：数据库不可达。
   b. 系统行为：受控错误。
   c. 用户感知：503 + `SERVICE_UNAVAILABLE`。

## 5.3 周课表查询（`GET /api/v1/schedule/week`）

### 5.3.1 业务规则

1. **契约路径、参数与权限**：路径 `/api/v1/schedule/week`，受保护（学生）；可选参数 `week_start=YYYY-MM-DD`（该周周一）、`semester_id=UUID`（对齐 `api.md` §4.2）。
   a. 验收条件：当不传 `week_start` 时 → 按当前日期计算所在周的周一；当传合法值时 → 使用该值；当不传 `semester_id` 时 → 使用当前学期。
2. **仅查询本人**：同 5.2.2（身份来自认证上下文）。
   a. 验收条件：当伪造身份参数时 → 仍返回本人数据。
3. **响应字段严格对齐 `api.md` §4.4**：`data` 含
   - `semester`：`{ id, name }`；
   - `week_start`：`YYYY-MM-DD`；
   - `teaching_week`：整数教学周；
   - `courses[]`：每项含 `id`、`course_name`、`weekday`、`start_section`、`end_section`、`start_time`、`end_time`、`classroom`、`teacher`、`week_type`。
   a. 验收条件：当调用该接口时 → 上述字段逐字段存在且类型正确。
4. **`week_type` 取值受控**：`week_type` 仅接受 `every`/`odd`/`even`。
   a. 验收条件：当返回课程时 → `week_type` ∈ {`every`,`odd`,`even`}。
5. **教学周与单双周过滤**：返回课程必须同时满足该周教学周在 `[start_week, end_week]` 内，且按 `week_type` 匹配奇偶（对齐 `testing.md` SCH-02、SCH-03）。
   a. 验收条件：当查询第 8 周（偶）时 → 只返回 `every` 与 `even` 且周次覆盖第 8 周的课程。
6. **节次时间取自配置**：`start_time`/`end_time` 由该学期节次配置推导。
   a. 验收条件：当返回课程时 → `start_time`/`end_time` 与节次配置一致；未配置时返回可理解错误（同 5.2.5）。
7. **学期归属隔离**：不得返回其他学期课程（对齐 `testing.md` SCH-04）。
   a. 验收条件：当指定某学期时 → 仅返回该学期课程。
8. **`week_start` 语义**：`week_start` 必须为某周周一（业务约定）；非法或非周一值的处理见第 7 章。
   a. 验收条件：当传入非 `YYYY-MM-DD` 格式时 → 400（对齐验收标准 4："week_start 非法格式"）。
9. **禁止项**：禁止把 SQLx 实体直接序列化为响应（须 DTO 转换）。

**本轮 API 清单（读取）：**

| 方法 | 路径 | 权限 | 优先级 | 参数 | 成功响应 `data` | 主要错误码 |
|---|---|---|---|---|---|---|
| GET | `/api/v1/semesters/current` | 学生 | P0 | 无 | 当前学期 + 教学周配置（字段待契约确认） | 401；404/200（无学期，待确认）；503 |
| GET | `/api/v1/schedule/today` | 学生 | P0 | `date?=YYYY-MM-DD` | 本人当日课程列表（结构待契约确认） | 400；401；503 |
| GET | `/api/v1/schedule/week` | 学生 | P0 | `week_start?=YYYY-MM-DD`、`semester_id?=UUID` | `semester{id,name}`、`week_start`、`teaching_week`、`courses[]` | 400；401；503 |

**周课表响应示例（对齐 `api.md` §4.4）：**

```json
{
  "success": true,
  "code": "OK",
  "message": "请求成功",
  "data": {
    "semester": { "id": "uuid", "name": "2026-2027 学年第一学期" },
    "week_start": "2026-10-26",
    "teaching_week": 8,
    "courses": [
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
    ]
  },
  "request_id": "..."
}
```

### 5.3.2 交互流程

```plantuml
@startuml
actor "学生" as U
participant "课表查询组件" as APP
participant "认证上下文" as AUTH
participant "PostgreSQL(学期/节次/课程)" as DB

U -> AUTH : Bearer + week_start? + semester_id?
AUTH --> APP : 可信 user_id
APP -> DB : 解析学期（缺省取当前学期）
APP -> APP : 推导 week_start → teaching_week
APP -> DB : 查询 [start_week,end_week] 覆盖该周且 week_type 匹配的本人课程 + 节次配置
alt 成功
    APP --> U : 200 + semester/week_start/teaching_week/courses[]
else 学期未配置节次
    APP --> U : 受控业务错误（可理解）
end
@enduml
```

### 5.3.3 异常场景

1. **未认证** → 401 `UNAUTHORIZED`。
2. **`week_start` 格式非法**
   a. 触发条件：`week_start` 非 `YYYY-MM-DD`。
   b. 系统行为：参数校验失败，不查询数据库。
   c. 用户感知：400 + `VALIDATION_ERROR`（或 `BAD_REQUEST`，须一致）。
3. **`semester_id` 不存在或不可见**
   a. 触发条件：指定的 `semester_id` 无对应学期（或不属于可访问范围）。
   b. 系统行为：按"不存在/不可见"处理，不泄露资源存在性。
   c. 用户感知：404 `NOT_FOUND`（或按第 7 章语义）。
4. **学期未配置节次** → 受控业务错误（非 500、非 panic）。
5. **数据库不可用** → 503 `SERVICE_UNAVAILABLE`。

## 5.4 教学周与单双周推导（领域纯计算）

### 5.4.1 业务规则

1. **教学周推导**：给定查询日期与学期起止，教学周 = 以学期第一周（含 `start_date` 所在周/第一周定义）为第 1 周，按周递增计算所得序号。
   a. 验收条件：当查询学期首周内日期时 → `teaching_week = 1`。
2. **单双周匹配**：`week_type` 为 `every` → 任何周生效；`odd` → 仅奇数教学周生效；`even` → 仅偶数教学周生效；第 1 周视为奇数周。
   a. 验收条件：当 `week_type = odd` 且教学周为奇数时 → 课程出现；为偶数时 → 不出现。
   b. 验收条件：当 `week_type = even` 且教学周为偶数时 → 课程出现；为奇数时 → 不出现。
3. **起止周约束**：教学周必须落在 `[start_week, end_week]` 内，且与 `week_type` 的奇偶约束同时成立。
   a. 验收条件：当教学周超出起止周范围时 → 该课程不出现。
4. **跨月/跨年边界**：教学周与周起始计算必须正确处理跨月、跨年（如 12 月末至次年 1 月初）。
   a. 验收条件：当查询跨年周时 → 教学周与 `week_start` 计算正确，不因年份切换而错位。
5. **`week_start` 缺省推导**：不传 `week_start` 时，系统必须按当前日期计算其所在周的周一。
   a. 验收条件：当缺省时 → `week_start` 为该周周一。
6. **非法 `week_start` 判定**：非 `YYYY-MM-DD` 格式必须被判定为参数错误。
   a. 验收条件：当 `week_start = "2026-13-99"` 或非日期字符串时 → 校验失败。
7. **纯函数约束**：教学周/单双周推导必须是 `domain` 层纯计算，不依赖 HTTP/SQLx，可独立单测（对齐 `development-rules.md` §2.1、§12）。
   a. 验收条件：当编写单元测试时 → 无需数据库即可覆盖上述边界。

### 5.4.2 交互流程

```plantuml
@startuml
participant "课表查询组件" as APP
participant "领域纯计算" as DOM

APP -> DOM : 输入（查询日期 / 学期起止 / 起止周 / week_type）
DOM -> DOM : 推导教学周（跨月/跨年安全）
DOM -> DOM : 判定单双周与起止周是否同时满足
DOM --> APP : 教学周 + 是否生效
@enduml
```

### 5.4.3 异常场景

1. **学期起止非法（数据异常）**
   a. 触发条件：`end_date < start_date` 等异常数据。
   b. 系统行为：不 panic；按可理解错误或空结果处理（策略见第 7 章）。
   c. 用户感知：受控错误或明确空结果。
2. **日期早于学期开始/晚于结束**
   a. 触发条件：查询日期越界。
   b. 系统行为：判定为不属于该学期，返回明确语义。
   c. 用户感知：空结果或 404（按第 7 章）。

## 5.5 课表数据模型与节次配置（迁移 `0003_*.sql`）

### 5.5.1 业务规则

1. **迁移与编号**：本轮新增且仅新增一个迁移文件 `0003_*.sql`（序号由后端负责人分配；命名与 `0001`/`0002` 风格一致），建立三张表。
   a. 验收条件：当在干净库按序执行时 → `0001`→`0003` 全部成功，无错误。
2. **学期表（semesters）**：必须表达学期归属学校、名称、起止日期与教学周配置（对齐 `database.md` §2）。
   a. 验收条件：当插入学期数据时 → 名称、起止日期、教学周配置可读且可判定当前学期。
3. **节次时间配置表**：必须将节次映射到起止本地时间，支持按学期（或学校/校区，粒度见第 7 章）配置；禁止写死时间。
   a. 验收条件：当查询某学期节次时 → 该学期节次的 `start_time`/`end_time` 可读出；未配置时接口可给出可理解错误。
4. **课程安排表（course_schedules）**：必须表达课程归属用户、学期归属、星期（1–7）、起止节次、起止周、`week_type`（`every`/`odd`/`even`）、课程名、教室、教师（快照）（对齐 `database.md` §4）。
   a. 验收条件：当插入课程安排时 → 上述字段可约束并可查询；课程归属为 `student_id`（不归属班级）。
5. **必要约束**：`weekday` 取值 1–7；`week_type` 仅 `every`/`odd`/`even`；节次范围 `start_section ≤ end_section`；周次范围 `start_week ≤ end_week`；起止时间合法。约束以数据库约束与业务校验双重保证。
   a. 验收条件：当插入非法 `weekday`/`week_type`/范围时 → 被拒绝（DB 或业务层）。
6. **查询索引**：必须按本轮查询模式建立必要索引（对齐 `database.md` §7 `course_schedules(student_id, semester_id, weekday)`）；索引实现属设计阶段。
   a. 验收条件：当执行周/今日查询时 → 查询按预期使用索引（设计阶段验证）。
7. **禁止项**：禁止在迁移中写入种子数据（对齐 `database.md` §9）；禁止改写 `0001`/`0002`；禁止创建本轮未使用的空表。

### 5.5.2 交互流程

```plantuml
@startuml
participant "开发者/运维" as OPS
participant "SQLx 迁移机制" as MIG
participant "PostgreSQL(干净库)" as DB

OPS -> DB : 清空并重建干净库（compose down -v / up -d）
OPS -> MIG : 启动迁移（0001 → 0002 → 0003）
MIG -> DB : 依序执行 DDL
DB --> MIG : 成功/失败
MIG --> OPS : 结果（成功或记录失败编号与原因）
@enduml
```

### 5.5.3 异常场景

1. **迁移失败**
   a. 触发条件：DDL 冲突或数据异常。
   b. 系统行为：记录编号与原因，不进入"假装成功"。
   c. 用户感知：迁移日志明确失败原因；不得报告为成功。
2. **约束与业务校验不一致**
   a. 触发条件：仅靠应用层校验、DB 无约束（或反之）。
   b. 系统行为：属设计缺陷，须以数据库约束 + 业务校验双重保证。
   c. 用户感知：验证报告标为不合格项。
3. **误改既有迁移**
   a. 触发条件：对 `0001`/`0002` 的改动。
   b. 系统行为：违反 `database.md` §8，须回退。
   c. 用户感知：代码审查不通过。

## 5.6 分层落地与身份安全（对齐既有 auth 模块）

### 5.6.1 业务规则

1. **四件套同构落地**：课表按 `api` → `application` → `domain` → `infrastructure` 分层，结构对齐既有 auth 模块（`api/auth.rs`、`application/auth.rs`、`domain/auth.rs`（+`ports.rs`）、`infrastructure/auth_repo.rs`）；命名二选一保持一致。
   a. 验收条件：当审查代码时 → 各层职责符合下表，且风格与 auth 模块一致。
2. **依赖方向单向**：`api → application → domain`；`infrastructure` 实现端口；`domain` 不依赖 axum/sqlx（对齐 `architecture.md` §4）。
   a. 验收条件：当审查依赖时 → `domain` 不引用 axum/sqlx。
3. **Handler 薄层**：Handler ≤40 行且不含业务计算；教学周/单双周计算在 `domain`；用例编排在 `application`。
   a. 验收条件：当审查 Handler 时 → 仅做参数解析、DTO 校验、服务调用与包络转换。
4. **DTO 转换**：响应必须经 DTO 转换，禁止直接序列化 SQLx 实体（对齐 `api.md` §13.3）。
   a. 验收条件：当审查响应构造时 → 存在显式 DTO 映射。
5. **身份来自认证上下文**：受保护路由经既有 `auth_guard`；Handler 从 `Extension` 取可信 `user_id`；禁止请求参数/请求体身份。
   a. 验收条件：当审查 Handler 时 → 未读取客户端传入的身份字段。
6. **路由最小改动**：仅在 `router.rs` 的受保护分组新增三个 `.route(...)`；公开路由与中间件顺序不变。
   a. 验收条件：当审查 `router.rs` 时 → 既有 `health`/`auth` 路由与 `route_layer`/层顺序未被改动。
7. **状态最小装配**：`state.rs` 仅新增 `ScheduleService`（及其端口/仓储实现）装配，不改动既有 `auth` 装配语义。
   a. 验收条件：当审查 `state.rs` 时 → 既有 `AppState` 字段语义不变，仅新增课表服务。

### 5.6.2 交互流程

```plantuml
@startuml
actor "学生" as U
participant "api 层(Handler/鉴权)" as API
participant "application 层" as APP
participant "domain 层" as DOM
participant "infrastructure 层" as INF
participant "PostgreSQL" as DB

U -> API : HTTP 请求（Bearer）
API -> API : 参数校验 / 取认证上下文
API -> APP : 调用查询用例（含 user_id）
APP -> DOM : 教学周/单双周推导
APP -> INF : 通过端口查询学期/节次/课程
INF -> DB : 只读查询
DB --> INF : 行数据
INF --> APP : 领域数据
APP --> API : 用例结果（领域 DTO）
API --> U : 统一包络（DTO 转换后）
@enduml
```

### 5.6.3 异常场景

1. **身份上下文缺失**
   a. 触发条件：受保护 Handler 未取到上下文（异常路径）。
   b. 系统行为：视为未认证，拒绝处理。
   c. 用户感知：401 `UNAUTHORIZED`。
2. **端口实现未就绪**
   a. 触发条件：仓储/服务未装配。
   b. 系统行为：编译期或不启动该用例，如实标注未实现。
   c. 用户感知：相关接口明确"待接入"，不返回伪成功。
3. **层间错误传播**
   a. 触发条件：infrastructure 抛出具名错误。
   b. 系统行为：映射为统一 `AppError`（400/401/404/500/503）。
   c. 用户感知：对应状态码 + 业务码。

## 5.7 错误语义与状态码

### 5.7.1 业务规则

1. **统一包络**：成功与错误响应均使用既有统一包络并回显 `request_id`（对齐 `api.md` §1.2/§1.3）。
   a. 验收条件：当调用三个端点时 → 响应含 `success`/`code`/`message`/`request_id`。
2. **状态码映射**：
   - 未认证 → 401 `UNAUTHORIZED`；
   - 参数/格式错误（`date`/`week_start` 非法、`semester_id` 非 UUID、`week_type` 非法值）→ 400 `BAD_REQUEST`/`VALIDATION_ERROR`；
   - 学期/资源不存在或不可见 → 404 `NOT_FOUND`（待第 7 章定稿）；
   - 数据库不可用 → 503 `SERVICE_UNAVAILABLE`；
   - 未配置节次 → 受控业务错误（建议 422 `BUSINESS_RULE_VIOLATION` 或 404，见第 7 章）。
   a. 验收条件：当触发对应场景时 → 返回对应状态码与业务码（对齐 `api.md` §1.4）。
3. **`week_type` 非法值**：仅 `every`/`odd`/`even` 合法；其余值必须被拒绝（若以查询参数传入）。
   a. 验收条件：当 `week_type=monthly`（或其他非法值）时 → 400（对齐验收标准 5）。
4. **错误脱敏**：错误体不得含 SQL、堆栈、连接串或内部路径。
   a. 验收条件：当发生错误时 → 响应与日志不含敏感信息。

### 5.7.2 交互流程

```plantuml
@startuml
actor "调用方" as C
participant "课表查询组件" as APP

C -> APP : 请求
alt 未认证
    APP --> C : 401 UNAUTHORIZED（统一包络 + request_id）
else 参数非法
    APP --> C : 400 VALIDATION_ERROR/BAD_REQUEST
else 资源不存在/不可见
    APP --> C : 404 NOT_FOUND
else 学期未配置节次
    APP --> C : 受控业务错误（可理解）
else 数据库不可用
    APP --> C : 503 SERVICE_UNAVAILABLE
else 通过
    APP --> C : 200 + 统一包络
end
@enduml
```

### 5.7.3 异常场景

1. **错误信息泄露内部细节**
   a. 触发条件：错误消息直接回显内部判断依据或路径。
   b. 系统行为：使用统一、不可区分的对外语义。
   c. 用户感知：状态码 + 可读但不敏感的 `message`。
2. **未配置节次被当作成功**
   a. 触发条件：学期无节次配置。
   b. 系统行为：必须返回可理解错误，不得返回空 `start_time` 冒充成功。
   c. 用户感知：受控业务错误。

---

# 6. 数据约束

> 本章仅记录领域对象的**逻辑约束**（字段业务含义、取值范围、唯一性、必填性、字段间关系）。**物理表结构、字段类型、索引实现与外键实现属设计阶段**，须遵循 `project/docs/database.md` §7/§8；本章不在此定稿 DDL。
> 三张表均**本轮新增**，与本轮查询能力一一对应；`course_schedules` 归属用户，**不归属班级**。

## 6.1 学期（Semester）—— 本轮新增对象

1. **标识（id）**：必须唯一。
2. **所属学校（school_id）**：必填，用于学校/范围归属（对齐 `database.md` §2）。
3. **名称（name）**：必填；用于响应 `semester.name`。
4. **开始日期（start_date）**：必填，格式日期；用于判定当前学期与教学周起点。
5. **结束日期（end_date）**：必填；必须不早于 `start_date`。
6. **教学周配置（teaching_week_config）**：必须可表达教学周总数等配置（对齐 `database.md` §2）；用于"教学周配置"输出。
7. **判定唯一性**：同一学校范围内，任一日期应当能唯一判定所属学期（重叠规则见第 7 章）。

## 6.2 节次时间配置（Section Time Configuration）—— 本轮新增对象

1. **归属（semester_id / school_id / campus_id）**：必须表达节次配置的作用范围；本轮须支持"按学期判定是否已配置"（粒度见第 7 章）。
2. **节次序号（section_no）**：必填；与课程安排的 `start_section`/`end_section` 可对应。
3. **开始时间（start_time）**：必填，本地时间 `HH:mm`；禁止写死在代码/前端。
4. **结束时间（end_time）**：必填，`HH:mm`；必须晚于 `start_time`。
5. **唯一性**：同一归属范围内，节次序号唯一。
6. **用途**：周/今日课表的 `start_time`/`end_time` 均由本对象推导（D06）。

## 6.3 课程安排（Course Schedule）—— 本轮新增对象

1. **标识（id）**：必须唯一；用于响应 `courses[].id`。
2. **归属用户（student_id）**：必填，指向 `users`；学生只能查询本人（`database.md` §3、§4）。
3. **所属学期（semester_id）**：必填，指向学期。
4. **课程名（course_name）**：必填；用于 `courses[].course_name`。
5. **课程代码（course_code）**：可选；承载 `api.md` §4.3 字段（本轮只读，可不作为响应字段）。
6. **教师（teacher）**：可选/必填按契约；用于 `courses[].teacher`。
7. **星期（weekday）**：必填；约定取值 1–7（1=周一）（`database.md` §4）。
8. **起止节次（start_section/end_section）**：必填；`start_section ≤ end_section`。
9. **起止周（start_week/end_week）**：必填；`start_week ≤ end_week`，均 ≥ 1。
10. **单双周（week_type）**：必填；仅 `every`/`odd`/`even`。
11. **教室（classroom）**：用于 `courses[].classroom`（可为空则按契约空值处理）。
12. **备注（note）**：可选。

## 6.4 教学周与单双周（逻辑对象）—— 无独立表

1. **教学周（teaching_week）**：由查询日期与学期起止推导的整数；≥1。
2. **生效判定**：`teaching_week ∈ [start_week, end_week]` 且 `week_type` 与奇偶匹配（见 5.4）。
3. **奇偶基准**：第 1 周为奇数周（`odd` 生效）。

## 6.5 查询请求参数（逻辑约束）

| 参数 | 端点 | 类型 | 必填 | 约束 |
|---|---|---|---|---|
| `date` | `/schedule/today` | string | 否 | `YYYY-MM-DD`；缺省当前日期；非法 → 400 |
| `week_start` | `/schedule/week` | string | 否 | `YYYY-MM-DD`（该周周一）；缺省按当前日期计算；非法 → 400 |
| `semester_id` | `/schedule/week` | UUID | 否 | 缺省当前学期；不存在/不可见 → 404（待定稿） |
| `week_type`（如实现在查询中） | 查询/过滤 | string | 否 | 仅 `every`/`odd`/`even`；非法 → 400 |

> 身份参数（`student_id`/`user_id`）**不在**本表：它们**禁止**作为输入参数（来自认证上下文）。

## 6.6 节次配置与演示数据（约束，非默认交付）

1. **不写种子**：迁移中禁止写入学期/节次/课程种子数据（对齐 `database.md` §9）。
2. **演示数据独立**：真实数据库验证所需的演示学期/节次/课程数据须使用**独立脚本或 fixture**并标注 demo；是否本轮提供见第 7 章。
3. **节次时间真实**：验证用节次时间须为真实可读配置（如 `08:00`/`09:40`），不得由代码常量伪造。

---

# 7. 本轮待确认的决策点与缺失输入

> 下列事项保持"待确认"，**禁止擅自定稿**。缺失时采用"对齐契约 + 安全默认 + 如实标注"策略。

| 编号 | 事项 | 状态 | 对本轮的影响 | 建议默认（待确认） |
|---|---|---|---|---|
| **D06** | 学校/校区节次时间表（可配置节次） | OPEN → **本轮方向：做可配置节次表，不在前端写死** | 决定 `start_time`/`end_time` 来源与"未配置节次"错误 | 按**学期**归属节次配置（支持"某学期未配置"语义）；具体节数与时间值待用户提供 |
| **新增-S1** | 节次配置归属粒度（学期 / 学校 / 校区） | **缺失输入** | 决定表结构与"未配置"判定 | 建议按学期归属；至少保证可用"学期未配置节次"给出可理解错误 |
| **新增-S2** | 当前学期判定规则（重叠/边界如何处理） | **缺失输入** | 决定 `/semesters/current` 与缺省学期 | 建议：日期落在 `[start_date,end_date]`；重叠取最近开始或报歧义；边界含端点 |
| **新增-S3** | `week_type` 非法值的校验位置（查询参数是否暴露） | OPEN | 决定 400 触发点 | 若 `week_type` 可作为查询过滤参数，则非法值 → 400；否则以 DB 约束 + 测试断言覆盖 |
| **新增-S4** | `GET /semesters/current` 响应字段 | **契约缺失**（`api.md` §4.1 无示例） | 决定该端点输出 | 按"当前学期 `{id,name}` + 教学周配置（当前教学周/总周数/学期起止）"最小实现，须与前端/契约对齐后再定稿 |
| **新增-S5** | `GET /schedule/today` 响应结构 | **契约缺失**（`api.md` §4.2 无示例） | 决定今日课表输出 | 建议复用周课表结构（含 `semester`/`teaching_week`/`courses[]`），日期语义明确 |
| **新增-S6** | 是否允许查询历史/未来日期（`today` 的 `date`） | OPEN（`api.md` §4.2 明确"由产品规则决定"） | 决定 `date` 越界语义 | 建议本轮允许（只读本人），越界返回空列表或 404（须一致） |
| **新增-S7** | `week_start` 是否强制为周一 | **缺失输入** | 决定非周一输入语义 | 建议：非周一取值时按该周周一归一或返回 400（须一致，验收标准 4 仅要求非法格式 400） |
| **新增-S8** | "未配置节次"的错误码（422 vs 404 vs 400） | **缺失输入** | 决定异常语义 | 建议 422 `BUSINESS_RULE_VIOLATION`（业务规则无法满足，对齐 `api.md` §1.4） |
| **新增-S9** | 无当前学期时的语义（404 vs 200 空语义） | **缺失输入** | 决定 `/semesters/current` 与缺省学期行为 | 建议 404 `NOT_FOUND`（无资源），或 200 + `data:null`，须与前端一致 |
| **新增-S10** | 是否本轮提供演示学期/节次/课程数据（fixture） | **缺失输入** | 影响真实数据库端到端验证 | 建议提供独立 demo fixture（标注 demo、真实节次时间），供 `#[ignore]` 用例实测 |
| **新增-S11** | 学校时区来源与日期计算时区 | 依赖 `schools.timezone`（默认 `Asia/Shanghai`） | 决定"今日/本周"按哪个时区计算 | 建议按学校时区（缺省 `Asia/Shanghai`）计算本地日期 |
| **新增-S12** | 课表模块命名（`schedule` vs `course`） | **缺失输入**（任务要求二选一并保持一致） | 决定文件名/模块名/DTO 名 | 建议 `schedule`（与端点路径一致） |
| **D05** | 课表数据来源（手动 vs 导入） | OPEN | 本轮不涉及导入；影响后续演示数据来源 | 保持 OPEN；本轮仅"查询"，数据由 fixture/后续写接口提供 |
| **D03** | 单校/双校数据范围 | OPEN | 影响学期/课程学校归属与隔离测试 | 默认严格隔离；若提供 fixture 覆盖多学校以验证隔离 |
| **0003 编号** | migration 序号与文件名 | 需求为 `0003_*.sql`（**编号由后端负责人分配**） | 决定新增迁移命名 | `0003_*.sql`（描述性后缀，如 `0003_schedule_entities.sql`） |

**缺失输入清单（需用户提供）：** ①节次配置归属粒度与具体节次时间值；②当前学期判定与重叠规则；③三个端点中契约未示例端点的响应字段（`semesters/current`、`schedule/today`）；④历史日期查询策略；⑤"未配置节次"与"无当前学期"的错误码取舍；⑥是否提供演示 fixture；⑦课表模块命名。

**契约偏差提请（单独评审，本轮不改文档）：** `api.md` §4.1 对 `GET /semesters/current`、§4.2 对 `GET /schedule/today` **未给出响应字段示例**；实现需据此确定字段。本轮**不修改** `project/docs/api.md`；若最终字段与契约存在补充关系，须**先提请更新契约并评审**。

---

# 8. 本轮实施顺序与阶段验收判据

> 下列顺序为**交付顺序与验收判据**（需求层面可验证目标），具体任务分解由 design/tasks 阶段产出。

| 阶段 | 目标 | 主要产出 | 验收判据（可执行） | 风险点 |
|---|---|---|---|---|
| S1 | 分支与工作区 | 从 `develop` 切 `feature/schedule-query` | `git status` 干净；`develop` 存在（**不存在则停下来报告**，不得自行决定基线分支） | `develop` 缺失 |
| S2 | 课表数据迁移（BE08） | `migrations/0003_*.sql`（三张表 + 约束 + 必要索引） | 干净库按序执行 `0001`→`0003` 成功；约束/索引符合 §6；**无种子数据** | 误改既有迁移；约束缺失 |
| S3 | 领域纯计算（BE17） | `domain/schedule.rs`（或 `course.rs`）：教学周/单双周/日期推导 | 单测覆盖第 1 周、奇数周、偶数周、跨月/跨年、`week_start` 非法（对齐验收标准 4） | 跨年边界错位 |
| S4 | 仓储与端口（BE17） | `infrastructure/schedule_repo.rs` + 端口定义 | SQL 全参数绑定；只读；错误映射符合既有 `RepoError` | SQL 非参数绑定 |
| S5 | 应用服务（BE17） | `application/schedule.rs` | 用例编排；DTO 转换；未配置节次/无学期错误语义 | 业务逻辑下沉到 Handler |
| S6 | API 与路由（BE18） | `api/schedule.rs` + `router.rs`（受保护分组注册三个路由） | Handler ≤40 行且无业务计算；路径/参数/响应与 `api.md` §4 一致；既有路由与中间件顺序不变 | 误改公开路由/中间件顺序 |
| S7 | 状态装配 | `state.rs`（仅新增 `ScheduleService`） | 既有 `auth` 装配语义不变 | 过度改动 `state.rs` |
| S8 | API 测试 | `tests/schedule_api.rs` | 成功（无库降级 `test_state` 死端口模式）、未登录 401、参数错误 400、`week_type` 非法值 400（对齐验收标准 5） | 伪报通过 |
| S9 | 真实数据库验证 | `#[ignore]` 用例 + 干净库迁移验证 | 对运行中的 `campuslife-db` 实执行一次并记录结果；`compose down -v` 后 `up -d`，`0001`→`0003` 成功、`/api/v1/health` 200、无回归 | 仅声称"应该能过"（**严禁**） |
| S10 | 质量门槛与交付汇报 | fmt/check/test 通过；文件清单/命令输出/契约逐条对照/diff 自检 | `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked` 全通过；`git diff --stat` 无越界改动 | 越界改动 |

**通用回滚原则：** 迁移 `0003` 与课表代码相互独立于既有 auth/health 能力；不得以改动既有路由/中间件/迁移换取"整合整齐"。**只能前进的关键点**：一旦 `0003` 在共享环境执行，不得改写（修正须新迁移）。

## 8.1 已知风险与应对

| 风险 | 影响 | 应对 |
|---|---|---|
| `develop` 分支不存在 | 无法确定基线分支 | **停下来报告**，不自行选择基线 |
| 契约字段缺失（`semesters/current`、`today`） | 前后端字段不一致 | 按 §5 最小实现并列入第 7 章；改动契约前先评审 |
| 节次配置粒度未定（D06/新增-S1） | 表结构与"未配置"判定 | 建议按学期归属；未配置 → 可理解错误（不 panic） |
| 跨月/跨年教学周计算 | 周次错位 | 领域纯函数单测覆盖边界 |
| 越权/伪造身份 | 数据泄露 | 身份仅来自认证上下文；覆盖 SCH-08 |
| 迁移误改既有文件 | 干净库迁移失败 | 仅新增 `0003`；干净库按序验证 |
| 伪报真实数据库结果 | 验收失真 | 如实记录；未执行标"阻塞/未执行" |

---

# 9. 测试与验证策略

> 对齐 `testing.md` §1：**未执行、被环境阻塞或仅降级（无库）的验证须分别标注，不得报告为真实通过。**

## 9.1 编译与格式门槛（Rust，对齐 `development-rules.md` §14、`task-board.md` §8.4）

1. `cargo fmt --all --check` 应当通过。
2. `cargo check --locked` 应当通过。
3. `cargo test --locked` 应当通过。

## 9.2 单元测试（领域纯计算，无数据库）

1. **教学周推导**：第 1 周 → `teaching_week = 1`；学期中间周 → 正确序号。
2. **单双周**：`odd` 在奇数周生效、偶数周不生效；`even` 反之；`every` 恒生效；第 1 周视为奇数周。
3. **跨月/跨年边界**：12 月末至次年 1 月初的周计算正确（对齐验收标准 4）。
4. **`week_start` 非法格式**：非 `YYYY-MM-DD` → 判定为参数错误（对齐验收标准 4）。
5. **起止周约束**：教学周超出 `[start_week, end_week]` → 不生效。

## 9.3 无库降级 API 测试（照 `tests/auth_api.rs` 的 `test_state` 死端口模式）

1. **成功路径**：在可用（mock/降级）条件下验证成功包络与字段（无数据库时按既有模式覆盖可验证部分）。
2. **未登录 401**：三个端点无令牌 → 401 `UNAUTHORIZED`（对齐验收标准 5）。
3. **参数错误 400**：`date`/`week_start` 非法格式、`semester_id` 非 UUID → 400（对齐验收标准 5）。
4. **`week_type` 非法值 400**：`week_type` 非 `every`/`odd`/`even` → 400（对齐验收标准 5）。
5. **数据库不可用**：返回受控 503，不 panic。

## 9.4 真实数据库验证项（`#[ignore]`，须对运行中 `campuslife-db` 实执行）

> 下列项以 `#[ignore = "...requires real PostgreSQL..."]` 标注（原因注明 requires real PostgreSQL），交付前**必须**对着正在运行的 `campuslife-db` 容器**实际执行一次**（`DATABASE_URL` 经环境变量传入），并把真实执行结果写进汇报（**不得只声称"应该能过"**）。

1. **SCH-01** 查询本人今日课程 → 仅返回本人且当日有效课程。
2. **SCH-02** 查询本人周课表 → 周次与星期正确。
3. **SCH-03** 单周/双周课程 → 只在对应教学周出现。
4. **SCH-04** 学期边界 → 不返回其他学期课程。
5. **SCH-08** 查询他人课表 → 越权失败（身份来自认证上下文，伪造参数无效）。
6. **未配置节次** → 返回可理解错误，不 panic（对齐验收标准 3）。
7. **字段级契约** → 响应含 `semester`/`week_start`/`teaching_week`/`courses[]`；`courses[]` 含 `id/course_name/weekday/start_section/end_section/start_time/end_time/classroom/teacher/week_type`；`week_type` 仅 `every/odd/even`（对齐验收标准 2）。

## 9.5 干净库迁移验证

1. `docker compose -f deploy/compose.yaml down -v` 后重新 `up -d`；
   a. 验收条件：当重建干净库时 → 容器健康。
2. `0001`→`0003` 依序执行成功；
   a. 验收条件：当执行迁移时 → 全部成功，无错误。
3. `GET /api/v1/health` 探活 200，既有功能无回归（对齐验收标准 7）。

## 9.6 验收判据（本轮可交付的最低标准）

1. 迁移 `0003_*.sql`、课表四件套、`router.rs`/`state.rs` 最小改动、`tests/schedule_api.rs` **均已产出**。
2. `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked` 全部通过（对齐验收标准 1）。
3. 三个端点行为与 `api.md` §4 逐字段一致（对齐验收标准 2；缺失示例字段列入第 7 章）。
4. 节次时间来自数据库配置；未配置学期返回可理解错误且不 panic（对齐验收标准 3）。
5. 领域纯计算单测覆盖规定边界（对齐验收标准 4）。
6. API 测试覆盖成功（无库降级）/401/400/非法 `week_type`（对齐验收标准 5）。
7. `#[ignore]` 真实数据库用例对运行中 `campuslife-db` 实执行一次并记录真实结果（对齐验收标准 6）。
8. 干净库迁移验证通过、health 200、无回归（对齐验收标准 7）。
9. 代码规模守则：Handler ≤40 行且不含业务计算；普通文件 ≤400 行；SQL 全参数绑定；注释解释"为什么"（对齐验收标准 8）。

## 9.7 验收声明规则

1. 区分"单元测试通过""无库降级 API 测试通过""真实数据库验证通过""干净库迁移验证通过"四类结论，分别标注。
2. 未执行或被阻塞项不得使用"已验证/已通过"等表述。
3. 本轮不产生任何超出 B4-S1 范围（建表 + 三个只读端点）的"业务功能已完成"声明。

---

# 10. 补充说明与变更记录

> 本规格以 `project/docs/` 现有文档为契约基线；若实现与契约不一致，须**先更新契约并评审**，再调整实现（对齐 `development-rules.md` §13）。本轮仅产出需求规格 `spec.md`，**不产出** design.md/tasks.md，**不修改** `project/` 下任何代码或 `project/docs/` 契约文档。

| 版本 | 日期 | 说明 |
|---|---|---|
| V1.0 | 2026-10-31 | 建立"课表业务第一批（学期/课表查询）"需求规格（B4-S1，对应 BE08 + BE17 + BE18）：界定本轮范围（`0003` 三张表 + 三个只读端点 + 领域纯计算 + 分层落地）与不做清单（课程 CRUD/导入/管理端学期写接口/首页聚合/前端）；定义三张表与节次配置（D06）的逻辑约束、三个端点的字段级契约（严格对齐 `api.md` §4）、教学周/单双周推导规则、分层与身份安全、错误语义与状态码、测试策略（单元 + 无库降级 + `#[ignore]` 真实数据库 + 干净库迁移）、实施顺序与验收判据，以及待确认决策点与缺失输入（含 `api.md` §4 对 `semesters/current`、`today` 缺少响应示例的契约提请） |