# CampusLife 校园报修业务第一批（repair_ticket）编码任务规划

> **特性标识：** repair_ticket
> **任务编号：** B5-S1（对应 `project/docs/task-board.md` 的 BE22 + BE23 + BE24 + BE25 + BE26 之 P0 部分；含 BE11 的报修部分）
> **文档类型：** 编码任务清单（Tasks，"按依赖顺序的可执行工作项"，不含实现代码）
> **需求基线：** `.codeartsdoer/specs/repair_ticket/spec.md`（V1.0，1451 行，已核实存在）
> **设计基线：** `.codeartsdoer/specs/repair_ticket/design.md`（V1.0，1086 行，已核实存在）
> **契约基线（以当前仓库为准）：** `project/docs/api.md`（§1.1–§1.5、§3.2/§3.3、§5.1–§5.5、§13、§14）、`database.md`（§2/§3/§5/§7/§8/§9）、`architecture.md`（§4/§5.4/§7）、`development-rules.md`（§2.1/§3/§5/§6/§8/§9/§10/§12/§14）、`task-board.md`（B5、§2.2、§8.3/§8.4、§9.1 步骤 7–10、§9.2）、`testing.md`（§1/§2/§3.3 REP-01…REP-10/§6/§7）、`open-decisions.md`（D03/D11）
> **本轮结论（V1.0）：** 新增迁移 `0004_repair_entities.sql`（报修分类 / 工单 / 工单事件三张表，**无种子数据**，**不改写 `0001`–`0003`**），按既有四层分层（`api` → `application` → `domain`，`infrastructure` 实现端口；`state` 装配；`api/router.rs` 复用既有 `auth_guard` 受保护分组）实现 **11 个受保护端点**与**工单状态机领域纯规则**；用户身份一律取自认证上下文，状态变更一律在事务内"改状态 + 写事件"。

---

## 0. 仓库现状复核结论（编码前事实基线，2026-11-01 实测）

| 项 | 实测现状 | 对本规划的影响 |
|---|---|---|
| Git 分支 | 当前 `main`；本地存在 `feature/auth-captcha`、`feature/infra-hardening`；**不存在 `develop`**（仅 `main`/`origin/main`/`origin/feature/wsy-front`/`origin/feature/auth-captcha`）；工作区干净 | **S1 分支基线**：用户已裁定"**直接在主分支 `main` 开发**"（沿用 B4-S1 裁定），本规划据此标注；**不再切出 `feature/*`**。若用户改判，S1 须重新裁定后放行 |
| 报修相关代码 | `migrations/` 无 `0004`；`src/{api,application,domain,infrastructure}` 无报修模块；`tests/` 无报修用例 | 三张表 + 四件套 + 测试均为本轮**全新新增** |
| 迁移 | `migrations/` 仅 `0001_core_entities.sql`、`0002_auth_sessions.sql`、`0003_schedule_entities.sql` | `0004_repair_entities.sql` 为本轮新增；`0001`/`0002`/`0003` **禁止改写** |
| 统一成功包络 | `ApiResponse<T>`：`{ code: u16(HTTP), message, data, request_id }`；**无 `success` 字段**；`ApiResponse::ok`（200）/`created`（201）（`src/error.rs:122-155`） | 报修成功响应须用该包络；创建成功用 **201**（`ApiResponse::created`） |
| 统一错误包络 | `ApiErrorBody`：`{ code: u16(HTTP), error_code: string, message, data: null, [details], request_id }`；`details` 仅参数校验错误出现（`src/error.rs:157-167,332-345`） | 报修错误响应须用 `AppError::into_api(request_id)`；不得绕过 |
| 业务错误码 | `ErrorCode` 已含通用码 `BadRequest/ValidationError/Unauthorized/Forbidden/NotFound/Conflict/InvalidStateTransition/BusinessRuleViolation/...` 及领域码 `Auth*/Schedule*`；**无 `REPAIR_*`**（`src/error.rs:17-90`） | 状态冲突用 `InvalidStateTransition`（409）或 `Conflict`（409）；`REPAIR_NOT_FOUND` **未登记**（见 S7.3 与待确认 C-R1） |
| `AppError` 变体 | 含 `Coded{code,message}`（HTTP 码由 `ErrorCode` 推导）（`src/error.rs:199-204,265-276`） | 新增报修领域码只需在 `ErrorCode` 增变体 + `AppError::coded`，**不必**新增 `AppError` 变体 |
| `request_id` | 服务端生成带 `req_` 前缀；客户端 `x-request-id` 合法则沿用并在响应头回显（`src/error.rs:92-120`、`src/api/middleware.rs`） | 报修响应回显 `request_id`；`details` 仅在参数校验错误出现 |
| 受保护路由分组 | `router.rs` 有 `protected`（`/me`、`/auth/logout` + `auth_guard`）+ `schedule_routes`（3 条 + `auth_guard` + 前置 `validate_schedule_query`）；`public` 含 `/health*`、`/auth/login`、`/auth/captcha`、`/auth/register`、`PATCH /me`（显式 404）；`fallback(not_found)` 统一 404 | 报修注册进**受保护分组**，复用 `auth_guard`；不改公开路由与中间件顺序 |
| 分层与端口 | `domain`（`ports.rs` 的 `RepoError{Unavailable,Conflict,Database}` + `RepoResult`）→ `application`（`AuthService`/`ScheduleService`）→ `infrastructure`（SQLx 运行时 API，`pool_or_unavailable`/`map_db_error`：`db=None`→`Unavailable`）→ `api`（薄 Handler + DTO）；`domain` 不依赖 axum/sqlx/argon2 | 报修按**同构四件套**落地；`domain` 纯规则不含 SQL |
| 事务范式 | 既有 `SqlxAccountRepo::create` 用 `pool.begin()` + 多语句 + `commit()`（`src/infrastructure/auth_repo.rs:80-112`）；`is_unique_violation`（SQLSTATE `23505`）可复用 | 报修"改状态 + 写事件"复用同一事务范式 |
| 状态装配 | `AppState{config, db:Option<PgPool>, auth, schedule, captcha}`（`src/state.rs:26-88`） | 新增 `repair: Arc<RepairService>` 字段与装配，最小改动 |
| 依赖 | `axum 0.8.9`、`tokio`、`tower-http`、`sqlx 0.9`（**禁用 `sqlx::query!` 编译期宏**）、`pgvector`、`reqwest`、`uuid`、`chrono`、`serde/serde_json`、`thiserror`、`anyhow`、`tracing`、`dotenvy`、`argon2`；edition 2024（`Cargo.toml`） | 报修所需 UUID/时间戳/serde 由既有依赖承担；**本轮零新增 crate** |
| 既有测试范式 | `tests/schedule_api.rs`：`test_state()`（`DATABASE_URL` 指未监听端口 `127.0.0.1:59999` → 无库降级）+ `spawn_server()`（`127.0.0.1:0` + `axum::serve` + `reqwest`）+ `#[ignore = "requires real PostgreSQL ..."]` 真实库用例（含 `purge_fixtures` 自清理、`seed_fixture`、`login`） | 报修 API 测试照此复刻（`tests/repair_api.rs`）；真实库用例**合并为一个**避免并发用例互相干扰 |
| 演示种子 | `src/bin/seed_demo.rs`（`ON CONFLICT` 幂等）：学校 `DEMO`、校区 `MAIN`、账号 `demo_student`（student/self）、`demo_service_admin`（service_admin/**global**）、`demo_knowledge_admin`；**无报修分类/工单数据** | 报修真实库验证需**自建 fixture**；`demo_service_admin` 为 `global` 范围，**不能**直接用于"跨范围拒绝"用例，须自建 school 范围管理员 |
| `campus_id` 现状 | `student_profiles` 无 campus 列，`load_profile` 将 `Profile.campus_id` 固定 `None`；`CurrentUser.campus_id` **恒为 `None`**（`src/infrastructure/auth_repo.rs:219-245`） | 管理员"校区范围"判定缺数据源；本轮**以学校粒度为主**（校区粒度见待确认 R7） |

**关键事实：** 11 个报修端点所需的横切底座（包络 / `error_code` / `request_id` / 路由与鉴权 / 身份范围判定 / 连接池与迁移 / 仓储与端口 / 事务范式 / 测试范式）**已全部就绪**，本轮主要是 `0004` 迁移 + 报修四件套 + 11 路由注册 + `state.rs` 最小装配 + 报修测试。**无需重构底座。**

---

## 允许修改范围（硬约束，越界即审查不通过）

本轮改动**严格限定**于下列文件：

1. `project/backend/migrations/0004_repair_entities.sql`（**新增**）
2. `project/backend/src/domain/repair.rs`（新增）、`src/domain/ports.rs`（**追加**端口 trait）、`src/domain/mod.rs`（**追加** `pub mod repair;`）
3. `project/backend/src/application/repair.rs`（新增）、`src/application/mod.rs`（追加声明）
4. `project/backend/src/infrastructure/repair_repo.rs`（新增）、`src/infrastructure/mod.rs`（追加声明）
5. `project/backend/src/api/repair.rs`（新增）、`src/api/mod.rs`（追加声明）、`src/api/router.rs`（**仅追加**受保护分组注册）、`src/state.rs`（**仅最小装配**）
6. `project/backend/tests/repair_api.rs`（新增）
7. **仅当 C-R1 评审通过**：`project/backend/src/error.rs`（新增 `ErrorCode::RepairNotFound` 变体，补齐 `as_str`/`status_code` 两处穷尽分支）

> **公共文件扩展必须显式披露：** `src/error.rs`（若改）、`src/api/router.rs`、`src/state.rs`、4 个 `mod.rs` 属公共/共享文件；任何改动须在 S11 交付汇报中**逐文件显式声明**（改了什么、为什么、影响面）。

**禁止（越界红线）：**

1. 改写 `0001`/`0002`/`0003` 既有迁移；在迁移中写种子数据。
2. 修改 `project/docs/` 任何契约文档（本轮只提请评审，**不实际改写**）。
3. 修改前端（`project/frontend/**`）、`Dockerfile`、`deploy/compose.yaml`。
4. 新增任何未授权 crate（B5 预计**零新增依赖**；如确需新增，**先停下**并标注"需用户授权"）。
5. `todo!()` / `unimplemented!()` / `panic!()` 作为占位；把 SQLx 实体直接作为 API 响应（必须 DTO）。
6. 提供允许客户端任意设置 `status` 的通用 `PATCH` 接口；在 Handler 内承载业务状态机计算或直接拼 SQL。
7. 伪造迁移/测试/真实数据库执行结果（未执行项须标"阻塞/未执行"）。

**代码规模守则：** Handler ≤40 行且不含业务计算；普通文件 ≤400 行；SQL 全参数绑定（禁用 `sqlx::query!`）；注释解释"为什么"。

---

## 任务依赖图

```text
S1 分支基线确认（用户已裁定：直接 main）
      ↓
S2 报修数据迁移 0004（三张表 + 序列 + 约束 + 索引，无种子）
      ↓
S3 领域状态机纯规则 + 实体 + 端口 trait（domain/repair.rs、ports.rs、mod.rs）
      ↓
S4 仓储实现（infrastructure/repair_repo.rs，事务：条件更新 + 写事件）
      ↓
S5 应用服务 RepairService（application/repair.rs）
      ↓
S6 API 层：11 Handler + DTO + 前置校验层（api/repair.rs）
      ↓
S7 路由注册与状态装配（api/router.rs、state.rs、各 mod.rs）── 公共文件扩展披露
      ↓
S8 无库降级 API 集成测试（tests/repair_api.rs）
      ↓
S9 真实数据库验证（#[ignore] REP-01…REP-10；端口被拦下的可靠执行路径）
      ↓
S10 干净库迁移验证（0001→0004；容器内取证）
      ↓
S11 质量门槛与交付汇报
```

---

## S1. 分支与工作区基线确认（前置项，用户已裁定）

**目标：** 在**用户确认的**基线上开发，确保工作区干净、不误用未确认的基线。

**涉及文件：** 无（仅 Git 确认；不改动任何源码）。

**依赖：** 无（编码前置项）。

**说明：** 任务书原要求"从 `develop` 切 `feature/repair-*`，若 `develop` 不存在则停下报告"。实测仓库**不存在 `develop`**；用户已裁定沿用 B4-S1 的"**直接在主分支 `main` 开发**"。本项据此为**已裁定**，仅做落笔确认；若用户改判为 `feature/*`，则按新裁定切分支后再进入 S2。

### S1.1 确认基线分支

- [ ] 确认当前分支为 `main`、工作区干净（无未提交改动）
- [ ] 记录裁定依据："用户已裁定直接在主分支开发"（本阶段沿用，不再切 `feature/*`）
- [ ] 若用户提出改判（新建 `feature/repair` 等），**先停下**等待明确基线，不自行假定

**验收标准：** `git status` 干净；`git branch --show-current` 返回 `main`；基线裁定已记录。

**验证命令（可执行）：**

```bash
git branch -a
git status --short           # 期望：无输出（干净）
git branch --show-current    # 期望：main
```

---

## S2. 报修数据迁移 `0004_repair_entities.sql`（BE11 报修部分）

**目标：** 新增且仅新增一个迁移文件，建立报修分类、报修工单、工单事件三张表（含外键、受控约束、查询索引、工单编号序列），**不含种子数据**，不改写既有迁移。

**涉及文件：** `project/backend/migrations/0004_repair_entities.sql`（新增）。

**依赖：** S1。

**建表顺序约束：** `repair_categories` → `repair_tickets` → `repair_ticket_events`（后表外键引用前表，顺序错误将导致迁移失败）。

### S2.1 报修分类表 `repair_categories`

- [ ] 建表字段：`id uuid PK default gen_random_uuid()`、`school_id uuid NOT NULL FK→schools(id) ON DELETE RESTRICT`、`campus_id uuid FK→campuses(id) ON DELETE RESTRICT`（可空）、`name text NOT NULL`、`code text`（可空）、`enabled boolean NOT NULL default true`、`sort_order integer NOT NULL default 0`、`created_at/updated_at timestamptz NOT NULL default now()`
- [ ] 建索引 `idx_repair_categories_school_enabled(school_id, enabled, sort_order)`（对齐 `database.md` §7）
- [ ] 建唯一索引 `uq_repair_categories_school_name(school_id, name)`（学校范围名称唯一；**分类粒度待确认 R7**，校区粒度后置）

### S2.2 报修工单表 `repair_tickets`

- [ ] 建 `SEQ repair_ticket_no_seq`（`CREATE SEQUENCE IF NOT EXISTS`）为 `REP-YYYYMMDD-XXXX` 提供日序号（**格式待确认 R2**）
- [ ] 建表字段：`id uuid PK default gen_random_uuid()`、`ticket_no text NOT NULL UNIQUE`、`school_id uuid NOT NULL FK→schools(id)`、`campus_id uuid FK→campuses(id)`（可空）、`creator_id uuid NOT NULL FK→users(id) ON DELETE RESTRICT`、`category_id uuid NOT NULL FK→repair_categories(id) ON DELETE RESTRICT`、`building text NOT NULL`、`room text NOT NULL`、`location_detail text`（可空）、`description text NOT NULL`、`status text NOT NULL default 'submitted'`、`assignee_id uuid FK→users(id) ON DELETE SET NULL`（可空，本轮不驱动）、`client_request_id text`（可空，**幂等键待确认 R3**）、`created_at/updated_at timestamptz NOT NULL default now()`
- [ ] 加受控约束 `CHECK (status IN ('submitted','accepted','processing','pending_confirmation','completed','rejected','cancelled'))`（对齐 `api.md` §5.3）
- [ ] 加长度约束 `CHECK (char_length(building) BETWEEN 1 AND 200)`、`room` 同、`location_detail IS NULL OR char_length(location_detail) <= 200`、`CHECK (char_length(description) BETWEEN 1 AND 2000)`（**长度上限待确认 R10**，DB 与领域双层一致）
- [ ] 建索引 `idx_repair_tickets_creator_status_created(creator_id, status, created_at DESC)`（学生列表路径）
- [ ] 建索引 `idx_repair_tickets_scope_status_created(school_id, campus_id, status, created_at DESC)`（管理员列表路径）
- [ ] 建部分唯一索引 `uq_repair_tickets_client_request_id(client_request_id) WHERE client_request_id IS NOT NULL`（**仅当引入幂等键时**；R3 未定稿前保留结构但如实标注）

### S2.3 工单事件表 `repair_ticket_events`

- [ ] 建表字段：`id uuid PK default gen_random_uuid()`、`ticket_id uuid NOT NULL FK→repair_tickets(id) ON DELETE RESTRICT`、`operator_id uuid NOT NULL FK→users(id) ON DELETE RESTRICT`、`old_status text`（可空，创建事件为 `NULL`）、`new_status text NOT NULL`、`remark text`（可空）、`created_at timestamptz NOT NULL default now()`
- [ ] 加受控约束：`old_status IS NULL OR old_status IN (...七值)`、`new_status IN (...七值)`
- [ ] 建索引 `idx_repair_ticket_events_ticket_created(ticket_id, created_at)`（事件升序路径）
- [ ] 明确"事件只追加"语义（无 UPDATE/DELETE 路径；`ON DELETE RESTRICT` 阻止级联删除）

### S2.4 迁移规范自检

- [ ] 全部使用 `CREATE TABLE IF NOT EXISTS` / `CREATE INDEX IF NOT EXISTS` / `CREATE SEQUENCE IF NOT EXISTS`
- [ ] **不写入任何 `INSERT`**（无种子数据）；不创建本轮未使用的空表（附件/通知表禁止）
- [ ] **不改写** `0001`/`0002`/`0003`
- [ ] 外键删除策略：报修侧多为 `ON DELETE RESTRICT`，`assignee_id` 用 `SET NULL`（**与 `0003` 的 CASCADE 风格不同，属有意选择**，见 design §2.3.2，须在汇报中说明）

**验收标准：** 干净库按序执行 `0001`→`0004` 成功；三张表、序列、约束（`status` 七值、长度、`old/new_status`）与四类索引存在；迁移**不含任何种子数据**；`git diff --stat` 显示仅新增 `0004_*.sql`。

**验证命令（可执行，静态自检；迁移执行见 S10）：**

```bash
# 工作目录：project/backend
ls migrations/                                            # 期望：0001/0002/0003/0004 四个文件
grep -niE "^\s*insert|seed" migrations/0004_repair_entities.sql   # 期望：无匹配（无种子）
```

---

## S3. 领域状态机纯规则 + 实体 + 端口 trait（BE23–BE26 领域部分）

**目标：** 在 `domain` 层实现报修实体、受控状态枚举、允许/禁止迁移纯规则、字段规则与三个端口 trait；`domain` **不依赖** axum/sqlx/argon2（仅 `uuid`/`chrono`/`async-trait`）。

**涉及文件：**
- 新增 `project/backend/src/domain/repair.rs`
- 修改 `project/backend/src/domain/ports.rs`（追加端口 trait）
- 修改 `project/backend/src/domain/mod.rs`（追加 `pub mod repair;`）

**依赖：** S2（表结构决定字段）。

### S3.1 定义受控状态与迁移枚举

- [ ] 定义 `RepairStatus` 受控枚举：七值 `Submitted/Accepted/Processing/PendingConfirmation/Completed/Rejected/Cancelled`
- [ ] 实现 `RepairStatus::from_str`（仅接受七值字符串，非法 → `None`）、`as_str`（用于 DTO 序列化）、`is_terminal()`（`Completed`）
- [ ] 定义 `TransitionAction` 枚举：`Accept`/`Start`/`RequestConfirmation`/`ConfirmCompletion`（本轮 4 个动作）
- [ ] 定义 `ActorKind`（`StudentSelf`/`Admin`/`NonOwner` 等，由 `application` 依据 `AuthContext` 归约）

### S3.2 实现迁移判定纯函数

- [ ] `fn next_status(current: RepairStatus, action: TransitionAction, actor: ActorKind) -> Result<RepairStatus, RepairTransitionError>`：集中映射允许迁移矩阵（`submitted→accepted`、`accepted→processing`、`processing→pending_confirmation`、`pending_confirmation→completed`）
- [ ] 实现 `ActorKind` 的角色校验：受理/开始/请求确认 = `Admin`；确认完成 = `StudentSelf`（管理员不得代确认）
- [ ] 定义具名错误 `RepairTransitionError::{NotAllowed{from,to}, WrongActor, TerminalState}`；非法/跳级/倒退/终态再变更 → `NotAllowed`/`TerminalState`（**不 panic**）
- [ ] 注释说明允许/禁止迁移的**理由**（"为什么"，对齐 `development-rules.md` §5）

### S3.3 定义领域实体

- [ ] `RepairCategory { id, school_id, campus_id, name, code, enabled, sort_order }`
- [ ] `NewRepairTicket { category_id, campus_id, building, room, location_detail, description, client_request_id }`（创建命令载体）
- [ ] `RepairTicket { id, ticket_no, school_id, campus_id, creator_id, category_id, building, room, location_detail, description, status, assignee_id, created_at, updated_at }`
- [ ] `RepairTicketEvent { id, ticket_id, operator_id, old_status: Option<RepairStatus>, new_status: RepairStatus, remark, created_at }`
- [ ] 定义字段规则纯函数 `fn validate_create(cmd: &NewRepairTicket) -> Result<(), RepairFieldError>`：`category_id`/`building`/`description` 必填，`room` 必填性按 R10，长度上限与 DB CHECK 对齐（`building`/`room`/`location_detail` ≤200、`description` ≤2000）

### S3.4 追加三个仓储端口 trait（`domain/ports.rs`）

- [ ] `RepairCategoryRepo`：按用户可见范围查询 available（`enabled`）分类
- [ ] `RepairTicketRepo`：`find_by_id`、`list_by_creator`（+状态，分页）、`list_by_scope`（+筛选，分页）、**`create`（事务内插入工单 + 创建事件，返回编号）**、**`apply_transition`（事务内条件更新 + 写事件，返回可区分结果）**
- [ ] `RepairEventRepo`：`list_by_ticket`（按 `created_at` 升序）
- [ ] 定义迁移结果枚举（如 `TransitionOutcome { Applied, Conflict, NotFound }` / 创建结果 `CreateOutcome { Created(ticket_no), Conflict }`）
- [ ] 复用既有 `RepoError`/`RepoResult`（不新增错误类型）
- [ ] `domain/mod.rs` 追加 `pub mod repair;`

### S3.5 领域纯函数单元测试（无数据库）

- [ ] `#[cfg(test)]`：受控状态集合（7 值接收、非法字符串拒绝）
- [ ] **允许迁移矩阵**：`submitted→accepted`、`accepted→processing`、`processing→pending_confirmation`、`pending_confirmation→completed` 全部通过
- [ ] **禁止迁移矩阵**：跳级（`submitted→processing`）、倒退（`processing→accepted`）、终态再变更（`completed→*`）全部拒绝
- [ ] **角色不符**：学生执行管理员动作 / 管理员执行确认完成 → `WrongActor`
- [ ] **字段规则**：`building`/`description`/`category_id` 缺失 → 错误；长度上限生效
- [ ] **纯函数约束**：无需数据库即可运行

**验收标准：** `domain` 不出现 `axum`/`sqlx`/`argon2` 依赖；全部纯函数可独立单测；覆盖允许/禁止迁移矩阵、角色不符、字段规则。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo test --locked domain::repair
grep -rnE "axum|sqlx|argon2|reqwest" src/domain/repair.rs   # 期望：无匹配
```

---

## S4. 仓储实现 `infrastructure/repair_repo.rs`（BE23–BE26 存储部分）

**目标：** 用 SQLx **运行时 API** 实现三个端口 trait；复用既有 `pool_or_unavailable`/`map_db_error`/`is_unique_violation`；`db=None` 时返回 `Unavailable`（不 panic）；SQL **全参数绑定**（禁用 `sqlx::query!`）；创建与状态迁移用**事务**。

**涉及文件：**
- 新增 `project/backend/src/infrastructure/repair_repo.rs`
- 修改 `project/backend/src/infrastructure/mod.rs`（追加声明）

**依赖：** S3（端口 trait 已定义）。

### S4.1 分类仓储 `SqlxRepairCategoryRepo`

- [ ] `list_available(scope)`：一次查询取范围内 `enabled` 分类，`ORDER BY sort_order, name`；范围以 `school_id` 为主（`campus_id` 可选，R7）；全参数绑定
- [ ] **不返回**停用/越范围分类

### S4.2 工单读取仓储

- [ ] `find_by_id(ticket_id)`：取工单（含 `school_id`/`campus_id`/`creator_id` 用于隔离）；不存在返回 `None`（不泄露存在性）
- [ ] `list_by_creator(creator_id, status, page, page_size)`：`WHERE creator_id=$1 [AND status=$2] ORDER BY created_at DESC LIMIT/OFFSET`；`total` 另查 `COUNT(*)`（避免 N+1）
- [ ] `list_by_scope(school_id, campus_id, filters, page, page_size)`：范围 + 筛选（`status`/`category_id`/`created_from`/`created_to`）；排序白名单 `created_at DESC`
- [ ] 行→领域实体映射（新建 `sqlx::FromRow` 行结构，**绝不用作 API 响应**）；`status` 文本经 `RepairStatus::from_str` 解析（DB CHECK 已保证合法）

### S4.3 工单写入仓储（事务，"改状态 + 写事件"原子）

- [ ] `create(cmd, ctx)`：`pool.begin()` → `INSERT repair_tickets(...)`（`ticket_no` 由序列 + 日期生成；若引入幂等键则 `ON CONFLICT (client_request_id) DO NOTHING`）→ `INSERT repair_ticket_events(ticket_id, operator_id, old_status=NULL, new_status='submitted')` → `commit()`；返回 `Created(ticket_no)` 或 `Conflict`（幂等命中，可区分编号冲突/幂等冲突）
- [ ] `apply_transition(ticket_id, expected_from, to_status, operator_id, remark)`：`pool.begin()` → `SELECT 工单（含归属/范围）` 判可见性 → `UPDATE repair_tickets SET status=$3, updated_at=now() WHERE id=$1 AND status=$2` → 按 `rows_affected()`：0 行则再查是否存在以区分 `NotFound`/`Conflict`；命中则 `INSERT event(old=$2, new=$3, operator)` → `commit()` → 返回 `Applied`/`Conflict`/`NotFound`
- [ ] **事务边界在仓储内**；任一步失败即回滚——**禁止出现"状态已改但无事件"或"有事件但状态未改"**
- [ ] 唯一冲突识别复用 `is_unique_violation`（SQLSTATE `23505`）

### S4.4 事件仓储 `SqlxRepairEventRepo`

- [ ] `list_by_ticket(ticket_id)`：`WHERE ticket_id=$1 ORDER BY created_at ASC`（升序）
- [ ] 仅只读；无 UPDATE/DELETE 路径

### S4.5 降级与安全自检

- [ ] 三个仓储均以 `pool_or_unavailable(&self.pool)?` 开头（`db=None` → `Unavailable`）
- [ ] 全部 SQL 使用 `.bind(...)`，**无字符串拼接**
- [ ] **禁用** `sqlx::query!`/`query_as!` 编译期宏

**验收标准：** `cargo check --locked` 通过；SQL 全参数绑定；`db=None` → `Unavailable`（映射 503）；事务内"条件更新按影响行数判定冲突"成立；事件仅 INSERT。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
grep -nE "query!|query_as!|format!\(\"SELECT|format!\(\"INSERT" src/infrastructure/repair_repo.rs   # 期望：无匹配
grep -nE "\.begin\(\)|commit\(\)" src/infrastructure/repair_repo.rs   # 期望：命中（事务存在）
```

---

## S5. 应用服务 `application/repair.rs`（BE22–BE26 编排）

**目标：** `RepairService` 编排 7 类用例（分类查询 / 创建 / 本人列表 / 范围列表 / 详情 / 事件 / 状态迁移）；统一错误语义；强制**数据隔离**；只返回领域视图（**不返回 SQLx 实体**）。

**涉及文件：**
- 新增 `project/backend/src/application/repair.rs`
- 修改 `project/backend/src/application/mod.rs`（追加声明）

**依赖：** S4（仓储实现就绪）。

### S5.1 定义 `RepairService` 与领域视图

- [ ] 定义 `RepairService`（持 `Arc<dyn RepairCategoryRepo>`/`Arc<dyn RepairTicketRepo>`/`Arc<dyn RepairEventRepo>`；`Clone`/`Send`/`Sync`）
- [ ] 定义领域视图 `CategoryView`/`CreatedView`/`RepairView`/`RepairDetailView`/`EventView`/`Page<T>`（供 `api` 层 DTO 转换；**不暴露 SQLx 实体**）

### S5.2 实现用例方法

- [ ] `list_categories(actor)`：按 `actor.school_id`（+可选 campus）取可用分类
- [ ] `create(cmd, actor)`：域字段校验 → **分类可用性校验（存在 + `enabled` + 范围）** → 事务内建单 + 写创建事件；`creator_id`/`school_id`/`campus_id` 一律取 `actor`（**禁止请求体身份/范围**）
- [ ] `list_mine(actor, filter)`：恒以 `creator_id = actor.user_id` 过滤
- [ ] `list_scope(actor, filter)`：先判 `actor.is_admin()`（学生 → 403），范围筛选不得越权（**越范围 `school_id` 口径待确认 R15**）
- [ ] `get_one(ticket_id, actor)`：**按角色分派可见性**——学生判本人（`can_access_self`/`creator_id==user_id`），管理员判 `can_manage_scope`（越权 403/404，**口径待确认 R4**）
- [ ] `list_events(ticket_id, actor)`：可见性同 `get_one`，再按 `ticket_id` 升序取事件
- [ ] `transition(ticket_id, action, actor)`：**先判可见性/权限（403/404）→ 再判状态迁移（domain 纯函数，409）**；事务内条件更新 + 写事件；操作者 = `actor.user_id`

### S5.3 统一错误映射（扩展 `map_repo_error`）

- [ ] `RepoError::Unavailable` → `AppError::service_unavailable`（503）
- [ ] `RepoError::Conflict` → `AppError::coded(ErrorCode::Conflict)`（409，幂等/重复）
- [ ] `RepoError::Database(detail)` → `tracing::error!` + `AppError::internal`（500，脱敏，**不泄露 SQL**）
- [ ] `TransitionOutcome::Conflict` → `AppError::coded(ErrorCode::InvalidStateTransition)`（409）
- [ ] `TransitionOutcome::NotFound` → `AppError::not_found`（404；C-R1 评审后改 `RepairNotFound`）
- [ ] 越权（非本人/越范围/非管理员）→ `AppError::forbidden`（403）
- [ ] 字段规则失败 → `AppError::validation`（400，含 `details`）
- [ ] 分类不可用 → 404（与"不可见"一致）或 422（**口径待确认 R12**，须一致）

**验收标准：** 业务逻辑（状态机/隔离/校验）**不在 Handler**，全在 `application`/`domain`；越权与状态冲突返回受控错误；`db=None` → 503 而非 panic；**不返回 SQLx 实体**。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
```

---

## S6. API 层：11 Handler + DTO + 前置校验层（`api/repair.rs`）

**目标：** 实现 11 个薄 Handler（≤40 行且不含业务计算）、请求/响应 DTO（对齐 `api.md` §5），并（可选）实现查询串/路径段前置校验层，使非法参数在**鉴权前** fail-fast 400。

**涉及文件：**
- 新增 `project/backend/src/api/repair.rs`
- 修改 `project/backend/src/api/mod.rs`（追加 `pub mod repair;`）

**依赖：** S5（应用服务就绪）。

### S6.1 定义请求 DTO

- [ ] `RepairCreateRequest { category_id: Uuid, campus_id: Option<Uuid>, building: String, room: String, location_detail: Option<String>, description: String, attachment_ids: Option<Vec<Uuid>> }`（`attachment_ids` **本轮不校验/不落库**，R6）
- [ ] `RepairListQuery { status: Option<String>, page: Option<u32>, page_size: Option<u32> }`（学生）
- [ ] `AdminRepairListQuery { status, school_id, campus_id, category_id, created_from, created_to, page, page_size }`（管理员）
- [ ] 引入自定义提取器 `ApiJson<T>`（`FromRequest`）：把 axum `JsonRejection` 映射为 `AppError::validation`（400 + `details`），**避免默认拒绝体破坏统一包络**（design §2.4.5）

### S6.2 定义响应 DTO（严格对齐 `api.md` §5 / design §2.5.1；字段名 C-R2/C-R3/C-R4/C-R5 待评审）

- [ ] `RepairCategoryDto { id, name, code?, sort_order? }`
- [ ] `RepairCreatedDto { id, ticket_no, status, category_id, building, room, created_at }`（创建 201）
- [ ] `RepairTicketDto { id, ticket_no, status, category_id, building, room, created_at, ... }`（列表项）
- [ ] `RepairTicketDetailDto { id, ticket_no, status, category, school_id, campus_id, creator_id, building, room, location_detail, description, assignee_id?, created_at, updated_at }`
- [ ] `RepairEventDto { id, operator_id, old_status, new_status, remark, created_at }` + `RepairEventsDto { items: Vec<RepairEventDto> }`
- [ ] `PageDto<T> { items, page, page_size, total }`（列表外层结构，对齐 `api.md` §1.2）
- [ ] **禁止直接序列化 SQLx 实体**——必须经显式 DTO 映射（`to_*` 函数）

### S6.3 实现 11 个薄 Handler（身份仅取 `AuthContext`）

- [ ] `list_repair_categories`（GET `/repair-categories`，登录用户）
- [ ] `create_repair`（POST `/repairs`，学生；返回 **201** `ApiResponse::created`）
- [ ] `list_my_repairs`（GET `/repairs`，学生）
- [ ] `get_repair`（GET `/repairs/{ticket_id}`，本人/授权管理员）
- [ ] `list_repair_events`（GET `/repairs/{ticket_id}/events`，本人/授权管理员）
- [ ] `confirm_completion`（POST `/repairs/{ticket_id}/confirm-completion`，本人）
- [ ] `admin_list_repairs`（GET `/admin/repairs`，服务管理员）
- [ ] `admin_get_repair`（GET `/admin/repairs/{ticket_id}`，服务管理员）
- [ ] `accept_repair`（POST `/admin/repairs/{ticket_id}/accept`）
- [ ] `start_repair`（POST `/admin/repairs/{ticket_id}/start`）
- [ ] `request_confirmation`（POST `/admin/repairs/{ticket_id}/request-confirmation`）
- [ ] 每个 Handler：解析参数 → 调用服务 → DTO 转换 → `ApiResponse`（≤40 行，无状态机计算）
- [ ] **未读取**请求体/查询参数中的 `user_id`/`creator_id`/角色/`school_id`（身份仅来自 `AuthContext`）
- [ ] 错误统一经 `AppError::into_api(request_id)` 出口

### S6.4 前置校验层（可选，同构 `validate_schedule_query`）

- [ ] `validate_repair_request(request, next)`：校验查询串（`status` 受控值、`page`/`page_size`、`created_from`/`created_to` 日期格式、`school_id`/`campus_id`/`category_id` UUID）与路径段（`ticket_id` UUID）；非法 → 鉴权前 400
- [ ] **仅作用于报修子 Router**，不影响既有层序
- [ ] 无效路径段 `ticket_id`：非法 UUID → 400（**或 404，口径待确认 R4，须一致**）

**验收标准：** Handler ≤40 行且无业务状态机计算；11 个端点路径/方法/权限/参数与 `api.md` §5.1 一致；成功响应为 `code/message/data/request_id`（无 `success`）；创建用 201；`cargo check --locked` 通过。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
```

---

## S7. 路由注册与状态装配（`router.rs`、`state.rs`、各 `mod.rs`）——公共文件扩展

**目标：** 在 `api/router.rs` 的**受保护分组**新增 11 条路由（复用既有 `auth_guard`，不改公开路由与中间件顺序）；在 `state.rs` **仅最小装配** `repair: Arc<RepairService>`；补齐 4 个 `mod.rs` 声明。

**涉及文件：**
- 修改 `project/backend/src/api/router.rs`（**仅追加**受保护分组注册）
- 修改 `project/backend/src/state.rs`（**仅新增** `repair` 字段与装配）
- 修改 `src/api/mod.rs`、`src/application/mod.rs`、`src/infrastructure/mod.rs`、`src/domain/mod.rs`（各追加一行声明）

**依赖：** S6（Handler/DTO 就绪）。

### S7.1 新增报修子 Router 并注册进受保护分组

- [ ] 新增 `repair_routes` 子 Router：11 条 `.route(...)`（路径见 S6.3）
- [ ] 叠加 `route_layer(from_fn_with_state(state.clone(), auth_guard))` +（可选）`route_layer(from_fn(repair::validate_repair_request))`（层序语义与 `schedule_routes` 一致：先鉴权，再最外层前置校验）
- [ ] `api = public.merge(protected).merge(schedule_routes).merge(repair_routes)`（**合并顺序不改既有**）
- [ ] **不改动** `public` 分组（`/health*`、`/auth/login`、`/auth/captcha`、`/auth/register`、`PATCH /me` 显式 404）、`protected`/`schedule_routes` 既有层序、`fallback(not_found)`、其余全局 layer 顺序

### S7.2 `state.rs` 最小装配

- [ ] 在 `AppState` 新增只读字段 `pub repair: Arc<RepairService>`
- [ ] 装配 `SqlxRepairCategoryRepo`/`SqlxRepairTicketRepo`/`SqlxRepairEventRepo`（持 `db.clone()`）并注入 `RepairService`
- [ ] **不改动** 既有 `config`/`db`/`auth`/`schedule`/`captcha` 字段语义与构造顺序
- [ ] `db=None` 时不 panic（仓储调用期才返回 `Unavailable`）

### S7.3 错误码扩展（**仅当 C-R1 评审通过**；否则暂用通用 `NotFound`）

- [ ] **前置**：先提请评审 C-R1（`REPAIR_NOT_FOUND`）；未通过则**不改** `error.rs`，404 统一用 `ErrorCode::NotFound`
- [ ] 评审通过后：在 `ErrorCode` 新增 `RepairNotFound` 变体，补齐 `as_str`→`"REPAIR_NOT_FOUND"` 与 `status_code`→404 **两处穷尽分支**（否则编译不通过）
- [ ] 该改动属**公共文件扩展**，须在 S11 汇报显式披露

**验收标准：** `router.rs` 仅新增报修注册、既有路由与层序**零改动**；`state.rs` 最小 diff（仅新增 `repair` 装配）；11 条路由均受 `auth_guard` 保护；`cargo check --locked` 通过。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --locked
git diff -- src/api/router.rs      # 期望：仅新增 repair 子 Router 与 merge
git diff --stat -- src/state.rs    # 期望：小范围新增
```

---

## S8. 无库降级 API 集成测试 `tests/repair_api.rs`

**目标：** 复刻 `tests/schedule_api.rs` 的 `test_state()`（死端口）+ `spawn_server()`（`127.0.0.1:0` + `axum::serve` + `reqwest`）范式，覆盖**可执行（无库）**断言；真实库用例以 `#[ignore]` 标注。

**涉及文件：** 新增 `project/backend/tests/repair_api.rs`。

**依赖：** S7（完整装配可路由）。

> **如实标注（重要）：** 无数据库时**无法完成鉴权**，故"缺必填字段 400""越权 403/404""状态冲突 409"**不能在无库场景断言**，须在真实库场景验证（S9）——**不得伪报为无库通过**。此处仅断言 401 / 前置 400 / 503 / fallback 404 / 回归。

### S8.1 搭建测试脚手架（无库降级）

- [ ] 复刻 `test_state()`：`DATABASE_URL` 指向 `127.0.0.1:59999`（未监听）、`DATABASE_CONNECT_TIMEOUT_SECONDS=1`、`CAPTCHA_ENABLED=false`
- [ ] 复刻 `spawn_server()`：`build_router(test_state())` + `TcpListener::bind("127.0.0.1:0")` + `axum::serve` + `reqwest`

### S8.2 无库降级用例（可执行）

- [ ] **未登录 401**：11 个端点无 `Authorization` → 401 `UNAUTHORIZED`（含统一包络 + `request_id`）
- [ ] **参数错误 400**（依赖 S6.4 前置校验层，在鉴权前 fail-fast）：非法 `status`、非法 `ticket_id`（非 UUID）、非法 `page`/`page_size`、`created_from` 非日期 → 400 `VALIDATION_ERROR`（含 `details`）
- [ ] **数据库不可用 503**：携带形态合法令牌（如 64 位十六进制）访问 11 个端点 → 503 `SERVICE_UNAVAILABLE`，**不 panic**，含统一包络 + `request_id`
- [ ] **不存在通用 `PATCH`**：`PATCH /repairs/{ticket_id}`、`PATCH /admin/repairs/{ticket_id}` 等未注册路径 → fallback 统一 404（无 401，对齐 `api.md` §5.3 禁止项）
- [ ] **回归**：`/health` 200；`/schedule/current` 等既有端点行为不变

### S8.3 `#[ignore]` 真实数据库用例（起草，实执行归 S9）

- [ ] 标注 `#[ignore = "requires real PostgreSQL (campuslife-db) via DATABASE_URL env"]`
- [ ] 用例**合并为一个**（避免并发用例互相干扰），含 `purge_fixtures` 自清理、自建 fixture（**含 school 范围管理员**，因 `demo_service_admin` 为 global）
- [ ] 起草 REP-01…REP-10（判据见 S9）与补充项（分类隔离 / 管理员范围隔离 / 事件不可变升序 / 事务原子性）

**验收标准：** 无库降级用例全部通过；`#[ignore]` 用例已起草并正确标注；测试用随机端口（`127.0.0.1:0`），不复用固定端口。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo test --locked --test repair_api              # 无库降级用例（不含 #[ignore]）
grep -n "requires real PostgreSQL" tests/repair_api.rs   # 期望：命中（标注存在）
```

---

## S9. 真实数据库验证（`#[ignore]` REP-01…REP-10）【需真实容器/数据库】

**目标：** 对**正在运行的 `campuslife-db`** 实执行 `#[ignore]` 用例并记录真实结果；覆盖 REP-01…REP-10 与补充项。

**涉及文件：** 无源码改动（仅执行与取证）；如需演示数据，可新增独立 fixture（不扩 `seed_demo` 为默认，见 R11）。

**依赖：** S8；需 `campuslife-db` 容器可达 + 自建 fixture。

### S9.1 可靠执行路径（**端口映射被沙箱拦截前提**）

> **关键约束：** 宿主→Docker 端口映射被沙箱统一拦截（含高位端口），**不得在宿主经 `127.0.0.1:5432` 直连**（既有 B4-S1 方式存在连到宿主实例而非容器的风险）。真实库用例须让**测试进程与数据库处于同一容器网络**，或改用容器内取证通道。

**执行方式（按可靠性排序）：**

- [ ] **方式 A（首选，容器网络内运行测试进程）**：将测试进程加入 compose 网络，以服务名 `db` 寻址数据库：
  ```bash
  # 先确认 compose 网络名（通常为 deploy_default）
  docker network ls | grep deploy
  # 在仓库根目录挂载 backend 源码到带 Rust 工具链的容器，在 compose 网络内运行（DATABASE_URL 以服务名 db 寻址）
  DOCKER_BUILDKIT=0 docker run --rm --network deploy_default \
    -v "$PWD/project/backend:/work" -w /work rust:1.90-bookworm \
    sh -c 'cargo test --locked --test repair_api -- --ignored'
  #   （DATABASE_URL 通过 -e 传入：postgres://campuslife:change_me@db:5432/campuslife）
  ```
  > 若 `campuslife-backend` 镜像内含 Rust 工具链，亦可用 `docker exec -e DATABASE_URL=...@db:5432/campuslife campuslife-backend cargo test --locked --test repair_api -- --ignored`；**执行前先确认镜像是否含 cargo**，否则退回方式 A。

- [ ] **方式 B（容器内取证通道，独立核对）**：经 `docker exec` 直接核对迁移与数据（不经宿主端口）：
  ```bash
  docker exec campuslife-db psql -U campuslife -d campuslife -c "\dt"
  docker exec campuslife-db psql -U campuslife -d campuslife \
    -c "SELECT version FROM _sqlx_migrations ORDER BY version;"
  docker exec campuslife-db psql -U campuslife -d campuslife \
    -c "SELECT id, ticket_no, status FROM repair_tickets ORDER BY created_at DESC LIMIT 5;"
  ```

- [ ] **目标实例确认（防 5432 多实例混淆）**：本机 5432 可能另有宿主 PostgreSQL 18；核对数据前**必须先确认目标实例**：
  ```bash
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT current_database(), inet_server_port(), version();"
  ```
  > 以该输出为准；**禁止**仅凭宿主 `127.0.0.1:5432` 判定。

### S9.2 `#[ignore]` 用例覆盖与判据

- [ ] REP-01 学生提交有效报修 → **201** + 工单编号；状态 `submitted`；事件表存在创建事件（`old_status=null`）
- [ ] REP-02 必填位置缺失 → 400 `VALIDATION_ERROR`（`details` 含字段）
- [ ] REP-03 学生查看本人列表 → 仅本人工单（不含他人工单）
- [ ] REP-04 学生访问他人工单 → 拒绝（403/404，**口径待确认 R4**）
- [ ] REP-05 管理员受理 → `submitted→accepted`；新增事件（old/new/operator）
- [ ] REP-06 管理员开始处理 → `accepted→processing`；新增事件
- [ ] REP-07 请求学生确认 → `processing→pending_confirmation`；新增事件
- [ ] REP-08 学生确认完成 → `pending_confirmation→completed`；新增事件
- [ ] REP-09 非法状态跳转 → 409 `INVALID_STATE_TRANSITION`；**状态与事件均不变**
- [ ] REP-10 重复创建请求 → 幂等（返回已有工单）或明确 409；**不产生重复工单**（**幂等键待确认 R3**）
- [ ] 补充：分类隔离（仅范围内 `enabled`）
- [ ] 补充：管理员范围隔离（自建 school 范围管理员不返回/不操作越范围工单）
- [ ] 补充：事件不可变且升序（多次迁移后事件集合单调增加、按 `created_at` 升序）
- [ ] 补充：事务原子性（构造事件写入失败场景或断言实现路径，确认状态未前进、无残留事件）

### S9.3 取证与标注

- [ ] 记录真实输出摘要（通过/失败用例、关键断言、`request_id`、`ticket_no`）
- [ ] 未执行或被 fixture/环境阻塞项**如实标注"阻塞/未执行"**，**严禁**声称"应该能过"
- [ ] 依赖未定稿决策的断言（R3 幂等键 / R4 越权口径 / R8 响应字段 / R12 分类不可用码）标"口径待确认"

**验收标准：** `#[ignore]` 用例对运行中 `campuslife-db` **实执行一次**并记录真实结果；目标实例经 `docker exec` 确认；未执行项如实标注。

**验证命令（需真实容器/数据库）：**

```bash
# 首选：容器网络内运行（示例，网络名/镜像按实际调整）
DOCKER_BUILDKIT=0 docker run --rm --network deploy_default \
  -e DATABASE_URL="postgres://campuslife:change_me@db:5432/campuslife" \
  -v "$PWD/project/backend:/work" -w /work rust:1.90-bookworm \
  cargo test --locked --test repair_api -- --ignored

# 独立取证（不经宿主端口）
docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT current_database(), inet_server_port();"
```

> **构建若走 buildx 因锁文件权限失败，改用 legacy builder：** `DOCKER_BUILDKIT=0 docker compose -f deploy/compose.yaml build`。
> **写 YAML/含特殊字符脚本时**：Write 工具校验器有缺陷，可先写 `.txt` 再重命名，或改用 heredoc。

---

## S10. 干净库迁移验证（`0001`→`0004`）【需真实容器/数据库】

**目标：** 在重建的干净库上按序执行 `0001`→`0004`，确认建表/外键/约束/索引齐全、`/api/v1/health` 200、既有功能无回归。

**涉及文件：** 无源码改动（仅执行与取证）。

**依赖：** S9（迁移已随 `run_migrations` 编译期嵌入）。

### S10.1 重建干净库并触发迁移

- [ ] `docker compose -f deploy/compose.yaml down -v` 后 `up -d`，确认容器 `healthy`
- [ ] 启动后端触发 `run_migrations`（启动时统一执行，`src/infrastructure/database.rs:22-24`；**无需新增迁移调用**）
- [ ] 确认 `0001`→`0004` 依序成功、无错误

### S10.2 结构与探活取证

- [ ] `\dt` 确认含三张 `repair_*` 表（`docker exec campuslife-db psql`）
- [ ] `SELECT version FROM _sqlx_migrations ORDER BY version;` 确认含 `0004`
- [ ] 核对三张表的外键、`status` 受控约束、长度约束、四类索引
- [ ] `GET /api/v1/health` → 200
- [ ] 既有功能（`/me`、`/auth/login`、课表端点）无回归

**验收标准：** 干净库按序 `0001`→`0004` 成功；三张表与约束/索引建立；health 200；无回归。Docker daemon 不可达时如实标注"阻塞/未执行"。

**验证命令（需真实容器/数据库）：**

```bash
# 工作目录：仓库根
docker compose -f deploy/compose.yaml down -v
docker compose -f deploy/compose.yaml up -d
docker exec campuslife-db psql -U campuslife -d campuslife -c "\dt"
docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT version FROM _sqlx_migrations ORDER BY version;"
curl -fsS http://127.0.0.1:8080/api/v1/health    # 期望：200（宿主→容器 8080 若被拦，改用 docker exec 容器内 curl）
docker compose -f deploy/compose.yaml config     # 静态校验（不启容器）
```

---

## S11. 质量门槛与交付汇报

**目标：** 通过全部门槛命令，产出结构化交付汇报，自检无越界改动，显式披露公共文件扩展。

**涉及文件：** 无源码改动（仅执行与汇报）。

**依赖：** S1–S10。

### S11.1 质量门槛

- [ ] `cargo fmt --all --check` 通过
- [ ] `cargo check --locked` 通过
- [ ] `cargo test --locked` 通过（含 `domain::repair` 单测、`tests/repair_api.rs` 无库降级用例）
- [ ] 代码规模守则自检：Handler ≤40 行且无业务计算；普通文件 ≤400 行；SQL 全参数绑定；注释解释"为什么"

### S11.2 越界改动自检

- [ ] `git diff --stat` 确认改动**仅限**允许范围（见下）；未改动 `project/docs/`、前端、`Dockerfile`/compose、`0001`–`0003`、既有 `health`/`auth`/`schedule` 路由与中间件顺序
- [ ] 确认未新增任何 crate（`Cargo.toml`/`Cargo.lock` 无依赖变更）；`.env`/`target/` 未被提交
- [ ] **公共文件扩展显式披露**：逐文件声明 `src/api/router.rs`、`src/state.rs`、4 个 `mod.rs`、以及（若改）`src/error.rs` 的改动内容、理由与影响面

### S11.3 结构化交付汇报（缺一不可）

- [ ] ① 文件清单及职责（区分新增/追加）
- [ ] ② 实际命令与真实输出摘要（区分"编译/格式"、"无库降级测试"、"真实库测试"、"干净库迁移"**四类结论**）
- [ ] ③ 与 `api.md` §5 逐字段对照（11 端点路径/方法/权限/参数/响应字段，`status` 仅七值）
- [ ] ④ 未解决问题与假设（含全部待确认项 R1–R19 与契约拟改点 C-R1–C-R11）
- [ ] ⑤ `git diff --stat` 自检确认无越界改动
- [ ] ⑥ 明确列出改动的每个文件（对齐用户偏好：语义化命名、实测证据、中文说明）

**验收标准：** 三项门槛命令全通过；汇报六要素齐备且四类验证结论**分别标注**；`git diff --stat` 无越界改动。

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
| 编译与格式 | S11.1 | **可执行**（不依赖沙箱） | `cargo fmt --all --check` / `cargo check --locked` |
| 领域状态机单测 | S3.5 | **可执行**（无需数据库） | `cargo test --locked domain::repair` |
| 无库降级 API 测试 | S8.2 | **可执行**（死端口模式） | `cargo test --locked --test repair_api` |
| 真实库 `#[ignore]` 用例 | S9.2 | **需真实容器/数据库**（端口被拦→容器网络内运行 + `docker exec` 取证） | 见 S9 方式 A / 方式 B |
| 干净库迁移验证 | S10 | **需真实容器/数据库** | `docker compose -f deploy/compose.yaml down -v && up -d` + `docker exec ... psql` |
| 容器编排静态校验 | S10 | **可执行** | `docker compose -f deploy/compose.yaml config` |
| 越界改动自检 | S11.2 | **可执行** | `git diff --stat` / `git status --short` |

> **恢复/阻塞条件：** 若 Docker daemon 不可达 → S9/S10 依赖真实库的项**阻塞**，须如实标注"阻塞/未执行"，不得伪报（`testing.md` §1）。演示 fixture 未提供时，S9 中依赖报修数据的用例阻塞于"缺演示数据"。

---

## 本轮不做项（Out of Scope）

1. `POST /api/v1/repairs/{ticket_id}/cancel`（学生取消）、`POST /api/v1/admin/repairs/{ticket_id}/reject`（退回）、`.../assign`（分派）、`.../reopen`（重开）→ 均 P1，延后下一批（`api.md` §5.1、§14 P1）。
2. 报修**附件上传**（`attachment_ids` 落库与文件校验、`api.md` §12 上传约定）→ 本轮不实现（P1）；`attachment_ids` 是否预留见 R6。
3. **Agent 待确认动作**与 `create_repair_ticket` 工具（BE41/BE42）→ 本轮仅保证服务能力可复用；Agent 不得绕过确认建单。
4. 报修分类/工单的**管理端写接口**（创建/编辑/停用分类、改派、备注模板）→ 延后。
5. `GET /api/v1/me/dashboard` 首页聚合（BE21，含 `repair_summary`）→ 延后。
6. 通知/消息推送（工单状态变更通知）→ 延后 B8。
7. `GET /api/v1/admin/statistics/overview` 等管理端统计 → 延后。
8. **BE19 课程 CRUD、BE20 课表导入、B6 AI Provider、B7 RAG/Agent**、前端页面与 Mock → 其他批次/前端负责。
9. 实际后勤系统对接（D11，BLOCKED）→ 本轮以可运行原型为准，**不声称已对接**。
10. `0001`/`0002`/`0003` 改写、`project/docs/` 任何契约文档、`Dockerfile`/compose 的修改 → 禁止。
11. 任何种子数据写入 migration（对齐 `database.md` §9：种子独立脚本、标注 demo）。

---

## 待确认决策点（保持"待确认"，不得擅自定稿）

| 编号 | 事项 | 状态 | 对本轮的影响 | 建议默认（待用户确认） |
|---|---|---|---|---|
| **R1** | 特性分支基线（仓库无 `develop`） | **已裁定** | 决定开发分支 | 用户已裁定**直接在主分支 `main` 开发**（沿用 B4-S1）；如改判 `feature/repair` 由用户明确（S1 会重新裁定） |
| **R2** | `ticket_no` 格式 | **缺失输入** | 创建响应编号形态与唯一性 | 建议 `REP-YYYYMMDD-XXXX`（日期 + 序列），DB 唯一（S2.2） |
| **R3** | 是否引入 `client_request_id` 幂等键 | **缺失输入** | 创建请求字段、工单列、唯一约束、REP-10 实现 | 建议**引入**（对齐 `api.md` §13.7 与 §7.2 用法）；未引入则以"短窗口重复内容去重"或 409 兜底 |
| **R4** | 越权口径（403 vs 404） | **缺失输入** | 学生访问他人工单、管理员越范围、非法 `ticket_id` 的错误码 | 建议**已认证但无权 → 403**；不存在/不可见 → 404；**列表/详情/事件/动作一致** |
| **R5** | 学生访问管理端端点口径 | **缺失输入** | AUTH-04 断言 | 建议 403 `FORBIDDEN`（与 R4 一致） |
| **R6** | `attachment_ids` 是否预留 | **缺失输入** | 请求 DTO 字段与校验 | 建议**保留字段但忽略/不落库**（不错误接受为"已存储"），附件延后 |
| **R7** | 分类范围粒度（学校/校区） | **缺失输入** | 分类表归属字段与可见性判定 | 建议**以学校为主**（`school_id` 必填，`campus_id` 可选）；因 `CurrentUser.campus_id` 恒 `None`，校区粒度暂不可判定 |
| **R8** | 分类/创建/详情/事件四类响应字段（`api.md` §5 缺示例） | **契约缺失** | 四个端点输出字段 | 按 design §2.5.1 最小实现（见 S6.2），须与前端/契约对齐后定稿 |
| **R9** | 列表外层结构（`items/page/page_size/total`） | **契约一致** | 列表响应结构 | 直接采用 `api.md` §1.2 |
| **R10** | `room` 必填性 与 各字段长度上限 | **缺失输入** | 400 触发点 | 建议 `building`/`description`/`room` 必填；`building`/`room`/`location_detail` ≤200、`description` ≤2000 |
| **R11** | 是否扩展 `seed_demo` 提供报修演示数据 | **缺失输入** | 影响真实库端到端便利性 | 建议**独立 fixture**（或扩展 `seed_demo`）：demo 分类 + 可选 demo 工单；标注 demo、可重复装载 |
| **R12** | 分类不可用错误码 | **缺失输入** | 创建时分类无效的码 | 建议 404（与"不可见"一致）或 422；**须一致** |
| **R13** | 状态冲突码分工 | **两者已在 `ErrorCode`** | 409 的 `error_code` | 建议**非法迁移 → `INVALID_STATE_TRANSITION`**；重复提交/通用 → `CONFLICT` |
| **R14** | 幂等/重复提交响应语义（幂等 200 vs 409） | **缺失输入** | REP-10 断言与前端处理 | 建议：重复**创建** → 返回已有工单（200/201 或 409，须一致）；重复**迁移** → 409 或幂等 200（须一致） |
| **R15** | 管理员列表传入越范围 `school_id`（403 vs 空） | **缺失输入** | AUTH-06 断言 | 建议 403 `FORBIDDEN`（显式越权），或返回空（隐式过滤）；**须一致** |
| **R16** | `created_from`/`created_to` 时区口径 | **缺失输入** | 日期边界过滤 | 建议按学校时区（`schools.timezone`，默认 `Asia/Shanghai`）或 UTC；**须一致并说明** |
| **R17** | 是否新增报修领域细分码（`REPAIR_*`） | **缺失输入** | `ErrorCode` 扩展 | 建议至少登记 `REPAIR_NOT_FOUND`（C-R1）；其余按需 |
| **R19** | 管理端精确角色（是否含 `knowledge_admin`） | **缺失输入** | AUTH-04/管理端权限口径 | 建议报修管理端仅 `service_admin`/`system_admin` 可操作（`can_manage_scope` 现纳入了 `KnowledgeAdmin`） |
| **D11** | 实际后勤工单对接 | **BLOCKED** | 本轮不涉及 | 保持 BLOCKED；不声称已对接 |
| **D03** | 单校/双校数据范围 | OPEN | 学校范围隔离测试 | 默认严格隔离；fixture 覆盖多学校验证隔离 |
| **0004 编号** | migration 序号与文件名 | 需求为 `0004_repair_entities.sql` | 决定新增迁移命名 | `0004_repair_entities.sql`（编号由后端负责人最终确认） |

### 契约拟改点（**待评审，本轮不改文档**，仅提请）

| 编号 | 契约文件 | 拟改点 | 现状 | 是否须先落地 |
|---|---|---|---|---|
| **C-R1** | `api.md` §1.3/§1.4 + `src/error.rs` | 错误示例已用 `"error_code": "REPAIR_NOT_FOUND"`，但 §1.4 未登记、`ErrorCode` 无变体 | 示例与登记表不一致，代码无法产出该码 | **是**（否则 404 无法与示例一致；未评审前暂用通用 `NotFound`） |
| **C-R2** | `api.md` §5.2 | 创建成功响应仅文字"201 + 工单编号"，无示例/编号字段名 | 字段名未定 | 否（先按 R8 最小实现，编号字段建议 `ticket_no`） |
| **C-R3/C-R4/C-R5** | `api.md` §5 | 分类/详情/事件响应无示例 | 字段未定 | 否 |
| **C-R6** | `api.md` §5.2/§13.7 | 报修创建未明确幂等键名 | 幂等键语义未登记 | 否（按 R3/R14） |
| **C-R7** | `api.md` §5.4 | 管理员筛选越权口径未明确 | 断言口径未定 | 否（按 R15） |
| **C-R8** | `database.md` §2 | 工单位置记为单一 `location`，与 `api.md` §5.2 三字段不一致 | 两文档不一致 | 否（实现按 `api.md` 三字段） |
| **C-R9** | `database.md` §2/§7 | 新增 `campus_id`/`code`/`sort_order`/`client_request_id` 字段 | 逻辑模型未含 | 否 |
| **C-R10** | `api.md` §5.3 | 状态图含 `rejected`/`cancelled`，本轮仅驱动 5 状态 | 实现面小于图 | 否（仅标注"本轮覆盖主链 5 状态，P1 后置"） |
| **C-R11** | `api.md` §1.4 | 409 两码分工未明确 | 映射未定 | 否（按 R13） |

---

## 缺失输入清单（需用户/负责人提供）

1. **分支基线**：已裁定沿用主分支 `main`（如改判请明确）。
2. **`ticket_no` 格式**（R2）。
3. **是否引入 `client_request_id` 幂等键**（R3）。
4. **越权 403/404 口径**（含学生访问管理端、管理员越范围、访问他人工单，R4/R5/R15）。
5. **`attachment_ids` 是否预留**（R6）。
6. **分类范围粒度**（学校/校区，R7）。
7. **四端点响应字段**（分类/创建/详情/事件，R8）。
8. **`room` 必填性与各字段长度上限**（R10）。
9. **是否扩展 `seed_demo`/独立 fixture 提供报修演示数据**（R11）。
10. **`created_from`/`created_to` 时区口径**（R16）。
11. **分类不可用错误码**（404 vs 422，R12）。
12. **管理端精确角色**（是否含 `knowledge_admin`，R19）。
13. **C-R1（`REPAIR_NOT_FOUND` 登记）是否评审通过**（决定 `error.rs` 是否扩展）。

---

> **本任务清单只规划编码工作，不含实现代码。** 生成后须经用户确认，方可进入编码阶段（由交付编码的代理执行）。所有"待确认"项在获得用户裁定前保持不决，**不得擅自定稿**；实现与契约不一致时**先停下报告**，不得静默偏离契约。