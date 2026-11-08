# CampusLife 报修工单 P1 工作流（repair_workflow_p1）编码任务规划

> **特性标识：** repair_workflow_p1
> **任务编号：** B5-S2（对应 `project/docs/task-board.md` 的 BE26；衔接已完成 B5-S1 报修第一批 11 端点与 `0004_repair_entities.sql`）
> **文档类型：** 编码任务清单（Tasks，"按依赖顺序的可执行工作项"，不含实现代码）
> **需求基线：** `.codeartsdoer/specs/repair_workflow_p1/spec.md`（V1.0，969 行，已核实存在）
> **设计基线：** `.codeartsdoer/specs/repair_workflow_p1/design.md`（V1.0，935 行，已核实存在）
> **契约基线（以当前仓库为准）：** `project/docs/api.md`（§1.1–§1.5、§5.1、§5.3、§5.4、§14 P1）、`database.md`（§5/§7/§8/§9/§10）、`architecture.md`（§4/§7）、`development-rules.md`（§2.1/§3/§6/§8/§9/§10/§12/§14）、`task-board.md`（BE26、§2.2 DoD、§8.3/§8.4、§9.1 步骤 9–10、§9.2）、`testing.md`（§1/§2/§3.2 REP/§6/§7）、`open-decisions.md`（D03/D11）
> **本轮结论（V1.0）：** 落地 B5-S2——在既有 `repair_routes` 受保护分组**新增 4 个端点**：`POST /api/v1/repairs/{ticket_id}/cancel`（工单本人）、`POST /api/v1/admin/repairs/{ticket_id}/reject`、`/assign`、`/reopen`（服务管理员）。**本轮不新增数据库迁移**（`rejected`/`cancelled` 已在两表受控 CHECK 内、`assignee_id` 列已存在、事件表 `remark` 可承载原因）、**零新增 crate**、**零新增配置项**、**不改 `src/error.rs`/`src/state.rs`**、**零外部服务**。
> **契约/未决口径：** 本轮**不实际改写** `project/docs/`；`P1-R1`–`P1-R13` 与 `C-P1`–`C-P6` 一律保持"待确认"，实现按各任务内标注的**建议默认**推进（口径见文末"待确认决策点"），**不得擅自定稿**。

---

## 0. 仓库现状复核结论（编码前事实基线，2026-11-02 实测）

> 复核方式：完整读取 `spec.md`（969 行）与 `design.md`（935 行）；逐文件读取 `src/domain/repair.rs`、`src/application/repair.rs`、`src/infrastructure/repair_repo.rs`、`src/api/repair.rs`、`src/api/router.rs`、`src/domain/ports.rs`、`src/state.rs`、`src/error.rs`（前 120 行）、`tests/repair_api.rs`、`project/docs/api.md`（§5 段落）；执行 `git branch/status/log`。以下"实测现状"均以此为准。

| 项 | 实测现状 | 对本规划的影响 |
|---|---|---|
| Git 分支 | 当前 `main`，工作区**干净**（`git status --short` 无输出）；最近提交 `f0e4f3b 后端：增加学生端首页聚合接口`；仓库**不存在 `develop`** | **S1 分支基线**：沿用用户既定裁定"**直接在主分支 `main` 开发**"（对应 P1-R1），本规划据此标注；若用户改判 `feature/*` 须重新裁定后放行 |
| 迁移现状 | `migrations/` 为 `0001`–`0004`（实测），**无 `0005`** | **本轮不新增迁移**；`0001`–`0004` 禁止改写 |
| `TransitionAction`（**本轮核心扩展点**） | 仅 `Accept`/`Start`/`RequestConfirmation`/`ConfirmCompletion` 四值 + `as_str`/`remark`；注释明确"P1 的 reject/cancel/assign/reopen 不在本轮"（`src/domain/repair.rs:60-88`） | `assign` 无对应动作 → 本轮**扩展**该枚举（+`Cancel`/`Reject`/`Assign`/`Reopen`），补 `as_str`/`remark` 分支 |
| `next_status`（**核心扩展点**） | 判定顺序：先排除终态（`is_terminal`）→ 判 `(current, action)` 允许矩阵 → 校验角色；未命中 `NotAllowed`（409），角色不符 `WrongActor`（403）（`src/domain/repair.rs:127-163`） | P1 动作需**追加**至矩阵；**保持判定顺序与 409/403 分类语义不变** |
| `is_terminal` | 仅 `Completed` 为终态；`Rejected`/`Cancelled` **当前不是终态**（`src/domain/repair.rs:54-57`） | 与 `reopen` 自洽：`rejected`/`cancelled` 非终态、可迁出；口径固化（P1-R4 建议默认） |
| `RepairStatus` 受控七值 | 七值 + `from_str`/`as_str` 双向映射齐备（`src/domain/repair.rs:16-58`） | 目标状态无需新增枚举值 |
| `validate_create` / `RepairFieldError` | 已具备（按**字符数**计上限，`RepairFieldError{field, reason}`）（`src/domain/repair.rs:165-246`） | `reason` 纯校验可**复用**该校验风格新增常量与纯函数 |
| `RepairService::transition` | `find_by_id` → 归约 `ActorKind`（不可见→404）→ `next_status`（错误映射 403/409）→ `apply_transition`；`remark` **固定** `Some(action.remark())`（`src/application/repair.rs:175-226`） | P1 复用该编排；**需扩展**以支持"调用方自定义 `remark`"（保持 B5-S1 默认文案不变） |
| `require_visible` / `map_transition_error` / `map_repo_error` / `map_field_error` | 全部就绪（`src/application/repair.rs:228-278`）；`WrongActor`→403、`NotAllowed`/`TerminalState`→409 `INVALID_STATE_TRANSITION`；`Conflict`→409 `CONFLICT`、`Unavailable`→503、`Database`→500 脱敏 | P1 **复用**，**无需新增 `ErrorCode` 变体** |
| `apply_transition`（仓储） | 事务内：条件更新 `UPDATE repair_tickets SET status=$3, updated_at=now() WHERE id=$1 AND status=$2` + 同事务写事件；`0 行` 时二次探测区分 `Conflict`/`NotFound`（`src/infrastructure/repair_repo.rs:338-384`） | `cancel`/`reject`/`reopen` 均只改 `status` → **直接复用**；`assign` 因改 `assignee_id` **需新增仓储方法** |
| `RepairTicketRepo` 端口 | 5 方法：`create`/`find_by_id`/`list_by_creator`/`list_by_scope`/`apply_transition`（`src/domain/ports.rs:130-150`） | 需**追加** `assign`（及可选被分派人只读校验）；复用 `RepoError`/`RepoResult`，不新增错误类型 |
| `RepairTicket.assignee_id` | 领域实体已含 `pub assignee_id: Option<Uuid>`（`src/domain/repair.rs:288`）；DB 列已存在（`0004:42`） | `assign` **无需新列/新迁移** |
| API 层现状 | 11 个薄 Handler + `ApiJson` 提取器 + `TicketStatusDto` + `run_transition` 共用封装 + `validate_repair_parts`/`validate_repair_request` + `patch_not_implemented`（`src/api/repair.rs`，共 690 行） | 新增 4 请求 DTO + 4 薄 Handler；**复用** `TicketStatusDto`；`validate_repair_parts` **已覆盖 4 条新路径的 UUID 段**（`repairs` 后一段） |
| 路由层序 | `repair_routes`：11 条 `.route()` → `route_layer(auth_guard)` → `route_layer(validate_repair_request)`（先校验后鉴权）（`src/api/router.rs:68-101`） | **仅追加** 4 条 `.route()`，位于既有最后一条路由之后、两个 `route_layer` 之前；**不改层序与既有分组** |
| PATCH 禁止项 | `patch_not_implemented` 注册在公开层（`router.rs:45-49`），稳定 404 | P1 **保持现状**，不提供通用 `PATCH status` |
| 状态装配 | `AppState` 已含 `pub repair: Arc<RepairService>` 与三个仓储装配（`src/state.rs:90-100`） | **无需改动** `state.rs`；`assign` 能力挂既有 `RepairTicketRepo`（P1-R5/R13） |
| 统一包络 | 成功 `{code(HTTP整数), message, data, request_id}`（**无 `success`**）；错误 `{code, error_code, message, data:null, [details], request_id}`；`request_id` 带 `req_` 前缀（`src/error.rs:92-120,123-167`） | P1 成功用 **200** + `ApiResponse::ok`；错误经 `AppError::into_api` |
| `ErrorCode` | 含通用码 + 领域码 `Auth*`/`Schedule*`；**无 `REPAIR_*`**（`src/error.rs:17-40`） | P1 沿用通用码（`NOT_FOUND`/`FORBIDDEN`/`INVALID_STATE_TRANSITION`/`VALIDATION_ERROR`/`SERVICE_UNAVAILABLE`）；**不改 `error.rs`**（P1-R10） |
| 测试范式 | `tests/repair_api.rs`（607 行）：无库降级 `test_state()`（死端口 `127.0.0.1:59999`）+ `spawn_server()`（`127.0.0.1:0` + `axum::serve` + `reqwest`）+ `ENDPOINTS`（11 条）+ 单个 `#[ignore]` 真实库用例（`purge`/`seed`/`login`/`post_json`/`get_json`） | P1 **扩展**该文件：`ENDPOINTS` +4、P1 断言、真实库用例扩展（复用 fixture 骨架） |
| 契约现状 | `api.md` §5.1 已登记 4 个 P1 端点（`:450,455,456,459`），**仅一行文字、无请求体/响应示例**；§5.3 七值齐备但转换图未定义 P1 动作源/目标/角色（`:491-498`） | 字段/必填/矩阵口径为**拟改点** `C-P1`–`C-P6`，本轮**只提请评审、不改文档**；实现按建议默认 |
| `dashboard_summary` 遗留拟改点 | `C-D1`–`C-D8`（首页聚合契约） | **本轮不并入**（沿用 spec §12.2 结论，不扩大范围） |
| 环境约束 | agent 沙箱内 **Docker daemon 不可达**（`desktop-linux`/`default` 命名管道缺失）；宿主→Docker 端口映射被整体拦截；`down -v` 后容器未重建，**当前无可用数据库实例** | S9（真实库 `#[ignore]`）与 S10（干净库迁移回归）为**阻塞/待执行**；S1–S8、S11 均可执行 |

**关键事实：** P1 所需横切底座（统一包络 / 错误码与错误映射 / `request_id` / 路由与鉴权与层序 / 身份与范围判定 / 条件更新事务 / 409-403-404 语义 / 前置校验 / 测试范式）**已全部就绪**，且**目标状态值与 `assignee_id` 列均已存在**。本轮工作量为"**4 个端点 + 状态机扩展 + 1 个 `assign` 端口/仓储方法 + 1 处 `transition` 自定义 `remark` + 4 个 Handler/DTO + 4 条路由 + 测试扩展**"，**无需重构底座，无需新增迁移/依赖/配置项，无需改 `error.rs`/`state.rs`**。

---

## 允许修改范围（硬约束，越界即审查不通过）

本轮改动**严格限定**于下列文件：

1. `project/backend/src/domain/repair.rs`（**扩展**：`TransitionAction` +4 值；`next_status` 追加 P1 矩阵；`is_terminal` 口径固化；`reason` 常量与校验纯函数；补单测）
2. `project/backend/src/domain/ports.rs`（**追加**：`RepairTicketRepo::assign`（及可选被分派人只读校验方法）；复用 `RepoError`/`RepoResult`）
3. `project/backend/src/application/repair.rs`（**扩展**：`transition` 支持自定义 `remark`，并新增 `transition_with_reason`；新增 `assign` 编排）
4. `project/backend/src/infrastructure/repair_repo.rs`（**扩展**：新增 `assign` 仓储方法：事务内更新 `assignee_id` + 写事件）
5. `project/backend/src/api/repair.rs`（**扩展**：4 个请求 DTO + 4 个薄 Handler；复用 `TicketStatusDto`）
6. `project/backend/src/api/router.rs`（**仅追加** 4 条 `.route()` 进既有 `repair_routes`；不改分组与层序）—— 见"公共文件扩展披露"
7. `project/backend/tests/repair_api.rs`（**扩展**：`ENDPOINTS` +4；P1 无库降级断言；真实库 `#[ignore]` 用例扩展）

> **⚠️ 白名单差异需用户确认（P1-W1）：** 用户任务书的逐文件白名单**未列明 `src/domain/ports.rs`**，但设计 §1.1.2/§4.2/A3 明确要求在 `RepairTicketRepo`（定义于 `ports.rs`）追加 `assign` 方法——否则 `infrastructure` 无从实现分派写入。**故本规划将 `ports.rs` 列入允许范围，并请用户在评审时确认是否纳入白名单**；若用户裁定不纳入，则 `assign` 需改为新增独立端口 trait（仍属公共文件改动，须另行披露），任务粒度不变但 S3 落点调整。

**共同约束：**
- 改动 7 个文件中任意"公共/共享文件"（`src/domain/repair.rs`、`src/domain/ports.rs`、`src/application/repair.rs`、`src/infrastructure/repair_repo.rs`、`src/api/repair.rs`、`src/api/router.rs`），须在 S11.3 交付汇报中**逐文件显式披露**（改了什么、为什么、影响面）（对齐 `task-board.md` §8.3）。其中 `src/api/router.rs` 属公共路由文件，**必须显式披露**。
- **不改** `src/error.rs`、`src/state.rs`、`migrations/0001`–`0004`、`project/docs/**`、前端（`project/frontend/**`）、`Dockerfile`/`deploy/compose.yaml`、`Cargo.toml`/`Cargo.lock`。

**禁止（越界红线）：**
1. 新增/改写任何迁移（不得建 `0005`，不得改写 `0001`–`0004`）；在迁移中写种子数据。
2. 修改 `project/docs/` 任何契约文档（本轮只提请评审，**不实际改写**）。
3. 新增任何未授权 crate（本轮**零新增依赖**；如确需新增，**先停下**并标注"需用户授权"）。
4. `todo!()` / `unimplemented!()` / `panic!()` 作为占位；把 SQLx 实体/行结构直接作为 API 响应（必须显式 DTO）。
5. 提供允许客户端任意设置 `status` 的通用 `PATCH` 接口（保持 `patch_not_implemented` 显式 404）。
6. 在 Handler 中承载状态机判定或直接拼接 SQL；信任请求体/路径参数中的 `user_id`/`creator_id`/角色/`school_id`/`campus_id`。
7. SQL 使用 `format!` 拼接；使用 `sqlx::query!`/`query_as!` 编译期宏（须用运行时 API + `.bind(...)`）。
8. 改动 `repair_routes` 既有 11 条路由、两个 `route_layer` 层序，或 `public`/`protected`/`schedule_routes`/`dashboard_routes` 与全局 layer 顺序。
9. 伪造迁移/测试/真实数据库执行结果（未执行项须标"阻塞/未执行"）。

**代码规模守则：** Handler ≤40 行且不含业务计算；普通 Rust 源文件 ≤400 行（`src/api/repair.rs` 现 690 行、`src/application/repair.rs` 现 279 行，**本轮预计增长，须关注是否超限并说明**）；注释解释"为什么"。

---

## 任务依赖图

```text
S1 分支基线确认（沿用用户裁定：直接在 main 开发）
      ↓
S2 状态机扩展（domain/repair.rs）：+4 动作、P1 矩阵、终态口径、reason 纯校验 + 单测
      ↓
S3 端口扩展（domain/ports.rs）：RepairTicketRepo::assign（+可选被分派人只读校验）
      ↓
S4 仓储扩展（infrastructure/repair_repo.rs）：assign（事务内更新 assignee_id + 写事件）
      ↓
S5 应用扩展（application/repair.rs）：transition 支持自定义 remark + assign 编排
      ↓
S6 API 层（api/repair.rs）：4 请求 DTO + 4 薄 Handler
      ↓
S7 路由注册（api/router.rs）：仅追加 4 条 .route() ── 公共文件扩展披露
      ↓
S8 无库降级 API 集成测试（tests/repair_api.rs）【可执行】
      ↓
S9 真实库 #[ignore] 用例（扩展用例）【需真实容器/数据库 · 当前阻塞】
      ↓
S10 干净库迁移回归（本轮无新迁移）【需真实容器/数据库 · 当前阻塞】
      ↓
S11 质量门槛与交付汇报
```

> 依赖标注：S2→S3→S4→S5→S6→S7 为**强串行**（各层编译依赖）；S8 依赖 S7（完整装配可路由）；S9 依赖 S8 且依赖 Docker 可达；S10 独立于源码但依赖 Docker；S11 依赖全部。

---

## S1. 分支与工作区基线确认（前置项，用户已裁定）

**目标：** 在**用户确认的**基线上开发，确保工作区干净、不误用未确认的基线。

**涉及文件：** 无（仅 Git 确认；不改动任何源码）。

**依赖：** 无（编码前置项）。

**说明：** 任务书原要求"从 `develop` 切 `feature/*`，若 `develop` 不存在则停下报告"。实测仓库**不存在 `develop`**；用户已既定裁定沿用 B4-S1/B5-S1 的"**直接在主分支 `main` 开发**"（对应 P1-R1）。本项据此为**已裁定**，仅做落笔确认；若用户改判为 `feature/*`，则按新裁定切分支后再进入 S2。此为**泛化前置项**，须先于 S2 执行。

### S1.1 确认基线分支与工作区

- [ ] 确认当前分支为 `main`、工作区干净（无未提交改动）
- [ ] 记录裁定依据："用户既定裁定直接在主分支 `main` 开发"（本阶段沿用，不再切 `feature/*`）
- [ ] 若用户提出改判（新建 `feature/repair-p1` 等），**先停下**等待明确基线，不自行假定

**验收标准：** `git status --short` 无输出；`git branch --show-current` 返回 `main`；基线裁定已记录。

**验证命令（可执行）：**

```bash
# 工作目录：仓库根
git branch -a
git status --short           # 期望：无输出（干净）
git branch --show-current    # 期望：main
```

---

## S2. 状态机扩展（`domain/repair.rs`）—— 本轮核心领域改动

**目标：** 扩展 `TransitionAction`（+4 值）与 `next_status` 允许矩阵，固化 `is_terminal` 口径，新增处置原因（`reason`）长度常量与纯校验函数，并补齐领域单测。`domain` **不依赖** axum/sqlx/argon2（仅 `chrono`/`uuid`/`async-trait`）。

**涉及文件：** 修改 `project/backend/src/domain/repair.rs`。

**依赖：** S1。

### S2.1 扩展迁移动作枚举 `TransitionAction`

- [ ] 在既有 `Accept`/`Start`/`RequestConfirmation`/`ConfirmCompletion` 后**追加** `Cancel`/`Reject`/`Assign`/`Reopen`（共 8 值）
- [ ] 补齐 `as_str` 分支：`"cancel"`/`"reject"`/`"assign"`/`"reopen"`
- [ ] 补齐 `remark`（审计默认文案）分支：如 `"取消工单"`/`"退回工单"`/`"分派处理人"`/`"重新打开工单"`
- [ ] **保持**既有 4 值的 `as_str`/`remark` 常量文案**逐字不变**（B5-S1 行为零变化）

### S2.2 扩展 `next_status` 允许矩阵（保持判定顺序）

- [ ] 在 `match (current, action)` 中**追加** P1 分支（建议默认，待 P1-R2/R3/R4/R5 定稿）：
  - `cancel`（`Owner`）：`submitted`/`accepted` → `cancelled`
  - `reject`（`RepairAdmin`）：`submitted`/`accepted`/`processing` → `rejected`
  - `assign`（`RepairAdmin`）：非终态在役状态 → **目标 = 当前状态**（状态不变）
  - `reopen`（`RepairAdmin`）：`rejected`/`cancelled` → `processing`
- [ ] **保持判定顺序**：终态 → `(current, action)` 矩阵 → 角色；保证"非法迁移（409）"与"角色不符（403）"分类不变
- [ ] **不新增** `RepairTransitionError` 变体（沿用 `NotAllowed`/`WrongActor`/`TerminalState`）
- [ ] **不改**既有 5 条主链分支语义

### S2.3 固化 `is_terminal` 口径

- [ ] 保持 `is_terminal` 仅 `Completed` 为真（`Rejected`/`Cancelled` **非终态**，可被 `reopen` 迁出）
- [ ] 补充注释说明"为什么 `rejected`/`cancelled` 不算终态"（与 `reopen` 自洽，消除"既称终态又允许重开"矛盾）

### S2.4 新增处置原因（`reason`）常量与纯校验函数

- [ ] 新增长度常量：`CANCEL_REASON_MAX_CHARS = 200`、`REJECT_REASON_MAX_CHARS = 500`、`REOPEN_REASON_MAX_CHARS = 500`（建议默认，待 P1-R8 定稿）
- [ ] 新增纯校验函数（复用 `RepairFieldError{field:"reason"}` 风格）：
  - `validate_optional_reason(raw: Option<&str>, max_chars: usize) -> Result<(), RepairFieldError>`（`cancel` 用：`None`/空白 → Ok；超限 → 字段错误）
  - `validate_required_reason(raw: Option<&str>, max_chars: usize) -> Result<(), RepairFieldError>`（`reject`/`reopen` 用：缺失或空白 → 字段错误；超限 → 字段错误）
- [ ] 长度按**字符数**计（`chars().count()`，与既有 `validate_create` 一致）；**不 panic**

### S2.5 领域纯函数单元测试（无数据库）—— 扩展既有 `#[cfg(test)] mod tests`

- [ ] **P1 允许矩阵**：`cancel`（`submitted`/`accepted`×Owner→`cancelled`）、`reject`（`submitted`/`accepted`/`processing`×RepairAdmin→`rejected`）、`assign`（非终态×RepairAdmin→同状态）、`reopen`（`rejected`/`cancelled`×RepairAdmin→`processing`）均返回 `Ok`
- [ ] **P1 禁止矩阵**：
  - 跳级/倒退/非法 → `NotAllowed`（如 `processing`+`cancel`、`pending_confirmation`+`reject`、`processing`+`reopen`）
  - 终态再变更 → `TerminalState`（如 `completed`+`cancel`/`reject`/`assign`/`reopen`）
  - 角色不符 → `WrongActor`（如 `submitted`+`cancel`×RepairAdmin、任意+`reject`×Owner、`rejected`+`reopen`×Owner）
  - **判定顺序验证**：`submitted`+`reject`×Owner 应返回 `WrongActor`（矩阵允许、角色不符），而非 `NotAllowed`
- [ ] **终态口径**：`Completed` 为终态；`Rejected`/`Cancelled` 非终态（可 `reopen` 迁出）
- [ ] **`reason` 校验**：`reject`/`reopen` 缺失/空白 → 错误（`field="reason"`）；超限 → 错误；`cancel` 缺省 → Ok；边界（恰好上限）→ Ok
- [ ] **回归**：既有 `allowed_transitions_pass`/`skipped_and_reverse_transitions_are_rejected`/`wrong_actor_is_rejected`/`status_is_controlled_seven_values`/`create_validation_covers_required_and_length`/`repair_admin_excludes_knowledge_admin`/`managed_school_ids_distinguishes_global_and_scoped` **仍通过**

**验收标准：** `domain` 无 `axum`/`sqlx`/`argon2`/`reqwest` 依赖；P1 允许/禁止矩阵、终态口径、`reason` 校验均可独立单测；既有 B5-S1 单测零回归；`TransitionAction` 既有 4 值文案未变。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo test --offline --locked domain::repair
grep -rnE "axum|sqlx|argon2|reqwest" src/domain/repair.rs   # 期望：无匹配
```

---

## S3. 端口扩展（`domain/ports.rs`）—— 公共文件扩展

**目标：** 在既有 `RepairTicketRepo` 端口**追加** `assign` 能力（及可选"被分派人只读校验"），复用既有 `RepoError`/`RepoResult`，**不新增错误类型**。

**涉及文件：** 修改 `project/backend/src/domain/ports.rs`（**公共文件扩展**）。

**依赖：** S2（领域实体/动作已扩展）。

**说明：** 把分派与（可选）被分派人校验挂在**既有** `RepairTicketRepo` 端口上（对齐设计 §1.1.2/§1.2.4），可避免改动 `src/state.rs` 与 `RepairService::new` 参数列表。`ports.rs` **不在用户任务书白名单**，须经 P1-W1 确认（见"允许修改范围"）。

### S3.1 定义分派请求载体

- [ ] 在 `domain/repair.rs` 或 `ports.rs` 定义 `AssignRequest { ticket_id: Uuid, expected_status: RepairStatus, assignee_id: Option<Uuid>, operator_id: Uuid, remark: Option<String> }`（`assignee_id` 为 `Option` 以支持"清空分派"，是否允许清空见 P1-R6）
  - 注：若将该结构放入 `domain/repair.rs`，相应文件已在白名单内；若放入 `ports.rs` 一并按公共文件披露
- [ ] 复用既有 `TransitionOutcome{Applied,Conflict,NotFound}` 作为 `assign` 返回结果（**不新增结果枚举**，语义同为"条件写入影响行数判定"）

### S3.2 追加 `RepairTicketRepo::assign`

- [ ] `async fn assign(&self, request: &AssignRequest) -> RepoResult<TransitionOutcome>`：事务内条件更新 `assignee_id` + 写分派事件（实现归 S4）
- [ ] 复用 `RepoError`/`RepoResult`，**不新增错误类型**

### S3.3 （可选，视 P1-R5）追加被分派人只读校验

- [ ] `async fn assignee_manages_school(&self, assignee_id: Uuid, school_id: Uuid) -> RepoResult<bool>`：一次查询 `user_roles`，判定被分派人是否为 `service_admin`/`system_admin` 且覆盖该学校（或 `global`）——仅返回事实，规则判定在 `application`
- [ ] **若 P1-R5 定稿为"不校验被分派人身份"**：则本子项取消（不新增该只读方法）；S5 相应移除校验步骤
- [ ] 若新增该方法，`assign` 校验走既有索引 `idx_user_roles_user_id`（`0001`），**无新增全表扫描**

**验收标准：** `cargo check --offline --locked` 通过；端口仅新增方法、不新增错误类型；`state.rs`/`RepairService::new` 签名不变。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --offline --locked
git diff -- src/domain/ports.rs     # 期望：仅新增 assign（及可选校验）方法定义
```

---

## S4. 仓储扩展（`infrastructure/repair_repo.rs`）—— 公共文件扩展

**目标：** 以 SQLx **运行时 API** 实现 `RepairTicketRepo::assign`：事务内条件更新 `assignee_id` + 写事件；`db=None` → `Unavailable`（不 panic）；SQL **字面量 + 参数绑定**（禁 `format!` 拼接、禁 `sqlx::query!`/`query_as!`）；**改哪列写哪列**，不复用改 `status` 的语句。

**涉及文件：** 修改 `project/backend/src/infrastructure/repair_repo.rs`（**公共文件扩展**）。

**依赖：** S3（端口已定义）。

### S4.1 实现 `assign`（事务，"改数据 + 写事件"原子）

- [ ] `assign(request)`：`pool.begin()` → 条件更新
  `UPDATE repair_tickets SET assignee_id = $3, updated_at = now() WHERE id = $1 AND status = $2`
  （`$1`=工单 id、`$2`=期望原状态 `expected_status.as_str()`、`$3`=被分派人 `assignee_id`）
- [ ] 按 `rows_affected()`：命中 → 同事务插入事件；`0 行` → 二次探测存在性区分 `Conflict`（存在）/`NotFound`（不存在）（与 `apply_transition` 同构）
- [ ] 事件插入：`INSERT INTO repair_ticket_events (ticket_id, operator_id, old_status, new_status, remark) VALUES ($1,$2,$3,$3,$4)`——`old_status = new_status =` 期望状态（"状态不变的分派事件"，P1-R9 建议默认）；`remark` 承载分派说明
- [ ] `tx.commit()` 后返回 `Applied`/`Conflict`/`NotFound`
- [ ] **禁止**"分派已改但无事件"或"有事件但未改"（同事务保证）

### S4.2 （若 P1-R5 采纳）实现 `assignee_manages_school`

- [ ] 字面量 SQL：`SELECT EXISTS(SELECT 1 FROM user_roles WHERE user_id = $1 AND (role IN ('service_admin','system_admin')) AND (scope_type = 'global' OR (scope_type = 'school' AND scope_id = $2)))`（一次查询，走既有 `idx_user_roles_user_id`）；返回 `bool`
- [ ] 该只读方法挂在 `SqlxRepairTicketRepo` 上（不改 `state.rs`）

### S4.3 降级与安全自检

- [ ] 新方法以 `pool_or_unavailable(&self.pool)?` 开头（`db=None` → `Unavailable` → 上层 503）
- [ ] 全部 SQL 使用 `.bind(...)`；**无**字符串拼接/`format!`；**禁用** `sqlx::query!`/`query_as!`
- [ ] 行结构（如有）仅文件内部使用，**绝不出 infrastructure 边界**，**绝不**作为 API 响应

**验收标准：** `cargo check --offline --locked` 通过；`assign` 事务内"条件更新 + 写事件"原子成立；`db=None` → `Unavailable`；SQL 全参数绑定、字面量列名；既有 5 个方法零改动。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --offline --locked
grep -nE "query!|query_as!|format!\(\"UPDATE|format!\(\"INSERT" src/infrastructure/repair_repo.rs   # 期望：无匹配
grep -nE "assignee_id = \\\$3|\.bind\(" src/infrastructure/repair_repo.rs                          # 期望：命中（绑定与分派列）
```

---

## S5. 应用扩展（`application/repair.rs`）—— 公共文件扩展

**目标：** 扩展 `RepairService::transition` 以支持"调用方自定义 `remark`"（保持 B5-S1 默认文案不变）；新增 `assign` 编排（角色/范围判定 → 状态机判定 → 被分派人校验（待确认）→ 事务写入 → 错误映射）；统一错误语义；**业务逻辑不入 Handler**，**不返回 SQLx 实体**。

**涉及文件：** 修改 `project/backend/src/application/repair.rs`（**公共文件扩展**）。

**依赖：** S4（仓储就绪）。

### S5.1 `transition` 支持自定义 `remark`（保持既有入口行为）

- [ ] 抽取私有 `apply_transition_with_remark(&self, ticket_id, action, remark: Option<String>, actor) -> Result<RepairTicket, AppError>`，承载现有 `transition` 全部逻辑，仅把 `remark` 改为入参
- [ ] 既有公开 `transition(ticket_id, action, actor)` **签名不变**，内部委托 `apply_transition_with_remark(..., None)`；`None` → 回退 `action.remark()`（**B5-S1 四个迁移 Handler 行为零变化**）
- [ ] 新增公开 `transition_with_reason(ticket_id, action, reason: Option<String>, actor)`：`reason` 经领域纯校验（S2.4）后作为事件 `remark`；`None`/空 → 走 `action.remark()` 默认文案（`cancel` 允许）
- [ ] `transition_with_reason` 内：`find_by_id` → 归约 `ActorKind`（不可见→404）→ `next_status` → 校验 `reason` → `apply_transition_with_remark` → 复用 `map_transition_error`/`map_field_error`/`map_repo_error`

### S5.2 新增 `assign` 编排

- [ ] `pub async fn assign(&self, ticket_id, assignee_id: Option<Uuid>, reason: Option<String>, actor: &CurrentUser) -> Result<RepairTicket, AppError>`
- [ ] 编排步骤（对齐设计 §2.1.3(3)/§2.2.2(C)）：
  1. `find_by_id`；不存在 / 不可见 → 404
  2. 角色/范围判定：非报修管理员 → 403（`is_repair_admin`）；范围外 → 404（越权口径见 P1-R7，管理端建议"非报修管理员→403、超范围→404"）
  3. `next_status(current, Assign, ActorKind::RepairAdmin)`：终态 → 409（`INVALID_STATE_TRANSITION`）
  4. **（若 P1-R5 采纳）** 被分派人校验：`assignee_id` 非空时 `assignee_manages_school(assignee_id, ticket.school_id)`；不满足 → 按 P1-R5 定稿拒绝（建议 400/404），**不写事件**
  5. 组装 `AssignRequest{ ticket_id, expected_status: current, assignee_id, operator_id: actor.user_id, remark: reason }`
  6. `tickets.assign(&request)` → `Applied` 重读返回 / `Conflict` 409 / `NotFound` 404
- [ ] **不改**既有 `create`/`list_mine`/`list_scope`/`get`/`list_events`/`require_visible` 行为

### S5.3 统一错误映射（复用既有，无新增变体）

- [ ] 复用 `map_repo_error`（`Unavailable`→503、`Conflict`→409、`Database`→500 脱敏）
- [ ] 复用 `map_transition_error`（`WrongActor`→403、`NotAllowed`/`TerminalState`→409 `INVALID_STATE_TRANSITION`）
- [ ] `reason` 校验失败 → `map_field_error`（400 `VALIDATION_ERROR`，`details.field="reason"`）
- [ ] 被分派人不满足 → 按 P1-R5 定稿（建议 400 `VALIDATION_ERROR` 或 404 `NOT_FOUND`，**须与契约/测试一致**）

**验收标准：** `cargo check --offline --locked` 通过；B5-S1 行为不变；越权/非法迁移/并发/reason 非法分别返回受控错误；`db=None` → 503 而非 panic；**不返回 SQLx 实体**；业务逻辑不在 Handler。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --offline --locked
git diff -- src/application/repair.rs   # 期望：新增 transition_with_reason/assign 与私有封装，公开 transition 语义不变
```

---

## S6. API 层（`api/repair.rs`）—— 4 请求 DTO + 4 薄 Handler

**目标：** 实现 4 个薄 Handler（≤40 行且不含业务计算）+ 4 个请求 DTO（`CancelRequest`/`RejectRequest`/`AssignRequest`/`ReopenRequest`），响应**复用** `TicketStatusDto`（`{id,ticket_no,status}`）；请求体校验为薄层解析，规则判定在 `application`/`domain`。

**涉及文件：** 修改 `project/backend/src/api/repair.rs`（**公共文件扩展**）。

**依赖：** S5（应用服务就绪）。

### S6.1 定义 4 个请求 DTO（字段名/必填性按 P1-R6 建议默认）

- [ ] `CancelRequest { reason: Option<String> }`（`#[serde(default)]`；可选）
- [ ] `RejectRequest { reason: Option<String> }`（用 `Option` 接收以便 400 携带 `details.field`，**业务上必填**）
- [ ] `AssignRequest { assignee_id: Option<Uuid>, reason: Option<String> }`（`assignee_id` 用 `Option` 接收以便 400 携带 `details.field`，**业务上必填**；`reason` 可选=分派说明）
- [ ] `ReopenRequest { reason: Option<String> }`（**建议必填**）
- [ ] 命名冲突规避：若 `application::repair` 的 `AssignRequest` 与本层 DTO 同名，建议 DTO 命名 `AssignRepairBody` 或分层限定（避免 `use` 冲突）

### S6.2 实现 4 个薄 Handler（身份仅取 `AuthContext`）

- [ ] `cancel_repair`（`POST /repairs/{ticket_id}/cancel`）：`ApiJson<CancelRequest>` → `state.repair.transition_with_reason(ticket_id, TransitionAction::Cancel, reason, &context.user)` → `TicketStatusDto`
- [ ] `reject_repair`（`POST /admin/repairs/{ticket_id}/reject`）：`TransitionAction::Reject` → `transition_with_reason`
- [ ] `assign_repair`（`POST /admin/repairs/{ticket_id}/assign`）：`ApiJson<AssignRequest>` → `state.repair.assign(...)`
- [ ] `reopen_repair`（`POST /admin/repairs/{ticket_id}/reopen`）：`TransitionAction::Reopen` → `transition_with_reason`
- [ ] 每个 Handler：解析参数 → 调用服务 → `to_status_dto` → `ApiResponse::ok(..., "操作成功")`；**≤40 行、无状态机计算**
- [ ] **未读取**请求体/路径中的 `user_id`/`creator_id`/角色/`school_id`/`campus_id`；身份仅来自 `AuthContext`
- [ ] 错误统一经 `AppError::into_api(request_id)` 出口
- [ ] 4 个 Handler **均返回 `200`**（状态变更，非创建，不用 201）

### S6.3 请求体/前置校验一致性

- [ ] 确认 `assignee_id` 非 UUID 由 `ApiJson`/`serde` 解析失败 → 统一 400 包络（`ApiJson` 已映射）
- [ ] `reason` 长度校验在 `application`（S5）；Handler 仅透传
- [ ] `validate_repair_parts` **无需新增**（已覆盖 4 条新路径 UUID 段，核对见 §0 与设计 §1.2.5）——**不改**前置校验逻辑

**验收标准：** 每个 Handler ≤40 行且无业务计算；4 端点路径/方法/权限/响应字段与 `api.md` §5.1 一致；成功包络为 `code/message/data/request_id`（无 `success`）；`cargo check --offline --locked` 通过。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --offline --locked
git diff -- src/api/repair.rs      # 期望：仅新增 4 DTO + 4 Handler（既有 11 Handler 不变）
```

---

## S7. 路由注册（`api/router.rs`）—— 公共文件扩展（仅追加 4 行路由）

**目标：** 在既有 `repair_routes` 子 Router 中、于既有最后一条路由之后、两个 `route_layer` **之前**，**仅追加** 4 条 `.route()`；不改既有路由、分组与层序。

**涉及文件：** 修改 `project/backend/src/api/router.rs`（**公共文件扩展，须显式披露**）。

**依赖：** S6（Handler 就绪）。

### S7.1 追加 4 条受保护路由

- [ ] 在既有 `/admin/repairs/{ticket_id}/request-confirmation`（`router.rs:93-96`）之后、`route_layer(auth_guard)`（`:97-100`）之前追加：
  - `.route("/repairs/{ticket_id}/cancel", post(repair::cancel_repair))`
  - `.route("/admin/repairs/{ticket_id}/reject", post(repair::reject_repair))`
  - `.route("/admin/repairs/{ticket_id}/assign", post(repair::assign_repair))`
  - `.route("/admin/repairs/{ticket_id}/reopen", post(repair::reopen_repair))`
- [ ] 复用既有两层中间件：`route_layer(auth_guard)` + `route_layer(validate_repair_request)`——**层序与语义不变**（前置校验先于鉴权）
- [ ] **不改动** `public`（含 `PATCH /repairs/{id}`、`PATCH /admin/repairs/{id}` 显式 404）、`protected`、`schedule_routes`、`dashboard_routes`、`.merge` 顺序、`fallback(not_found)` 与全局 layer 顺序

### S7.2 `state.rs` / `error.rs` 说明（**本轮均不改**）

- [ ] **不改** `src/state.rs`：`assign` 挂既有 `RepairTicketRepo`，`AppState`/`RepairService::new` 装配无需变动
- [ ] **不改** `src/error.rs`：P1 复用通用码（`NOT_FOUND`/`FORBIDDEN`/`INVALID_STATE_TRANSITION`/`VALIDATION_ERROR`/`SERVICE_UNAVAILABLE`）
- [ ] 若实施中发现确需新增 `REPAIR_*` 码：**先停下**，列为"公共文件扩展·待授权"，并在 S11 汇报显式披露（对齐 P1-R10）

**验收标准：** `git diff -- src/api/router.rs` 仅新增 4 行 `.route()`；既有分组/层序零改动；`state.rs`/`error.rs` 无改动；4 条路由均受 `auth_guard` 保护；`cargo check --offline --locked` 通过。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo check --offline --locked
git diff -- src/api/router.rs              # 期望：仅新增 4 条 .route()
git diff --stat -- src/state.rs src/error.rs   # 期望：无输出（未改动）
```

---

## S8. 无库降级 API 集成测试（`tests/repair_api.rs`）【可执行】

**目标：** 扩展既有 `tests/repair_api.rs`，覆盖 4 个 P1 端点的**可执行（无库）**断言；真实库用例以 `#[ignore]` 标注（实执行归 S9）。

**涉及文件：** 修改 `project/backend/tests/repair_api.rs`。

**依赖：** S7（完整装配可路由）。

> **如实标注（重要）：** 无数据库时**无法完成鉴权**，故"真实状态流转""范围隔离""并发冲突""事件追加""越权 403"**不能在无库场景断言**，须在真实库场景验证（S9）——**不得伪报为无库通过**。此处仅断言 401 / 前置 400 / 503 / fallback 404 / 回归。

### S8.1 扩展 `ENDPOINTS`（+4 P1 端点）

- [ ] 在 `ENDPOINTS` 追加：
  - `("POST", "/repairs/00000000-0000-0000-0000-000000000001/cancel")`
  - `("POST", "/admin/repairs/00000000-0000-0000-0000-000000000001/reject")`
  - `("POST", "/admin/repairs/00000000-0000-0000-0000-000000000001/assign")`
  - `("POST", "/admin/repairs/00000000-0000-0000-0000-000000000001/reopen")`
  - 注：4 端点均为 `POST`，未登录用例可带空 JSON 体（`{"reason":null}`/`{}`），断言仍为 **401**（鉴权先于请求体解析）

### S8.2 无库降级用例（可执行）

- [ ] **未登录 401**：4 个 P1 端点无 `Authorization` → 401 `UNAUTHORIZED`（含统一包络 + `req_` 前缀 `request_id`）
- [ ] **路径非法 400**（前置校验，鉴权前 fail-fast）：`POST /repairs/not-a-uuid/cancel`、`POST /admin/repairs/not-a-uuid/reject|assign|reopen` → 400 `VALIDATION_ERROR`
- [ ] **数据库不可用 503**：携带形态合法令牌（64 位十六进制）访问 4 端点 → 503 `SERVICE_UNAVAILABLE`，**不 panic**，含统一包络 + `request_id`
- [ ] **未注册方法/路径 404**：`GET /repairs/{id}/cancel`（P1 仅 POST）、`PATCH /admin/repairs/{id}/reject` → fallback 统一 404；既有 `patch_not_implemented` 仍返回 404
- [ ] **回归**：既有 11 个报修端点、`/health`、`/me`、课表端点、`/me/dashboard` 行为不变

### S8.3 `#[ignore]` 真实库用例（起草，实执行归 S9）

- [ ] 扩展既有 `repair_flow_with_real_database`（**保持单用例**，避免并发用例互相干扰）或在同文件新增一个 `#[ignore]` 合用例
- [ ] 复用既有 `purge`/`seed`/`seed_account`/`login`/`post_json`/`get_json` 骨架
- [ ] 草案覆盖 `REP-P1-01`…`REP-P1-11`（判据见 S9.2）

**验收标准：** 无库降级用例全部通过；`#[ignore]` 用例已扩展并正确标注；测试用随机端口（`127.0.0.1:0`），不复用固定端口。

**验证命令（可执行）：**

```bash
# 工作目录：project/backend
cargo test --offline --locked --test repair_api             # 无库降级用例（不含 #[ignore]）
grep -n "requires real PostgreSQL" tests/repair_api.rs       # 期望：命中（标注存在）
```

---

## S9. 真实库 `#[ignore]` 用例（`REP-P1-01`…`REP-P1-11`）【需真实容器/数据库 · 当前阻塞】

**目标：** 对**正在运行的 `campuslife-db`** 实执行扩展后的 `#[ignore]` 用例并记录真实结果；覆盖取消/退回/分派/重开全链路、越权、终态拒绝、并发、身份伪造与回归。

**涉及文件：** 无源码改动（仅执行与取证）；真实库 fixture 在测试内自建（**不改** `seed_demo`，对齐 P1-R11）。

**依赖：** S8；需 `campuslife-db` 容器可达 + 自建 fixture。**当前 Docker daemon 不可达 → 标注"阻塞/未执行"**。

> **阻塞标注（2026-11-02 实测）：** agent 沙箱内 Docker daemon 不可达（`desktop-linux`/`default` 命名管道缺失）；宿主→Docker 端口映射被整体拦截；`down -v` 后容器未重建，**当前无可用数据库实例**。因此**不得在宿主经 `127.0.0.1:5432` 直连**（存在连到宿主 PostgreSQL 18 而非容器的风险）。以下路径**待 Docker 可达后**执行，**不得伪报**。

### S9.1 可靠执行路径（端口被拦且 daemon 不可达前提）

- [ ] **方式 A（首选，容器网络内运行测试进程，服务名 `db` 寻址）**：
  ```bash
  docker network ls | grep deploy
  DOCKER_BUILDKIT=0 docker run --rm --network deploy_default \
    -e DATABASE_URL="postgres://campuslife:change_me@db:5432/campuslife" \
    -v "$PWD/project/backend:/work" -w /work rust:1.90-bookworm \
    cargo test --locked --test repair_api -- --ignored
  ```
- [ ] **方式 B（容器内取证通道，独立核对，不经宿主端口）**：
  ```bash
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT current_database(), inet_server_port(), version();"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT id, status, assignee_id FROM repair_tickets ORDER BY created_at DESC LIMIT 20;"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT ticket_id, old_status, new_status, remark FROM repair_ticket_events ORDER BY created_at DESC LIMIT 20;"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT version FROM _sqlx_migrations ORDER BY version;"
  ```
- [ ] **目标实例确认（防 5432 多实例混淆）**：数据取证前**先**核对 `current_database()`/`inet_server_port()`/`version()`，以容器输出为准；**禁止**仅凭宿主 `127.0.0.1:5432` 判定

### S9.2 `#[ignore]` 用例覆盖与判据（对齐 spec §9.3 / design §5.3）

- [ ] **REP-P1-01 取消**：学生取消本人 `submitted` 工单（带 `reason`）→ 200 `cancelled`；事件末条为取消事件且 `remark`=原因
- [ ] **REP-P1-02 取消失败**：取消本人 `completed` → 409 `INVALID_STATE_TRANSITION`；取消他人工单 → 404（按 P1-R7 口径，建议 404）
- [ ] **REP-P1-03 退回**：管理员退回范围内 `processing` 工单（带 `reason`）→ 200 `rejected`；事件 `remark`=原因；学生可经 `GET .../events` 见
- [ ] **REP-P1-04 退回校验**：缺 `reason` → 400；学生/`knowledge_admin` 调用 → 403；超范围工单 → 404
- [ ] **REP-P1-05 分派**：管理员分派范围内工单给合法处理人 → 200；`assignee_id` 更新、**状态不变**、事件末条为分派事件（`old=new=当前状态`）
- [ ] **REP-P1-06 分派校验**：非法 `assignee_id` → 400；不满足身份约束的被分派人 → 按 P1-R5 定稿拒绝（建议 400/404）
- [ ] **REP-P1-07 重开**：管理员重开 `rejected`/`cancelled` 工单 → 200；目标状态正确（建议 `processing`）；事件末条为重开事件
- [ ] **REP-P1-08 重开校验**：重开 `processing`/`completed` → 409；超范围 → 404
- [ ] **REP-P1-09 并发**：并发对同一工单执行同一 P1 动作 → 仅一成功、另一 409、事件只增 1（取消/退回/重开类）
- [ ] **REP-P1-10 身份伪造**：请求体/路径携带 `creator_id`/`user_id` → 仍按令牌用户/范围判定（伪造不生效）
- [ ] **REP-P1-11 回归**：B5-S1 主链（受理→开始→请求确认→确认完成）与既有列表/详情/事件**无回归**

### S9.3 取证与标注

- [ ] 记录真实输出摘要（通过/失败用例、关键断言、`request_id`、`ticket_no`、事件 `remark`）
- [ ] 未执行或被 fixture/环境阻塞项**如实标注"阻塞/未执行"**，**严禁**声称"应该能过"
- [ ] 依赖未定稿决策的断言（P1-R2/R3/R4/R5/R6/R7/R8）标"口径待确认"

**验收标准：** `#[ignore]` 用例对运行中 `campuslife-db` **实执行一次**并记录真实结果；目标实例经 `docker exec` 确认；未执行项如实标注。Docker daemon 不可达时如实标注"阻塞/未执行"。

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

> **工程注意事项（既往实证）：** ① 长 docker 命令宜用脚本封装写日志；② 后台常驻服务不可与等待合并在一条命令（须分步探测）；③ `docker compose build` 走 buildx 可能因锁文件权限失败，改用 `DOCKER_BUILDKIT=0`；④ Docker daemon 反复不可达时不要重复轮询，改做不依赖 daemon 的收尾核对。

---

## S10. 干净库迁移回归（`0001`→`0004`）【需真实容器/数据库 · 当前阻塞】

**目标：** 在重建的干净库上按序执行 `0001`→`0004`，确认既有表/外键/约束/索引完好、`/api/v1/health` 200、既有功能无回归。**本轮无新迁移，故为回归验证。**

**涉及文件：** 无源码改动（仅执行与取证）。

**依赖：** S9（迁移已随 `run_migrations` 编译期嵌入）。**当前 Docker daemon 不可达 → 标注"阻塞/未执行"**。

### S10.1 重建干净库并触发迁移

- [ ] `docker compose -f deploy/compose.yaml down -v` 后 `up -d`，确认容器 `healthy`
- [ ] 启动后端触发 `run_migrations`（启动时统一执行；**本轮无新增迁移调用**）
- [ ] 确认 `0001`→`0004` 依序成功、无错误

### S10.2 结构与探活取证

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

## S11. 质量门槛与交付汇报

**目标：** 通过全部门槛命令，产出结构化交付汇报，自检无越界改动，显式披露公共文件扩展。

**涉及文件：** 无源码改动（仅执行与汇报）。

**依赖：** S1–S10。

### S11.1 质量门槛（可执行）

- [ ] `cargo fmt --all --check` 通过
- [ ] `cargo check --offline --locked` 通过
- [ ] `cargo test --offline --locked` 通过（含 `domain::repair` 单测、`tests/repair_api.rs` 无库降级用例）
- [ ] 代码规模守则自检：Handler ≤40 行且无业务计算；普通文件 ≤400 行（若 `api/repair.rs`/`application/repair.rs` 超限须说明或拆分）；SQL 全参数绑定；注释解释"为什么"

### S11.2 越界改动自检（可执行）

- [ ] `git diff --stat` 确认改动**仅限**允许范围内 7 文件（含经 P1-W1 确认的 `src/domain/ports.rs`）；未改动 `project/docs/`、前端、`Dockerfile`/`deploy/compose.yaml`、迁移 `0001`–`0004`、`src/error.rs`、`src/state.rs`
- [ ] 确认未新增任何 crate（`Cargo.toml`/`Cargo.lock` 无依赖变更）；`.env`/`target/` 未被提交
- [ ] **公共文件扩展显式披露**：逐文件声明 `src/domain/repair.rs`、`src/domain/ports.rs`、`src/application/repair.rs`、`src/infrastructure/repair_repo.rs`、`src/api/repair.rs`、`src/api/router.rs` 的改动内容、理由与影响面

### S11.3 结构化交付汇报（缺一不可）

- [ ] ① 文件清单及职责（区分**扩展**/新增；显式区分"B5-S1 已实现主链"与"本轮 P1 新增分支"）
- [ ] ② 实际命令与真实输出摘要（区分"编译/格式"、"无库降级测试"、"真实库测试"、"干净库迁移"**四类结论**，未执行项标注阻塞）
- [ ] ③ 与 `api.md` §5.1/§5.3 逐字段对照（4 端点路径/方法/权限/响应 `{id,ticket_no,status}`；`status` 仅七值；P1 动作矩阵与转换图对照）
- [ ] ④ 未解决问题与假设（含全部待确认项 `P1-R1`–`P1-R13`、`P1-W1` 与契约拟改点 `C-P1`–`C-P6`）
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
| 编译与格式 | S11.1 | **可执行**（不依赖沙箱） | `cargo fmt --all --check` / `cargo check --offline --locked` |
| 领域纯规则单测 | S2.5 | **可执行**（无需数据库） | `cargo test --offline --locked domain::repair` |
| 无库降级 API 测试 | S8.2 | **可执行**（死端口模式） | `cargo test --offline --locked --test repair_api` |
| 真实库 `#[ignore]` 用例 | S9.2 | **阻塞**（Docker daemon 不可达；端口被拦） | 见 S9.1 方式 A / 方式 B |
| 干净库迁移回归（本轮无新迁移） | S10 | **阻塞**（Docker 不可达） | `docker compose -f deploy/compose.yaml down -v && up -d` + `docker exec ... psql` |
| 容器编排静态校验 | S10.2 | **可执行** | `docker compose -f deploy/compose.yaml config` |
| 越界改动自检 | S11.2 | **可执行** | `git diff --stat` / `git status --short` |

> **阻塞标注：** 当前 agent 沙箱内 Docker daemon 不可达（`desktop-linux`/`default` 命名管道缺失；宿主→Docker 端口映射被拦截；`down -v` 后容器未重建、无可用数据库实例）。S9/S10 的**真实库项标记为"阻塞/未执行"**，待 Docker 恢复后按 S9.1 执行，**不得伪报**（对齐 `testing.md` §1）。

---

## 本轮不做项（Out of Scope）

1. 课程 CRUD / 课表导入（BE19/BE20，`api.md` §4.3/§4.5）→ 其他批次。
2. B6 AI Provider / 文档入库（BE09 + BE27–BE34，`api.md` §6）→ 其他批次。
3. B7 RAG / Agent（BE35–BE43，`api.md` §7）→ 其他批次。
4. 公告 / 通知 / 个人清单（BE44–BE46，`api.md` §8/§9）→ 延后 B8（需新建表）。
5. B2 其余业务表（BE09/BE10/BE12）→ 延后。
6. 管理端 dashboard / 统计（`api.md` §10）→ 延后。
7. 报修附件（`attachment_ids`）落库 → 沿用 B5-S1 决定（保留字段、不落库）。
8. 前端学生/管理端页面实现与 Mock（FE07/FE09）→ 前端负责。
9. 通知/消息推送 → 延后。
10. `dashboard_summary` 遗留契约拟改点 `C-D1`–`C-D8` → **本轮不并入**（沿用 spec §12.2/design §8.3 结论，建议单独立项评审）。
11. 新迁移、`0001`–`0004` 改写、`project/docs/` 实际改写、前端/`Dockerfile`/compose 改动。
12. 通用 `PATCH status` 接口（保持 `patch_not_implemented` 显式 404）。
13. 实际后勤系统对接（D11，`BLOCKED`）；任何种子数据写入 migration。

---

## 待确认决策点（保持"待确认"，不得擅自定稿）

> **口径说明：** 下列 `P1-R*` 均为**待确认/缺失输入**。在用户定稿前，实现按"建议默认"推进（见下表），并在测试断言与汇报中标注"口径待确认"；**一旦用户裁定，须以裁定为准修订本文档对应子任务与断言**。

| 编号 | 事项 | 状态 | 对本轮的影响 | 建议默认（待用户确认） |
|---|---|---|---|---|
| **P1-R1** | 特性分支基线（无 `develop`） | **已裁定（沿用）** | 决定开发分支（S1） | 沿用"**直接在主分支 `main` 开发**"；若改判 `feature/*` 须重新裁定 |
| **P1-R2** | `cancel` 允许的状态集合 | 缺失输入 | 决定取消矩阵与断言（S2.2/S9.2） | `submitted`/`accepted` 可取消；`processing` 起不可学生取消 |
| **P1-R3** | `reject` 允许的状态集合 | 缺失输入 | 决定退回矩阵与断言 | `submitted`/`accepted`/`processing` 可退回；`pending_confirmation` 起不可 |
| **P1-R4** | `reopen` 源/目标状态；`rejected`/`cancelled` 是否终态 | 缺失输入 | 决定重开矩阵、`is_terminal` 口径与断言 | 源=`rejected`/`cancelled`，目标=`processing`；二者**允许重开**故非终态；`completed` 是否可重开另行定稿 |
| **P1-R5** | `assign` 是否改状态；被分派人身份约束与失败口径 | 缺失输入 | 决定分派矩阵、校验（S3.3/S4.2/S5.2）与断言 | **不改状态**（仅设 `assignee_id` 并写事件）；被分派人须为 `service_admin`/`system_admin` 且覆盖工单学校范围；失败建议 400/404 |
| **P1-R6** | 请求体字段名与必填性（`reason`/`assignee_id`/是否支持清空分派） | 契约缺失 | 决定请求 DTO（S6.1）与 400 触发点 | `cancel.reason?`、`reject.reason`（必填）、`assign.assignee_id`（必填；清空另行定稿）、`reopen.reason`（必填） |
| **P1-R7** | 越权/不可见口径（403 vs 404）一致性 | 缺失输入 | 决定 4 端点口径与断言（S5.2/S9.2） | `cancel` 采"本人限定，非本人/不存在→404"；`reject`/`assign`/`reopen` 采"非报修管理员（学生/`knowledge_admin`）→403、范围外/不存在→404"；**须与既有列表/详情/事件口径对齐并经用户裁定** |
| **P1-R8** | `reason` 长度上限 | 缺失输入 | 决定 400 触发点（S2.4） | `cancel.reason ≤ 200`、`reject.reason`/`reopen.reason ≤ 500` 字符（按字符数计） |
| **P1-R9** | `assign` 事件 `old_status=new_status=当前状态` 语义 | 待确认 | 决定事件语义与前端时间轴 | 建议接受（"状态不变的分派事件"）；替代方案（新增事件类型字段）须迁移，本轮不触发 |
| **P1-R10** | 是否新增 `REPAIR_*` 领域细分码 | 待确认 | 决定是否改 `src/error.rs` | **本轮不新增**（沿用通用码），与 B5-S1 一致；一致化另开批次（C-P5） |
| **P1-R11** | 是否扩展 `seed_demo` 提供报修 P1 演示数据 | 缺失输入 | 影响真实库验证便利性 | 真实库用例**自建 fixture**（不改 `seed_demo`），或后续单独扩展并标注 demo |
| **P1-R12** | 分派是否要求"目标在工单学校范围内" | 缺失输入 | 决定分派校验与断言（S3.3/S4.2） | **要求覆盖工单学校范围**（拒绝跨校分派），与范围隔离一致 |
| **P1-R13** | `reopen` 是否保留原退回原因链 | 待确认 | 影响前端时间轴与审计 | 事件只追加即可（无需额外字段）；前端按时间轴展示 |
| **P1-W1** | `src/domain/ports.rs` 是否纳入允许修改白名单（**本规划新增**） | 待确认 | 决定 S3 落点（端口扩展） | 建议**纳入**（`assign` 能力必须挂 `RepairTicketRepo`，该 trait 定义在 `ports.rs`）；若裁定不纳入，改为新增独立端口 trait（仍属公共文件，须另行披露） |
| **D03** | 单校/双校数据范围 | `OPEN` | 影响范围隔离测试 | 默认严格隔离；fixture 含第二学校以验证跨范围拒绝 |
| **D11** | 实际后勤工单对接 | `BLOCKED` | 本轮不涉及 | 保持 `BLOCKED`；本轮以可运行原型为准 |
| **0005 编号** | 迁移序号与文件名（若后续确需） | 本轮不触发 | 决定命名 | 若需则 `0005_repair_p1_transitions.sql`（须先更新 `database.md` 并评审） |

### 契约拟改点（**待评审，本轮不改文档**，仅提请）

| 编号 | 位置 | 现状 | 拟改点（建议） | 理由 |
|---|---|---|---|---|
| **C-P1** | `api.md` §5.1 | `cancel` 端点无请求体示例 | 补 `cancel` 请求体示例（建议 `{ "reason"?: string }`）与允许状态说明 | 使实现与契约一致，前端类型可对齐 |
| **C-P2** | `api.md` §5.1 | `reject`/`reopen` 仅文字，无请求体示例 | 补 `{ "reason": string }`（必填）示例 | 明确"原因"字段名与必填性 |
| **C-P3** | `api.md` §5.1 | `assign` 仅文字"分配处理人（初赛可选）"，无请求体示例 | 补 `{ "assignee_id": uuid }` 示例与"是否改状态"说明 | 明确分派契约与语义 |
| **C-P4** | `api.md` §5.3 / `database.md` §5 | 转换图含 `rejected`/`cancelled` 分支但**未定义源/目标与角色** | 明确 P1 动作矩阵（源状态、目标状态、触发者），并注明"`reopen` 使二者可迁出" | 防止状态机实现与图形歧义 |
| **C-P5** | `api.md` §1.4 / `src/error.rs` | 报修使用通用码；`REPAIR_NOT_FOUND` 未登记 | 明确"报修 404 用通用 `NOT_FOUND`"或登记 `REPAIR_*`（二选一并一致化） | 消除示例与登记表不一致（与 B5-S1 C-R1 一致） |
| **C-P6** | `api.md` §5.1 | 4 个 P1 端点无响应示例 | 补统一响应示例（建议复用 `{ id, ticket_no, status }`） | 与 B5-S1 状态类端点响应一致 |

> 上述改动**本轮不实施**；实施前须同步前端类型与测试（对齐 `development-rules.md` §8）。`C-D1`–`C-D8`（`dashboard_summary` 遗留）**本轮不并入**。

---

## 缺失输入清单（需用户/负责人提供）

1. **`cancel`/`reject`/`reopen` 允许状态与目标状态**（P1-R2/R3/R4）。
2. **`assign` 语义**：是否改状态、被分派人身份约束与失败口径、是否支持清空分派、是否要求覆盖工单学校范围（P1-R5/R6/R12）。
3. **越权/不可见口径一致性**：4 端点 403 vs 404（P1-R7）。
4. **请求体字段名与必填性**（P1-R6）与 **`reason` 长度上限**（P1-R8）。
5. **是否新增 `REPAIR_*` 领域码**（P1-R10，决定是否改 `src/error.rs`）。
6. **是否扩展 `seed_demo` 提供报修 P1 演示数据**（P1-R11）。
7. **`src/domain/ports.rs` 是否纳入允许修改白名单**（P1-W1）。
8. **依赖恢复项（环境）**：真实库验证（S9）与干净库迁移回归（S10）依赖 Docker daemon 可达（当前**阻塞**）；须待 `campuslife-db` 可用后执行并按方式 A/B 记录真实输出。

---

> **本任务清单只规划编码工作，不含实现代码。** 生成后须经用户确认，方可进入编码阶段（由交付编码的代理执行）。所有"待确认"项在获得用户裁定前保持不决，**不得擅自定稿**；实现与契约不一致时**先停下报告**，不得静默偏离契约。