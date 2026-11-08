# CampusLife 课表查询（schedule_query）编码任务规划

> **特性标识：** schedule_query
> **任务编号：** B4-S1（对应 `project/docs/task-board.md` 的 BE08 + BE17 + BE18）
> **文档类型：** 编码任务清单（Tasks，"按依赖顺序的可执行工作项"，不含实现代码）
> **需求基线：** `.codeartsdoer/specs/schedule_query/spec.md`（V1.0）
> **设计基线：** `.codeartsdoer/specs/schedule_query/design.md`
> **契约基线：** `project/docs/api.md`（§4.1/§4.2/§4.4）、`database.md`（§2/§3/§4/§7/§8/§9）、`architecture.md`（§4/§5.3/§7）、`development-rules.md`（§2.1/§3/§5/§6/§8/§9/§10/§12/§14）、`testing.md`（§1/§3.2/§6/§7）
> **本轮结论：** 新增迁移 `0003_*.sql`（学期 / 节次时间配置 / 课程安排三张表，无种子数据），按既有四层分层实现三个只读端点（`GET /api/v1/semesters/current`、`GET /api/v1/schedule/today`、`GET /api/v1/schedule/week`）与领域纯计算（教学周 / 单双周 / 节次时间推导）；用户身份一律取自认证上下文，节次时间一律取自数据库配置。

---

## 0. 仓库现状复核结论（编码前事实基线，2026-10-31 实测）

| 项 | 实测现状 | 对本规划的影响 |
|---|---|---|
| Git 分支 | 当前 `main`；**不存在 `develop`**（仅 `main`/`origin/main`/`origin/feature/wsy-front`）；工作区干净 | **S1 为编码前置阻塞项**：任务书要求"从 `develop` 切 `feature/schedule-query`"，须由用户裁定基线分支 |
| 迁移 | `migrations/` 仅 `0001_core_entities.sql`、`0002_auth_sessions.sql`；**无 `0003`** | 三张表均为新增；`0001`/`0002` 禁止改写 |
| 分层底座 | `src/{api,application,domain,infrastructure}` + auth 四件套齐备；`router.rs` 有 `protected` 分组 + `route_layer(auth_guard)`；`state.rs` 为 `AppState{config,db,auth}` | 课表按同构分层落地；仅追加，不重构底座 |
| 错误模型 | `ErrorCode::BusinessRuleViolation` 已定义，但 **`AppError` 无 422 变体** | 若"未配置节次"定稿为 422，需在 `error.rs` 新增 `AppError::BusinessRuleViolation` 并补齐 `status_code`/`error_code`/`message`/`details` 四处穷尽分支（否则复用既有 `NotFound`/`Validation` 语义） |
| 依赖 | `axum 0.8.9`、`sqlx 0.9`（**禁用 `sqlx::query!` 编译期宏**）、`chrono`、`uuid`、`serde`、`async-trait`、`tracing` 等；edition 2024 | 日期/周次计算由既有 `chrono` 承担，**本轮不新增任何 crate** |
| 测试范式 | `tests/auth_api.rs`：`test_state()` 死端口（`127.0.0.1:59999`）无库降级 + `spawn_server()`（`127.0.0.1:0` + `reqwest`）；真实库用例标 `#[ignore]` | `tests/schedule_api.rs` 照此复刻 |
| 运行容器 | `campuslife-db`（pgvector/pg16，宿主 5432，healthy）、`campuslife-backend:0.1.0`（8080，healthy）、`campuslife-frontend:0.1.0`（80）**均运行中** | "干净库 0001→0003 迁移验证"与"`#[ignore]` 真实库用例实测"**已具备执行条件**（不再是阻塞） |

**关键事实：** 三个只读端点所需的横切底座（统一包络 / 错误码 / 请求追踪 / 路由与鉴权 / 状态装配 / 连接池与迁移 / 仓储与端口模式 / 测试范式）**已全部就绪**，本轮无需重构底座，主要是 `0003` 迁移 + 课表四件套 + 三路由注册 + `state.rs` 最小装配 + 课表测试。

---

## 任务依赖图

```text
S1 分支基线确认（前置阻塞，用户裁定）
      ↓
S2 课表数据迁移 0003（三张表 + 约束 + 索引）
      ↓
S3 领域实体与纯计算 + 端口定义（domain/schedule.rs、domain/ports.rs）
      ↓
S4 仓储实现（infrastructure/schedule_repo.rs）
      ↓
S5 应用服务（application/schedule.rs）────────────┐
      ↓                                          │
S6 API 层与路由注册（api/schedule.rs、router.rs） │
      ↓                                          │
S7 状态装配（state.rs，仅新增 ScheduleService）   │
      ↓                                          │
S8 API 集成测试（tests/schedule_api.rs）─────────┘
      ↓
S9 真实数据库与干净库迁移验证（需 campuslife-db）
      ↓
S10 质量门槛与交付汇报
```

---

## S1. 分支与工作区基线确认（编码前置阻塞，须用户裁定）

**目标：** 在**用户确认的**基线分支上切出 `feature/schedule-query`，确保工作区干净、不误用未确认的基分支。

**涉及文件：** 无（仅 Git 操作；不改动任何源码）。

**依赖：** 无（编码前置项）。

**说明：** 任务书要求"从 `develop` 切 `feature/schedule-query`，若 `develop` 不存在则停下来报告，不要自行决定基分支"。实测仓库**不存在 `develop`**（仅 `main`/`origin/main`/`origin/feature/wsy-front`），故此项**必须由用户/负责人裁定基线**，代理**不得自行假定基分支**。

### S1.1 向用户报告 `develop` 缺失并请求裁定

- [ ] 报告实测分支现状（`main`、`origin/main`、`origin/feature/wsy-front`，无 `develop`）
- [ ] 请用户裁定基线分支之一：①先创建 `develop` 再切出；②直接以 `main` 为基线切出；③以其他指定分支为基线
- [ ] 在获得明确答复前，**不进入 S2 及之后任何编码任务**

### S1.2 按裁定结果建立特性分支

- [ ] 依据用户裁定结果执行分支创建与切换（如 `git switch -c feature/schedule-query <基线>`）
- [ ] 确认 `git status` 干净、当前分支为 `feature/schedule-query`

**验收标准：** 用户已明确指定基线分支；`git status` 干净；`git branch --show-current` 返回 `feature/schedule-query`。

**验证命令（可执行）：**

```bash
git branch -a
git status --short          # 期望：无输出（干净）
git branch --show-current   # 期望：feature/schedule-query
```

> **阻塞声明：** 若用户未裁定基线，S1 保持"阻塞/未执行"，**不得**凭代理自行选择基线继续。

---

## S2. 课表数据迁移 `0003_*.sql`（BE08）

**目标：** 新增且仅新增一个迁移文件，建立学期、节次时间配置、课程安排三张表（含约束与查询索引），**不含种子数据**，不改写既有迁移。

**涉及文件：** `project/backend/migrations/0003_schedule_entities.sql`（名称沿用 `0001`/`0002` 风格的描述性后缀）。

**依赖：** S1。

**命名约定约束：** 课表业务模块命名在 `schedule` 与 `course` 间二选一并**全仓一致**（迁移文件名、模块名、DTO 名、端口名同步）——此为**待确认项 S12**，默认建议 `schedule`（与端点路径一致）。选定前不得混用。

### S2.1 创建 `semesters`（学期）表

- [ ] 建表 `semesters(id uuid PK default gen_random_uuid(), school_id uuid NOT NULL FK→schools(id) ON DELETE CASCADE, name text NOT NULL, start_date date NOT NULL, end_date date NOT NULL, teaching_week_config jsonb NOT NULL default '{}', created_at/updated_at timestamptz NOT NULL default now())`
- [ ] 添加约束 `CHECK (end_date >= start_date)`
- [ ] 建索引 `idx_semesters_school_id(school_id)`（判定当前学期用 `(school_id, start_date, end_date)`）

### S2.2 创建 `section_times`（节次时间配置）表

- [ ] 建表 `section_times(id uuid PK default gen_random_uuid(), semester_id uuid NOT NULL FK→semesters(id) ON DELETE CASCADE, section_no integer NOT NULL CHECK (section_no >= 1), start_time time NOT NULL, end_time time NOT NULL CHECK (end_time > start_time), created_at/updated_at timestamptz NOT NULL default now())`
- [ ] 添加唯一约束 `UNIQUE (semester_id, section_no)`
- [ ] 建索引 `idx_section_times_semester_id(semester_id)`
- [ ] 备注：归属粒度按**学期**（`semester_id`）为**待确认项 S1**；若最终确认按学校/校区，则改归属字段并同步唯一约束与查询

### S2.3 创建 `course_schedules`（课程安排，归属用户）表

- [ ] 建表 `course_schedules(id uuid PK default gen_random_uuid(), student_id uuid NOT NULL FK→users(id) ON DELETE CASCADE, semester_id uuid NOT NULL FK→semesters(id) ON DELETE CASCADE, course_name text NOT NULL, course_code text NULL, teacher text NULL, weekday smallint NOT NULL CHECK (weekday BETWEEN 1 AND 7), start_section integer NOT NULL CHECK (start_section >= 1), end_section integer NOT NULL CHECK (end_section >= start_section), start_week integer NOT NULL CHECK (start_week >= 1), end_week integer NOT NULL CHECK (end_week >= start_week), week_type text NOT NULL CHECK (week_type IN ('every','odd','even')), classroom text NULL, note text NULL, created_at/updated_at timestamptz NOT NULL default now())`
- [ ] 明确"课程归属 `student_id`（**不归属班级**）"
- [ ] 建查询索引 `idx_course_schedules_student_semester_weekday(student_id, semester_id, weekday)`（对齐 `database.md` §7，支撑今日/周课表查询路径）

### S2.4 迁移规范自检

- [ ] 全部使用 `CREATE TABLE IF NOT EXISTS` / `CREATE INDEX IF NOT EXISTS`
- [ ] 建表顺序 `semesters` → `section_times` → `course_schedules`（后表外键引用前表）
- [ ] **不写入任何 `INSERT`**（无种子数据）；不创建本轮未使用的空表
- [ ] **不改写** `0001`/`0002`

**验收标准：** 干净库按序执行 `0001`→`0002`→`0003` 成功；三张表、约束（`weekday` 1–7、`week_type` 三值、`start_section ≤ end_section`、`start_week ≤ end_week`、`end_time > start_time`、`end_date ≥ start_date`）与索引存在；迁移文件不含任何种子数据；`git diff --stat` 显示仅新增 `0003_*.sql`。

**验证命令（可执行，静态检查 + 迁移执行归 S9）：**

```bash
# 工作目录：project/backend
ls migrations/                      # 期望：0001、0002、0003 三个文件
grep -niE "insert|seed" migrations/0003_schedule_entities.sql   # 期望：无匹配（无种子）
# 干净库迁移执行见 S9；此处仅做文件级静态自检
```

---

## S3. 领域实体与纯计算 + 端口定义（BE17）

**目标：** 在 `domain` 层实现课表实体、受控值对象与全部纯函数（教学周 / 单双周 / 节次时间 / 日期解析），并定义三个仓储端口 trait；`domain` **不依赖** axum/sqlx/reqwest。

**涉及文件：**
- 新增 `project/backend/src/domain/schedule.rs`（或 `course.rs`，与 S2 命名一致）
- 修改 `project/backend/src/domain/ports.rs`（追加三个 trait）
- 修改 `project/backend/src/domain/mod.rs`（追加一行模块声明）

**依赖：** S2（表结构决定字段）。

### S3.1 定义领域实体与受控值对象

- [ ] 定义 `Semester { id, school_id, name, start_date, end_date, teaching_week_config }`（承载起止日期与教学周配置）
- [ ] 定义 `SectionTime { section_no, start_time, end_time }`（节次 → `HH:mm`）
- [ ] 定义 `CourseSchedule { id, student_id, semester_id, course_name, teacher, weekday, start_section, end_section, start_week, end_week, week_type, classroom }`（快照字段）
- [ ] 定义 `WeekType` 受控枚举（`Every`/`Odd`/`Even`）+ `from_str`（仅接受 `every`/`odd`/`even`，非法值返回错误）；实现 `as_str` 用于 DTO 序列化

### S3.2 定义领域具名错误 `ScheduleError`

- [ ] 定义 `ScheduleError`（`InvalidDate` / `NoCurrentSemester` / `SectionTimeNotConfigured` / `InvalidSemesterRange`），供 `application` 映射为 `AppError`
- [ ] 禁止以 `todo!()`/`unimplemented!()`/`panic!()` 作为占位

### S3.3 实现纯函数（签名见 design §2.2.2）

- [ ] `parse_iso_date(raw: &str) -> Result<NaiveDate, ScheduleError>`：仅接受 `YYYY-MM-DD`，`"2026-13-99"`、非日期串 → `InvalidDate`
- [ ] `week_start_of(date: NaiveDate) -> NaiveDate`：返回该日期所在周**周一**；使用 `chrono` 日期算术，跨月/跨年安全
- [ ] `teaching_week_of(semester: &Semester, date: NaiveDate) -> Result<u32, ScheduleError>`：以`week_start_of(start_date)` 为第 1 周起点，`teaching_week = ((date - first_week_monday).num_days() / 7) + 1`；`end_date < start_date` → `InvalidSemesterRange`（不 panic）
- [ ] `matches_week_type(week_type: WeekType, teaching_week: u32) -> bool`：`every` 恒真；`odd` 奇数周；`even` 偶数周；**第 1 周视为奇数周**
- [ ] `is_active_in_week(schedule: &CourseSchedule, teaching_week: u32) -> bool`：`teaching_week ∈ [start_week, end_week]` **且** `matches_week_type` **同时**成立
- [ ] `resolve_section_time(times: &[SectionTime], start_section: u32, end_section: u32) -> Result<(SectionTimeValue, SectionTimeValue), ScheduleError>`：取 `section_no == start_section` 的 `start_time` 与 `section_no == end_section` 的 `end_time`；任一未配置 → `SectionTimeNotConfigured`（**不 panic、不返回空时间**）

### S3.4 追加三个仓储端口 trait（`domain/ports.rs`）

- [ ] `SemesterRepo`：`find_current_on(date) -> RepoResult<Option<Semester>>`、`find_by_id(semester_id) -> RepoResult<Option<Semester>>`
- [ ] `SectionTimeRepo`：`list_by_semester(semester_id) -> RepoResult<Vec<SectionTime>>`
- [ ] `CourseScheduleRepo`：`list_by_student_semester(student_id, semester_id, weekdays: &[u8]) -> RepoResult<Vec<CourseSchedule>>`
- [ ] 复用既有 `RepoError`/`RepoResult`（不新增错误类型）
- [ ] `domain/mod.rs` 追加 `pub mod schedule;`（与 S2 命名一致）

### S3.5 领域纯函数单元测试（无数据库、无沙箱依赖）

- [ ] `teaching_week_of`：学期首周内日期 → `teaching_week == 1`；学期中间周（含第 8 周）序号正确
- [ ] `teaching_week_of` / `week_start_of`：跨月（月末→月初）、跨年（12 月末→次年 1 月初）周次与 `week_start` 不错位
- [ ] `matches_week_type`：`odd`@奇周 / `odd`@偶周 / `even`@偶周 / `even`@奇周 / `every`；第 1 周为奇数周
- [ ] `is_active_in_week`：教学周超出 `[start_week, end_week]` → 不生效
- [ ] `parse_iso_date`：`"2026-13-99"`、非日期串 → 返回错误
- [ ] `resolve_section_time`：节次缺失 → `SectionTimeNotConfigured`，不 panic
- [ ] `WeekType::from_str`：`weekly`/`monthly` 等 → 错误/`None`

**验收标准：** `domain` 不出现 `axum`/`sqlx`/`reqwest` 依赖；全部纯函数可独立单测；单测覆盖第 1 周 / 奇偶周 / 跨月跨年 / 非法 `week_start` / 起止周越界 / 未配置节次。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo test --locked domain::schedule    # 领域纯函数单测（无库）
grep -rnE "axum|sqlx|reqwest" src/domain/schedule.rs   # 期望：无匹配（domain 无外部框架依赖）
```

---

## S4. 仓储实现 `infrastructure/schedule_repo.rs`（BE17）

**目标：** 用 SQLx **运行时 API** 实现三个端口 trait；复用既有 `pool_or_unavailable`/`map_db_error` 语义；`db=None` 时返回 `Unavailable`（不 panic）；SQL **全参数绑定**（禁用 `sqlx::query!` 编译期宏）。

**涉及文件：**
- 新增 `project/backend/src/infrastructure/schedule_repo.rs`
- 修改 `project/backend/src/infrastructure/mod.rs`（追加一行模块声明）

**依赖：** S3（端口 trait 已定义）。

### S4.1 实现 `SqlxSemesterRepo`

- [ ] `find_current_on(date)`：按 `date ∈ [start_date, end_date]` 查学期（含端点）；运行时 `sqlx::query_as::<_, (..)>` + `bind`
- [ ] `find_by_id(semester_id)`：按 id 取学期；不存在返回 `None`（**不泄露资源存在性**）

### S4.2 实现 `SqlxSectionTimeRepo`

- [ ] `list_by_semester(semester_id)`：一次查询取该学期全部节次配置（`section_no`、`start_time`、`end_time`）

### S4.3 实现 `SqlxCourseScheduleRepo`

- [ ] `list_by_student_semester(student_id, semester_id, weekdays)`：按 `(student_id, semester_id)` + `weekday = ANY($3)` 参数绑定查询（一次取数支撑周/今日课表）
- [ ] 行→实体映射中 `week_type` 文本经 `WeekType::from_str` 解析（DB CHECK 已保证取值合法）

### S4.4 降级与安全自检

- [ ] 三个仓储均以 `pool_or_unavailable(&self.pool)?` 开头（`db=None` → `Unavailable`）
- [ ] 全部 SQL 使用 `.bind(...)` 参数绑定，**无字符串拼接**
- [ ] **禁用** `sqlx::query!`/`query_as!` 编译期宏（对齐 `auth_repo.rs` 范式）

**验收标准：** `cargo check --locked` 通过；仓储仅只读查询；`db=None` 时返回 `Unavailable`（映射 503）；SQL 全参数绑定。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
grep -nE "query!|query_as!|format!\(\"SELECT|format!\(\"INSERT" src/infrastructure/schedule_repo.rs  # 期望：无匹配
```

---

## S5. 应用服务 `application/schedule.rs`（BE17）

**目标：** 编排三个用例（`current_semester` / `today_schedule` / `week_schedule`），统一错误语义（`RepoError`→`AppError`），只返回领域视图（**不返回 SQLx 实体**），所有取数按 `user_id` 过滤（数据隔离）。

**涉及文件：**
- 新增 `project/backend/src/application/schedule.rs`
- 修改 `project/backend/src/application/mod.rs`（追加一行模块声明）

**依赖：** S4（仓储实现就绪）。

### S5.1 定义 `ScheduleService` 与领域视图

- [ ] 定义 `ScheduleService`（持 `Arc<dyn SemesterRepo>`/`Arc<dyn SectionTimeRepo>`/`Arc<dyn CourseScheduleRepo>`；`Clone`/`Send`/`Sync`）
- [ ] 定义领域视图 `CurrentSemesterView` / `TodayView` / `WeekView`（供 `api` 层 DTO 转换；**不暴露 SQLx 实体**）

### S5.2 实现用例 `current_semester(user_id, now_local)`

- [ ] 判定当前学期（按 `now_local` 落在 `[start_date, end_date]`）
- [ ] 命中 → 返回 `{ semester{id,name}, teaching_week_config }`；无命中 → `NoCurrentSemester`（映射见 S8 / 待确认 S9）

### S5.3 实现用例 `today_schedule(user_id, date: Option<NaiveDate>, now_local)`

- [ ] 判定当前学期 → `teaching_week_of` → 取本人当日课程 → `is_active_in_week` 过筛 → `resolve_section_time` 推导 `start_time`/`end_time`
- [ ] 身份隔离：课程查询恒以 `student_id = user_id` 过滤

### S5.4 实现用例 `week_schedule(user_id, week_start: Option<NaiveDate>, semester_id: Option<Uuid>, now_local)`

- [ ] 解析学期（指定 `semester_id` 取该学期；缺省取当前学期）
- [ ] 推导 `week_start`（缺省按当前日期所在周周一）与 `teaching_week`
- [ ] 取本人该学期课程 → `is_active_in_week` 过筛 → `resolve_section_time` 推导每节时间
- [ ] 组装 `semester{id,name}` / `week_start` / `teaching_week` / `courses[]`

### S5.5 统一错误映射（复用 `map_repo_error` 策略）

- [ ] `RepoError::Unavailable` → `AppError::service_unavailable`（503）
- [ ] `RepoError::Database(detail)` → 记录 `tracing::error!` + `AppError::internal`（500），**不泄露 SQL/连接串**
- [ ] `ScheduleError::SectionTimeNotConfigured` → 可理解业务错误（**不 panic、不返回空时间**；码取舍见 S8 / 待确认 S8）
- [ ] `ScheduleError::NoCurrentSemester` → 404/200 空语义（待确认 S9）

**验收标准：** 业务逻辑（教学周/单双周/时间推导）**不在 Handler**，全部在 `application`/`domain`；无当前学期、未配置节次返回受控错误；`db=None` 时返回 503 而非 panic。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
```

---

## S6. API 层与路由注册 `api/schedule.rs` + `router.rs`（BE18）

**目标：** 实现三个薄 Handler（≤40 行且不含业务计算）、请求/响应 DTO（与 `api.md` §4 逐字段对齐），并在 `protected` 分组注册三个路由（不改动公开路由与中间件顺序）。

**涉及文件：**
- 新增 `project/backend/src/api/schedule.rs`
- 修改 `project/backend/src/api/router.rs`（**仅**追加三条 `.route(...)`）
- 修改 `project/backend/src/api/mod.rs`（追加一行模块声明）

**依赖：** S5（应用服务就绪）。

### S6.1 定义请求 DTO

- [ ] `TodayQuery { date: Option<String> }`、`WeekQuery { week_start: Option<String>, semester_id: Option<Uuid> }`（`serde` 反序列化；`semester_id` 靠 `Uuid` 类型天然校验）
- [ ] 可选 `week_type` 过滤参数校验入口（是否暴露为过滤参数为**待确认项 S3**；若暴露，非法值 → 400）

### S6.2 定义响应 DTO（严格对齐 `api.md` §4.4）

- [ ] `CourseItem { id, course_name, weekday, start_section, end_section, start_time, end_time, classroom, teacher, week_type }`（`week_type` 仅 `every`/`odd`/`even`；`start_time`/`end_time` 为 `"HH:mm"`）
- [ ] `WeekData { semester { id, name }, week_start, teaching_week, courses: Vec<CourseItem> }`
- [ ] `TodayData { date, teaching_week, semester { id, name }, courses: Vec<CourseItem> }`（结构为**待确认项 S5**，建议复用周结构 + `date`）
- [ ] `SemesterData { semester { id, name }, teaching_week_config { current_week, total_weeks, start_date, end_date } }`（字段为**待确认项 S4**，最小实现）
- [ ] 禁止直接序列化 SQLx 实体——必须经显式 DTO 映射

### S6.3 实现三个薄 Handler

- [ ] `current_semester`：取 `AuthContext` → 调用用例 → DTO → `ApiResponse::ok`（≤40 行，无业务计算）
- [ ] `today`：解析/校验 `date`（非法 → 400，不查库）→ 身份取自 `AuthContext.user.user_id` → 调用用例 → DTO
- [ ] `week`：解析/校验 `week_start`/`semester_id` → 调用用例 → DTO
- [ ] 三个 Handler **未读取**请求体/查询参数中的 `student_id`/`user_id`（身份仅来自认证上下文）
- [ ] 错误统一经 `AppError::into_api(request_id)` 出口

### S6.4 路由注册（最小改动）

- [ ] 在 `router.rs` 的 `protected` 分组追加 `GET /semesters/current`、`GET /schedule/today`、`GET /schedule/week` 三条 `.route(...)`
- [ ] **保持** `route_layer(from_fn_with_state(state.clone(), auth_guard))` 位置与层序不变
- [ ] **不改动** `public` 分组（`/health*`、`/auth/login`、`PATCH /me`）、`nest("/api/v1", api)`、`fallback(not_found)` 与其余 layer 顺序
- [ ] `api/mod.rs` 追加 `pub mod schedule;`

**验收标准：** Handler ≤40 行且无业务计算；三个端点路径/查询参数/响应字段与 `api.md` §4 一致；既有 `health`/`auth` 路由与中间件顺序**零改动**；`cargo check --locked` 通过。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
git diff -- project/backend/src/api/router.rs   # 期望：仅新增三行 .route(...)
```

---

## S7. 状态装配 `state.rs`（最小改动）

**目标：** 在 `AppState` 仅新增 `schedule: Arc<ScheduleService>` 字段并装配三个 SQLx 仓储；既有 `auth` 装配语义与构造顺序不变。

**涉及文件：** 修改 `project/backend/src/state.rs`。

**依赖：** S6（服务与仓储已就绪）。

### S7.1 追加 schedule 字段与装配

- [ ] 在 `AppState` 新增只读字段 `pub schedule: Arc<ScheduleService>`
- [ ] 装配 `SqlxSemesterRepo`/`SqlxSectionTimeRepo`/`SqlxCourseScheduleRepo`（持 `db.clone()`）并注入 `ScheduleService`
- [ ] **不改动** 既有 `config`/`db`/`auth` 字段语义与构造顺序
- [ ] 若"未配置节次"定稿 422（待确认 S8），同步在 `error.rs` 新增 `AppError::BusinessRuleViolation` 并补齐 `status_code`/`error_code`/`message`/`details` 四处分支

**验收标准：** `state.rs` 最小 diff（仅新增 schedule 装配）；`AppState::new` 在 `db=None` 时不 panic（仓储调用期才返回 `Unavailable`）；既有 `state.rs` 单测仍通过。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
cargo test --locked state::
git diff --stat -- project/backend/src/state.rs   # 期望：小范围新增
```

---

## S8. API 集成测试 `tests/schedule_api.rs`

**目标：** 复刻 `tests/auth_api.rs` 的 `test_state()`（死端口）+ `spawn_server()`（`127.0.0.1:0` + `reqwest`）范式，覆盖无库降级成功路径、401、400、非法 `week_type` 400 / 503 不 panic；真实库用例以 `#[ignore = "requires real PostgreSQL ..."]` 标注。

**涉及文件：** 新增 `project/backend/tests/schedule_api.rs`。

**依赖：** S7（完整装配可路由）。

### S8.1 搭建测试脚手架（无库降级）

- [ ] 复刻 `test_state()`：`DATABASE_URL` 指向 `127.0.0.1:59999`（未监听）、`DATABASE_CONNECT_TIMEOUT_SECONDS=1`
- [ ] 复刻 `spawn_server()`：`build_router(test_state())` + `TcpListener::bind("127.0.0.1:0")` + `axum::serve` + `reqwest`

### S8.2 无库降级用例（可执行）

- [ ] 未登录 401：三端点无 `Authorization` → 401 `UNAUTHORIZED`（含 `request_id`）
- [ ] 参数错误 400：`date=2026-13-99`、`week_start=abc`、`semester_id=not-uuid` → 400（`VALIDATION_ERROR`/`BAD_REQUEST`，**须与 S6 一致**）
- [ ] 非法 `week_type` 400：`week_type=monthly`（若暴露为过滤参数）→ 400（**依赖 S3 定稿**）
- [ ] 数据库不可用：三端点（死端口、携带合法形态令牌）→ 503 `SERVICE_UNAVAILABLE`，**不 panic**，含统一包络 + `request_id`
- [ ] 成功路径（无库降级）：在降级条件下验证可验证部分（受控响应，不 panic）

### S8.3 `#[ignore]` 真实数据库用例（起草，实执行归 S9）

- [ ] 标注 `#[ignore = "requires real PostgreSQL (campuslife-db) with demo fixture"]`（原因注明 requires real PostgreSQL）
- [ ] SCH-01 查询本人今日课程 → 仅本人且当日有效课程
- [ ] SCH-02 查询本人周课表 → 周次与星期正确
- [ ] SCH-03 单周/双周课程 → 只在对应教学周出现
- [ ] SCH-04 学期边界 → 不返回其他学期课程
- [ ] SCH-08 查询他人课表（伪造身份参数）→ 仍按令牌用户过滤
- [ ] 未配置节次 → 返回可理解错误（非 500、非 panic）
- [ ] 字段级契约 → 响应含 `semester`/`week_start`/`teaching_week`/`courses[]`；`CourseItem` 各字段；`week_type` 仅三值

**验收标准：** 无库降级用例全部通过；`#[ignore]` 用例已起草并正确标注；测试用随机端口，不复用固定端口。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo test --locked --test schedule_api              # 无库降级用例（不含 #[ignore]）
grep -n "requires real PostgreSQL" tests/schedule_api.rs   # 期望：命中（标注存在）
```

---

## S9. 真实数据库与干净库迁移验证（需真实容器/数据库，当前已具备条件）

**目标：** 对**正在运行的 `campuslife-db`** 实执行 `#[ignore]` 用例并记录真实结果；执行干净库迁移验证，确认 `0001`→`0003` 依序成功、`/api/v1/health` 200、无回归。

**涉及文件：** 无源码改动（仅执行与取证）。

**依赖：** S8；需 demo fixture（**待确认项 S10**，缺失时相关用例标阻塞）。

### S9.1 真实数据库 `#[ignore]` 用例实测

- [ ] 通过环境变量传入 `DATABASE_URL`（指向宿主 `5432` 的 `campuslife-db`），执行 `cargo test --locked --test schedule_api -- --ignored`
- [ ] 记录真实输出摘要（通过/失败用例、关键断言、`request_id`）
- [ ] 未执行或被 fixture/环境阻塞项**如实标注"阻塞/未执行"**，**严禁**声称"应该能过"

### S9.2 干净库迁移验证

- [ ] `docker compose -f deploy/compose.yaml down -v` 后 `up -d`，确认容器 `healthy`
- [ ] 启动后端（`cargo run`）触发 `run_migrations`，确认 `0001`→`0002`→`0003` 依序成功、无迁移错误；确认三张表与约束/索引存在（可用 `docker exec` + `psql` 核对）
- [ ] 探活 `GET /api/v1/health` → 200
- [ ] 既有功能（`/me`、`/auth/login` 等）无回归

**验收标准：** `#[ignore]` 用例对运行中 `campuslife-db` **实执行一次**并记录真实结果；干净库迁移依序成功；health 200；无回归。Docker daemon 不可达或 fixture 缺失时，如实标注"阻塞/未执行"。

**验证命令（需真实容器/数据库）：**

```powershell
# 工作目录：project/backend
# 1) 真实库用例（DATABASE_URL 经环境变量传入，勿硬编码）
$env:DATABASE_URL="postgres://<user>:<pass>@127.0.0.1:5432/<db>"
cargo test --locked --test schedule_api -- --ignored

# 2) 干净库迁移验证（工作目录：仓库根）
docker compose -f deploy/compose.yaml down -v
docker compose -f deploy/compose.yaml up -d
# 启动后端触发迁移，然后：
curl -s -o NUL -w "%{http_code}" http://127.0.0.1:8080/api/v1/health   # 期望：200
```

---

## S10. 质量门槛与交付汇报

**目标：** 通过全部门槛命令，产出结构化交付汇报，并自检无越界改动。

**涉及文件：** 无源码改动（仅执行与汇报）。

**依赖：** S1–S9。

### S10.1 质量门槛

- [ ] `cargo fmt --all --check` 通过
- [ ] `cargo check --locked` 通过
- [ ] `cargo test --locked` 通过（含领域纯函数单测、无库降级 API 测试）
- [ ] 代码规模守则自检：Handler ≤40 行且无业务计算；普通文件 ≤400 行；SQL 全参数绑定；注释解释"为什么"

### S10.2 越界改动自检

- [ ] `git diff --stat` 确认改动**仅限**允许范围：`migrations/0003_*.sql`、`src/domain/{schedule.rs,ports.rs,mod.rs}`、`src/application/{schedule.rs,mod.rs}`、`src/infrastructure/{schedule_repo.rs,mod.rs}`、`src/api/{schedule.rs,router.rs,mod.rs}`、`src/state.rs`、`tests/schedule_api.rs`（若 422 定稿另含 `src/error.rs`）
- [ ] 确认未改动：`project/docs/`、前端、`Dockerfile`/compose、迁移 `0001`/`0002`、既有 `health`/`auth` 路由与中间件顺序
- [ ] 确认未新增任何 crate（`Cargo.toml`/`Cargo.lock` 无依赖变更）；`.env`/`target/` 未被提交

### S10.3 结构化交付汇报（缺一不可）

- [ ] ① 文件清单及职责
- [ ] ② 实际命令与真实输出摘要（区分"编译/格式"、"无库降级测试"、"真实库测试"、"干净库迁移"四类结论）
- [ ] ③ 与 `api.md` §4 字段级对照（逐字段核对 `semester`/`week_start`/`teaching_week`/`CourseItem`，`week_type` 仅 `every/odd/even`）
- [ ] ④ 未解决问题与假设（含全部待确认项）
- [ ] ⑤ `git diff --stat` 自检确认无越界改动

**验收标准：** 三项门槛命令全通过；汇报五要素齐备且四类验证结论分别标注；`git diff --stat` 无越界改动。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo fmt --all --check
cargo check --locked
cargo test --locked

# 越界自检（工作目录：仓库根）
git diff --stat
git status --short
```

---

## 验证分层总表（可执行 vs 需真实容器/数据库）

| 类别 | 任务 | 状态（复核） | 命令 |
|---|---|---|---|
| 编译与格式 | S10.1 | **可执行**（不依赖沙箱） | `cargo fmt --all --check` / `cargo check --locked` |
| 领域纯函数单测 | S3.5 | **可执行**（无需数据库） | `cargo test --locked` |
| 无库降级 API 测试 | S8.2 | **可执行**（死端口模式） | `cargo test --locked --test schedule_api` |
| 真实库 `#[ignore]` 用例 | S9.1 | **可执行**（`campuslife-db` healthy；依赖 demo fixture） | `cargo test --locked --test schedule_api -- --ignored` |
| 干净库迁移验证 | S9.2 | **可执行**（容器运行中） | `docker compose -f deploy/compose.yaml down -v && up -d` |
| 容器编排静态校验 | S9.2 | **可执行** | `docker compose -f deploy/compose.yaml config` |

> **恢复条件：** 若 Docker daemon 再次不可达，则 S9.1/S9.2 依赖真实库的项**阻塞**，须如实标注"阻塞/未执行"，不得伪报（`testing.md` §1）。**演示 fixture（S10）未提供时**，S9.1 中依赖课程/节次数据的用例阻塞于"缺演示数据"。

---

## 本轮不做项（Out of Scope）

1. `GET /api/v1/courses`、`POST /api/v1/courses`、`PATCH/DELETE /api/v1/courses/{course_schedule_id}`（BE19 课程增删改查）→ 延后。
2. `POST /api/v1/schedule/import`、`GET /api/v1/schedule/import-jobs/{job_id}`（BE20 CSV/Excel 导入）→ 延后；**不新增** CSV/Excel 解析 crate。
3. `GET/POST /api/v1/admin/semesters`（学期与节次配置管理端写接口，P1）→ 延后。
4. `GET /api/v1/me/dashboard` 首页聚合（BE21）→ 延后。
5. 独立 `courses` 课程基本资料表与课程冲突检测（BE19）→ 延后；本轮课程名/教师/教室以**安排快照**表达。
6. Agent 工具 `get_schedule` 实际接入与编排（BE39/BE40）→ 延后（本轮仅保证服务能力可被复用）。
7. 前端课表页面、类型与 Mock（FE06）→ 前端负责。
8. 改写 `0001`/`0002`、修改 `project/docs/` 契约、修改 `Dockerfile`/compose → 禁止。
9. 在 migration 中写种子数据 → 禁止（对齐 `database.md` §9）。

---

## 待确认决策点（保持"待确认"，不得擅自定稿）

| 编号 | 事项 | 状态 | 影响 | 建议默认（待用户确认） |
|---|---|---|---|---|
| **A0 基分支** | `develop` 是否存在 | **阻塞** | 编码前置（S1） | **停下来报告**，由用户/负责人指定基线（不得自选） |
| **S12** | 课表模块命名（`schedule` vs `course`） | **缺失输入** | 文件名/模块名/DTO 名 | 建议 `schedule`（与端点路径一致）；二选一须全仓一致 |
| **D06 / S1** | 节次配置归属粒度（学期/学校/校区）及具体节次时间值 | OPEN / **缺失输入** | `section_times` 表结构与"未配置"判定 | 建议按学期归属；具体节数与时间值待用户提供 |
| **S2** | 当前学期判定规则（重叠/边界） | **缺失输入** | `/semesters/current` 与缺省学期 | 建议 `date ∈ [start_date, end_date]`（含端点）；重叠取最近开始或报歧义 |
| **S3** | `week_type` 非法值校验位置（是否暴露为查询参数） | OPEN | 400 触发点 | 若暴露则非法值 → 400；否则以 DB CHECK + 单测覆盖 |
| **S4** | `GET /semesters/current` 响应字段 | **契约缺失**（`api.md` §4.1 无示例） | 端点输出 | 建议"当前学期 `{id,name}` + 教学周配置（当前周/总周数/起止）"最小实现 |
| **S5** | `GET /schedule/today` 响应结构 | **契约缺失**（`api.md` §4.2 无示例） | 今日课表输出 | 建议复用周课表结构 + `date` 语义 |
| **S6** | 是否允许查询历史/未来日期（`today.date`） | OPEN | `date` 越界语义 | 建议本轮允许（只读本人）；越界返回空列表或 404（须一致） |
| **S7** | `week_start` 是否强制为周一 | **缺失输入** | 非周一输入语义 | 建议按该周周一归一或返回 400（须一致；验收仅要求非法格式 400） |
| **S8** | "未配置节次"错误码（422 vs 404 vs 400） | **缺失输入** | 异常语义（可能需新增 `AppError` 422 变体） | 建议 422 `BUSINESS_RULE_VIOLATION` |
| **S9** | 无当前学期语义（404 vs 200 空语义） | **缺失输入** | `/semesters/current` 与缺省学期 | 建议 404 `NOT_FOUND`（或 200 + `data:null`，须与前端一致） |
| **S10** | 是否本轮提供演示学期/节次/课程 fixture | **缺失输入** | 影响 S9.1 真实库端到端验证 | 建议提供独立 demo fixture（标注 demo、真实节次时间） |
| **S11** | 学校时区来源与日期计算时区 | 依赖 `schools.timezone`（默认 `Asia/Shanghai`） | "今日/本周"按哪个时区计算 | 建议按学校时区（缺省 `Asia/Shanghai`） |
| **D03** | 单校/双校数据范围 | OPEN | 学期/课程学校归属与隔离测试 | 默认严格隔离 |
| **D05** | 课表数据来源（手动 vs 导入） | OPEN | 本轮不涉及导入；影响后续演示数据来源 | 保持 OPEN；本轮仅"查询" |
| **0003 编号** | migration 序号与文件名 | 需求为 `0003_*.sql` | 新增迁移命名 | `0003_<描述>.sql`（如 `0003_schedule_entities.sql`） |

---

## 缺失输入清单（需用户/负责人提供）

1. 基线分支裁定（`develop` 不存在，须指定基线）。
2. 节次配置归属粒度与具体节次时间值。
3. 当前学期判定与重叠规则。
4. `semesters/current`、`schedule/today` 的响应字段（契约缺失）。
5. 历史日期查询策略。
6. "未配置节次"与"无当前学期"的错误码取舍（可能触发 `AppError` 新增 422 变体）。
7. 是否提供演示 fixture（S9.1 真实库验证的数据来源）。
8. 课表模块命名（`schedule` vs `course`）。
9. `week_start` 是否强制为周一。
10. `week_type` 是否暴露为查询过滤参数。

**契约偏差提请（单独评审，本轮不改文档）：** ① `api.md` §4.1（`semesters/current`）、§4.2（`today`）**缺响应示例**；② `database.md` §3/§4 的 `courses`/`course_id` 本轮暂不落地，§2 未列 `section_times` 表。按 `spec` 1.4-9，须**先提请更新契约并评审**，本轮**不修改** `project/docs/` 任何文档。

---

> **本任务清单只规划编码工作，不含实现代码。** 生成后须经用户确认，方可进入编码阶段（由交付编码的代理执行）。所有"待确认"项在获得用户裁定前保持不决，**不得擅自定稿**。