# CampusLife 学生首页聚合（dashboard_summary）编码任务规划

> **特性标识：** dashboard_summary
> **任务编号：** B4-S2（对应 `project/docs/task-board.md` 的 BE21；衔接已完成 B4-S1 课表查询与 B5-S1 报修第一批）
> **文档类型：** 编码任务清单（Tasks，"按依赖顺序的可执行工作项"，不含实现代码）
> **需求基线：** `.codeartsdoer/specs/dashboard_summary/spec.md`（V1.0，727 行，已核实存在）
> **设计基线：** `.codeartsdoer/specs/dashboard_summary/design.md`（V1.0，978 行，已核实存在）
> **契约基线（以当前仓库为准）：** `project/docs/api.md`（§1.1–§1.5、§3.2、§3.3、§4.2、§4.4、§13、§14）、`database.md`（§2/§3/§5/§7/§8/§9）、`architecture.md`（§4/§5.3/§7）、`development-rules.md`（§2.1/§3/§5/§6/§8/§9/§10/§12/§14）、`task-board.md`（BE21、§2.2、§8.3/§8.4、§9.1 步骤 2、§9.2）、`testing.md`（§1/§2/§3.1/§3.2/§6/§7）、`open-decisions.md`（D03/D05/D06/D13）
> **本轮结论（V1.0）：** 落地 BE21——**新增 1 个受保护端点 `GET /api/v1/me/dashboard`**，在单请求内聚合"当前登录学生"的**真实**个人信息（含 `school_name`）、**当日课表**（复用 `ScheduleService::today_schedule`，字段与 `/schedule/today` 同构）与**报修状态汇总**（按本人 `creator_id` 的 `submitted`/`processing`/`pending_confirmation` 三键计数）；未实现模块（待办/未读公告/最近公告）按契约返回 `0`/`[]`，并**显式区分"真实聚合"与"空值占位"**。**零新增迁移**（不建 `0005`、不改 `0001`–`0004`）、**零新增 crate**、**零新增配置项**、**零外部服务**。

---

## 0. 仓库现状复核结论（编码前事实基线，2026-11-02 实测）

| 项 | 实测现状 | 对本规划的影响 |
|---|---|---|
| Git 分支 | 当前 `main`，工作区干净；最近提交 `3a3171e 后端：增加保修接口`；仓库**不存在 `develop`** | **S1 分支基线**：用户既定裁定"**直接在主分支 `main` 开发**"（沿用 B4-S1/B5-S1），本规划据此标注；若改判 `feature/*` 须重新裁定后放行 |
| 首页聚合相关代码 | `grep dashboard` 于 `project/backend` **零命中**：无 dashboard 模块、无 `/me/dashboard` 路由、无相关测试 | 端点 + 领域/应用/仓储四件套 + 测试均为本轮**全新新增** |
| 统一成功包络 | `ApiResponse<T>`：`{ code: u16(HTTP), message, data, request_id }`；**无 `success` 字段**；`ApiResponse::ok(data, &request_id, message)`（`src/error.rs:122-155`） | dashboard 成功响应用 **200** + `ApiResponse::ok` |
| 统一错误包络 | `ApiErrorBody`：`{ code, error_code, message, data: null, [details], request_id }`；`details` 仅参数校验错误出现（`src/error.rs:157-167,306-314,332-345`） | dashboard 错误须经 `AppError::into_api(request_id)`；不得绕过 |
| **业务错误码（关键）** | `ErrorCode` 已含通用码 + 领域码 `Auth*`/`Schedule*`；**其中 `ScheduleSemesterNotFound` 已存在**（`as_str="SCHEDULE_SEMESTER_NOT_FOUND"`、`status_code=404`，`src/error.rs:37,62,74`）；**无 `Dashboard*`，且本轮不需要** | **降级判定所需错误码已具备** → dashboard 全部错误复用既有通用码（400/401/403/500/503），**`src/error.rs` 不在本轮白名单**（见"允许修改范围"） |
| `AppError` 构造器 | 含 `validation/unauthorized/forbidden/business_rule_violation/not_found/service_unavailable/internal/coded`；`AppError` 可 `Clone`（`src/error.rs:169-263,317-322`） | `DashboardService` 错误映射直接复用；识别"无学期"只用 `error.error_code() == ErrorCode::ScheduleSemesterNotFound`，**不改错误模型** |
| `request_id` | 服务端生成带 `req_` 前缀；客户端 `x-request-id` 合法则沿用并回显（`src/error.rs:92-120`、`src/api/middleware.rs`） | dashboard 响应回显 `request_id` |
| 受保护路由分组 | `router.rs` 分四组 `merge`：`public`（`/health*`、`/auth/login`、`/auth/captcha`、`/auth/register`、`PATCH /me` 显式 404、报修 `PATCH` 显式 404）；`protected`（`GET /me`、`POST /auth/logout` + `auth_guard`）；`schedule_routes`（3 条 + `auth_guard` + 前置 `validate_schedule_query`）；`repair_routes`（11 条 + `auth_guard` + 前置 `validate_repair_request`）；`fallback(not_found)` 统一 404（`src/api/router.rs:21-133`） | dashboard 注册方式为**待确认项 D-D11**（独立 `dashboard_routes` 建议默认）；均复用既有 `auth_guard`，**不改既有分组与层序** |
| 层序语义 | `route_layer` 多次调用时**后添加者在外层、先执行**（`router.rs:56-60,92-96`）；既有课表/报修均在**鉴权前**校验查询参数 | 若为 `date` 提供鉴权前 fail-fast 400，可同构复刻该机制（D-D11 建议默认） |
| 认证上下文 | `AuthContext{user: CurrentUser, profile: Option<Profile>}` 由 `auth_guard` 注入；`AuthContext: FromRequestParts`（缺失即 401）（`src/api/auth_middleware.rs:17-45,48-78`） | dashboard Handler 以 `context: AuthContext` 取身份与资料；**禁止**读取请求查询参数中的身份字段 |
| 身份与范围判定 | `CurrentUser{user_id, username, roles, school_id, campus_id}`；`is_admin()`/`can_access_self()`（`src/domain/user.rs:66-101`） | 学生隔离用 `user_id` 直接作过滤键；管理员口径见 D-D1 |
| 学生资料 | `Profile{student_no, display_name, school_id, campus_id, ...}`（`src/domain/user.rs:103-113`）；`load_profile` 将 `campus_id` 固定 `None` | `profile.display_name` 来自 `AuthContext.profile`；`campus_id` 恒 `None`（不涉及校区粒度） |
| `display_name` 退化语义 | `MeData.display_name` 为 `Option<String>`（`src/api/auth.rs:76-88`） | dashboard 采用 `profile.display_name.clone().or(Some(user.username))`（与 `GET /me` 语义一致） |
| **课表服务（复用点）** | `ScheduleService::today_schedule(student_id, date, week_type) -> Result<TodayView, AppError>`；`TodayView{date,teaching_week,semester,courses}`；`ScheduleCourse{id,course_name,weekday,start_section,end_section,start_time,end_time,classroom,teacher,week_type}` 已按 `(weekday,start_section)` 升序（`src/application/schedule.rs:42-73,117-139,129`） | `today_schedule` **可直接复用**；**无当前学期时返回 `AppError::Coded(ScheduleSemesterNotFound)`（404）**，dashboard 必须**降级**而非整体 404（见 S4） |
| **课表响应 DTO（复用点）** | `CourseItemDto{id,course_name,weekday,start_section,end_section,start_time,end_time,classroom,teacher,week_type:&'static str}`（`pub`，`src/api/schedule.rs:48-60`）；`to_course_item()` 为**私有**（`:244-257`）；`today_local()` 为**私有**（`:25-27`，固定 `+08:00`）；`validate_query()` 为 `pub`（`:127-152`） | `CourseItemDto` 可直接复用；`to_course_item`/`today_local` 需**提升为 `pub(crate)`**（逻辑不变）供 dashboard 复用，避免字段漂移（见 S5） |
| **报修仓储（缺口）** | `RepairTicketRepo{create,find_by_id,list_by_creator(creator_id,status,page),list_by_scope,apply_transition}`（`src/domain/ports.rs:129-149`）；**无"按状态计数"能力** | 本章需**新增 1 个独立只读端口**（不新增表/迁移），见 S2/S3 |
| **学校表（缺口）** | `schools(id,name,code,timezone DEFAULT 'Asia/Shanghai',...)`（`0001`）；**无任何学校读取端口** | 需**新增 1 个只读端口**取 `name`，见 S2/S3 |
| 工单状态 | `RepairStatus` 七值受控（`src/domain/repair.rs:16-58`）；`0004` 有 `CHECK(status IN (...))` 与索引 `idx_repair_tickets_creator_status_created(creator_id, status, created_at DESC)` | 按 `(creator_id, status)` 计数**可走既有索引**，无需新索引 |
| 迁移现状 | `migrations/` 为 `0001_core_entities.sql`、`0002_auth_sessions.sql`、`0003_schedule_entities.sql`、`0004_repair_entities.sql` | **本轮不新增迁移**；`0001`–`0004` 禁止改写；编号若确需顺延为 `0005`（本轮不触发） |
| 分层与端口 | `domain`（`ports.rs` 端口 trait + `RepoError{Unavailable,Conflict,Database}` + `RepoResult`）→ `application`（`AuthService`/`ScheduleService`/`RepairService`）→ `infrastructure`（SQLx 运行时 API，`pool_or_unavailable`/`map_db_error`：`db=None`→`Unavailable`）→ `api`（薄 Handler + DTO）；`domain` 不依赖 axum/sqlx/argon2 | dashboard 按**同构四件套**落地；`domain` 纯规则不含 SQL |
| 状态装配 | `AppState{config, db:Option<PgPool>, auth, schedule, repair, captcha}`（`src/state.rs:30-107`） | 新增 `dashboard: Arc<DashboardService>` 字段与装配，最小改动 |
| 配置项 | `AppConfig` **无校园时区配置项**（`src/config.rs`） | 本轮**不新增**配置项；"校园本地日期"沿用 `today_local()`（固定 `+08:00`，D-D7） |
| 依赖 | `axum 0.8.9`、`tokio`、`tower-http`、`sqlx 0.9`（**禁用 `sqlx::query!` 编译期宏**）、`chrono`、`uuid`、`serde/serde_json`、`async-trait`、`tracing` 等；edition 2024 | dashboard 所需 UUID/日期/serde 由既有依赖承担；**本轮零新增 crate** |
| 既有测试范式 | `tests/schedule_api.rs`：`test_state()`（`DATABASE_URL` 指向未监听端口 `127.0.0.1:59999`、`DATABASE_CONNECT_TIMEOUT_SECONDS=1` → 无库降级）+ `spawn_server_with()`（`127.0.0.1:0` + `axum::serve` + `reqwest`）+ `#[ignore="requires real PostgreSQL ..."]` 真实库**合并单用例**（`purge_fixtures` 自清理 + `seed_fixture` + `login`）（`tests/schedule_api.rs:21-47,170-518`） | dashboard 测试照此复刻（`tests/dashboard_api.rs`） |
| 演示种子 | `seed_demo.rs`（`ON CONFLICT` 幂等）：学校 `DEMO`、校区 `MAIN`、`demo_student`（student/self）、`demo_service_admin`（service_admin/**global**）等；**无学期/课表/报修数据** | dashboard 真实库验证需**自建 fixture**（学期 + 节次 + 本人课程 + 本人/他人报修工单），见 S7/S8 |
| `api.md` §3.3 现状 | 已给 dashboard 字段**建议**结构（`profile`/`today_schedule`/`todo_summary`/`repair_summary`/`unread_announcement_count`/`recent_announcements`）；权限列标注"学生"（`api.md:200,279-296`）；**但** `today_schedule` 仅 `[]`（无元素结构）、未说明 `school_name` 空值/`date` 语义/权限口径/"空值占位"标注 | 上述按"最小一致实现 + 待确认 + 提请评审"处理，**不擅自改文档**（见 §12 拟改点） |
| 环境约束 | **Docker daemon 当前从 agent 沙箱不可达**（`desktop-linux`/`default` 命名管道缺失）；宿主→Docker 端口映射被沙箱整体拦截（含高位端口） | 真实库用例**不得在宿主经 `127.0.0.1:5432` 直连**；可靠路径为"容器网络内运行测试进程（服务名 `db`）"或"`docker exec campuslife-db psql` 取证"；**当前为阻塞项**，见 S8/S9 |

**关键事实：** dashboard 所需横切底座（统一包络 / 错误码与错误模型 / `request_id` / 路由与鉴权与层序 / 身份上下文 / 惰性连接池与迁移 / 端口与仓储与错误映射 / 测试范式）**已全部就绪**，且**降级判定所需的 `SCHEDULE_SEMESTER_NOT_FOUND` 已登记**。本轮主要是"**1 个聚合端点 + 1 个聚合服务 + 2 项只读取数扩展 + 1 处路由与 `state.rs` 最小装配 + 1 处 `api/schedule.rs` 可见性提升 + 测试**"。**无需重构底座，无需新增迁移、依赖或配置项，无需改动 `src/error.rs`。**

---

## 允许修改范围（硬约束，越界即审查不通过）

本轮改动**严格限定**于下列文件：

1. `project/backend/src/domain/dashboard.rs`（**新增**：值对象 + 投影纯函数 + `#[cfg(test)]` 单测）、`src/domain/ports.rs`（**追加** 2 个只读端口 trait）、`src/domain/mod.rs`（**追加** `pub mod dashboard;`）
2. `project/backend/src/application/dashboard.rs`（**新增**：`DashboardView` + `DashboardService`）、`src/application/mod.rs`（追加声明）
3. `project/backend/src/infrastructure/dashboard_repo.rs`（**新增**：`SqlxSchoolRepo`/`SqlxRepairSummaryRepo`）、`src/infrastructure/mod.rs`（追加声明）
4. `project/backend/src/api/dashboard.rs`（**新增**：`DashboardQuery`/DTO/Handler/前置校验）、`src/api/mod.rs`（追加声明）、`src/api/router.rs`（**仅追加** `dashboard_routes` 与 `merge`）、`src/state.rs`（**仅最小装配** `dashboard`）
5. `project/backend/src/api/schedule.rs`（**仅**将 `today_local()`、`to_course_item()` 可见性提升为 `pub(crate)`，**逻辑不变**）
6. `project/backend/tests/dashboard_api.rs`（**新增**）

> **公共文件扩展必须显式披露：** `src/api/router.rs`、`src/state.rs`、4 个 `mod.rs`（`domain`/`application`/`infrastructure`/`api`）、`src/api/schedule.rs`（可见性）属公共/共享文件；任何改动须在 S10 交付汇报中**逐文件显式声明**（改了什么、为什么、影响面）。

**明确不在白名单（本轮不得改动）：**

- `project/backend/src/error.rs`：**实测 `ErrorCode::ScheduleSemesterNotFound` 已存在**，降级判定无需扩展错误码，故**本轮不改**。若实施中发现确需新增 `Dashboard*` 领域码，**必须先停下**，将其列为"**公共文件扩展**"提请授权，并在汇报中声明，**不得擅自改动**。
- `project/backend/migrations/**`：不新增 `0005`，不改写 `0001`–`0004`。

**禁止（越界红线）：**

1. 新增/改写任何迁移（不得建 `0005`，不得改写 `0001`–`0004`）；在迁移中写种子数据。
2. 修改 `project/docs/` 任何契约文档（本轮只提请评审，**不实际改写**）。
3. 修改前端（`project/frontend/**`）、`Dockerfile`、`deploy/compose.yaml`。
4. 新增任何未授权 crate（本轮预计**零新增依赖**；如确需新增，**先停下**并标注"需用户授权"）。
5. `todo!()` / `unimplemented!()` / `panic!()` 作为占位；把 SQLx 实体/行结构直接作为 API 响应（必须显式 DTO）。
6. 在 Handler 中承载聚合逻辑或直接拼接 SQL；信任请求体/查询参数中的 `user_id`/`student_id`/`creator_id`/角色/`school_id`/`campus_id`。
7. 返回固定假数据（mock 课表/工单数/公告）冒充真实聚合结果。
8. 伪造迁移/测试/真实数据库执行结果（未执行项须标"阻塞/未执行"）。

**代码规模守则：** Handler ≤40 行且不含业务计算；普通 Rust 源文件 ≤400 行；仓储 SQL 全参数绑定、禁止 `format!` 拼接 SQL、禁用 `sqlx::query!`/`query_as!` 编译期宏；注释解释"为什么"。

---

## 任务依赖图

```text
S1 分支基线确认（用户已裁定：直接 main）
      ↓
S2 领域值对象 + 投影纯函数 + 2 个只读端口（domain/dashboard.rs、ports.rs、mod.rs）
      ↓
S3 只读仓储实现（infrastructure/dashboard_repo.rs、mod.rs）
      ↓
S4 DashboardService 编排 + 部分降级 + 错误映射（application/dashboard.rs、mod.rs）
      ↓
S5 API 层：Query/DTO/薄 Handler/前置校验 + 复用课表元素 DTO（api/dashboard.rs、mod.rs、api/schedule.rs）
      ↓
S6 路由注册与状态装配（router.rs、state.rs）── 公共文件扩展披露
      ↓
S7 无库降级 API 集成测试（tests/dashboard_api.rs）
      ↓
S8 真实库 #[ignore] 合并用例（当前 Docker 不可达 → 阻塞/待执行）
      ↓
S9 干净库迁移回归（本轮无新迁移；当前阻塞）
      ↓
S10 质量门槛与交付汇报
```

> 依赖标注：S2→S3→S4→S5→S6 为强串行；S7 依赖 S6；S8 依赖 S7（并依赖 Docker 可达）；S9 独立于源码但依赖 Docker；S10 依赖全部。

---

## S1. 分支与工作区基线确认（前置项，用户已裁定）

**目标：** 在**用户确认的**基线上开发，确保工作区干净、不误用未确认的基线。

**涉及文件：** 无（仅 Git 确认；不改动任何源码）。

**依赖：** 无（编码前置项）。

**说明：** 任务书原要求"从 `develop` 切 `feature/dashboard-*`，若 `develop` 不存在则停下报告"。实测仓库**不存在 `develop`**；用户已既定裁定沿用 B4-S1/B5-S1 的"**直接在主分支 `main` 开发**"（对应 D-D9）。本项据此为**已裁定**，仅做落笔确认；若用户改判为 `feature/*`，则按新裁定切分支后再进入 S2。

### S1.1 确认基线分支

- [ ] 确认当前分支为 `main`、工作区干净（无未提交改动）
- [ ] 记录裁定依据："用户既定裁定直接在主分支 `main` 开发"（本阶段沿用，不再切 `feature/*`）
- [ ] 若用户提出改判（新建 `feature/dashboard` 等），**先停下**等待明确基线，不自行假定

**验收标准：** `git status` 干净；`git branch --show-current` 返回 `main`；基线裁定已记录。

**验证命令（可执行）：**

```bash
# 工作目录：仓库根
git branch -a
git status --short           # 期望：无输出（干净）
git branch --show-current    # 期望：main
```

---

## S2. 领域值对象 + 投影纯函数 + 2 个只读端口（`domain` 层）

**目标：** 在 `domain` 层新增聚合视图值对象与"报修三键汇总"投影纯函数，并追加 2 个**独立只读端口** trait（学校名读取、本人报修按状态计数）；`domain` **不依赖** axum/sqlx/argon2（仅 `uuid`/`chrono`/`async-trait` 与 `domain::repair`）。

**涉及文件：**
- 新增 `project/backend/src/domain/dashboard.rs`
- 修改 `project/backend/src/domain/ports.rs`（追加 2 个只读端口 trait，并 `use` 引用 `RepairStatusCount`）
- 修改 `project/backend/src/domain/mod.rs`（追加 `pub mod dashboard;`）

**依赖：** S1。

### S2.1 定义领域值对象（`domain/dashboard.rs`）

- [ ] 定义 `RepairStatusCount { pub status: RepairStatus, pub count: i64 }`（值对象，来自仓储只读查询）
- [ ] 定义 `RepairSummary { pub submitted: i64, pub processing: i64, pub pending_confirmation: i64 }`（三键汇总结果）
- [ ] 定义 `DashboardProfile { pub display_name: Option<String>, pub school_name: Option<String> }`（承载空值语义）
- [ ] 说明：`DashboardView` 因组合 `application::schedule::ScheduleCourse` 而**置于 `application` 层**（避免 `domain` 反向依赖 `application`）；本文件只放与 `application` 无关的值对象与纯函数

### S2.2 实现投影纯函数（`domain/dashboard.rs`）

- [ ] `pub fn project_repair_summary(counts: &[RepairStatusCount]) -> RepairSummary`：**仅**提取 `submitted`/`processing`/`pending_confirmation` 三键；`accepted`/`completed`/`rejected`/`cancelled` 一律**忽略**；缺失键计 `0`
- [ ] 重复状态条目策略：按**求和**处理（防御重复行；对齐 design §2.8.1 建议），不得 panic
- [ ] 纯函数不触库、不依赖 axum/sqlx；注释说明"为什么仅计三键"

### S2.3 追加 2 个只读端口 trait（`domain/ports.rs`）

- [ ] `SchoolRepo`：`async fn find_name(&self, school_id: Uuid) -> RepoResult<Option<String>>`（主键单表读取；不存在返回 `None`，不泄露存在性）
- [ ] `RepairSummaryRepo`：`async fn count_by_creator(&self, creator_id: Uuid) -> RepoResult<Vec<RepairStatusCount>>`（一次 `GROUP BY status`；**恒以 `creator_id` 限定**）
- [ ] 复用既有 `RepoError`/`RepoResult`（**不新增错误类型**）；端口职责单一，**不复用** `RepairTicketRepo`（避免列表/事务职责耦合，D-D8 建议默认）
- [ ] `domain/mod.rs` 追加 `pub mod dashboard;`

### S2.4 领域纯函数单元测试（无数据库）

- [ ] `#[cfg(test)]`：`project_repair_summary([submitted=2, processing=1, completed=3])` → `{submitted:2, processing:1, pending_confirmation:0}`（`completed` 忽略）
- [ ] 空集合 → 三键均 `0`
- [ ] `accepted`/`rejected`/`cancelled` 一律不计入
- [ ] 重复状态条目按求和（如 `submitted` 出现两次 1+1=2）
- [ ] `RepairStatus::from_str` 非法值 → `None`（覆盖既有受控七值）

**验收标准：** `domain` 不出现 `axum`/`sqlx`/`argon2`/`reqwest` 依赖；投影纯函数可独立单测；`domain/mod.rs` 已声明 `dashboard` 模块。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo test --locked domain::dashboard
grep -rnE "axum|sqlx|argon2|reqwest" src/domain/dashboard.rs   # 期望：无匹配
```

---

## S3. 只读仓储实现（`infrastructure/dashboard_repo.rs`）

**目标：** 用 SQLx **运行时 API** 实现 `SchoolRepo` 与 `RepairSummaryRepo`；复用既有 `pool_or_unavailable`/`map_db_error` 语义（`db=None`/连接层失败 → `Unavailable`）；SQL **全参数绑定、列名字面量**（禁用 `sqlx::query!`/`query_as!` 宏，禁止 `format!` 拼 SQL）；**纯只读，无事务、无写路径**。

**涉及文件：**
- 新增 `project/backend/src/infrastructure/dashboard_repo.rs`
- 修改 `project/backend/src/infrastructure/mod.rs`（追加 `pub mod dashboard_repo;`）

**依赖：** S2（端口 trait 已定义）。

### S3.1 实现 `SqlxSchoolRepo`

- [ ] `find_name(school_id)`：字面量 SQL `SELECT name FROM schools WHERE id = $1`，`$1` 绑定 `school_id: Uuid`；命中主键索引；无行 → `Ok(None)`
- [ ] 持 `Option<PgPool>`（`db.clone()`）；入口 `pool_or_unavailable(&self.pool)?`

### S3.2 实现 `SqlxRepairSummaryRepo`

- [ ] `count_by_creator(creator_id)`：一次 `GROUP BY` 查询 `SELECT status, COUNT(*)::bigint FROM repair_tickets WHERE creator_id = $1 GROUP BY status`；`$1` 绑定 `creator_id: Uuid`（**恒为认证上下文的 `user_id`**）
- [ ] 命中既有索引 `idx_repair_tickets_creator_status_created(creator_id, status, ...)`（前缀列 `creator_id`）；**禁止**逐状态 N+1 查询
- [ ] 行→`RepairStatusCount` 映射：`status` 文本经 `RepairStatus::from_str` 解析，**非法值防御性忽略**（`filter_map`，不 panic）；`COUNT(*)::bigint` → `i64`
- [ ] 行结构（如 `RepairStatusCountRow`）仅本文件内部使用，**绝不出 infrastructure 边界**

### S3.3 降级与安全自检

- [ ] 两个仓储均以 `pool_or_unavailable(&self.pool)?` 开头（`db=None` → `Unavailable` → 上层映射 503）
- [ ] `map_db_error`：`PoolTimedOut`/`PoolClosed`/`Io` → `Unavailable`；其余 → `Database(String)`（与 `schedule_repo.rs:16-28`/`repair_repo.rs` 同构）
- [ ] 全部 SQL 使用 `.bind(...)`；**无** 字符串拼接/`format!`；**禁用** `sqlx::query!`/`query_as!` 编译期宏

**验收标准：** `cargo check --locked` 通过；仅只读查询、无事务/无写路径；`db=None` → `Unavailable`；SQL 全参数绑定、字面量列名；两条查询均命中既有索引路径。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
grep -nE "query!|query_as!|format!\(\"SELECT" src/infrastructure/dashboard_repo.rs   # 期望：无匹配
grep -nE "\.bind\(" src/infrastructure/dashboard_repo.rs                              # 期望：命中（参数绑定）
```

---

## S4. 应用服务 `DashboardService`（编排 + 部分降级 + 错误映射）

**目标：** 新增 `DashboardService`，编排"学校名取数 → 复用 `ScheduleService::today_schedule` → 报修计数 → 汇总投影 → 组装视图"；统一错误语义并实现**部分降级**（仅"无当前学期"降级为空数组，数据库错误**不得**伪装空数据）；只返回领域视图（**不返回 SQLx 实体**）；业务逻辑**不在 Handler**。

**涉及文件：**
- 新增 `project/backend/src/application/dashboard.rs`
- 修改 `project/backend/src/application/mod.rs`（追加 `pub mod dashboard;`）

**依赖：** S3（仓储就绪）。

### S4.1 定义 `DashboardView` 与 `DashboardService`

- [ ] `pub struct DashboardView { pub profile: DashboardProfile, pub today_schedule: Vec<ScheduleCourse>, pub repair_summary: RepairSummary }`（`ScheduleCourse` 复用 `application::schedule`）
- [ ] `DashboardService` 持 `Arc<dyn SchoolRepo>`、`Arc<dyn RepairSummaryRepo>`、`Arc<ScheduleService>`（`Clone`/`Send`/`Sync` 由 `Arc` 保证）
- [ ] `pub fn new(schools, summaries, schedule: Arc<ScheduleService>) -> Self`
- [ ] `pub async fn load(&self, user: &CurrentUser, profile: Option<&Profile>, date: NaiveDate) -> Result<DashboardView, AppError>`（不依赖 axum 请求对象）

### S4.2 实现 `load` 编排步骤

- [ ] `display_name = profile.and_then(|p| p.display_name.clone()).or(Some(user.username.clone()))`（语义对齐 `GET /me` 的 `display_name`）
- [ ] `school_name`：`user.school_id` 有值 → `schools.find_name(id)`（`repo_error` 经映射）；无值 → `None`（**不查库**）
- [ ] `today_schedule`：`schedule.today_schedule(user.user_id, date, None)`：
  - `Ok(view)` → `view.courses`
  - `Err(AppError::Coded { code: ErrorCode::ScheduleSemesterNotFound, .. })` → `Vec::new()`（**部分降级**，整体仍 200）
  - `Err(other)` → 原样 `return Err(other)`（503/500 透传，**禁止伪装空数组**）
- [ ] `counts = summaries.count_by_creator(user.user_id)` → `project_repair_summary(&counts)`
- [ ] 组装 `DashboardView { profile, today_schedule, repair_summary }`
- [ ] **只读**：无 INSERT/UPDATE/DELETE；无事务；重复请求无副作用

### S4.3 权限口径与统一错误映射

- [ ] 权限口径（**待确认 D-D1**）：建议默认**仅学生**——在 `load` 入口 `if user.is_admin() { return Err(AppError::forbidden("仅学生可访问首页聚合")) }`；若定稿为"任意登录用户"，则移除该判定（**须产品/用户确认后定稿**）
- [ ] `RepoError::Unavailable` → `AppError::service_unavailable`（503）
- [ ] `RepoError::Conflict` → `AppError::internal`（dashboard 读取不期望唯一冲突）
- [ ] `RepoError::Database(detail)` → `tracing::error!(error = %detail, ...)` + `AppError::internal`（500，脱敏，**不泄露 SQL/连接串**）
- [ ] 识别"无学期"**只读** `error.error_code()`，**不修改** `ScheduleService` 任何行为（不改 `src/error.rs`）

**验收标准：** 聚合/降级/校验全部在 `application`/`domain`，**不在 Handler**；越权/无学期/数据库不可用分别返回受控错误；`db=None` → 503 而非 panic；**不返回 SQLx 实体**；`cargo check --locked` 通过。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
```

---

## S5. API 层：Query/DTO/薄 Handler/前置校验（`api/dashboard.rs`）+ 课表元素复用

**目标：** 实现 1 个薄 Handler（≤40 行且不含业务计算）、请求/响应 DTO（`today_schedule` **复用** `CourseItemDto` 结构，避免字段漂移），并（可选，视 D-D11）实现 `date` 查询串前置校验层，使非法 `date` 在**鉴权前** fail-fast 400。

**涉及文件：**
- 新增 `project/backend/src/api/dashboard.rs`
- 修改 `project/backend/src/api/mod.rs`（追加 `pub mod dashboard;`）
- 修改 `project/backend/src/api/schedule.rs`（**仅**将 `today_local()`、`to_course_item()` 提升 `pub(crate)`，逻辑不变）

**依赖：** S4（应用服务就绪）。

### S5.1 定义请求 DTO

- [ ] `pub struct DashboardQuery { pub date: Option<String> }`（`serde` 反序列化；未知查询参数忽略）

### S5.2 定义响应 DTO（严格对齐 `api.md` §3.3；`today_schedule` 对齐 §4.4 元素）

- [ ] `DashboardProfileDto { display_name: Option<String>, school_name: Option<String> }`
- [ ] `TodoSummaryDto { incomplete_checklist_items: i64 }`（占位：`0`）
- [ ] `RepairSummaryDto { submitted: i64, processing: i64, pending_confirmation: i64 }`
- [ ] `DashboardDataDto { profile: DashboardProfileDto, today_schedule: Vec<CourseItemDto>, todo_summary: TodoSummaryDto, repair_summary: RepairSummaryDto, unread_announcement_count: i64, recent_announcements: Vec<serde_json::Value> }`
- [ ] `today_schedule` **复用** `crate::api::schedule::CourseItemDto` 与 `to_course_item`（提升 `pub(crate)` 后可达）；**禁止**在 dashboard 重新定义课表元素字段
- [ ] `recent_announcements` 占位 `[]`、`unread_announcement_count` 占位 `0`、`todo_summary.incomplete_checklist_items` 占位 `0`
- [ ] **禁止直接序列化 SQLx 实体**——必须经显式 DTO 转换

### S5.3 实现薄 Handler

- [ ] `dashboard` Handler：签名 `State(state)` + `Extension(request_id)` + `Query(query)` + `context: AuthContext`；返回 `Result<Json<ApiResponse<DashboardDataDto>>, ApiError>`
- [ ] 流程：解析 `date`（缺省 `today_local()`）→ `state.dashboard.load(&context.user, context.profile.as_ref(), date)` → `DashboardView` 转 `DashboardDataDto` → `ApiResponse::ok(..., &request_id, "请求成功")`
- [ ] 错误统一经 `AppError::into_api(request_id)` 出口
- [ ] ≤40 行、**无聚合计算**；**未读取**查询参数中的身份字段

### S5.4 前置校验层（同构 `validate_schedule_query`；落位视 D-D11）

- [ ] `validate_dashboard_query`：仅校验 `date` 键（复用 `domain::schedule::parse_iso_date`；非法 → `AppError::validation`，`details` 指明 `date`）；未知参数忽略
- [ ] 供路由层在**鉴权前** fail-fast 400（层序与 `schedule_routes` 一致）——**仅当 D-D11 定稿为独立 `dashboard_routes`**（建议默认）
- [ ] 若 D-D11 改判为"注册进 `protected` 分组且无前置校验"，则本项取消，改为在 Handler 内解析 `date`（无库场景 `?date=非法` 将返回 401 而非 400）——**须与 S6/S7 用例同步调整**

### S5.5 `api/schedule.rs` 可见性提升（小范围公共文件改动）

- [ ] 将 `today_local()` 由 `fn` 提升为 `pub(crate) fn`（**仅可见性**，逻辑与 `+08:00` 口径不变）
- [ ] 将 `to_course_item()` 由 `fn` 提升为 `pub(crate) fn`（**仅可见性**，字段映射不变）
- [ ] 不改动 `CourseItemDto`/`TodayDataDto`/`validate_query` 等既有定义与行为

**验收标准：** Handler ≤40 行且无业务计算；`data` 含六部分且字段与 `api.md` §3.3/§4.4 一致；成功包络为 `code/message/data/request_id`（无 `success`）；`today_schedule` 元素与 `/schedule/today` 同构；`cargo check --locked` 通过。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
git diff -- src/api/schedule.rs   # 期望：仅 today_local/to_course_item 可见性变化
```

---

## S6. 路由注册与状态装配（`router.rs`、`state.rs`）── 公共文件扩展

**目标：** 在 `api/router.rs` 注册 1 条受保护路由（复用既有 `auth_guard`，不改既有分组与层序）；在 `state.rs` **仅最小装配** `dashboard: Arc<DashboardService>`；补齐各 `mod.rs` 声明。

**涉及文件：**
- 修改 `project/backend/src/api/router.rs`（**仅追加** `dashboard_routes` + `merge`）
- 修改 `project/backend/src/state.rs`（**仅新增** `dashboard` 字段与装配）
- 修改 `src/api/mod.rs`、`src/application/mod.rs`、`src/infrastructure/mod.rs`、`src/domain/mod.rs`（各追加一行声明）

**依赖：** S5（Handler/DTO 与可见性就绪）。

### S6.1 新增路由（落位视 D-D11，建议默认独立 `dashboard_routes`）

- [ ] 新增 `dashboard_routes` 子 Router：`.route("/me/dashboard", get(dashboard::dashboard))`
- [ ] 叠加 `.route_layer(from_fn_with_state(state.clone(), auth_guard))` + `.route_layer(from_fn(dashboard::validate_dashboard_query))`（层序语义与 `schedule_routes` 一致：**查询参数校验先于鉴权**）
- [ ] `api = public.merge(protected).merge(schedule_routes).merge(repair_routes).merge(dashboard_routes)`（**合并顺序不改既有四组**）
- [ ] **不改动** `public`（含 `PATCH /me` 显式 404、报修 `PATCH` 显式 404）、`protected`、`schedule_routes`、`repair_routes` 及其层序、`fallback(not_found)`、全局 layer 顺序
- [ ] 若 D-D11 改判为"追加进 `protected` 分组"：则在 `protected` 追加 `.route("/me/dashboard", get(dashboard::dashboard))`，并移除 S5.4 前置校验层（**须与 S7 用例同步调整**；`POST/PATCH /me/dashboard` 仍走统一 404）

### S6.2 `state.rs` 最小装配

- [ ] 在 `AppState` 新增只读字段 `pub dashboard: Arc<DashboardService>`
- [ ] 装配 `SqlxSchoolRepo`/`SqlxRepairSummaryRepo`（持 `db.clone()`），装配 `DashboardService::new(schools, summaries, schedule.clone())`（**复用既有 `schedule` 实例**），写入新增字段
- [ ] **不改动** 既有 `config`/`db`/`auth`/`schedule`/`repair`/`captcha` 字段语义与构造顺序
- [ ] `db=None` 时不 panic（仓储调用期才返回 `Unavailable`）

### S6.3 `src/error.rs` 说明（**本轮不改**）

- [ ] **不改** `error.rs`：实测 `ErrorCode::ScheduleSemesterNotFound` 已存在，降级判定无需扩展错误码；dashboard 全部错误复用通用码
- [ ] 若实施中发现确需新增 `Dashboard*` 码：**先停下**，列为"公共文件扩展·待授权"，并同步补齐 `as_str`/`status_code` 两处穷尽分支，在 S10 汇报显式披露

**验收标准：** `router.rs` 仅新增 1 条受保护路由（`git diff` 仅新增）；`state.rs` 最小 diff（仅新增 `dashboard` 装配）；既有路由与层序**零改动**；`/me/dashboard` 受 `auth_guard` 保护；`cargo check --locked` 通过。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
git diff -- src/api/router.rs      # 期望：仅新增 dashboard_routes 与一行 merge
git diff --stat -- src/state.rs    # 期望：小范围新增
```

---

## S7. 无库降级 API 集成测试 `tests/dashboard_api.rs`

**目标：** 复刻 `tests/schedule_api.rs` 的 `test_state()`（死端口）+ `spawn_server_with()`（`127.0.0.1:0` + `axum::serve` + `reqwest`）范式，覆盖**可执行（无库）**断言；真实库用例以 `#[ignore]` 标注。

**涉及文件：** 新增 `project/backend/tests/dashboard_api.rs`。

**依赖：** S6（完整装配可路由）。

> **如实标注（重要）：** 无数据库时**无法完成鉴权**，故"真实聚合""本人隔离""部分降级""越权口径"**不能在无库场景断言**，须在真实库场景验证（S8）——**不得伪报为无库通过**。此处仅断言 401 / 前置 400 / 503 / fallback 404 / 回归。

### S7.1 搭建测试脚手架（无库降级）

- [ ] 复刻 `test_state()`：`DATABASE_URL` 指向 `127.0.0.1:59999`（未监听）、`DATABASE_CONNECT_TIMEOUT_SECONDS=1`、`CAPTCHA_ENABLED=false`
- [ ] 复刻 `spawn_server_with()`：`build_router(test_state())` + `TcpListener::bind("127.0.0.1:0")` + `axum::serve` + `reqwest`

### S7.2 无库降级用例（可执行）

- [ ] **未登录 401**：`GET /me/dashboard` 无 `Authorization` → 401 `UNAUTHORIZED`（含统一包络 + `request_id`）
- [ ] **`date` 非法 400**（依赖 S5.4 前置校验层，在鉴权前 fail-fast）：`?date=2026-13-99`、`?date=abc` → 400 `VALIDATION_ERROR`（含 `details`）
- [ ] **数据库不可用 503**：携带形态合法令牌（64 位十六进制）访问 → 503 `SERVICE_UNAVAILABLE`，**不 panic**，含统一包络 + `request_id`
- [ ] **未注册方法/路径 404**：`POST /me/dashboard`、`PATCH /me/dashboard` → fallback 统一 404
- [ ] **回归**：`/health` 200；`/me` 无令牌 401；`/schedule/today` 无令牌 401；`PATCH /me` 显式 404（既有行为不变）

### S7.3 `#[ignore]` 真实数据库用例（起草，实执行归 S8）

- [ ] 标注 `#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]`
- [ ] 用例**合并为一个**（避免并发用例互相干扰"当前学期"判定），含 `purge_fixtures` 自清理 + 自建 fixture
- [ ] 起草 DASH-01…DASH-08（判据见 S8.2）

**验收标准：** 无库降级用例全部通过；`#[ignore]` 用例已起草并正确标注；测试用随机端口（`127.0.0.1:0`），不复用固定端口。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo test --locked --test dashboard_api              # 无库降级用例（不含 #[ignore]）
grep -n "requires real PostgreSQL" tests/dashboard_api.rs   # 期望：命中（标注存在）
```

---

## S8. 真实数据库用例（`#[ignore]` DASH-01…DASH-08）【需真实容器/数据库 · 当前阻塞】

**目标：** 对**正在运行的 `campuslife-db`** 实执行 `#[ignore]` 用例并记录真实结果；覆盖真实聚合、本人隔离、部分降级、身份伪造、角色口径、缺资料空值。

**涉及文件：** 无源码改动（仅执行与取证）；如需演示数据，可在测试内自建 fixture（不扩 `seed_demo` 为默认）。

**依赖：** S7；需 `campuslife-db` 容器可达 + 自建 fixture。**当前 Docker daemon 不可达 → 标注"阻塞/未执行"**。

> **阻塞标注（2026-11-02 实测）：** agent 沙箱内 Docker daemon 不可达（`desktop-linux`/`default` 命名管道缺失）；宿主→Docker 端口映射被整体拦截（含高位端口）。因此**不得在宿主经 `127.0.0.1:5432` 直连**（存在连到宿主 PostgreSQL 18 而非容器的风险）。以下路径**待 Docker 可达后**执行，**不得伪报**。

### S8.1 可靠执行路径（端口被拦且 daemon 不可达前提）

- [ ] **方式 A（首选，容器网络内运行测试进程，服务名 `db` 寻址）**：
  ```bash
  # 先确认 compose 网络名（通常为 deploy_default）
  docker network ls | grep deploy
  DOCKER_BUILDKIT=0 docker run --rm --network deploy_default \
    -e DATABASE_URL="postgres://campuslife:change_me@db:5432/campuslife" \
    -v "$PWD/project/backend:/work" -w /work rust:1.90-bookworm \
    cargo test --locked --test dashboard_api -- --ignored
  ```
  > 若 `campuslife-backend` 镜像内含 Rust 工具链，亦可用 `docker exec -e DATABASE_URL=...@db:5432/campuslife campuslife-backend cargo test --locked --test dashboard_api -- --ignored`；执行前先确认镜像是否含 cargo，否则退回方式 A。
- [ ] **方式 B（容器内取证通道，独立核对，不经宿主端口）**：
  ```bash
  # 先确认目标实例（宿主可能另装 PostgreSQL 18 造成多实例混淆）
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT current_database(), inet_server_port(), version();"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT creator_id, status, COUNT(*) FROM repair_tickets GROUP BY 1,2;"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT version FROM _sqlx_migrations ORDER BY version;"
  ```

### S8.2 `#[ignore]` 用例覆盖与判据

- [ ] 自建 fixture：学期（覆盖目标日期）+ 节次时间配置 + **本人**课程（含单双周边界）；**本人**工单（`submitted`×N、`processing`×N、`pending_confirmation`×N，含 `completed` 验证"不计入"）；**他人**工单（验证不计入本人汇总）；管理员账号（角色口径断言，视 D-D1 定稿）
- [ ] **DASH-01**：学生登录 → `GET /me/dashboard` → 200；`profile.display_name`/`school_name` 为真实值
- [ ] **DASH-02**：`today_schedule` 元素字段与 `/schedule/today` 一致；**仅含本人课程**；单双周过滤正确
- [ ] **DASH-03**：`repair_summary` 三键计数正确；`completed` 不计入；他人工单不计入
- [ ] **DASH-04**：`todo_summary.incomplete_checklist_items == 0`、`unread_announcement_count == 0`、`recent_announcements == []`（**未实现占位**，显式断言）
- [ ] **DASH-05**：构造"无覆盖目标日期的学期" → 200 且 `today_schedule == []`（其余字段正常）
- [ ] **DASH-06**：查询串携带 `user_id`/`student_id` → 仍返回本人数据（身份伪造不生效）
- [ ] **DASH-07**：角色口径——按 D-D1 定稿断言（403 或按登录用户处理）
- [ ] **DASH-08**：缺资料/学校记录 → `school_name` 为 `null`（按 D-D3 定稿）

### S8.3 取证与标注

- [ ] 记录真实输出摘要（通过/失败用例、关键断言、`request_id`）
- [ ] 未执行或被 fixture/环境阻塞项**如实标注"阻塞/未执行"**，**严禁**声称"应该能过"
- [ ] 依赖未定稿决策的断言（D-D1 权限口径 / D-D3 空值语义）标"口径待确认"

**验收标准：** `#[ignore]` 用例对运行中 `campuslife-db` **实执行一次**并记录真实结果；目标实例经 `docker exec` 确认；未执行项如实标注。Docker daemon 不可达时如实标注"阻塞/未执行"。

**验证命令（需真实容器/数据库）：**

```bash
# 首选：容器网络内运行（示例，网络名/镜像按实际调整）
DOCKER_BUILDKIT=0 docker run --rm --network deploy_default \
  -e DATABASE_URL="postgres://campuslife:change_me@db:5432/campuslife" \
  -v "$PWD/project/backend:/work" -w /work rust:1.90-bookworm \
  cargo test --locked --test dashboard_api -- --ignored

# 独立取证（不经宿主端口）
docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT current_database(), inet_server_port();"
```

> **工程注意事项（既往实证）：** ① 写 YAML 用 Write 工具会触发校验缺陷（先写 `.txt` 再重命名，或改用 heredoc）；② `docker compose build` 走 buildx 可能因锁文件权限失败，改用 `DOCKER_BUILDKIT=0`；③ 长 docker 命令宜用脚本封装写日志；④ 后台常驻服务不可与等待合并在一条命令（须分步探测）。

---

## S9. 干净库迁移回归（`0001`→`0004`）【需真实容器/数据库 · 当前阻塞】

**目标：** 在重建的干净库上按序执行 `0001`→`0004`，确认既有表/外键/约束/索引完好、`/api/v1/health` 200、既有功能无回归。**本轮无新迁移，故为回归验证。**

**涉及文件：** 无源码改动（仅执行与取证）。

**依赖：** S8（迁移已随 `run_migrations` 编译期嵌入）。**当前 Docker daemon 不可达 → 标注"阻塞/未执行"**。

### S9.1 重建干净库并触发迁移

- [ ] `docker compose -f deploy/compose.yaml down -v` 后 `up -d`，确认容器 `healthy`
- [ ] 启动后端触发 `run_migrations`（启动时统一执行；**本轮无新增迁移调用**）
- [ ] 确认 `0001`→`0004` 依序成功、无错误

### S9.2 结构与探活取证

- [ ] `\dt` 确认既有表未被破坏（**不新增表**）
- [ ] `SELECT version FROM _sqlx_migrations ORDER BY version;` 确认含 `0001`–`0004` 且**无 `0005`**
- [ ] `GET /api/v1/health` → 200（宿主→容器 8080 若被拦，改用 `docker exec` 容器内探测）
- [ ] 既有功能（`/me`、`/auth/login`、课表端点、报修端点）无回归

**验收标准：** 干净库按序 `0001`→`0004` 成功；既有表与约束/索引完好；health 200；无回归。Docker daemon 不可达时如实标注"阻塞/未执行"。

**验证命令（需真实容器/数据库）：**

```bash
# 工作目录：仓库根
docker compose -f deploy/compose.yaml down -v
docker compose -f deploy/compose.yaml up -d
docker exec campuslife-db psql -U campuslife -d campuslife -c "\dt"
docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT version FROM _sqlx_migrations ORDER BY version;"
docker compose -f deploy/compose.yaml config    # 静态校验（不启容器，可执行）
```

---

## S10. 质量门槛与交付汇报

**目标：** 通过全部门槛命令，产出结构化交付汇报，自检无越界改动，显式披露公共文件扩展。

**涉及文件：** 无源码改动（仅执行与汇报）。

**依赖：** S1–S9。

### S10.1 质量门槛（可执行）

- [ ] `cargo fmt --all --check` 通过
- [ ] `cargo check --offline --locked` 通过
- [ ] `cargo test --offline --locked` 通过（含 `domain::dashboard` 单测、`tests/dashboard_api.rs` 无库降级用例）
- [ ] 代码规模守则自检：Handler ≤40 行且无业务计算；普通文件 ≤400 行；SQL 全参数绑定；注释解释"为什么"

### S10.2 越界改动自检

- [ ] `git diff --stat` 确认改动**仅限**允许范围（见"允许修改范围"）；未改动 `project/docs/`、前端、`Dockerfile`/compose、迁移 `0001`–`0004`、`src/error.rs`
- [ ] 确认未新增任何 crate（`Cargo.toml`/`Cargo.lock` 无依赖变更）；`.env`/`target/` 未被提交
- [ ] **公共文件扩展显式披露**：逐文件声明 `src/api/router.rs`、`src/state.rs`、4 个 `mod.rs`、`src/api/schedule.rs`（可见性）的改动内容、理由与影响面

### S10.3 结构化交付汇报（缺一不可）

- [ ] ① 文件清单及职责（区分**新增**/追加/修改）
- [ ] ② 实际命令与真实输出摘要（区分"编译/格式"、"无库降级测试"、"真实库测试"、"干净库迁移"**四类结论**，未执行项标注阻塞）
- [ ] ③ 与 `api.md` §3.3 逐字段对照（六部分字段 + `today_schedule` 元素对齐 §4.4；**显式区分"真实聚合"与"空值占位"**）
- [ ] ④ 未解决问题与假设（含全部待确认项 D-D1–D-D11 与契约拟改点 C-D1–C-D8）
- [ ] ⑤ `git diff --stat` 自检确认无越界改动
- [ ] ⑥ 明确列出改动的每个文件（对齐用户偏好：语义化命名、实测证据、中文说明）

**验收标准：** 三项门槛命令全通过；汇报六要素齐备且四类验证结论**分别标注**；`git diff --stat` 无越界改动。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo fmt --all --check
cargo check --offline --locked
cargo test --offline --locked

# 越界自检（工作目录：仓库根）
git diff --stat
git status --short
```

---

## 验证分层总表（可执行 vs 需真实容器/数据库）

| 类别 | 任务 | 状态（当前环境） | 命令 |
|---|---|---|---|
| 编译与格式 | S10.1 | **可执行**（不依赖沙箱） | `cargo fmt --all --check` / `cargo check --offline --locked` |
| 领域投影纯规则单测 | S2.4 | **可执行**（无需数据库） | `cargo test --offline --locked domain::dashboard` |
| 无库降级 API 测试 | S7.2 | **可执行**（死端口模式） | `cargo test --offline --locked --test dashboard_api` |
| 真实库 `#[ignore]` 用例 | S8.2 | **阻塞**（Docker daemon 不可达；端口被拦） | 见 S8.1 方式 A / 方式 B |
| 干净库迁移回归 | S9 | **阻塞**（Docker 不可达） | `docker compose -f deploy/compose.yaml down -v && up -d` + `docker exec ... psql` |
| 容器编排静态校验 | S9.2 | **可执行** | `docker compose -f deploy/compose.yaml config` |
| 越界改动自检 | S10.2 | **可执行** | `git diff --stat` / `git status --short` |

> **阻塞标注：** 当前 agent 沙箱内 Docker daemon 不可达（`desktop-linux`/`default` 命名管道缺失；宿主→Docker 端口映射被拦截）。S8/S9 的**真实库项标记为"阻塞/未执行"**，待 Docker 恢复后按 S8.1 执行，**不得伪报**（对齐 `testing.md` §1）。

---

## 本轮不做项（Out of Scope）

1. 课程 CRUD / 课表导入（BE19/BE20，`api.md` §4.3/§4.5）→ 其他批次；本轮仅**读取**当日课表。
2. 报修 P1：`cancel`/`reject`/`assign`/`reopen`（`api.md` §5.1、§14 P1）→ 延后。
3. 公告/通知（`api.md` §9，BE44/BE45）与个人清单（`api.md` §8，BE46）→ 延后 B8；本轮对应字段返回空/零值。
4. 管理端工作台/统计（`GET /api/v1/admin/dashboard`、`/admin/statistics/overview`，`api.md` §10）→ 延后（P1）。
5. B6 AI Provider、B7 RAG/Agent（`api.md` §6/§7）→ 延后；本轮不依赖模型服务。
6. 前端学生首页（FE04）页面实现与 Mock → 前端负责。
7. `PATCH /me`（保持显式 404）→ 本轮不改。
8. 通知/消息推送 → 延后。
9. 新迁移、`0001`–`0004` 改写、`project/docs/` 实际改写、前端/`Dockerfile`/compose 改动。
10. 实际教务/后勤系统对接（D05/D11/D12）；任何种子数据写入 migration。

---

## 待确认决策点（保持"待确认"，不得擅自定稿）

| 编号 | 事项 | 状态 | 对本轮的影响 | 建议默认（待用户确认） |
|---|---|---|---|---|
| **D-D1** | dashboard 权限口径（仅学生 vs 任意登录用户；管理员调用是否 403） | **待确认** | 决定权限校验（S4.3）与 DASH-07 断言 | 建议**仅学生**（对齐 `api.md` §3.3 标注"学生"），管理员 → 403 `FORBIDDEN` |
| **D-D2** | `date` 参数语义（是否允许任意/历史日期；默认本地当天） | **待确认** | 决定校验规则（S5.4）与降级判定 | 建议与 `GET /schedule/today` 完全一致（可选 `date`，缺省本地当天，允许合法日期） |
| **D-D3** | `profile.school_name` 缺失（无学生资料/无学校记录）时的语义 | **待确认** | 决定响应字段是否 `null` 或省略（S5.2） | 建议返回 `null`（字段存在、值为空），并在 `api.md` §3.3 明确"可空" |
| **D-D4** | `today_schedule` 元素字段契约（`api.md` §3.3 未定义元素结构） | **缺失输入** | 决定响应字段与前端类型（S5.2） | 建议**与 `GET /schedule/today` 的 `courses` 元素同构**（见 C-D2） |
| **D-D5** | 空值占位是否需在契约中显式标注"未实现" | **待确认** | 影响验收措辞与前端空状态 | 建议在 `api.md` §3.3 明确"未实现模块返回空/零值"，验收时显式区分 |
| **D-D6** | 无当前学期时是"降级空数组"还是"整体 404" | **待确认** | 决定异常语义（S4.2）与 DASH-05 断言 | 建议**降级空数组 + 200**（首页不应因无学期不可打开） |
| **D-D7** | "校园本地日期"来源：固定 `+08:00` vs `schools.timezone` | **待确认** | 决定"今天"口径（S5.5） | 本轮沿用既有 `today_local()`（固定 `+08:00`），与 B4-S1 一致；后续统一时区再改 |
| **D-D8** | 是否复用/扩展既有 `RepairTicketRepo` 或新增独立只读端口 | **待确认** | 决定端口边界（S2.3） | 建议**新增独立只读端口**（职责单一） |
| **D-D9** | 特性分支基线（仓库无 `develop`） | **已裁定（沿用）** | 决定开发分支（S1） | 沿用"**直接在主分支 `main` 开发**"；若改判 `feature/*` 须重新裁定 |
| **D-D10** | `school_name` 与 `api.md` §3.2 `GET /me` 契约的既有差异是否一并修正 | **待确认** | 影响是否改动 `GET /me` | 建议**本轮不动 `GET /me`**，仅在拟改点提请评审；如需一致化，另开批次 |
| **D-D11** | 路由落点：独立 `dashboard_routes`（鉴权前 400） vs 追加进既有 `protected`（无库时 401） | **待确认（设计阶段新增）** | 决定 `route_layer` 层序（S5.4/S6.1）与 S7 的 `date` 非法用例期望码 | 建议**独立 `dashboard_routes`**（与 `schedule_routes`/`repair_routes` 同构，功能等价受 `auth_guard` 保护，且更严格满足"既有层序零改动"） |

**缺失输入 / 需授权项：**

1. **无需新增依赖**：本轮全部能力由既有依赖（`axum`/`sqlx`/`chrono`/`uuid`/`serde`）承担；预计**零新增 crate**。若实施中发现确需新增（如时区解析），必须**先停下**并标注"需用户授权"。
2. **依赖恢复项（环境）**：真实库验证（S8）与干净库迁移回归（S9）依赖 Docker daemon 可达（当前**阻塞**）；须待 `campuslife-db` 可用后执行。
3. **`src/error.rs` 扩展（本轮预期不需）**：实测 `ErrorCode::ScheduleSemesterNotFound` 已存在；若实施中确需新增 `Dashboard*` 码，须列为"公共文件扩展·待授权"。

---

## 契约拟改点（仅供评审，本轮**不实际改写** `project/docs/`）

> 依据"契约文档允许优先修改以对齐实现，但须显式列出拟改点并提请评审"。以下为**建议改动**，须经评审后另行实施；本轮**不改文档**。

| 编号 | 位置 | 现状 | 拟改点（建议） | 理由 |
|---|---|---|---|---|
| **C-D1** | `api.md` §3.3 `profile` | 给了 `{ display_name, school_name }` 但未说明空值语义 | 明确"`school_name` 在缺少学校记录时为 `null`；`display_name` 缺失时退化为用户名" | 使实现与契约一致，消除前端空状态歧义 |
| **C-D2** | `api.md` §3.3 `today_schedule` | 仅写 `[]`，**未定义元素结构** | 明确"元素字段与 §4.4 周课表 `courses` 元素一致（id/course_name/weekday/start_section/end_section/start_time/end_time/classroom/teacher/week_type）" | 防止 dashboard 与课表接口字段漂移 |
| **C-D3** | `api.md` §3.3 未实现字段 | 有"尚未实现的模块返回空数组/零值"总则 | 在字段级标注 `todo_summary`/`unread_announcement_count`/`recent_announcements` 当前为**未实现占位** | 验收与汇报需显式区分"真实聚合"与"空值占位"（防误报） |
| **C-D4** | `api.md` §3.3 `date` 参数 | 示例仅给 `?date=2026-10-30`，未定义语义 | 明确"`date` 可选，缺省为校园本地当天，格式 `YYYY-MM-DD`，非法返回 400" | 与 §4.2 `today` 参数语义一致 |
| **C-D5** | `api.md` §3.3 权限列 | 表中标注"学生" | 维持"学生"，并明确管理员调用的处理（建议 403） | 与 §1.5 角色权限原则一致（D-D1） |
| **C-D6** | `api.md` §3.3 `repair_summary` | 给了三键示例 | 明确"仅统计本人创建工单；其余状态（`accepted`/`completed`/`rejected`/`cancelled`）不进入三键" | 明确口径，避免"为什么 completed 不出现"的歧义 |
| **C-D7** | `api.md` §3.3 无学期场景 | 未说明 | 明确"无可用学期时 `today_schedule` 返回 `[]`，整体 200" | 首页可用性红线（D-D6） |
| **C-D8**（旁证） | `api.md` §3.2 `GET /me` vs 实现 | 契约含 `school_name`，实现未返回 | 另行评审：要么契约去掉 `school_name`，要么实现补齐 | 属**既有差异**，本轮不引入也不修复（D-D10） |

> 上述改动**本轮不实施**；实施前须同步前端类型与测试。

---

> **本任务清单只规划编码工作，不含实现代码。** 生成后须经用户确认，方可进入编码阶段（由交付编码的代理执行）。所有"待确认"项在获得用户裁定前保持不决，**不得擅自定稿**。