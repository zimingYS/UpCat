# CampusLife 报修工单 P1 工作流（repair_workflow_p1）实现方案设计

> **特性标识：** repair_workflow_p1
> **任务编号：** B5-S2（对应 `project/docs/task-board.md` 的 BE26；衔接已完成 B5-S1 报修第一批 11 端点与 `0004_repair_entities.sql`）
> **文档类型：** 技术设计（Design，"怎么做"；架构、接口、数据模型与业务规则，不含逐行实现）
> **需求基线：** `.codeartsdoer/specs/repair_workflow_p1/spec.md`（V1.0，969 行，已核实存在）
> **契约基线（以当前仓库为准）：** `project/docs/api.md`（§1.1 基础规则、§1.2 统一成功响应、§1.3 统一错误响应、§1.4 状态码与业务错误码、§1.5 角色与数据权限、§5.1 报修 API 清单、§5.3 工单状态、§14 交付清单 P1）、`project/docs/database.md`（§5 报修状态机、§7 索引与约束建议、§8 migration 规范、§9 数据种子与隐私、§10 变更流程）、`project/docs/architecture.md`（§4 后端依赖方向、§7 架构约束）、`project/docs/development-rules.md`（§2.1 Rust 后端分层、§3 文件与函数规模、§6 Rust 代码规范、§8 API 规范、§9 数据库规范、§10 安全规范、§12 测试要求、§14 DoD）、`project/docs/task-board.md`（BE26、§2.2 DoD、§8.3/§8.4、§9.2 权限测试）、`project/docs/testing.md`
> **存量代码基线（实测，2026-11-02）：** `backend_foundation`（B1 包络/错误/路由/`request_id`/迁移机制 + `0001`）、`auth_and_permission`（B3/B3.5 认证、角色、范围判定 + `0002`）、`schedule_query`（`0003`）、`repair_ticket`（B5-S1：`0004_repair_entities.sql` + 11 个受保护端点 + `RepairService` + 工单状态机领域纯规则）、`dashboard_summary`（BE21）、`docker_configuration`、`infra_hardening`
> **本轮结论（V1.0）：** 落地 B5-S2——在既有 `repair_routes` 受保护分组**新增 4 个端点**：`POST /api/v1/repairs/{ticket_id}/cancel`（工单本人）、`POST /api/v1/admin/repairs/{ticket_id}/reject`、`/assign`、`/reopen`（服务管理员）。**本轮不新增数据库迁移**（`rejected`/`cancelled` 已在受控 CHECK 内、`assignee_id` 列已存在、事件表 `remark` 可承载原因）、**不新增任何 crate**、**不新增配置项**、**不改 `src/error.rs`/`src/state.rs`**。
> **约束：** 本文只做设计，**不修改任何代码或 `project/docs/` 契约文档**；分支基线、状态集合、请求字段、越权口径、原因长度等未决项一律保持"待确认"，**不擅自定稿**；如确需改契约，仅在第七章列出拟改点并提请评审。

---

# 一、需求与存量功能关系分析

本章以 `project/backend` 的**真实代码现状**（非 spec 描述）为准，逐条比对需求与存量实现的匹配程度，作为增量设计的基础。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 判定依据：功能语义与存量代码**完全或高度**重合，无需改造或仅需接入即可复用。匹配度四档：100%（直接可用）/ 75%（主体可用，需小幅修正）/ 50%（机制在、语义待补）/ 25%（仅骨架）。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 受控状态七值（`submitted/accepted/processing/pending_confirmation/completed/rejected/cancelled`） | `RepairStatus` 枚举 + `from_str`/`as_str` 双向映射 | `src/domain/repair.rs:16-58` | 100% |
| 统一成功响应包络（`code(HTTP整数)/message/data/request_id`，**无 `success`**） | `ApiResponse<T>` + `ApiResponse::ok` / `created` | `src/error.rs:123-155` | 100% |
| 统一错误响应包络（`code/error_code/message/data:null/[details]/request_id`） | `ApiErrorBody` + `impl IntoResponse for ApiError` | `src/error.rs:158-167,332-345` | 100% |
| `request_id` 生成（`req_` 前缀）/沿用/回显 | `RequestId::generate/parse_or_generate/is_valid` + `request_id` 中间件 | `src/error.rs:92-120`、`src/api/middleware.rs` | 100% |
| 通用业务码（400/401/403/404/409/503/500 等） | `ErrorCode` 通用变体（含 `Forbidden`/`NotFound`/`Conflict`/`InvalidStateTransition`/`ValidationError`/`ServiceUnavailable`） | `src/error.rs:17-40,42-66,69-89` | 100%（**复用，不新增 `REPAIR_*`**，见 C-P5） |
| 受保护路由分组 + 鉴权中间件 | `repair_routes` 子 Router + `route_layer(from_fn_with_state(auth_guard))` | `src/api/router.rs:68-101` | 100% |
| 前置参数校验中间件（非法参数在鉴权前 400） | `validate_repair_request` + `validate_repair_parts`（路径 UUID 段 + 查询串） | `src/api/repair.rs:226-303`、`src/api/router.rs:101` | 100%（**已覆盖 P1 路径**，见 1.2.5） |
| 可信认证上下文注入与提取 | `auth_guard` → `AuthContext{user,profile}`；`AuthContext: FromRequestParts`（缺失即 401） | `src/api/auth_middleware.rs:16-78` | 100% |
| 身份/范围判定能力（本人 / 报修管理员 / 授权学校集合） | `CurrentUser::can_access_self` + `is_repair_admin` + `can_operate_repair` + `managed_school_ids` | `src/domain/user.rs:87-100`、`src/domain/repair.rs:368-409` | 100% |
| 可见性判定（本人或授权管理员；否则 404） | `RepairService::require_visible` | `src/application/repair.rs:228-247` | 100%（P1 复用其口径） |
| 状态迁移编排（取数 → 归约 `ActorKind` → `next_status` → `apply_transition`） | `RepairService::transition` | `src/application/repair.rs:175-226` | 100%（**需扩展自定义 `remark`**，见 1.1.2） |
| 状态迁移错误分类（`WrongActor`→403；`NotAllowed`/`TerminalState`→409） | `map_transition_error` | `src/application/repair.rs:269-278` | 100%（P1 复用，不新增变体） |
| 仓储错误分类（`Conflict`→409 `CONFLICT`；`Unavailable`→503；`Database`→500 脱敏） | `map_repo_error` | `src/application/repair.rs:250-260` | 100% |
| **事务范式**：条件更新（按原状态）+ 影响行数判定 `Applied`/`Conflict`/`NotFound` + 同事务写事件 | `SqlxRepairTicketRepo::apply_transition` | `src/infrastructure/repair_repo.rs:338-384` | 100%（**cancel/reject/reopen 直接复用**） |
| 端口 trait + 仓储错误类型 | `#[async_trait]` 端口 + `RepoError{Unavailable,Conflict,Database}` + `RepoResult` | `src/domain/ports.rs:56-65,130-155` | 100% |
| 惰性连接池（DB 不可用仍可启动）+ 连接层错误映射 | `create_lazy_pool` + `pool_or_unavailable` + `map_db_error` | `src/infrastructure/database.rs`、`src/infrastructure/repair_repo.rs:22-33` | 100% |
| 状态装配（`RepairService` 及三个仓储） | `AppState.repair` + `RepairService::new` | `src/state.rs:38,90-100` | 100%（**无需改动**，见 1.1.2 说明） |
| `repair_tickets.assignee_id` 列（可空，FK `users`，`ON DELETE SET NULL`） | `0004` 建表显式保留 | `migrations/0004_repair_entities.sql:42` | 100%（P1 **启用**，无需新列） |
| `repair_tickets.status` 受控 CHECK（含 `rejected`/`cancelled`） | `repair_tickets_status_check` | `migrations/0004_repair_entities.sql:47-49` | 100% |
| `repair_ticket_events.remark text`（可空，已用于承载动作文案） | `0004` 建表 + `create` 写入 `"学生提交报修"` | `migrations/0004_repair_entities.sql:73`、`src/infrastructure/repair_repo.rs:207-216` | 100%（P1 承载退回/取消/重开原因） |
| `repair_ticket_events.old_status/new_status` 受控 CHECK（含 `rejected`/`cancelled`） | 两个 CHECK 约束 | `migrations/0004_repair_entities.sql:75-80` | 100% |
| 事件只追加、升序回放 | `SqlxRepairEventRepo::list_by_ticket`（`ORDER BY created_at ASC, id ASC`） | `src/infrastructure/repair_repo.rs:398-438` | 100% |
| 工单状态视图 DTO `{id, ticket_no, status}` | `TicketStatusDto` + `to_status_dto` | `src/api/repair.rs:160-165,613-619` | 100%（P1 响应复用，避免字段漂移） |
| 自定义 JSON 提取器（`JsonRejection` → 统一 400 包络） | `ApiJson<T>` | `src/api/repair.rs:27-51` | 100% |
| 无库降级 HTTP 集成测试范式 | `test_state()`（死端口 `127.0.0.1:59999`）+ `spawn_server()`（`127.0.0.1:0` + `axum::serve` + `reqwest`） | `tests/repair_api.rs:18-44` | 100%（P1 **扩展**同文件） |
| 真实库用例范式（`#[ignore]` + `purge` 自清理 + 自建 fixture + `login`） | `repair_flow_with_real_database` | `tests/repair_api.rs:166-607` | 100%（P1 复用 fixture 骨架） |
| 通用 `PATCH status` 显式 404 禁止项 | `patch_not_implemented`（公开层注册，避免被鉴权层拦截成 401） | `src/api/repair.rs:534-538`、`src/api/router.rs:45-49` | 100%（**保持现状**） |

**结论：** P1 所需的**横切底座（包络 / `error_code` / `request_id` / 路由与鉴权 / 身份范围判定 / 条件更新事务 / 409-403-404 错误映射 / 前置校验 / 测试范式）已全部就绪**；且 **P1 的目标状态值（`rejected`/`cancelled`）与 `assignee_id` 列均已存在**。本轮主要是"**4 个端点 + 状态机扩展 + 1 个 `assign` 仓储方法 + 4 个 Handler/DTO + 4 条路由 + 测试**"，**无需重构底座，无需新增迁移、依赖或配置项，无需改动 `src/error.rs`/`src/state.rs`**。

### 1.1.2 需要扩展的功能

> 判定依据：存量已有机制主体，但需求语义尚未覆盖，需在**不破坏既有契约与中间件顺序**的前提下做增量改造。

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---|---|---|---|
| `TransitionAction` 覆盖 P1 四动作 | 仅 `Accept`/`Start`/`RequestConfirmation`/`ConfirmCompletion` 四值；注释明确"P1 的 reject/cancel/assign/reopen 不在本轮"（`src/domain/repair.rs:60-88`） | **差异**：无 `Cancel`/`Reject`/`Assign`/`Reopen` 枚举值与 `as_str`/`remark` 分支 | **扩展**枚举（+4 值），补 `as_str`/`remark` 分支（`src/domain/repair.rs:60-88`）；**这是本轮核心领域改动** |
| `next_status` 允许矩阵覆盖 P1 | 仅 4 条主链（`src/domain/repair.rs:142-157`）；判定顺序：终态 → `(current,action)` 矩阵 → 角色（`src/domain/repair.rs:131-163`） | **差异**：无 P1 分支；`is_terminal` 仅 `Completed`（`src/domain/repair.rs:54-57`） | **追加** P1 迁移分支（含角色判定），**保持判定顺序与错误分类**（409 vs 403 语义不变） |
| `is_terminal` 与"重开"一致 | 注释在 dashboard 侧已把 `rejected`/`cancelled` 视为"已终结"（`src/domain/dashboard.rs:46-47,100-101`），但 `is_terminal` 不含二者 | **差异**：口径需明确"`rejected`/`cancelled` 可被 `reopen` 迁出" | **明确** `is_terminal` 仅 `Completed`（保持现状）；在文档与单测中固化"`rejected`/`cancelled` 非终态、可重开"（对齐 §5.5，见 P1-R4） |
| 处置原因（`reason`）领域纯校验 | `validate_create` 校验创建字段（`src/domain/repair.rs:192-246`），无 `reason` 校验 | **差异**：P1 需要 `cancel` 可选、`reject`/`reopen` 必填、长度上限的纯校验 | **新增** `reason` 长度常量与校验纯函数（可与 `RepairFieldError` 复用），供 `application` 调用 |
| `RepairService::transition` 支持调用方自定义 `remark` | `remark` 固定为 `action.remark()`（`src/application/repair.rs:204`） | **差异**：`cancel`/`reject`/`reopen` 需携带"处置原因"写入事件 `remark` | **扩展**：新增可传自定义 `remark` 的入口（`None` 时回退 `action.remark()`），**保持既有默认文案对 B5-S1 无行为改变** |
| `assign` 编排（分派对象校验 + 更新 `assignee_id` + 写事件） | `RepairService` 无 `assign`；仓储无"更新 `assignee_id`"方法 | **差异**：需"范围判定 + （可选）被分派人身份校验 + 事务内更新 `assignee_id` + 写事件" | **新增** `RepairService::assign` 编排 + `RepairTicketRepo::assign` 仓储方法（事务内，见 2.5/2.6） |
| `assign` 的仓储写入 | `apply_transition` 仅改 `status`（`src/infrastructure/repair_repo.rs:338-384`） | **差异**：需改 `assignee_id` 且**可能不改 `status`** | **新增**仓储方法（字面量 SQL + 参数绑定；**禁用 `format!` 拼接**）；复用同事务"改数据 + 写事件"范式 |
| 端口层 `assign` 能力 | `RepairTicketRepo` 仅 5 个方法（`src/domain/ports.rs:130-150`） | **差异**：无分派能力与（可选）被分派人校验能力 | 在 `RepairTicketRepo` **追加**方法（复用 `RepoError`/`RepoResult`，**不新增错误类型**）；**不改 `state.rs`**（端口已在既有装配中） |
| 4 个薄 Handler + 请求 DTO | 11 个 Handler + DTO，无 P1 端点（`src/api/repair.rs:305-532`） | **差异**：无 `cancel`/`reject`/`assign`/`reopen` Handler 与请求 DTO | **新增** 4 个 Handler（≤40 行、无业务计算）+ 4 个请求 DTO；响应复用 `TicketStatusDto` |
| 4 条受保护路由 | `repair_routes` 仅 11 条（`src/api/router.rs:68-101`） | **差异**：无 P1 路由 | **仅追加** 4 条 `.route(...)`，**不改** `public`/`protected`/`schedule_routes`/`dashboard_routes` 与层序 |
| 报修集成测试覆盖 P1 | `tests/repair_api.rs` 覆盖 11 端点 + 真实库主链（`tests/repair_api.rs:46-607`） | **差异**：无 P1 动作断言 | **扩展**该文件：4 动作的无库降级 + 真实库合用例 |

> **关于 `src/state.rs`**：P1 的 `assign` 若需校验被分派人身份，设计选择**把该校验能力挂在既有 `RepairTicketRepo` 端口**（读取 `user_roles`），因此 `AppState` 的字段与 `RepairService::new` 的参数列表**不变**——这与 spec §7.1.5"`state` 无需改动"一致（见 1.2.4 / 2.6 的理由）。

### 1.1.3 需要新增的功能或接口

> 判定依据：存量代码**完全没有**对应实现。按业务模块分组，标注输入 / 输出 / 核心逻辑与依赖关系。

**（A）状态机领域扩展（`domain` 层，无 SQL/HTTP 依赖）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| P1 迁移动作枚举 | — | `TransitionAction::{Cancel,Reject,Assign,Reopen}` | 与既有 4 动作并列；`as_str`/`remark` 给出审计文案 | 无 |
| P1 允许迁移判定 | 当前状态、P1 动作、`ActorKind` | `Ok(目标状态)` 或 `NotAllowed`/`WrongActor`/`TerminalState` | 在既有矩阵追加 4 分支；`cancel`=Owner、其余=RepairAdmin | `RepairStatus`/`ActorKind` |
| 终态口径 | 状态 | `bool` | `completed` 为绝对终态；`rejected`/`cancelled` 非终态（可重开） | 无 |
| 处置原因纯校验 | `reason` 文本 + 必填/上限 | `Ok(())` 或 `RepairFieldError{field:"reason"}` | 必填非空白、按**字符数**计上限；`cancel` 可选、`reject`/`reopen` 必填 | 无 |

**（B）`assign` 端口与仓储（`domain/ports.rs` 追加；`infrastructure/repair_repo.rs` 实现）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 分派写入仓储 | `ticket_id`、期望状态、`assignee_id`、操作者、`remark` | `Applied`/`Conflict`/`NotFound` | 事务内 `UPDATE ... SET assignee_id=$3, updated_at=now() WHERE id=$1 AND status=$2` + 插入事件（`old_status=new_status=期望状态`）；按影响行数判定 | 既有事务范式、`map_db_error` |
| （可选）被分派人校验 | 被分派人 `user_id` + 工单 `school_id` | `bool` | 一次查询 `user_roles`：是否为 `service_admin`/`system_admin` 且覆盖该学校（或 `global`） | 现有 `user_roles` 表 |

**（C）`assign` 应用编排（`application/repair.rs`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `RepairService::assign` | `ticket_id`、`assignee_id`、`reason?`、`actor` | 最新工单状态视图 | 角色/范围判定（403/404）→ 状态机判定（409）→ 被分派人校验（待确认）→ 事务内更新 + 写事件 | 端口 + `domain::repair` |

**（D）报修 API（`api/repair.rs` + `api/router.rs`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 4 个请求 DTO | — | `CancelRequest`/`RejectRequest`/`AssignRequest`/`ReopenRequest` | 显式 DTO（`reason`/`assignee_id`）；**禁直接序列化 SQLx 实体** | `serde` |
| 4 个薄 Handler | HTTP 请求 + `AuthContext` | 统一包络（复用 `TicketStatusDto`） | 参数解析、调用服务、DTO 转换；**无状态机计算** | `RepairService` |
| 4 条路由 | 子 Router | 4 条受保护路由 | 追加进既有 `repair_routes`，复用既有两层中间件 | `build_router` |

**（E）测试（`tests/repair_api.rs` 扩展）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 领域单测 | 状态/动作/角色/原因 | 断言 | 覆盖 P1 允许/禁止矩阵、终态口径、原因校验 | `cargo test` |
| 无库降级用例 | 请求 + 死端口状态 | 401/400/503/404 断言 | 复刻既有范式 | `test_state`/`spawn_server` |
| `#[ignore]` 真实库用例 | 请求 + 真实库 | 字段级断言 | 自建 fixture + 自清理；覆盖 cancel/reject/assign/reopen 全链路 | `campuslife-db`（当前阻塞） |

## 1.2 存量功能详细分析

> 本节对 1.1.1 的深入解读，聚焦"接口契约 / 业务规则 / 扩展点 / 约束"四个维度；不做逐行代码解读，不复述注释。

### 1.2.1 状态机现状（`src/domain/repair.rs`）——**P1 扩展的核心对象**

- **受控状态（接口契约）**：`RepairStatus` 七值，`from_str`/`as_str` 双向映射齐备（`src/domain/repair.rs:16-58`）；`is_terminal` 仅 `Completed`（`:54-57`）。
- **动作枚举（扩展点）**：`TransitionAction` 4 值 + `as_str`/`remark`（`:60-88`）——`remark` 是既有"事件文案"扩展点，P1 四动作各需一个文案（如 `"取消工单"`/`"退回工单"`/`"分派处理人"`/`"重新打开工单"`）。
- **操作者类别（业务规则）**：`ActorKind::{Owner,RepairAdmin}`（`:90-97`），由 `application` 依据 `AuthContext` 与工单归属归约。
- **判定顺序（关键约束）**：`next_status` 先排除终态 → 判 `(current, action)` 是否在允许矩阵 → 最后校验角色（`:127-163`）。**这保证了"非法迁移"（409）与"角色不符"（403）的区分**：角色不符但迁移本身非法时先命中 `NotAllowed` 返回 409；迁移合法但角色不符才返回 `WrongActor`（403）。P1 必须沿用该顺序。
- **矩阵表达方式（扩展点）**：以 `match (current, action) => (expected_actor, next)` 单点表达（`:142-157`）；P1 追加分支不改既有 5 条语义。
- **领域错误**：`RepairTransitionError::{NotAllowed,WrongActor,TerminalState}`（`:99-125`）——**P1 不新增错误变体**，沿用分类。
- **约束**：`domain` **不得**依赖 axum/sqlx（`:1-10` 注释与 layered 架构）；纯函数、可独立单测（`:411-588` 已建立单测范式）。

### 1.2.2 应用编排现状（`src/application/repair.rs`）

- **`transition` 契约**：`find_by_id` → 归约 `ActorKind`（本人 `can_access_self` / 或 `can_operate_repair` 范围判定；两者皆否 → **404 不泄露存在性**）→ `next_status`（错误经 `map_transition_error` 映射 403/409）→ `apply_transition`（`Applied`/`Conflict`/`NotFound` 分别返回最新工单 / 409 / 404）（`src/application/repair.rs:175-226`）。
- **`remark` 现状（差异点）**：固定 `Some(action.remark().to_string())`（`:204`）——P1 需支持自定义原因。
- **可见性**：`require_visible` 恒以"本人或授权管理员"判定，否则 404（`:228-247`）——`cancel` 复用其"本人"口径。
- **错误映射（复用点）**：`map_transition_error`（`WrongActor`→403、`NotAllowed`/`TerminalState`→409 `INVALID_STATE_TRANSITION`，`:269-278`）；`map_repo_error`（`Conflict`→409 `CONFLICT`、`Unavailable`→503、`Database`→500 脱敏，`:250-260`）。**P1 复用，无需新增。**

### 1.2.3 仓储与事务现状（`src/infrastructure/repair_repo.rs`）

- **`apply_transition`（可直接复用）**：事务内条件更新 `UPDATE repair_tickets SET status=$3, updated_at=now() WHERE id=$1 AND status=$2`（`:343-352`）→ 影响 0 行时二次探测存在性区分 `Conflict`/`NotFound`（`:354-366`）→ 同事务插入事件（`:369-380`）。**cancel/reject/reopen 均只改 `status`，可直接走此路径。**
- **`assign` 差异**：需改 `assignee_id`，`apply_transition` 不改该列，故**必须新增仓储方法**（原则：改哪列就写哪列的 SQL，不复用改 `status` 的语句）。
- **约束**：SQL 全参数绑定、列名以**字面量**书写（`:1-7` 注释）；**禁用 `sqlx::query!`/`query_as!` 编译期宏**；`db=None` → `Unavailable`（`:22-24`）；错误经 `map_db_error`（`:26-33`）。
- **事务边界在仓储内**：P1 各动作沿用"改数据 + 写事件"同事务（禁止"数据已改但无事件"）。

### 1.2.4 端口现状（`src/domain/ports.rs`）

- `RepairTicketRepo`（`:130-150`）：`create`/`find_by_id`/`list_by_creator`/`list_by_scope`/`apply_transition`。**P1 在此追加 `assign`（及可选被分派人校验）**，复用 `RepoError`/`RepoResult`，**不新增错误类型**。
- **不改 `state.rs` 的理由**：`RepairTicketRepo` 已在 `AppState`/`RepairService::new` 装配（`src/state.rs:92-100`）——把分派与（可选）被分派人校验挂在既有端口上，即可避免改动 `state.rs` 与 `RepairService::new` 签名。

### 1.2.5 API 与路由现状（`src/api/repair.rs`、`src/api/router.rs`）——**含前置校验覆盖核对结论**

- **Handler 范式**：薄 Handler + `ApiJson` 提取器 + `run_transition` 共用封装（`src/api/repair.rs:540-560`）；DTO 显式转换，**禁止 SQLx 实体直接响应**。
- **路由层序（关键约束）**：`repair_routes` 先用 `route_layer(auth_guard)` 再 `route_layer(validate_repair_request)`；因 `route_layer` 后添加者在外层，故**前置校验先于鉴权**（`src/api/router.rs:97-101`）。P1 追加路由不得改动该层序。
- **前置校验覆盖 P1 路径的核对结论**：`validate_repair_parts` 在 `segments` 中定位 `"repairs"` 并校验其后一段为 UUID（`src/api/repair.rs:229-235`）。对 `/api/v1/repairs/{id}/cancel`，段为 `[…,"repairs","{id}","cancel"]`，`repairs` 下标 2，其后段 `{id}` 被校验；对 `/api/v1/admin/repairs/{id}/reject|assign|reopen`，段为 `[…,"admin","repairs","{id}","reject"]`，`repairs` 下标 3，其后段 `{id}` 被校验。**结论：既有前置校验已覆盖 4 条新路径的 UUID 段，无需新增校验中间件。**
- **`PATCH` 禁止项**：`patch_not_implemented` 在**公开层**注册（`router.rs:45-49`），使 `PATCH /repairs/{id}` 稳定 404 而不被鉴权层拦截成 401——P1 **保持现状**。

### 1.2.6 迁移与数据现状（`migrations/`）——**"无需新迁移"的核对结论**

- 现有迁移：`0001`–`0004`（`0004` 为报修三表，`migrations/0004_repair_entities.sql`）。
- `repair_tickets`：`assignee_id uuid REFERENCES users(id) ON DELETE SET NULL`（`:42`，注释"本轮不驱动分配（P1），保留列以备后续"）；`status` CHECK 含七值（`:47-49`）。
- `repair_ticket_events`：`remark text`（`:73`）；`old_status/new_status` CHECK 含七值（`:75-80`）。
- **结论：P1 的目标状态值、`assignee_id` 列、事件 `remark` 列均已存在——本轮无需新增迁移、无需新增表/列/约束/索引**（对齐 spec §6.3）。`0001`–`0004` **禁止改写**；若后续确需新结构，编号顺延 `0005`（须先更新 `database.md` 并评审）。
- **索引充分性结论**：P1 动作均"按主键 `id` 读 + 按主键条件更新"（命中主键索引）；事件插入走既有表；`assign` 若校验被分派人走 `user_roles` 既有索引 `idx_user_roles_user_id`（`migrations/0001:59`）。**无新增全表扫描模式。**

### 1.2.7 测试现状（`tests/repair_api.rs`）

- 无库降级：`ENDPOINTS` 11 端点 401（`:46-91`）、非法参数 400（`:93-118`）、无库 503（`:120-137`）、通用 PATCH 404（`:139-160`）。
- 真实库：单用例 `repair_flow_with_real_database`（`:385-607`），含 `purge`/`seed`/`login`/`post_json`/`get_json`，覆盖分类隔离、创建、幂等、主链、范围隔离、事件升序。
- **约束**：无库时**无法完成鉴权**，故"真实状态流转/范围隔离/并发"不能在无库场景断言（`:3-5` 注释），须真实库验证；真实库需 `DATABASE_URL` 且走容器网络（见第五章）。

### 1.2.8 契约现状核对结论（`api.md` §5.1/§5.3、`database.md` §5）

| 项 | 实测现状 | 对本轮影响 |
|---|---|---|
| `api.md` §5.1 端点清单 | 已登记 4 个 P1 端点（`:450,455,456,459`）但**仅一行文字说明**，无请求/响应示例 | 字段名/必填性 → 拟改点 C-P1/C-P2/C-P3/C-P6，待评审（不改文档） |
| `api.md` §5.3 状态集合 | 七值齐备（`:481-489`） | P1 目标状态无需新增枚举值 |
| `api.md` §5.3 转换图 | 含 `rejected`/`cancelled` 分支但**未定义各动作源/目标状态与角色**（`:491-498`） | P1 动作矩阵 → 拟改点 C-P4，待评审 |
| `api.md` §1.4 领域码表 | 仅 `AUTH_*`/`SCHEDULE_*`，**未登记 `REPAIR_*`** | P1 沿用通用码 `NOT_FOUND` 等 → 拟改点 C-P5（与 B5-S1 C-R1 一致） |
| `database.md` §5 状态机 | 文字建议 `accepted/processing -> rejected`、"cancelled 按规则限制"，**未定义 `reopen`** | P1 矩阵与 C-P4 同步（`reopen` 使 `rejected`/`cancelled` 可迁出） |
| `api.md` §14 P1 清单 | "工单退回、取消、分派和重新打开"（`:873`） | 与本轮范围一致 |

**结论：** P1 契约存在"字段/结构/口径"缺口，均属**拟修改或待确认**；本轮按"最小一致实现 + 第七章建议默认 + 如实标注"处理，**不擅自改文档、不擅自定稿**。

---

# 二、增量设计方案

本章将需求转化为可落地的技术方案，先整体后局部，先宏观后微观；接口设计优先于数据模型；每个方案决策附带选择理由；不罗列多方案而不做选择。

## 2.1 实现模型

### 2.1.1 上下文视图

P1 组件对上游仅暴露 4 个新增 HTTP 端点，对下游仅依赖既有报修组件、既有认证组件与 PostgreSQL；不引入任何新中间件。

```plantuml
@startuml
skinparam componentStyle rectangle
actor "学生（工单本人）" as STU
actor "服务/系统管理员" as ADM
actor "运维/测试" as OPS

component "前端\n(学生工单页 / 管理端工单处理页)" as FE
rectangle "报修 P1 工作流\n(api/application/domain, 复用 B5-S1)" as CORE
component "认证与权限\n(auth_guard + AuthContext)" as AUTH
component "报修业务组件\n(RepairService, 复用并扩展)" as REP
database "PostgreSQL\nrepair_tickets / repair_ticket_events / user_roles" as DB
component "cargo / compose 沙箱" as CI

STU --> FE : 取消本人工单 (Bearer)
ADM --> FE : 退回 / 分派 / 重开 (Bearer)
FE --> CORE : POST /repairs/{id}/cancel\nPOST /admin/repairs/{id}/{reject|assign|reopen}
CORE -> AUTH : 取可信 user_id / 角色 / 授权范围
CORE -> REP : 复用状态机与事务编排（扩展 remark / assign）
CORE --> DB : 参数绑定事务读写（条件更新 + 事件插入）
OPS --> CI : cargo check/test；compose 干净库回归
CI --> CORE : 编译 / 格式 / 测试
CORE ..> FE : 统一包络 (code/message/data/request_id) 与错误包络
@enduml
```

- **上游调用方**：HTTP 客户端（前端 / 测试脚本），一律经 `Authorization: Bearer`；无内部特有协议。
- **下游依赖**：既有报修组件（进程内复用）、既有认证组件（进程内）、PostgreSQL（请求级同步事务读写）。
- **中间件依赖**：**无新增**消息队列 / 缓存；`request_id`、CORS、请求体限制均为既有全局层。
- **通信协议**：REST/JSON（`/api/v1` 前缀）；数据库为 SQL 参数绑定。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "api 层" {
  [4 个薄 Handler\n(cancel/reject/assign/reopen)] as H
  [4 个请求 DTO] as DTO
}
package "application 层" {
  [RepairService\n(transition+remark / assign)] as SVC
}
package "domain 层" {
  [RepairStatus / TransitionAction\nnext_status 状态机] as SM
  [reason 纯校验] as VAL
  [端口: RepairTicketRepo\n(+assign / 可选 assignee 校验)] as PORT
}
package "infrastructure 层" {
  [SqlxRepairTicketRepo\n(apply_transition 复用 + assign 新增)] as TR
}
database "PostgreSQL" as DB

H --> SVC
H --> DTO
H ..> AUTH_MW
AUTH_MW ..> H : 注入 AuthContext
SVC --> SM
SVC --> VAL
SVC --> PORT
PORT <|.. TR
TR --> DB
SVC --> ERR : 领域错误 → AppError(400/403/404/409/503)
@enduml
```

- **模块划分与职责**：`api`（HTTP 契约 + 薄校验）→ `application`（用例编排 / 授权 / 事务结果映射）→ `domain`（状态机纯规则 / 实体 / 端口）；`infrastructure` 实现端口。
- **核心类型**：`RepairService`（编排）；`TransitionAction`/`next_status`（状态机）；`SqlxRepairTicketRepo::assign`（新事务）。
- **依赖方向**：单向 `api → application → domain`，`infrastructure → domain::ports`；`domain` **不引用** axum/sqlx（对齐 `architecture.md` §4、`development-rules.md` §2.1）。
- **配置项**：本轮**不新增**配置（沿用既有 `AppConfig`）。

### 2.1.3 实现设计文档

**（1）P1 状态机扩展（有状态流转场景）**

```plantuml
@startuml
[*] --> submitted : 创建（学生本人, old=null）
submitted --> accepted : 受理（RepairAdmin）
accepted --> processing : 开始处理（RepairAdmin）
processing --> pending_confirmation : 请求确认（RepairAdmin）
pending_confirmation --> completed : 确认完成（Owner）
completed --> [*] : 绝对终态

submitted --> cancelled : 取消（Owner）
accepted --> cancelled : 取消（Owner）
submitted --> rejected : 退回（RepairAdmin）
accepted --> rejected : 退回（RepairAdmin）
processing --> rejected : 退回（RepairAdmin）
rejected --> processing : 重开（RepairAdmin）
cancelled --> processing : 重开（RepairAdmin）

note right of completed
  绝对终态：completed -> * 一律 409（TerminalState）
  跳级 / 倒退 一律 409（NotAllowed）
  角色不符：迁移合法但角色不符 -> 403（WrongActor）
  rejected / cancelled 非终态，但除 reopen 外
  不允许 from->to 其它迁移（矩阵决定）
end note
@enduml
```

- **触发条件与处理**：仅当"当前状态 == 该动作期望的原状态"时允许；否则 `INVALID_STATE_TRANSITION`(409)；角色不符 `FORBIDDEN`(403)。
- **操作者角色约束**：`cancel`=工单本人（`Owner`）；`reject`/`assign`/`reopen`=授权管理员（`RepairAdmin`）；`assign` 的**允许来源状态与是否改状态待确认**（见 P1-R5）。
- **终态口径**：`completed` 为绝对终态；`rejected`/`cancelled` **非终态**（可被 `reopen` 迁出）——`is_terminal` 保持"仅 `Completed`"，与矩阵无矛盾（见 P1-R4）。
- **扩展点**：`TransitionAction` 枚举 + `next_status` 单点矩阵承载"动作→(期望角色, 目标状态)"映射；P1 仅新增枚举分支与矩阵行，**不改既有 5 条主链**。

**（2）P1 动作流程（含事务与并发）**

```plantuml
@startuml
participant "Handler(api)" as API
participant "RepairService(application)" as APP
participant "domain(状态机/校验)" as DOM
participant "仓储(事务)" as INF
participant "PostgreSQL" as DB

API -> APP : transition_with_reason(id, Action, reason, actor)
APP -> INF : find_by_id(id) 判可见性/范围（不可见 → 404）
alt 管理员端点且非报修管理员
  APP --> API : 403 FORBIDDEN（无副作用）
else 可见
  APP -> DOM : next_status(当前状态, Action, kind)
  alt 允许
    APP -> DOM : 校验 reason（cancel 可选 / reject|reopen 必填+长度）
    alt reason 非法
      APP --> API : 400 VALIDATION_ERROR（details.field=reason）
    else reason 合法
      APP -> INF : apply_transition（条件更新 status + 写事件, remark=reason?）
      INF -> DB : BEGIN; UPDATE status WHERE id=$1 AND status=$2; INSERT event; COMMIT
      DB --> INF : rows_affected / ok
      INF --> APP : Applied / Conflict / NotFound
      APP --> API : 200 最新状态视图 / 409 / 404
    end
  else 不允许 / 终态 / 角色不符
    APP --> API : 409 INVALID_STATE_TRANSITION 或 403 FORBIDDEN（无副作用）
  end
end
@enduml
```

- **事务边界**：状态变更与事件写入**同事务**（`BEGIN`…`COMMIT`）；任一步失败 → 回滚（无"改状态无事件"）。
- **并发控制**：`UPDATE ... WHERE id=$1 AND status=$2`（期望原状态）；`rows_affected()==0` 时区分"资源不存在"（`NotFound`→404）与"并发下状态已变"（`Conflict`→409）。

**（3）`assign` 流程（不改状态的写操作）**

```plantuml
@startuml
participant "Handler" as H
participant "RepairService" as S
participant "仓储(事务)" as R
participant "PostgreSQL" as DB

H -> S : assign(id, assignee_id, reason?, actor)
S -> S : 角色/范围判定（非报修管理员 → 403；范围外/不存在 → 404）
S -> R : find_by_id(id) → 当前状态/归属
S -> S : next_status(当前状态, Assign, RepairAdmin)（终态 → 409）
S -> R : （待确认）校验被分派人身份/范围（一次查询）
alt 被分派人不满足约束
  S --> H : 400/404（按 P1-R5 定稿）
else 满足
  S -> R : assign（条件更新 assignee_id + 写事件, old=new=当前状态）
  R -> DB : BEGIN; UPDATE assignee_id WHERE id=$1 AND status=$2; INSERT event; COMMIT
  DB --> R : rows_affected / ok
  R --> S : Applied / Conflict / NotFound
  S --> H : 200 最新状态视图（status 不变）/ 409 / 404
end
@enduml
```

- **是否改状态待确认**：建议默认**不改状态**，仅更新 `assignee_id` 并写一条"状态不变的分派事件"（`old_status=new_status=当前状态`，`remark` 记录分派说明）——见 P1-R5/P1-R9。
- **被分派人校验待确认**：建议默认"须为 `service_admin`/`system_admin` 且覆盖工单学校范围"，失败口径建议 400/404（见 P1-R5/P1-R12）。

## 2.2 接口设计

### 2.2.1 总体设计

- **分类依据**：按"权限主体"分为两类——①学生侧（`cancel`，工单本人）；②管理端（`reject`/`assign`/`reopen`，服务管理员）。
- **接口继承体系**：无继承；统一以 `Router::route()` 注册，复用 `auth_guard` + `validate_repair_request`。
- **稳定性等级**：全部 **稳定（P1）**；路径 / 方法 / 权限严格对齐 `api.md` §5.1（`project/docs/api.md:450,455,456,459`）。
- **命名一致性**：`cancel` 挂在学生资源式路径 `/repairs/{ticket_id}/cancel`；管理端动作为 `/admin/repairs/{ticket_id}/{reject|assign|reopen}`。
- **响应复用**：4 端点成功均返回 `TicketStatusDto` 语义的 `{id, ticket_no, status}`（复用既有 `TicketStatusDto`），避免字段漂移。
- **变更策略**：字段/语义变更须先更新 `api.md` 并评审（`development-rules.md` §8）；本轮不改文档。

| # | 方法 | 路径 | 权限 | 稳定性 | Handler（概念） | 服务方法（概念） | 响应 `data` |
|---|---|---|---|---|---|---|---|
| 1 | POST | `/api/v1/repairs/{ticket_id}/cancel` | 工单本人 | 稳定 | `cancel_repair` | `transition_with_reason(Cancel, reason?)` | `{id,ticket_no,status:cancelled}` |
| 2 | POST | `/api/v1/admin/repairs/{ticket_id}/reject` | 服务管理员 | 稳定 | `reject_repair` | `transition_with_reason(Reject, reason)` | `{id,ticket_no,status:rejected}` |
| 3 | POST | `/api/v1/admin/repairs/{ticket_id}/assign` | 服务管理员 | 稳定 | `assign_repair` | `assign(assignee_id, reason?)` | `{id,ticket_no,status:<不变>}` |
| 4 | POST | `/api/v1/admin/repairs/{ticket_id}/reopen` | 服务管理员 | 稳定 | `reopen_repair` | `transition_with_reason(Reopen, reason)` | `{id,ticket_no,status:<目标>}` |

### 2.2.2 接口清单

> 统一约定：成功 `{code(HTTP整数), message, data, request_id}`（无 `error_code`）；错误 `{code, error_code, message, data:null, [details], request_id}`；下列"响应 `data`"仅取 `data` 主体。请求字段为**待确认最小集合**（见 P1-R6）。

**（A）学生取消工单**

```rust
// POST /api/v1/repairs/{ticket_id}/cancel  （工单本人）
#[derive(Debug, Deserialize)]
struct CancelRequest {
    /// 取消原因（可选；空则写入默认文案）。字段名/上限待确认（P1-R6/R8）。
    #[serde(default)]
    reason: Option<String>,
}
async fn cancel_repair(
    State(AppState), Extension<RequestId>, Path<Uuid>, AuthContext, ApiJson<CancelRequest>,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 工单本人在允许状态将工单置为 `cancelled`，并写事件 |
| 前置条件 | 已认证（`auth_guard`）；`user_id == creator_id`（`can_access_self`）；当前状态 ∈ 允许取消集合（待确认，建议 `submitted`/`accepted`） |
| 后置条件 | 事务内 `status=cancelled` + 事件（`old`=原状态、`new`=`cancelled`、`operator_id`=本人、`remark`=原因或默认文案） |
| 请求字段 | `reason?`（可选；长度上限见 P1-R8，建议 ≤200） |
| 响应 `data` | `{id, ticket_no, status:"cancelled"}` |
| 状态码 | 200；400（`reason` 超长）；401；404（非本人/不存在）；409（不允许状态/并发）；503 |
| 异常映射 | 非本人/不存在→404 `NOT_FOUND`；状态不符→409 `INVALID_STATE_TRANSITION`；`reason` 超长→400 `VALIDATION_ERROR`（`details.field=reason`）；DB 不可用→503 `SERVICE_UNAVAILABLE` |
| 调用示例 | `curl -X POST -H "Authorization: Bearer <t>" -H "Content-Type: application/json" -d '{"reason":"重复报修"}' $BASE/api/v1/repairs/<id>/cancel` |

**（B）管理员退回工单**

```rust
// POST /api/v1/admin/repairs/{ticket_id}/reject  （服务管理员）
#[derive(Debug, Deserialize)]
struct RejectRequest {
    /// 退回原因（**必填**；字段名/上限待确认）。用 Option 接收以便 400 携带 details.field。
    #[serde(default)]
    reason: Option<String>,
}
async fn reject_repair(
    State(AppState), Extension<RequestId>, Path<Uuid>, AuthContext, ApiJson<RejectRequest>,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 授权管理员在允许状态将工单置为 `rejected`，并记录退回原因 |
| 前置条件 | 已认证且 `is_repair_admin`；工单在授权范围内；当前状态 ∈ 允许退回集合（待确认，建议 `submitted`/`accepted`/`processing`） |
| 后置条件 | 事务内 `status=rejected` + 事件（`remark`=原因） |
| 请求字段 | `reason`（必填；长度上限见 P1-R8，建议 ≤500） |
| 响应 `data` | `{id, ticket_no, status:"rejected"}` |
| 状态码 | 200；400（缺/超长 `reason`）；401；403（学生/`knowledge_admin`）；404（范围外/不存在）；409（不允许状态/并发）；503 |
| 异常映射 | 缺/空 `reason`→400 `VALIDATION_ERROR`（`details.field=reason`）；角色不符→403 `FORBIDDEN`；范围外→404；状态不符/并发→409 `INVALID_STATE_TRANSITION` |
| 调用示例 | `curl -X POST -H "Authorization: Bearer <t>" -H "Content-Type: application/json" -d '{"reason":"不属维修范围"}' $BASE/api/v1/admin/repairs/<id>/reject` |

**（C）管理员分派处理人**

```rust
// POST /api/v1/admin/repairs/{ticket_id}/assign  （服务管理员）
#[derive(Debug, Deserialize)]
struct AssignRequest {
    /// 被分派用户 UUID（**必填**）。用 Option 接收以便 400 携带 details.field。
    #[serde(default)]
    assignee_id: Option<Uuid>,
    /// 分派说明（可选；待确认是否允许携带）。
    #[serde(default)]
    reason: Option<String>,
}
async fn assign_repair(
    State(AppState), Extension<RequestId>, Path<Uuid>, AuthContext, ApiJson<AssignRequest>,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 授权管理员为工单设置 `assignee_id`，并写一条分派事件（**是否改状态待确认**，建议不改） |
| 前置条件 | 已认证且 `is_repair_admin`；工单在授权范围内；当前状态允许分派（终态不可，待确认） |
| 后置条件 | 事务内更新 `assignee_id`（+ 可选 `updated_at`）+ 事件（`old_status=new_status=当前状态`，`remark`=分派说明） |
| 请求字段 | `assignee_id`（必填 UUID）；`reason?`（可选；清空分派是否允许待确认，见 P1-R6） |
| 响应 `data` | `{id, ticket_no, status:<不变>}` |
| 状态码 | 200；400（缺/非法 `assignee_id`）；401；403；404（范围外/不存在/被分派人不满足）；409（终态）；503 |
| 异常映射 | 缺 `assignee_id`→400 `VALIDATION_ERROR`（`details.field=assignee_id`）；被分派人不满足约束→400/404（按 P1-R5 定稿）；终态→409 |
| 调用示例 | `curl -X POST -H "Authorization: Bearer <t>" -H "Content-Type: application/json" -d '{"assignee_id":"<uuid>"}' $BASE/api/v1/admin/repairs/<id>/assign` |

**（D）管理员重开工单**

```rust
// POST /api/v1/admin/repairs/{ticket_id}/reopen  （服务管理员）
#[derive(Debug, Deserialize)]
struct ReopenRequest {
    /// 重开理由（**建议必填**；与退回对称；待确认）。
    #[serde(default)]
    reason: Option<String>,
}
async fn reopen_repair(
    State(AppState), Extension<RequestId>, Path<Uuid>, AuthContext, ApiJson<ReopenRequest>,
) -> Result<Json<ApiResponse<TicketStatusDto>>, ApiError>;
```

| 项目 | 内容 |
|---|---|
| 业务说明 | 授权管理员将 `rejected`/`cancelled` 工单重新纳入可处理流程（目标状态待确认，建议 `processing`） |
| 前置条件 | 已认证且 `is_repair_admin`；工单在授权范围内；当前状态 ∈ {`rejected`,`cancelled`}（待确认） |
| 后置条件 | 事务内 `status=<目标>` + 事件（`remark`=理由） |
| 请求字段 | `reason`（建议必填；长度上限 P1-R8，建议 ≤500） |
| 响应 `data` | `{id, ticket_no, status:<目标>}` |
| 状态码 | 200；400；401；403；404；409（非争议状态）；503 |
| 异常映射 | 缺 `reason`（若定稿必填）→400；角色不符→403；范围外→404；`processing`/`completed` 等→409 |
| 调用示例 | `curl -X POST -H "Authorization: Bearer <t>" -H "Content-Type: application/json" -d '{"reason":"申诉成立"}' $BASE/api/v1/admin/repairs/<id>/reopen` |

> 说明：4 端点**均不提供**通用 `PATCH status`；`PATCH /repairs/{id}` 与 `PATCH /admin/repairs/{id}` 仍由 `patch_not_implemented` 显式 404（`src/api/router.rs:45-49`）。

## 2.3 数据模型

### 2.3.1 设计目标

1. **支持的业务场景**：工单本人取消；管理员退回 / 分派 / 重开；每次动作追加一条审计事件。
2. **性能 / 容量 / 扩展性**：动作均为"读 1 行 + 条件更新 1 行 + 插入 1 行"，固定上限的数据库往返（建议 ≤3 次）；按主键收敛，不引入全表扫描（对齐 spec §4.1）。
3. **与存量数据的兼容策略**：**完全复用**既有 `repair_tickets`（含 `assignee_id`/七值 `status`）与 `repair_ticket_events`（含 `remark`/七值 CHECK）；**不新增表/列/约束/索引**；`0001`–`0004` 不改写。
4. **事件不可变**：事件只 INSERT；P1 不提供事件 UPDATE/DELETE 路径。

### 2.3.2 模型实现

**领域对象类图（仅业务属性/方法签名，不含访问修饰符与技术字段如 id/created_at）**

```plantuml
@startuml
class RepairTicket {
  +ticket_no
  +status: RepairStatus
  +assignee_id: UserId?
  +building
  +room
  +description
}
class RepairTicketEvent {
  +operator_id
  +old_status: RepairStatus?
  +new_status: RepairStatus
  +remark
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
  Cancel
  Reject
  Assign
  Reopen
}
enum ActorKind {
  Owner
  RepairAdmin
}
class AssignRequest {
  +ticket_id
  +expected_status
  +assignee_id
  +operator_id
  +remark?
}
RepairTicket "1" *-- "1..*" RepairTicketEvent : 只追加事件轨迹（每次 P1 动作 1 条）
RepairTicket --> RepairStatus : 受控状态
RepairTicket --> UserId : assignee_id（可空，P1 首次启用）
TransitionAction --> RepairStatus : 推导目标状态（Assign 目标=当前状态）
ActorKind --> TransitionAction : 角色约束（Cancel=Owner，其余=RepairAdmin）
@enduml
```

**P1 复用既有表结构与列（要点，非 DDL 重写；DDL 见 `migrations/0004_repair_entities.sql`）**

| 表 | 列 | P1 用途 | 现状 |
|---|---|---|---|
| `repair_tickets` | `status` | 写入 `rejected`/`cancelled`；从二者迁出 | CHECK 已含七值（`0004:47-49`） |
| `repair_tickets` | `assignee_id` | `assign` 写入被分派人 | 列已存在，`FK users ON DELETE SET NULL`（`0004:42`） |
| `repair_tickets` | `updated_at` | 每次 P1 变更刷新 | 既有（`0004:46`） |
| `repair_ticket_events` | `old_status`/`new_status` | 记录迁移前后状态；`assign` 时二者相等 | CHECK 已含七值（`0004:75-80`） |
| `repair_ticket_events` | `operator_id` | 动作操作者（本人或管理员） | 既有（`0004:69`） |
| `repair_ticket_events` | `remark` | 承载取消/退回/重开原因与分派说明 | 可空 `text`（`0004:73`） |

**`assign` 的事务内更新要点（"为什么"）**

1. **条件更新按主键 + 原状态**：`UPDATE repair_tickets SET assignee_id = $3, updated_at = now() WHERE id = $1 AND status = $2`——`$1`=工单 id、`$2`=期望原状态、`$3`=被分派人。与 `apply_transition` 同构的乐观并发控制；`rows_affected()==0` 时二次探测区分 `Conflict`（存在）与 `NotFound`（不存在）。
2. **同事务写事件**：`INSERT INTO repair_ticket_events (ticket_id, operator_id, old_status, new_status, remark) VALUES ($1,$2,$3,$3,$4)`——`old_status=new_status=$3`（期望状态），保证"状态不变的分派事件"语义（P1-R9）。
3. **SQL 卫生**：字面量 SQL + 参数绑定，**禁止 `format!` 拼接**，**禁用 `sqlx::query!`/`query_as!`**（对齐 spec §7.3、开发规范 §9）。
4. **`db=None` 降级**：复用 `pool_or_unavailable` → `RepoError::Unavailable` → 上层 503。
5. **是否新增"被分派人校验"查询**：建议在 `RepairTicketRepo::assign` 前，由 `application` 调用一个只读端口方法（如 `assignee_manages_school(assignee_id, school_id) -> RepoResult<bool>`）完成**一次**查询（对齐 spec §4.1.3"不得对每个候选重复查询"）。该方法内不含业务规则，仅返回事实；是否拒绝由 `application` 判定。

**设计取舍（"为什么"）**

| 决策 | 选择 | 理由 |
|---|---|---|
| 是否新增迁移 | **不新增** | 目标状态值、`assignee_id` 列、事件 `remark` 列均已存在（`0004`）；无表/列/约束缺口（见 1.2.6） |
| cancel/reject/reopen 的写入 | **复用 `apply_transition`** | 三者均只改 `status`；复用可保证与 B5-S1 完全一致的并发/事务语义，零重复代码 |
| assign 的写入 | **新增 `assign` 仓储方法** | 改 `assignee_id` 而非 `status`；"改哪列写哪列"原则，避免张冠李戴 |
| 被分派人校验位置 | **端口只读方法 + `application` 判定规则** | 业务规则不入 `infrastructure`；只读查询挂 `RepairTicketRepo` 可不改 `state.rs`（见 P1-R5） |
| assign 是否改状态 | **建议不改**（待确认） | 分派是"分配处理人"，与状态推进正交；改状态会与 `accept`/`start` 语义重叠（P1-R5） |
| 事件 `remark` 承载原因 | **复用既有 `remark` 列** | 无需新列；`GET .../events` 已展示 `remark`，前端时间轴可直接呈现 |
| 终态口径 | **仅 `completed` 终态** | 与"允许 `reopen`"自洽；避免"既称终态又允许重开"的矛盾（P1-R4） |

---

# 三、业务规则与边界

## 3.1 状态迁移全表（建议默认，**待确认**）

> 下表为**建议默认矩阵**（P1-R2/R3/R4/R5），最终以用户裁定为准；实现必须严格遵循"终态 → 矩阵 → 角色"判定顺序。

| 动作 | 触发者（`ActorKind`） | 允许原状态 | 目标状态 | 说明 |
|---|---|---|---|---|
| `cancel` | `Owner` | `submitted` / `accepted` | `cancelled` | `processing` 起不可学生取消（改走退回/重开）；待确认 |
| `reject` | `RepairAdmin` | `submitted` / `accepted` / `processing` | `rejected` | `pending_confirmation` 起不可退回；待确认 |
| `assign` | `RepairAdmin` | 非终态（是否含 `rejected`/`cancelled` 待确认；建议仅"在役"状态） | 同原状态（建议默认） | 是否改状态待确认（P1-R5） |
| `reopen` | `RepairAdmin` | `rejected` / `cancelled` | `processing`（待确认） | 使二者可迁出；`completed` 是否可重开另行定稿 |

## 3.2 允许 / 禁止转换全表

| # | 当前状态 | 动作 | 角色 | 结果 |
|---|---|---|---|---|
| 1 | `submitted` | `cancel` | Owner | ✅ → `cancelled` |
| 2 | `accepted` | `cancel` | Owner | ✅ → `cancelled` |
| 3 | `submitted` | `cancel` | RepairAdmin | ❌ 403（WrongActor） |
| 4 | `processing` | `cancel` | Owner | ❌ 409（NotAllowed） |
| 5 | `rejected` | `cancel` | Owner | ❌ 409（NotAllowed） |
| 6 | `cancelled` | `cancel` | Owner | ❌ 409（NotAllowed） |
| 7 | `completed` | `cancel` | Owner | ❌ 409（TerminalState） |
| 8 | `submitted`/`accepted`/`processing` | `reject` | RepairAdmin | ✅ → `rejected` |
| 9 | `submitted` | `reject` | Owner | ❌ 403（WrongActor） |
| 10 | `pending_confirmation` | `reject` | RepairAdmin | ❌ 409（NotAllowed） |
| 11 | `completed` | `reject` | RepairAdmin | ❌ 409（TerminalState） |
| 12 | `submitted` | `reject` | Owner | ❌ 403（先命中矩阵允许→角色不符） |
| 13 | 非终态（在役） | `assign` | RepairAdmin | ✅（建议不改状态） |
| 14 | `completed` | `assign` | RepairAdmin | ❌ 409（TerminalState） |
| 15 | 任意 | `assign` | Owner | ❌ 403（WrongActor；矩阵允许但角色不符） |
| 16 | `rejected`/`cancelled` | `reopen` | RepairAdmin | ✅ → `processing`（待确认） |
| 17 | `processing`/`pending_confirmation` | `reopen` | RepairAdmin | ❌ 409（NotAllowed） |
| 18 | `completed` | `reopen` | RepairAdmin | ❌ 409（TerminalState） |
| 19 | 任意 | `reopen` | Owner | ❌ 403（WrongActor） |

> 判定顺序决定"409 优先于 403"：若"矩阵不允许"与"角色不符"同时成立，先返回 `NotAllowed`(409)。例：`submitted` 状态下学生发起 `reject`——`(submitted, reject)` 在矩阵内（预期角色为 RepairAdmin），故返回 `WrongActor`(403)；而 `processing` 状态下学生发起 `cancel`——`(processing, cancel)` 不在矩阵内，返回 `NotAllowed`(409)。

## 3.3 原因（`reason`）校验规则（建议默认，待确认）

| 动作 | 必填性 | 长度上限（字符数） | 空/超限行为 |
|---|---|---|---|
| `cancel` | 可选 | 建议 200 | 空 → 写入默认文案（如 `"学生取消工单"`）；超限 → 400 `VALIDATION_ERROR`（`details.field=reason`） |
| `reject` | **必填** | 建议 500 | 缺失/空白 → 400；超限 → 400 |
| `reopen` | **建议必填** | 建议 500 | 缺失/空白 → 400（若定稿必填）；超限 → 400 |
| `assign` | 可选（`reason` 为分派说明） | 建议 200 | 超限 → 400 |

> 校验为**纯函数**（`domain`），Handler 仅调用并映射 400；长度按**字符数**计（与既有 `validate_create` 一致，`src/domain/repair.rs:191-246`）。

## 3.4 越权与不可见口径（**一致性红线，待确认 P1-R7**）

两条候选口径必须在 4 端点间**保持一致**：

| 口径 | 描述 | 与 B5-S1 一致性 |
|---|---|---|
| **A（沿用 B5-S1 现状）** | 不可见（非本人 / 超范围 / 不存在）→ **404**；可见但角色不符 → **403** | 与既有 `transition`/`require_visible` 完全一致 |
| **B（对齐 spec §5.2/§5.3/§5.4 字面）** | 报修管理端点：非报修管理员（学生/`knowledge_admin`）→ **403**；报修管理员范围外/不存在 → **404** | 与既有 11 端点对"非本人学生"的 404 口径**不同** |

- **建议默认**：`cancel` 采口径 A（本人限定，非本人/不存在 → 404，不泄露存在性）；`reject`/`assign`/`reopen` 采**口径 B**（先判 `is_repair_admin` 否 → 403，再判范围 → 404）——以满足 spec 明确要求"学生/`knowledge_admin` → 403"。
- **须用户裁定**：口径 B 会使同一 `repair_routes` 组内"P1 管理端端点"与"B5-S1 管理端端点"对非本人学生的响应不同（403 vs 404），属一致性取舍，**不得擅自定稿**。

## 3.5 并发与幂等

| 场景 | 语义 | 依据 |
|---|---|---|
| 并发同一 P1 动作（改状态类） | 仅一成功（200），后到者 409 `INVALID_STATE_TRANSITION`；事件只增 1 | `apply_transition` 条件更新 + 影响行数判定（`src/infrastructure/repair_repo.rs:338-384`） |
| 重复执行同动作（改状态类） | 第二次状态已变，条件更新 0 行 → 409；不产生重复事件 | 同上 |
| 重复分派同目标 | **待确认**：建议每次写一条事件（不去重）；或加"`assignee_id` 不同才更新"使其幂等（P1-R5/P1-R9） | 需定稿 |
| 事务中途失败 | 回滚，数据与事件均不变 | 同事务范式 |
| 数据库不可用（含 `db=None`） | 503 `SERVICE_UNAVAILABLE`，不 panic | `pool_or_unavailable` → `map_repo_error` |

## 3.6 边界与禁止项

1. **禁止项**：不提供通用 `PATCH status`（保持显式 404）；禁止信任请求体/路径中的 `user_id`/`creator_id`/角色/`school_id`/`campus_id`；禁止在校验失败时产生事件；禁止把 SQLx 实体直接作为响应。
2. **幂等边界**：`cancel`/`reject`/`reopen` 的"重复提交"由状态条件更新天然处理（409）；`assign` 的幂等待定稿。
3. **可见性边界**：`cancel` 恒以"本人"限定；`reject`/`assign`/`reopen` 恒校验授权范围（`managed_school_ids`/`can_operate_repair`）。
4. **终态边界**：`completed` 不可再变更；`rejected`/`cancelled` 仅可被 `reopen` 迁出，不可被其它动作迁出。

---

# 四、分层与模块设计（含逐文件白名单）

## 4.1 分层职责与文件清单

| 层 | 文件 | P1 性质 | 职责 | 约束 |
|---|---|---|---|---|
| `domain` | `src/domain/repair.rs` | **需扩展** | `TransitionAction` +4 值；`next_status` 追加 P1 矩阵；`is_terminal` 口径固化；`reason` 常量与校验纯函数 | 不引用 axum/sqlx；纯函数可独立单测 |
| `domain` | `src/domain/ports.rs` | **需扩展** | `RepairTicketRepo` 追加 `assign`（及可选只读校验方法） | 复用 `RepoError`/`RepoResult`；不新增错误类型 |
| `application` | `src/application/repair.rs` | **需扩展** | `transition` 支持自定义 `remark`；新增 `assign` 编排（角色/范围/状态机/被分派人校验/错误映射） | 不依赖 axum 请求对象；不暴露 SQLx 实体 |
| `infrastructure` | `src/infrastructure/repair_repo.rs` | **需扩展** | 实现 `assign`（事务内更新 `assignee_id` + 写事件）+ 可选只读校验 | 字面量 SQL + 参数绑定；禁 `query!`/`query_as!`；`db=None` → `Unavailable` |
| `api` | `src/api/repair.rs` | **需扩展** | 4 请求 DTO + 4 薄 Handler；复用 `TicketStatusDto` | Handler ≤40 行、无业务计算；不读请求体身份 |
| `api` | `src/api/router.rs` | **需扩展（仅追加 4 条路由）** | 在既有 `repair_routes` 追加 4 条 `.route()` | 不改分组、层序与既有 11 条 |
| `tests` | `tests/repair_api.rs` | **需扩展** | 4 动作的无库降级 + 真实库合用例 | 无库不伪报流转；真实库 `#[ignore]` |

**P1 明确不改动的文件（红线）**：`src/error.rs`、`src/state.rs`、`src/application/*`（除 `repair.rs`）、`migrations/0001`–`0004`、`project/docs/`、前端、`Dockerfile`/`compose`、`Cargo.toml`/`Cargo.lock`（**零新增 crate**）。

## 4.2 逐文件改动白名单（**公共文件扩展**须逐文件披露）

| 文件 | 改动性质 | 具体改动（设计要点） | 影响面 | 回归保障 |
|---|---|---|---|---|
| `src/domain/repair.rs` | **公共文件扩展** | ① `TransitionAction` 增 `Cancel`/`Reject`/`Assign`/`Reopen` 与 `as_str`/`remark` 分支；② `next_status` 矩阵追加 P1 行；③ `is_terminal` 注释/口径固化；④ `reason` 常量（`CANCEL_REASON_MAX_CHARS`/`REJECT_REASON_MAX_CHARS`/`REOPEN_REASON_MAX_CHARS`）+ 校验纯函数；⑤ 补单测 | 状态机对全报修端点共享 | 既有 5 条主链单测（`:459-524`）**必须仍通过** |
| `src/domain/ports.rs` | **公共文件扩展** | `RepairTicketRepo` 追加 `assign(&AssignRequest) -> RepoResult<TransitionOutcome>` + 可选 `assignee_manages_school(...)` | 端口契约对 `infrastructure`/`application` | 端口为 trait，仅新增方法；既有实现补实现即可 |
| `src/application/repair.rs` | **公共文件扩展** | ① 私有 `apply_transition_with_remark`；② 公开 `transition`（签名不变，`remark=action.remark()`）保持 B5-S1；③ 新增 `transition_with_reason`；④ 新增 `assign` 编排 | 全部报修用例共享服务 | B5-S1 的 4 个迁移 Handler 行为**零变化** |
| `src/infrastructure/repair_repo.rs` | **公共文件扩展** | 新增 `assign`（事务：条件更新 `assignee_id` + 事件）+ 可选只读校验方法 | 工单仓储 | 既有 5 个方法不变；SQL 字面量 + 绑定 |
| `src/api/repair.rs` | **公共文件扩展** | 新增 `CancelRequest`/`RejectRequest`/`AssignRequest`/`ReopenRequest` + 4 Handler；复用 `TicketStatusDto` | 报修 API 契约 | 既有 11 Handler 不变；Handler ≤40 行 |
| `src/api/router.rs` | **公共文件扩展（仅追加 4 行路由）** | 在 `repair_routes` 追加 4 条 `.route()` | 路由装配 | 既有分组/层序零改动 |
| `tests/repair_api.rs` | 测试扩展 | 扩展 `ENDPOINTS`（+4 P1 端点）与断言、真实库合用例 | 测试 | 既有断言不变 |

> **披露要求**：实施完成后须在交付汇报中**逐文件**说明"改了什么、为什么、影响面"（对齐 `task-board.md` §8.3）；`git diff --stat` 须仅含上述 7 个文件之一。

## 4.3 路由追加方式（复用既有 `repair_routes`，不改中间件顺序）

在 `src/api/router.rs` 的 `repair_routes` 子 Router 中，于既有 `/admin/repairs/{ticket_id}/request-confirmation`（`:93-96`）之后、`.route_layer(auth_guard)`（`:97-100`）之前**追加 4 条**：

```rust
// （示意，非最终代码）
.route("/repairs/{ticket_id}/cancel", post(repair::cancel_repair))
.route("/admin/repairs/{ticket_id}/reject", post(repair::reject_repair))
.route("/admin/repairs/{ticket_id}/assign", post(repair::assign_repair))
.route("/admin/repairs/{ticket_id}/reopen", post(repair::reopen_repair))
```

- **复用既有两层中间件**：`route_layer(from_fn_with_state(auth_guard))` + `route_layer(from_fn(validate_repair_request))`（`:97-101`）——前置校验先于鉴权的语义不变（见 1.2.5）。
- **前置校验免新增**：`validate_repair_parts` 已覆盖 4 条新路径的 UUID 段（核对见 1.2.5）。
- **不改 `public`/`protected`/`schedule_routes`/`dashboard_routes`**：其路由与层序**零改动**（对齐 spec §4.5.4）。
- **`PATCH` 禁止项保持**：`patch_not_implemented` 仍注册在公开层（`:45-49`）。

## 4.4 依赖方向与代码规模约束

1. **依赖方向**：`api → application → domain`，`infrastructure → domain::ports`；`domain` 不依赖 axum/sqlx（`development-rules.md` §2.1、`architecture.md` §4）。
2. **规模约束**：Handler ≤40 行且无业务计算（`development-rules.md` §3）；普通 Rust 文件建议 ≤400 行——**`src/api/repair.rs`（现 690 行）与 `src/application/repair.rs`（现 279 行）预计增长**，若超限须拆分或说明（如把 P1 DTO/Handler 抽为同文件内分区，或按职责拆分子模块）。**这是本设计的已知风险（见第七章 R4）。**
3. **SQL 卫生**：字面量 SQL + 参数绑定；禁 `format!` 拼接、禁 `sqlx::query!`/`query_as!`。
4. **业务逻辑不入 Handler / `main.rs`**：状态机在 `domain`，编排在 `application`。

---

# 五、测试设计

> 区分**可执行（无需真实库）**与**需真实容器/数据库**（须给出容器网络内或 `docker exec` 的可靠执行路径）。Docker 不可达导致的阻塞项**如实标注**（对齐 `testing.md` §1）。

## 5.1 领域状态机单测（可执行，无需数据库）

> 扩展 `src/domain/repair.rs` 的 `#[cfg(test)] mod tests`。

1. **P1 允许迁移矩阵**：`(current, action, actor)` 合法组合返回正确目标状态——`cancel`（`submitted`/`accepted` × Owner → `cancelled`）、`reject`（`submitted`/`accepted`/`processing` × RepairAdmin → `rejected`）、`assign`（非终态 × RepairAdmin → 同状态）、`reopen`（`rejected`/`cancelled` × RepairAdmin → `processing`）。
2. **P1 禁止迁移**：跳级/倒退/终态再变更 → `NotAllowed`/`TerminalState`；角色不符 → `WrongActor`（例：`(submitted, cancel, RepairAdmin)`、`(any, reject, Owner)`、`(rejected, reopen, Owner)`）。
3. **终态口径**：`Completed` 为终态（`next_status(Completed, X, _)` → `TerminalState`）；`Rejected`/`Cancelled` **非终态**（可被 `reopen` 迁出）。
4. **原因校验**：`reason` 必填（`reject`/`reopen`）与长度上限（按字符数）的纯校验，返回 `RepairFieldError{field:"reason"}`。
5. **回归**：B5-S1 既有五条主链用例（`:459-524`）**仍通过**。
6. **验收判据**：`cargo test --offline --locked` 通过；`grep -rnE "axum|sqlx" src/domain/repair.rs` 无匹配。

## 5.2 无库降级 API 测试（可执行，扩展 `tests/repair_api.rs`）

> 复刻既有 `test_state()`（死端口 `127.0.0.1:59999`）+ `spawn_server()`（`127.0.0.1:0` + `axum::serve` + `reqwest`）。

1. **未登录 401**：4 个 P1 端点无 `Authorization` → 401 `UNAUTHORIZED`（含统一包络 + `req_` 前缀 `request_id`）。**注意**：`cancel`/`reject`/`assign`/`reopen` 均为 `POST`，需带请求体（可空 JSON）。
2. **路径非法 400**：`POST /repairs/not-a-uuid/cancel`、`POST /admin/repairs/not-a-uuid/reject|assign|reopen` → 400 `VALIDATION_ERROR`（前置校验，鉴权前 fail-fast）。
3. **数据库不可用 503**：携带形态合法令牌（64 位十六进制）访问 4 端点 → 503 `SERVICE_UNAVAILABLE`，**不 panic**。
4. **未注册方法/路径 404**：`GET /repairs/{id}/cancel`、`PATCH /admin/repairs/{id}/reject` → fallback 统一 404；既有 `patch_not_implemented` 仍返回 404。
5. **回归**：既有 11 个报修端点、`/health`、`/me`、课表端点、`/me/dashboard` 行为不变。
6. **验收判据**：`cargo test --offline --locked --test repair_api` 通过；随机端口。

> **如实标注：** 无数据库时**无法完成鉴权**，故"真实状态流转""范围隔离""并发冲突""事件追加""越权 403"**不能在无库场景断言**，须在真实库场景验证（5.3），**不得伪报**。

## 5.3 真实数据库用例（`#[ignore]`，需真实容器/数据库）

**用例合并为一个**（避免并发用例互相干扰），含 `purge` 自清理 + 自建 fixture（复用 `tests/repair_api.rs:212-333` 骨架并在其上扩展）：

- 报修分类（本校）+ 多状态工单（`submitted`/`accepted`/`processing`/`pending_confirmation`/`completed`/`rejected`/`cancelled`）；
- **本人**与**他人**工单（验证隔离）；
- 授权范围管理员（`demo_service_admin` 为 global，或自建 school 范围管理员）+ 可选**第二学校**工单与受限管理员（验证范围拒绝）。

**断言清单（覆盖 `testing.md` §3.2 REP 用例并新增 P1 项）：**

| 编号 | 场景 | 期望 |
|---|---|---|
| REP-P1-01 | 学生取消本人 `submitted` 工单（带 `reason`） | 200 `cancelled`；事件末条 `remark`=原因 |
| REP-P1-02 | 取消本人 `completed` 工单 → 409；取消他人工单 → 404 | 无副作用 |
| REP-P1-03 | 管理员退回范围内 `processing` 工单（带 `reason`） | 200 `rejected`；事件 `remark`=原因；学生可见 |
| REP-P1-04 | 退回缺 `reason` → 400；学生/`knowledge_admin` 调用 → 403；超范围 → 404 | 无副作用、无事件 |
| REP-P1-05 | 管理员分派范围内工单给合法处理人 | 200；`assignee_id` 更新、状态不变；事件末条为分派事件 |
| REP-P1-06 | 非法 `assignee_id` → 400；不满足身份约束的被分派人 → 按 P1-R5 定稿拒绝 | — |
| REP-P1-07 | 管理员重开 `rejected`/`cancelled` 工单 | 200；目标状态正确；事件末条为重开事件 |
| REP-P1-08 | 重开 `processing`/`completed` → 409；超范围 → 404 | 无副作用 |
| REP-P1-09 | 并发对同一工单执行同一 P1 动作 | 仅一成功、另一 409、事件只增 1 |
| REP-P1-10 | 请求体/路径携带 `creator_id`/`user_id` | 仍按令牌用户/范围判定（身份伪造不生效） |
| REP-P1-11 | 回归 B5-S1 主链与既有列表/详情/事件 | 无回归 |

**验收判据**：对运行中的 `campuslife-db` 执行 `--ignored` 用例时，上述断言全部通过并记录真实输出；否则**如实标注"阻塞/未执行"**。

## 5.4 可靠执行路径（真实库）与阻塞标注

> **关键约束**：不得在宿主经 `127.0.0.1:5432` 直连（存在连到宿主 PostgreSQL 18 而非容器的风险）。须让**测试进程与数据库处于同一容器网络**，或改用容器内取证通道。

- **方式 A（首选，容器网络内运行测试进程，服务名 `db` 寻址）**：
  ```bash
  docker network ls | grep deploy
  DOCKER_BUILDKIT=0 docker run --rm --network deploy_default \
    -e DATABASE_URL="postgres://campuslife:change_me@db:5432/campuslife" \
    -v "$PWD/project/backend:/work" -w /work rust:1.90-bookworm \
    cargo test --locked --test repair_api -- --ignored
  ```
- **方式 B（容器内取证通道，独立核对）**：
  ```bash
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT current_database(), inet_server_port(), version();"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT id, status, assignee_id FROM repair_tickets ORDER BY created_at DESC LIMIT 20;"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT ticket_id, old_status, new_status, remark FROM repair_ticket_events ORDER BY created_at DESC LIMIT 20;"
  docker exec campuslife-db psql -U campuslife -d campuslife -c "SELECT version FROM _sqlx_migrations ORDER BY version;"
  ```

> **阻塞标注（当前环境实测，2026-11-02）：** agent 沙箱内 Docker daemon **不可达**（`desktop-linux`/`default` 命名管道缺失；`down -v` 后容器未重建，**当前无可用数据库实例**）；宿主→Docker 端口映射被整体拦截。因此 **5.3 真实库用例与 5.5 干净库迁移回归标记为"阻塞/未执行"**，待 Docker 恢复后按方式 A/B 执行，**不得伪报**。

## 5.5 验证分层总表与验收判据

| 类别 | 状态（当前环境） | 命令 | 验收判据 |
|---|---|---|---|
| 编译与格式 | **可执行** | `cargo fmt --all --check`、`cargo check --offline --locked` | 无错误、无格式差异 |
| 领域纯规则单测 | **可执行** | `cargo test --offline --locked` | 5.1 全部通过 |
| 无库降级 API 测试 | **可执行** | `cargo test --offline --locked --test repair_api` | 5.2 全部通过 |
| 真实库 `#[ignore]` 用例 | **需真实容器/数据库（当前阻塞）** | 见 5.4 方式 A/B | 5.3 断言全部通过并记录输出 |
| 干净库迁移回归（**本轮无新迁移**） | **需真实容器/数据库（当前阻塞）** | `docker compose -f deploy/compose.yaml down -v && up -d` | `0001`→`0004` 依序成功；`/api/v1/health` 200；既有端点无回归；`\dt` 确认无新增表 |
| 容器编排静态校验 | **可执行** | `docker compose -f deploy/compose.yaml config` | 无报错 |
| 越界改动自检 | **可执行** | `git diff --stat` / `git status --short` | 改动仅限 4.2 白名单 7 文件 |

---

# 六、安全与合规

1. **身份来源唯一**：4 端点的 `user_id`/角色/授权范围**只取自 `AuthContext`**（`auth_guard` 注入，`src/api/auth_middleware.rs:48-78`）；请求体/路径中的身份字段一律忽略；Handler **不读** `creator_id`/`user_id`（对齐 `api.md` §1.5 约束 1、`development-rules.md` §10）。
2. **数据隔离红线**：`cancel` 恒以"本人（`creator_id = user_id`）"限定（`can_access_self`）；`reject`/`assign`/`reopen` 恒校验授权范围（`is_repair_admin` + `can_operate_repair`/`managed_school_ids`）；不得因参数读取他人/跨校数据。
3. **被分派人经服务端校验**：`assign` 的被分派人**必须**经服务端校验（不得把任意 `user_id` 写为处理人）；校验规则与失败口径见 P1-R5（"一次查询完成"，对齐 spec §4.1.3）。
4. **SQL 参数绑定**：所有 P1 SQL 为字面量 + 参数绑定，**禁止 `format!` 拼接**，**禁用 `sqlx::query!`/`query_as!`**；行结构**不得**作为 API 响应（显式 DTO 转换）。
5. **不泄露内部信息**：错误响应不携带 SQL、堆栈、连接串、内部路径；401/403/404/409 响应**不携带 `details`**（`AppError::details` 仅对 `BadRequest`/`Validation` 返回 Some，`src/error.rs:306-314`）；对"不可见/不存在"资源统一按不可见处理（口径见 3.4）。
6. **审计事件**：每次 P1 动作在 `repair_ticket_events` 写入一条事件（`old_status`/`new_status`/`operator_id`/`remark`），与目标数据变更**同事务**，禁止"改数据无事件"；事件只追加、不可更新/删除。
7. **结构化日志与脱敏**：记录动作完成（含 `request_id`、动作、工单号、操作者角色）、越权拒绝、非法迁移、并发冲突、数据库异常；**不记录**完整令牌、密码、`DATABASE_URL`、敏感个人字段明文（对齐 `development-rules.md` §10、spec §8.3）。
8. **零新增依赖 / 零新增密钥**：本轮零新增 crate、零新增配置；密钥仅走后端环境变量，不进源码/日志/响应。

---

# 七、实施步骤、每步验收判据、风险与回滚

## 7.1 实施步骤 A1..A11

| 步骤 | 内容 | 涉及文件 | 验收判据 |
|---|---|---|---|
| **A1 基线确认** | 确认 `main` 分支、工作区干净（实测已满足：`main`，`git status --short` 无输出） | — | `git branch --show-current`=`main`；`git status --short` 无输出 |
| **A2 状态机扩展（domain）** | `TransitionAction` +4；`next_status` P1 矩阵；`is_terminal` 口径；`reason` 常量 + 校验纯函数；补单测 | `src/domain/repair.rs` | `cargo test --offline --locked` 通过；`grep -rnE "axum|sqlx" src/domain/repair.rs` 无匹配 |
| **A3 端口扩展（domain）** | `RepairTicketRepo` 追加 `assign`（+ 可选 `assignee_manages_school`） | `src/domain/ports.rs` | `cargo check --offline --locked` 通过 |
| **A4 仓储扩展（infrastructure）** | 新增 `assign`：事务内条件更新 `assignee_id` + 写事件；字面量 SQL + 绑定；`db=None` → `Unavailable` | `src/infrastructure/repair_repo.rs` | `cargo check` 通过；`grep -nE "query!\|query_as!"` 无匹配 |
| **A5 应用扩展（application）** | `transition` 支持自定义 `remark`（`None` 回退默认文案）；新增 `assign` 编排（角色/范围/状态机/被分派人校验/错误映射） | `src/application/repair.rs` | `cargo check` 通过；B5-S1 行为不变；业务逻辑不在 Handler |
| **A6 API 层（api）** | 4 请求 DTO + 4 薄 Handler；复用 `TicketStatusDto`；`reason`/`assignee_id` 校验经 `application`/`domain` | `src/api/repair.rs` | `cargo check` 通过；每个 Handler ≤40 行 |
| **A7 路由注册（api）** | 在既有 `repair_routes` **仅追加 4 条** `.route()` | `src/api/router.rs` | `git diff -- src/api/router.rs` 仅新增 4 行路由；既有分组/层序零改动；`state.rs`/`error.rs` 无改动 |
| **A8 无库降级测试** | 扩展 `ENDPOINTS`（+4）+ 401/400/503/404/回归断言 | `tests/repair_api.rs` | `cargo test --offline --locked --test repair_api` 通过；随机端口 |
| **A9 真实库用例** | 扩展真实库合用例（cancel/reject/assign/reopen 全链路 + 越权 + 终态 + 并发） | `tests/repair_api.rs` | 对运行中 `campuslife-db` **实执行一次**并记录真实输出；或**如实标注"阻塞/未执行"** |
| **A10 干净库迁移回归** | `down -v` 后 `up -d`，确认 `0001`→`0004` 依序成功、health 200、无回归、无新增表 | 部署环境 | 全部满足；或**标注阻塞** |
| **A11 质量门槛与交付汇报** | `fmt`/`check`/`test` 全通过；`git diff --stat` 确认改动仅限白名单 7 文件；未新增 crate；四类验证结论**分别标注**；公共文件扩展**逐文件披露**；**显式区分"B5-S1 已实现主链"与"本轮 P1 新增分支"** | — | 见 5.5 判据；报告如实 |

## 7.2 风险与缓解

| # | 风险 | 影响 | 缓解措施 |
|---|---|---|---|
| R1 | **状态机矩阵与 `api.md` §5.3 图不一致**（源/目标/角色未定义） | 实现与契约歧义 | 建议矩阵 + C-P4 提请评审；**评审前不擅自定稿**（P1-R2/R3/R4） |
| R2 | **越权口径不一致**（403 vs 404；P1 管理端与 B5-S1 管理端可能不同） | 权限测试断言分歧 | 3.4 列两口径，**请用户裁定 P1-R7**；实现前定稿 |
| R3 | **`assign` 语义未定**（是否改状态 / 被分派人约束 / 幂等） | 分派行为与断言分歧 | 建议默认（不改状态 + 身份校验）并标注；**请用户裁定 P1-R5/P1-R9/P1-R12** |
| R4 | **`api/repair.rs`（690 行）、`application/repair.rs`（279 行）超规模线** | 可维护性/审查负担 | 若超 400 行须拆分或说明（如 api 侧把 P1 DTO/Handler 归入独立分区或子模块）；PR 说明原因 |
| R5 | **`assign` 需校验被分派人却不愿改 `state.rs`** | 端口装配 | 校验方法挂既有 `RepairTicketRepo`（只读），避免改 `state.rs`（见 4.1/1.2.4） |
| R6 | **Docker 不可达** | 真实库/干净库验证阻塞 | 5.4 给可靠路径；**如实标注阻塞**，不伪报 |
| R7 | **重复分派语义**（是否去重） | 事件条数断言 | 待定稿 P1-R5/P1-R9；默认每次写事件并标注 |

## 7.3 回滚方案

- 改动集中在 **7 个文件**、**零迁移**、**零新增依赖**、**零新增配置**：数据库**无 schema 变更**，无数据迁移。
- 回滚方式：`git revert <commit>` 或按文件 `git checkout` 还原即可；既有 11 端点与 B5-S1 行为不受影响（A5/A7 已验证零改动语义）。
- 未合入前开发在主分支/特性分支上的局部改动均可安全丢弃（无共享环境迁移）。

---

# 八、待确认决策点与缺失输入清单

> 以下一律保持"待确认"，**不得擅自定稿**；给出建议默认供评审。编号沿用 spec §11。

## 8.1 待确认决策点（P1-R1..P1-R13）

| 编号 | 事项 | 状态 | 对本设计的影响 | 建议默认（待用户确认） |
|---|---|---|---|---|
| **P1-R1** | 特性分支基线（仓库无 `develop`） | 待确认 | 决定开发分支 | 沿用既往裁定"**直接在主分支 `main` 开发**"（当前已在 `main`） |
| **P1-R2** | `cancel` 允许的状态集合 | 缺失输入 | 决定取消矩阵与断言 | `submitted`/`accepted` 可取消；`processing` 起不可学生取消 |
| **P1-R3** | `reject` 允许的状态集合 | 缺失输入 | 决定退回矩阵与断言 | `submitted`/`accepted`/`processing` 可退回；`pending_confirmation` 起不可 |
| **P1-R4** | `reopen` 源/目标状态；`rejected`/`cancelled` 是否终态 | 缺失输入 | 决定重开矩阵、`is_terminal` 口径 | 源=`rejected`/`cancelled`，目标=`processing`；二者**允许重开**故非终态；`completed` 是否可重开另行定稿 |
| **P1-R5** | `assign` 是否改状态；被分派人身份约束与失败口径 | 缺失输入 | 决定分派矩阵、校验与断言 | **不改状态**（仅设 `assignee_id` 并写事件）；被分派人须为 `service_admin`/`system_admin` 且覆盖工单范围；失败建议 400/404 |
| **P1-R6** | 三动作请求体字段名与必填性（`reason`/`assignee_id`/是否支持清空分派） | 契约缺失 | 决定请求 DTO 与 400 触发点 | `cancel.reason?`、`reject.reason`（必填）、`assign.assignee_id`（必填；清空另行定稿）、`reopen.reason`（必填） |
| **P1-R7** | 越权/不可见口径（403 vs 404）在 P1 动作间的一致性 | 缺失输入 | 决定 3.4 口径与断言 | 见 3.4：`cancel` 采 404；`reject`/`assign`/`reopen` 采"非报修管理员→403、范围外→∞404"；**须与既有列表/详情/事件口径对齐并经用户裁定** |
| **P1-R8** | `reason` 长度上限 | 缺失输入 | 决定 400 触发点 | `cancel.reason ≤ 200`、`reject.reason`/`reopen.reason ≤ 500` 字符 |
| **P1-R9** | `assign` 事件 `old_status=new_status=当前状态` 语义 | 待确认 | 决定事件语义与前端时间轴 | 建议接受（"状态不变的分派事件"）；替代方案（新增事件类型字段）须迁移，本轮不触发 |
| **P1-R10** | 是否新增 `REPAIR_*` 领域细分码 | 待确认 | 决定是否改 `src/error.rs` | **本轮不新增**（沿用通用码），与 B5-S1 一致；一致化另开批次（C-P5） |
| **P1-R11** | 是否扩展 `seed_demo` 提供报修 P1 演示数据 | 缺失输入 | 影响真实库验证便利性 | 真实库用例**自建 fixture**（不改 `seed_demo`），或后续单独扩展并标注 demo |
| **P1-R12** | 分派是否要求"目标在工单学校范围内"（跨校分派） | 缺失输入 | 决定分派校验与断言 | **要求覆盖工单学校范围**（拒绝跨校分派），与范围隔离一致 |
| **P1-R13** | `reopen` 是否保留原退回原因链 | 待确认 | 影响前端时间轴与审计 | 事件只追加即可（无需额外字段）；前端按时间轴展示 |
| **D03** | 单校/双校数据范围 | `OPEN` | 影响范围隔离测试 | 默认严格隔离；fixture 含第二学校以验证跨范围拒绝 |
| **D11** | 实际后勤工单对接 | `BLOCKED` | 本轮不涉及 | 保持 `BLOCKED`；本轮以可运行原型为准 |
| **0005 编号** | 迁移序号与文件名（若后续确需） | 本轮不触发 | 决定命名 | 若需则 `0005_repair_p1_transitions.sql`（须先更新 `database.md` 并评审） |

## 8.2 契约拟改点清单（**仅在设计中列出并提请评审，本轮不实际改写 `project/docs/`**）

| 编号 | 位置 | 现状 | 拟改点（建议） | 理由 |
|---|---|---|---|---|
| **C-P1** | `api.md` §5.1 | `cancel` 端点无请求体示例 | 补 `cancel` 请求体示例（建议 `{ "reason"?: string }`）与允许状态说明 | 使实现与契约一致，前端类型可对齐 |
| **C-P2** | `api.md` §5.1 | `reject`/`reopen` 仅文字，无请求体示例 | 补 `{ "reason": string }`（必填）示例 | 明确"原因"字段名与必填性 |
| **C-P3** | `api.md` §5.1 | `assign` 仅文字"分配处理人"，无请求体示例 | 补 `{ "assignee_id": uuid }` 示例与是否改状态说明 | 明确分派契约与语义 |
| **C-P4** | `api.md` §5.3 / `database.md` §5 | 转换图含 `rejected`/`cancelled` 分支但**未定义源/目标与角色** | 明确 P1 动作矩阵并注明"`reopen` 使二者可迁出" | 防止状态机实现与图形歧义 |
| **C-P5** | `api.md` §1.4 / `src/error.rs` | 报修使用通用码；`REPAIR_NOT_FOUND` 未登记 | 明确"报修 404 用通用 `NOT_FOUND`"或登记 `REPAIR_*`（二选一并一致化） | 消除示例与登记表不一致（与 B5-S1 C-R1 一致） |
| **C-P6** | `api.md` §5.1 | 4 个 P1 端点无响应示例 | 补统一响应示例（建议复用 `{ id, ticket_no, status }`） | 与 B5-S1 状态类端点响应一致 |

> 上述改动**本轮不实施**；实施前须同步前端类型与测试（对齐 `development-rules.md` §8）。

## 8.3 关于 `dashboard_summary` 遗留拟改点（`C-D1`–`C-D8`）的结论

**结论：本轮不回写，建议单独立项评审**（确认 spec §12.2 的论证）：

1. 本轮是**报修 P1 阶段**，`C-D1`–`C-D8` 属**首页聚合契约**，与报修 P1 **无功能耦合**；一并回写会混入无关改动，违反"只改当前阶段需要的文件"与"最小改动"原则。
2. 本轮**不在代码层触碰 `dashboard`**；若回写其契约而代码不变，会造成"文档先于代码"的时序不一致。
3. `C-D8`（`GET /me` 的 `school_name` 既有差异）**跨模块**，更需独立评审。

**建议**：将 `C-D1`–`C-D8` 保留在 `dashboard_summary` 的评审清单中，由契约维护人在"契约对齐批次"统一处理（可与 `C-P1`–`C-P6` 合并为一次评审）。本轮仅在本文档**交叉引用**。

## 8.4 缺失输入与依赖授权项

1. **无需新增依赖**：本轮全部能力由既有依赖（`axum`/`sqlx`/`uuid`/`serde`/`chrono`）承担，**零新增 crate**。若实施中发现确需新增，必须**先停下**并标注"需用户授权"。
2. **依赖恢复项（环境）**：真实库验证依赖 Docker daemon 可达（当前**阻塞**）；须待 `campuslife-db` 可用后执行 5.3/5.5。
3. **Docker 可达后需补跑的真实库项（明确清单）**：
   - 5.3 全部 `REP-P1-01`…`REP-P1-11` 断言（cancel/reject/assign/reopen 全链路 + 越权 + 终态拒绝 + 并发 + 身份伪造 + 回归）；
   - 5.5 干净库迁移回归（`0001`→`0004` 依序成功、health 200、`\dt` 确认无新增表）；
   - 每次记录真实命令输出作为证据。
4. **与前序批次无关的未决项**：D01/D02（模型供应商与向量维度）、D05（课表来源）、D09（文件存储）等**本轮不涉及**，其状态影响 B6/B7 的启动。