# CampusLife 报修工单 P1 工作流（取消 / 退回 / 分派 / 重开）需求规格

> **特性标识：** repair_workflow_p1
> **任务编号：** B5-S2（对应 `project/docs/task-board.md` 的 BE26；衔接已完成 B5-S1 报修第一批 11 端点与 `0004_repair_entities.sql`）
> **文档类型：** 需求规格（Spec，"做什么"，不含实现细节；物理表结构、字段类型、索引实现、类与函数签名属设计阶段）
> **契约基线（以当前仓库为准）：** `project/docs/api.md`（§1.1 基础规则、§1.2 统一成功响应、§1.3 统一错误响应、§1.4 状态码与业务错误码、§1.5 角色与数据权限、§5.1 报修 API 清单、§5.3 工单状态、§5.4 列表筛选、§14 交付清单 P1）、`project/docs/database.md`（§5 报修状态机、§7 索引与约束建议、§8 migration 规范、§9 数据种子与隐私、§10 变更流程）、`project/docs/architecture.md`（§4 后端依赖方向、§7 架构约束）、`project/docs/development-rules.md`（§2.1 Rust 后端分层、§3 文件与函数规模、§6 Rust 代码规范、§8 API 规范、§9 数据库规范、§10 安全规范、§12 测试要求、§14 DoD）、`project/docs/task-board.md`（BE26、§2.2 DoD、§8.3/§8.4、§9.1 P0 主流程步骤 9–10、§9.2 权限测试）、`project/docs/testing.md`（§1 真实性、§2 测试层级、§3.2 REP 用例、§6 PR 门槛、§7 发布前验收）、`project/docs/open-decisions.md`（D03 数据范围、D11 后勤对接 BLOCKED）
> **上一阶段基线（均已合入 `main`）：** `backend_foundation`（B1 包络/错误/路由/`request_id`/迁移机制 + `0001`）、`auth_and_permission`（B3/B3.5 认证、角色、范围判定 + `0002`）、`schedule_query`（B4-S1 课表 + `0003`）、`repair_ticket`（B5-S1：`0004_repair_entities.sql` + 11 个受保护端点 + `RepairService` + 工单状态机领域纯规则）、`dashboard_summary`（BE21：`GET /me/dashboard` + `DashboardService`）、`docker_configuration`、`infra_hardening`
> **本轮结论（V1.0）：** 落地 B5-S2——在既有 `repair_routes` 受保护分组**新增 4 个端点**：`POST /api/v1/repairs/{ticket_id}/cancel`（工单本人）、`POST /api/v1/admin/repairs/{ticket_id}/reject`、`/assign`、`/reopen`（服务管理员），把 B5-S1 注释预留的"P1 的 reject/cancel/assign/reopen"补齐。**本轮不新增数据库迁移**（`rejected`/`cancelled` 已在 `repair_tickets` 与 `repair_ticket_events` 的受控 CHECK 内、`assignee_id` 列已存在、事件表 `remark` 可承载退回/取消原因）、**不新增任何 crate**、**不新增配置项**；课程 CRUD/导入（BE19/BE20）、B6 AI Provider、B7 RAG/Agent、B8 公告/清单、B2 其余业务表、前端页面**均不在本轮**。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责在既有报修工单主链之外，补齐"取消、退回、分派、重开"四类 P1 状态与处置动作，实现工单处置的争议闭环与管理员分派能力。

## 1.2 核心输入

1. 学生取消请求：`POST /api/v1/repairs/{ticket_id}/cancel`（来源：前端学生工单详情/列表；内容：路径 `ticket_id`、可选取消原因；**不含身份**）。
2. 管理员处置请求：`POST /api/v1/admin/repairs/{ticket_id}/reject`（退回，含原因）、`/assign`（分派，含处理人）、`/reopen`（重开，含理由）。（来源：前端管理端工单处理页；内容：路径 `ticket_id`、对应请求体字段；**不含身份**）。
3. 当前用户上下文：可信的 `user_id`、`roles`（含授权 `scope`）、`school_id`、`campus_id`（来源：既有认证中间件 `auth_guard` 注入的 `AuthContext`）。
4. 目标工单权威数据：`id`、`school_id`、`campus_id`、`creator_id`、`status`、`assignee_id` 等（来源：既有 `repair_tickets` 表，`0004` 建立；经 `RepairTicketRepo::find_by_id` 读取）。
5. 分派对象校验数据：被分派用户是否存在且具备报修管理身份（来源：既有 `users`/`user_roles` 数据；**分派规则待确认，见 §11**）。
6. 后端运行配置：数据库连接与超时、演示种子凭据（来源：既有 `AppConfig` / 部署环境变量；密钥不进入源码）。
7. 干净库迁移与沙箱输入：`deploy/compose.yaml` 编排下的 PostgreSQL + pgvector 实例（来源：`docker_configuration` 交付物；内容：真实执行迁移与端到端验证的环境）。
8. 演示种子：`src/bin/seed_demo.rs` 提供的学校 `DEMO`、校区 `MAIN`、学生 `demo_student`、服务管理员 `demo_service_admin`（来源：`infra_hardening`；内容：真实库验证所需账号与范围）。

## 1.3 核心输出

1. 工单状态视图：4 个端点成功后返回 `{ id, ticket_no, status }` 的工单状态（目标：前端学生/管理端页面）。
2. 追加审计事件：每次 P1 动作在 `repair_ticket_events` 写入一条历史（承载 `old_status`/`new_status`/`operator_id`/`remark`），供 `GET /repairs/{ticket_id}/events` 回放（目标：审计与前端时间轴）。
3. 统一 JSON 响应与错误包络：成功 `{ code(HTTP 整数), message, data, request_id }`；错误 `{ code, error_code, message, data:null, [details], request_id }`，含 400 / 401 / 403 / 404 / 409 / 503 / 500（目标：所有调用方）。
4. 结构化操作日志：P1 动作完成、越权拒绝、非法迁移、并发冲突、数据库异常等事件（含 `request_id`，脱敏；目标：运维与审计）。

## 1.4 职责边界

**本轮明确负责（In Scope）：**

1. **学生取消工单端点**（`cancel`）：在**允许状态**下，由**工单本人**将工单置为 `cancelled`，并写入事件。
2. **管理员退回工单端点**（`reject`）：由**授权服务管理员**在允许状态下将工单置为 `rejected`，并记录退回原因（写入事件 `remark`）。
3. **管理员分派处理人端点**（`assign`）：由**授权服务管理员**为工单设置 `assignee_id`，并写入一条分派事件（**是否同时改状态待确认，见 §11**）。
4. **管理员重开工单端点**（`reopen`）：由**授权服务管理员**将 `rejected`/`cancelled` 工单**重新置入可继续处理的状态**（目标状态待确认，见 §11），并记录重开理由。
5. **状态机扩展与领域纯规则**：扩展既有 `domain::repair` 的受控状态迁移矩阵，新增 `cancel`/`reject`/`assign`/`reopen` 四类动作的合法性与角色判定；保持"纯函数、可独立单测、不触库"。
6. **事务原子性延续**：每个 P1 动作沿用既有"改数据 + 写事件"同事务范式（`apply_transition` 语义），禁止出现"状态已改但无事件"。
7. **并发冲突延续**：沿用"按原状态条件更新 + 影响行数判定"的乐观控制；并发下后到者返回 409。
8. **数据隔离规则**（安全红线）：`cancel` 恒以"本人（`creator_id = user_id`）"限定；`reject`/`assign`/`reopen` 恒校验目标工单落在管理员**授权范围**内；身份一律来自认证上下文。
9. **路由注册**：仅在既有 `repair_routes` 分组新增 4 条受保护路由（复用既有 `auth_guard` + 既有前置校验 `validate_repair_request`），不改既有 `public`/`protected`/`schedule_routes`/`dashboard_routes` 与中间件顺序。
10. **最小状态装配**：本轮**无需**改动 `state.rs`/`src/error.rs`（复用既有 `RepairService`、既有错误码）。
11. **测试**：领域/应用层纯规则单测 + 无库降级 API 测试 + `#[ignore]` 真实数据库用例 + 干净库迁移回归验证（`0001`→`0004` 不变）。

**本轮明确不负责（Out of Scope，延后）：**

1. **课程 CRUD / 课表导入**（BE19/BE20，`api.md` §4.3/§4.5）→ 延后（见 §1.4.1）。
2. **B6 AI Provider / 文档入库**（`api.md` §6，BE27–BE34）→ 延后（未决输入 + 可能需授权新依赖）。
3. **B7 RAG / Agent**（`api.md` §7，BE35–BE43）→ 延后（依赖 B6）。
4. **公告 / 通知 / 个人清单**（`api.md` §8/§9，BE44/BE45/BE46）→ 延后 B8（需新建表）。
5. **B2 其余业务表**（BE09 文档/片段/入库任务、BE10 对话/消息/来源、BE12 清单/公告/评测）→ 延后（无端点支撑、端到端不可验证）。
6. **管理端 dashboard / 统计**（`api.md` §10）→ 延后（P1）。
7. **报修附件（`attachment_ids`）落库** → 沿用 B5-S1 决定（保留字段、不落库）→ 本轮不改。
8. **前端学生/管理端页面实现与 Mock** → 前端负责；本轮仅保证后端契约可用。
9. **通知/消息推送**（工单状态变更提醒）→ 延后。
10. **`0001`–`0004` 既有迁移的改写、任何新迁移的引入**；`project/docs/` 任何契约文档的**实际**改写（本轮仅在 §12 列出拟改点并提请评审）。
11. **实际后勤系统对接**（D11，`BLOCKED`）→ 本轮以可运行原型为准，不声称已对接。
12. **任何种子数据写入 migration**（对齐 `database.md` §9：种子独立脚本、标注 demo）。

**禁止项（防止职责蔓延与安全退化）：**

1. 禁止在 Handler 中承载状态机判定或直接拼接 SQL；状态机与校验在 `domain`/`application`。
2. 禁止信任请求体/路径参数中的 `user_id`/`creator_id`/角色/`school_id`/`campus_id`；身份与范围只能来自认证上下文（对齐 `api.md` §1.5 关键约束 1、`development-rules.md` §8/§10）。
3. 禁止提供允许客户端任意设置 `status` 的通用 `PATCH` 接口（对齐 `api.md` §5.3 禁止项；既有 `patch_not_implemented` 仍生效）。
4. 禁止把 SQLx 数据库实体直接作为 API 响应（必须显式 DTO 转换，参考既有 `TicketStatusDto`）。
5. 禁止 `todo!()`/`unimplemented!()`/`panic!()` 作为未完成占位；数据库不可用等应返回可理解错误而非崩溃。
6. 禁止新增任何 crate（B5-S2 预计**零新增依赖**；如确需新增，必须标注为**需用户授权**的缺失输入）。
7. 禁止伪造迁移/测试/真实数据库执行结果（对齐 `testing.md` §1）；未执行项须标注"阻塞/未执行"。
8. 禁止修改 `project/docs/api.md` 等契约文档：实现与契约不一致时必须**停下来报告**，不得静默偏离（本轮拟改点仅在 §12 列出并提请评审，**不在本轮实际改写**）。
9. 禁止把"B5-S1 已实现的主链"与"本轮 P1 新增分支"混为一谈（汇报中须显式区分）。

### 1.4.1 本轮范围取舍与理由（"下一步"如何确定）

> 依据 `task-board.md` §3 后端路线（B4/B5 → B6 → B7 …）、§7 冲刺节奏、§9.1 P0 主流程与 §9.2 权限测试，对候选范围做如下取舍。

| 候选 | 结论 | 理由 |
|---|---|---|
| **B5-S2 报修 P1（本轮选定）** | **选为本轮主线** | ①**依赖 100% 就绪**：`0004` 已建 `repair_tickets`/`repair_ticket_events`，`assignee_id` 列已存在（注释显式预留"P1 保留列"），`rejected`/`cancelled` 已在两表 CHECK 内，`RepairService`/`apply_transition`/`next_status` 编排机制已建立；②**零新增迁移、零新增 crate、零外部服务**（无未授权依赖、无模型密钥）；③**可完整验证**（无库降级 + 真实库 `#[ignore]`，与 B5-S1 同构）；④是 `repair_ticket`（B5-S1）与本轮此前的 `dashboard_summary` **两阶段均明确列为延后项**的自然衔接；⑤状态机规则在 `api.md` §5.3 与 `database.md` §5 已有**建议转换图**，方向明确（细项待确认，见 §11）。 |
| BE19 课程 CRUD（`api.md` §4.3，P0 交付清单） | 不选（列为次选） | 虽属 P0 交付清单（`GET/POST/DELETE /courses`），但**依赖尚未定稿的"课程冲突检测规则"**（用户明确点名）；且 §4.3 创建请求含 `course_code`/`note`，与既有 `course_schedules` 表列的匹配须核实，**可能需要新迁移**；引入多于 B5-S2 的未决规则与 schema 变更风险。 |
| BE20 课表导入（`api.md` §4.5） | 不选 | 依赖未决 D05（课表数据来源）；Excel 解析**很可能需新增解析 crate**（如 `calamine`）→ **需用户授权**，不得擅入；CSV 零依赖但 Excel 分支无法本轮闭环。 |
| B6 AI Provider / 文档入库（BE09 + BE27–BE34） | 不选 | **关键输入未决且可能引入未授权依赖**：D01（Chat 供应商）/D02（Embedding 维度）为 `OPEN`、D09（文件存储）为 `OPEN`；PDF 解析很可能需新增 crate（**需授权**）；真实模型服务可用性未知。强推将产生大量"阻塞/未验证"项，违反"优先小而完整可运行"与"不伪报"。 |
| B7 RAG / Agent（BE35–BE43） | 不选 | 依赖 B6，无法先行。 |
| B8 公告 / 通知 / 个人清单（`api.md` §8/§9，BE44–BE46） | 不选 | 对应表（BE12 的 `announcements`/`notifications`/`checklists`）**尚未创建**，需**新迁移**建表；为 P1，schema 与规则未定，风险高于 B5-S2。 |
| B2 其余业务表（BE09/BE10/BE12 等） | 不选 | 仅建表无端到端可验证价值（对照 B4/B5 经验：端点是确定查询模式与索引的依据，`database.md` §7 要求索引在真实查询模式确定后创建）；且 B6/B7 未定，表结构先行可能返工。 |

**依赖关系：**

```text
repair_ticket（B5-S1：0004_repair_entities.sql + 11 个受保护端点 + RepairService
              + RepairTicketRepo::apply_transition（条件更新 + 同事务写事件）
              + domain::repair::{RepairStatus 七值, TransitionAction 4 动作, next_status 状态机})
        + auth_and_permission（auth_guard + AuthContext + CurrentUser.can_access_self/can_manage_scope
                               + domain::repair::{is_repair_admin, can_operate_repair, managed_school_ids}）
                          ↓
本轮 B5-S2（repair_workflow_p1）
   = 4 个受保护端点（cancel / reject / assign / reopen）
   + domain::repair 状态机扩展（+4 动作、新迁移矩阵、终态口径）
   + application::RepairService 扩展（自定义 remark + assign 编排）
   + infrastructure::RepairTicketRepo 新增 1 个只读/写方法（assign：更新 assignee_id + 写事件）
   + api::repair 新增 4 个薄 Handler + 4 个请求 DTO
                          ↓
前端管理端工单处理页（FE09，受理/开始/请求确认 + 退回/分派/重开）  （前端负责）
```

- 上行依赖（已满足）：鉴权中间件与可信用户上下文就绪；`RepairStatus` 七值与 DB CHECK 就绪；`assignee_id` 列与事件表就绪；`apply_transition` 条件更新机制与 409 冲突语义就绪；`managed_school_ids`/`can_operate_repair` 范围判定就绪。
- 本轮**不依赖** D01/D02/D05/D09（模型、课表来源、存储），不依赖 D11/D12（系统对接，`BLOCKED`）。
- 本轮不新增依赖、不新增配置项；沿用既有 `AppConfig` 与既有 `ErrorCode`/`AppError` 机制。

### 1.4.2 已确认的现状事实（实测基线，以当前代码与 `project/docs` 为准）

> 以下为**以当前仓库为准**的实测结论；与旧描述冲突处一律以现状为准。本轮据此判定范围与可行性。

| 项 | 实测现状 | 对本轮影响 |
|---|---|---|
| Git 分支 | 当前 `main`，工作区干净；最近提交 `f0e4f3b 后端：增加学生端首页聚合接口`；仓库**不存在 `develop`** | 特性分支基线**待确认**；建议沿用既往裁定"**直接在主分支开发**"（见 §11 P1-R1） |
| 报修 P1 相关代码 | `api/repair.rs` 顶部注释标注"11 个薄 Handler"；`router.rs::repair_routes` 仅 11 条；`grep cancel|reject|assign|reopen` 于 `project/backend` **零命中** | 4 个端点 + 请求 DTO + Handler 均为本轮**全新新增** |
| **`TransitionAction`（关键）** | 仅 `Accept`/`Start`/`RequestConfirmation`/`ConfirmCompletion` 四值；注释明确"**P1 的 reject/cancel/assign/reopen 不在本轮**"（`src/domain/repair.rs:60-88`） | 本轮**扩展**该枚举（+4 动作）并扩展 `next_status` 矩阵；**这是本轮核心领域改动** |
| **`next_status`（关键）** | 判定顺序：先排除终态 → 判 `(current, action)` 允许矩阵 → 校验操作者角色；未命中返回 `NotAllowed`；角色不符返回 `WrongActor`（`src/domain/repair.rs:127-163`） | P1 动作需**追加**至允许矩阵；判定顺序与错误分类（409 vs 403）保持既有语义 |
| **`is_terminal`（关键）** | 仅 `Completed` 为终态（`src/domain/repair.rs:54-58`）；`Rejected`/`Cancelled` **当前不是终态** | `reopen` 从 `rejected`/`cancelled` 重开在既有口径下"未被禁止"，但**状态机矩阵未定义** → 本轮须明确定义（见 §5.5 与 §11 P1-R4） |
| `RepairStatus` 受控七值 | `submitted/accepted/processing/pending_confirmation/completed/rejected/cancelled`；`from_str`/`as_str` 双向映射齐备（`src/domain/repair.rs:16-58`） | 目标状态无需新增枚举值 |
| DB 状态约束 | `repair_tickets_status_check` 与 `repair_ticket_events_{old,new}_status_check` 均含七值（`migrations/0004:47-49,75-80`） | **无需新迁移**即可写入 `rejected`/`cancelled` |
| `assignee_id` 列 | `repair_tickets.assignee_id uuid REFERENCES users(id) ON DELETE SET NULL`，注释"本轮不驱动分配（P1），保留列以备后续"（`migrations/0004:42`） | `assign` **无需新列**；本轮正是其"自然启用"点 |
| 事件表 `remark` | `repair_ticket_events.remark text`（可空），已用于承载"学生提交报修"/动作文案（`migrations/0004:73`） | `reject`/`reopen`/`cancel` 的原因可写入 `remark`，**无需新列** |
| `apply_transition` | 事务内：`UPDATE ... SET status=$3 WHERE id=$1 AND status=$2`（条件更新）+ 插入事件；0 行时区分 `Conflict`/`NotFound`（`src/infrastructure/repair_repo.rs:338-384`） | P1 的 **cancel/reject/reopen 可直接复用**该路径；`assign` 因需改 `assignee_id`，需**新增仓储方法**（见 §7） |
| `RepairService::transition` | 先 `find_by_id` → 判 `ActorKind`（`Owner`/`RepairAdmin`，不可见则 404）→ `next_status` → `apply_transition`；`remark` 固定为 `action.remark()`（`src/application/repair.rs:176-226`） | P1 复用该编排；**需扩展**以支持"调用方自定义 `remark`"（`reject`/`reopen`/`cancel` 的原因） |
| 角色与范围判定 | `is_repair_admin`（仅 `service_admin`/`system_admin`，含 `knowledge_admin` 排除）、`can_operate_repair`、`managed_school_ids`（`src/domain/repair.rs:369-409`） | `reject`/`assign`/`reopen` 复用既有范围判定；`cancel` 复用 `can_access_self` |
| 双值判定语义 | `RepairTicketRepo::find_by_id` 返回 `Option<RepairTicket>`；`apply_transition` 以影响行数区分 409/404（`src/domain/repair.rs:360-366`） | P1 沿用 404（不可见/不存在）与 409（非法迁移/并发）口径 |
| 既有错误映射 | `map_transition_error`：`WrongActor`→403；`NotAllowed`/`TerminalState`→409 `INVALID_STATE_TRANSITION`；`map_repo_error`：`Conflict`→409 `CONFLICT`、`Unavailable`→503（`src/application/repair.rs:250-278`） | P1 复用；**无需新增 `ErrorCode` 变体** |
| 路由与前置校验 | `repair_routes` 叠加 `auth_guard` + `validate_repair_request`（路径 UUID 段 + 查询串校验，鉴权前 fail-fast 400）（`src/api/router.rs:68-101`；`src/api/repair.rs:227-303`） | 新增 4 条路由进入同组；`validate_repair_parts` 已覆盖 `/repairs/{ticket_id}` 与 `/admin/repairs/{ticket_id}/...` 的 UUID 段校验 |
| PATCH 禁止项 | `POST`/`PATCH` 之外的通用状态设置仍由 `patch_not_implemented` 显式 404（`router.rs:45-49`） | P1 **不提供** `PATCH status`；保持现状 |
| 迁移现状 | `migrations/` 为 `0001`–`0004` | **本轮不新增迁移**；`0001`–`0004` 禁止改写；若后续确需，编号顺延 `0005`（见 §6.3） |
| 统一成功包络 | `ApiResponse<T>`：`{ code: u16(HTTP), message, data, request_id }`；**无 `success`**；`ok`/`created`（`src/error.rs`） | P1 成功响应用 `200` + `ApiResponse::ok`（`cancel`/`reject`/`assign`/`reopen` 均为状态变更，非创建） |
| 统一错误包络 | `ApiErrorBody`：`{ code, error_code, message, data:null, [details], request_id }`；`details` 仅参数校验错误出现 | P1 错误须经 `ApiError` 出口；`reason` 长度校验失败可带 `details` |
| `request_id` | 服务端生成带 `req_` 前缀；客户端 `x-request-id` 合法则沿用并回显 | P1 响应回显 `request_id` |
| 既有测试范式 | `tests/repair_api.rs`：无库降级（死端口 `127.0.0.1:59999`）+ 随机端口 + `#[ignore]` 真实库合并用例（`purge_fixtures`/`seed_fixture`/`login`） | P1 用例**扩展**该文件（4 个 P1 动作的无库 + 真实库断言） |
| 演示种子 | `seed_demo.rs`：学校 `DEMO`、校区 `MAIN`、`demo_student`、`demo_service_admin`（**global**）；无报修演示工单 | 真实库 P1 用例需**自建 fixture**（分类 + 本人/他人各状态工单 + 可选第二学校管理员以验证范围） |
| 环境约束 | Docker daemon 当前从 agent 沙箱**不可达**；宿主→Docker 端口映射被整体拦截 | 真实库用例须走"容器网络内运行测试进程（服务名 `db`）"或"`docker exec campuslife-db psql` 独立取证"；**当前为阻塞项**，见 §9/§10 |

**关键事实：** P1 所需的横切底座（状态机纯规则 / 条件更新事务 / 409-403-404 错误映射 / 范围判定 / 路由与鉴权 / 前置校验 / 测试范式）**已全部就绪**，且**目标状态值与 `assignee_id` 列均已存在**。本轮主要是"**4 个端点 + 状态机扩展 + 1 个 `assign` 仓储方法 + 4 个 Handler/DTO + 4 条路由 + 测试**"。**无需重构底座，无需新增迁移、依赖或配置项，无需改动 `src/error.rs`/`state.rs`。**

---

# 2. 领域术语

**报修工单 P1 工作流（Repair Workflow P1）**
: 指在 B5-S1 已实现的报修主链（受理→开始处理→请求确认→确认完成）之外，补齐的"取消、退回、分派、重开"四类处置动作及其状态与权限规则；本组件以其为对象。

**取消（Cancel）**
: 指工单**本人**在工单尚未进入不可取消阶段时，主动终止工单并将其置为 `cancelled` 的动作；取消后该工单不再被处置。

**退回（Reject）**
: 指**授权服务管理员**因"工单不属于本维修范围 / 信息不足 / 重复报修"等原因，将工单置为 `rejected` 并**必须说明原因**的动作；退回原因写入工单事件，供学生查看与审计。

**分派（Assign）**
: 指**授权服务管理员**为工单指定具体处理人（`assignee_id`）的动作；分派本身是否改变工单状态、以及处理人须满足何种身份约束**待确认**（见 §11）。

**重开（Reopen）**
: 指**授权服务管理员**对有依据的争议工单（`rejected`/`cancelled`）**重新纳入可处理流程**的动作；目标状态待确认（见 §11）。

**允许迁移矩阵（Allowed Transition Matrix）**
: 指"当前状态 × 动作 × 操作者角色"三元组到"是否允许、目标状态为何"的完整映射；本组件将其扩展以纳入 P1 动作，并以**纯函数**在 `domain` 表达。

**终态（Terminal State）**
: 指不允许再发生任何状态迁移的状态；B5-S1 仅 `completed` 为终态。`rejected`/`cancelled` 是否为终态，取决于"重开"是否被允许，**须在本轮明确**（见 §5.5）。

**处置原因（Disposition Reason）**
: 指 `cancel`/`reject`/`reopen` 携带的说明文本，写入工单事件 `remark`，用于前端时间轴展示与审计追溯。

**数据隔离（Data Isolation）**
: 指服务端自动将操作范围限定为"当前用户本人"或"当前管理员授权范围"，不依赖前端隐藏或请求参数声明。

**同事务审计（Atomic Audit）**
: 指每个 P1 动作的"目标数据变更"与"事件写入"必须在同一数据库事务内完成，任一失败即整体回滚，禁止出现"变更成功但事件缺失"。

---

# 3. 角色与边界

## 3.1 核心角色

1. 学生（`student`）：**取消**动作的执行者；只能取消**本人**工单，且仅限允许状态。
2. 服务管理员（`service_admin`）/ 系统管理员（`system_admin`）：**退回 / 分派 / 重开**动作的执行者；只能操作**授权学校/校区范围内**的工单（系统管理员为全局）。
3. 知识库管理员（`knowledge_admin`）：**非报修管理角色**；对 `reject`/`assign`/`reopen` 一律拒绝（对齐既有 `is_repair_admin`）。
4. 测试员：验证 P1 状态流转、角色与范围隔离、并发冲突、事件追加、错误语义；区分无库降级验证与真实数据库验证。
5. 运维/部署人员：启动 `campuslife-db` 沙箱、执行干净库迁移回归、装载演示种子、探活与排障。
6. 项目负责人/后端：维护 `api/repair.rs`、`router.rs`、`domain/repair.rs`、`application/repair.rs`、`infrastructure/repair_repo.rs` 与公共 DTO，审核公共文件变更（对齐 `task-board.md` §8.3）。

## 3.2 外部系统

1. PostgreSQL（+pgvector，由 `campuslife-db`/compose 提供）：提供工单与事件数据；本组件在事务内执行读取与条件更新、事件插入。
2. 认证与权限组件（既有 `auth_guard` + `AuthContext` + `CurrentUser`）：为受保护路由注入可信身份、角色与范围。
3. 报修业务组件（既有 `RepairService`）：本轮在其上**扩展**（新增动作编排），非新增外部系统。
4. 前端应用（学生工单页 / 管理端工单处理页 FE07/FE09）：作为能力消费方；不承担权限判定与状态机判定。
5. 上游构建/检查工具链（cargo、rustfmt）与 Docker/Compose：触发编译、格式检查、测试与干净库迁移回归验证。

## 3.3 交互上下文

```plantuml
@startuml
skinparam componentStyle rectangle

actor "学生\n(工单本人)" as STU
actor "服务/系统管理员" as ADM
actor "运维/部署人员" as OPS
actor "测试员" as QA

rectangle "CampusLife 报修工单 P1 工作流\n(Repair Workflow P1)" as CORE

component "认证与权限组件\n(auth_guard + AuthContext + 范围判定)" as AUTH
component "报修业务组件\n(RepairService, B5-S1 复用并扩展)" as REP
component "前端学生/管理端工单页\n(FE07/FE09)" as FE
database "PostgreSQL\n(repair_tickets / repair_ticket_events / users)" as DB
component "构建/检查工具链\n(cargo / rustfmt)" as CI
component "Docker 沙箱\n(campuslife-db)" as SBX

STU --> FE : 取消本人工单（cancelled）
ADM --> FE : 退回 / 分派 / 重开
FE --> CORE : POST /repairs/{id}/cancel\nPOST /admin/repairs/{id}/{reject|assign|reopen} (Bearer)
CORE -> AUTH : 取可信 user_id / 角色 / 授权范围
CORE -> REP : 复用并扩展状态机与服务编排
OPS --> SBX : 启动沙箱 / 干净库迁移回归 / 种子
OPS --> CORE : 部署 / 探活 / 排障
QA --> CORE : 验证状态流转 / 范围隔离 / 并发 / 审计
CI --> CORE : cargo check / test / fmt
CORE --> DB : 事务内（条件更新 + 事件插入）
CORE ..> FE : 统一包络\n(code/message/data/request_id) 与错误包络
@enduml
```

> 说明：身份与范围一律经服务端隔离判定；认证组件以"身份来源"出现，不展示其内部结构；报修组件以"被复用的应用服务"出现，不展示内部实现细节；沙箱仅用于本地开发/验证。

---

# 4. DFX 约束

> 验收条件采用"当[场景]时 → 系统应[行为]"表述。

## 4.1 性能

1. 单个 P1 动作请求在数据库正常时的 P95 响应时间应当 ≤ 300ms（本地开发机基线；动作均为"读 1 行 + 条件更新 1 行 + 插入 1 行"）。
2. 每个动作应当以**固定上限的数据库往返**完成（建议 ≤ 3 次：读取工单、条件更新、按需写事件），**不得**引入额外全表扫描或逐行查询。
3. 分派动作如需校验被分派人身份，应当**一次**查询完成，不得对每个候选处理人重复查询。

## 4.2 可靠性

1. 数据库不可用时：P1 动作应当返回受控错误（503 `SERVICE_UNAVAILABLE`），禁止 panic 或崩溃（对齐 `testing.md` §3.1 INF-03 精神）。
2. **事务原子性**：每个动作的"目标数据变更 + 事件写入"必须在同一事务内提交；任一步失败即回滚，**不得**出现"状态/分派已改但无事件"（对齐 `database.md` §5）。
3. **并发冲突可恢复**：并发下后到者应当返回 409（`INVALID_STATE_TRANSITION`），不得产生重复事件或脏状态。
4. 动作均为**有限副作用**写操作：除目标工单与其事件外，不得改写其他业务数据。

## 4.3 安全性

1. P1 端点均为受保护接口；未认证请求一律返回 401 `UNAUTHORIZED`（对齐 `api.md` §1.5、`testing.md` §3.2）。
2. `user_id`/`creator_id`/角色/`school_id`/`campus_id` 只能来自认证上下文；即使请求携带伪造身份字段，服务端仍按令牌用户判定（对齐 `testing.md` AUTH-05、§3.2）。
3. 学生只能操作**本人**工单（`cancel` 恒以 `creator_id = user_id` 限定）；管理员只能操作**授权范围**内工单（`reject`/`assign`/`reopen` 恒校验 `can_operate_repair`）。
4. 对"不可见/不存在"资源统一按不可见处理（404），不泄露资源存在性（对齐既有 `require_visible` 语义）。
5. 错误响应不得泄露 SQL、堆栈、连接串、内部路径或资源存在性细节（对齐 `api.md` §1.3）。
6. 分派目标用户身份必须经服务端校验（不能把任意 `user_id` 作为处理人）；具体约束待确认（见 §11）。

## 4.4 可维护性

1. 动作完成、越权拒绝、非法迁移、并发冲突、数据库异常等事件应当记录结构化日志（含 `request_id`，脱敏）。
2. 状态机判定必须集中在 `domain::repair` 的纯函数（扩展既有 `next_status`），**不得**把判定散落到 Handler/服务多处。
3. Handler 保持薄层（≤40 行且不含业务计算），编排在 `application`（对齐 `development-rules.md` §3/§6）。
4. 普通 Rust 源文件建议 ≤400 行，超出需拆分或说明（`api/repair.rs`、`application/repair.rs` 本轮预计增长，须关注）。

## 4.5 兼容性

1. API 前缀固定 `/api/v1`；端点路径、方法、权限、参数与响应字段必须与 `api.md` §5.1 一致；契约变更须先更新文档并评审（对齐 `development-rules.md` §8）。
2. 成功包络为 `code(HTTP 整数)/message/data/request_id`，错误包络含 `error_code`；不得沿用旧的 `success` 字段。
3. **不新增迁移**：本轮不得改写 `0001`–`0004`；干净库仍按 `0001`→`0004` 依序执行（对齐 `database.md` §8）。
4. **既有行为不变**：`repair_routes` 既有 11 条路由、`public`（含 `patch_not_implemented` 显式 404）、`protected`、`schedule_routes`、`dashboard_routes` 及其层序**零改动**；仅**追加** 4 条路由。
5. **状态机向后兼容**：B5-S1 已定义的 5 条主链迁移行为**不得改变**；`completed` 仍为终态；本轮仅**新增** P1 分支（对齐 `api.md` §5.3 转换图，见 §12 C-P4）。

## 4.6 运行与验证环境

1. 真实读写验证须在**正在运行的 `campuslife-db` 容器**上执行，`DATABASE_URL` 经环境变量传入（不得硬编码）。
2. 干净库回归：`docker compose -f deploy/compose.yaml down -v` 后重新 `up -d`，`0001`→`0004` 依序执行成功、`/api/v1/health` 探活 200、既有功能无回归（本轮**无新迁移**，故为回归验证）。
3. 真实库用例须自行 `purge_fixtures` / 自建 fixture 并在结束时清理，避免污染既有数据（沿用 `tests/repair_api.rs` 范式）。

---

# 5. 核心能力

> 所有验收条件采用"当[场景]时 → 系统应[行为]"表述。
> 本轮端点清单（严格对齐当前 `api.md` §5.1）：

| # | 方法 | 路径 | 权限 | 优先级 | 本轮 |
|---|---|---|---|---|---|
| 1 | POST | `/api/v1/repairs/{ticket_id}/cancel` | 工单本人 | P1 | ✅ |
| 2 | POST | `/api/v1/admin/repairs/{ticket_id}/reject` | 服务管理员 | P1 | ✅ |
| 3 | POST | `/api/v1/admin/repairs/{ticket_id}/assign` | 服务管理员 | P1 | ✅ |
| 4 | POST | `/api/v1/admin/repairs/{ticket_id}/reopen` | 服务管理员 | P1 | ✅ |
| — | POST | `/api/v1/repairs/{ticket_id}/confirm-completion` | 工单本人 | P0 | 已由 B5-S1 实现（不在本轮） |
| — | POST | `/api/v1/admin/repairs/{ticket_id}/{accept\|start\|request-confirmation}` | 服务管理员 | P0 | 已由 B5-S1 实现（不在本轮） |

**统一响应包络（对齐当前 `api.md` §1.2/§1.3）：**

成功（200）——`code` 为 HTTP 状态码整数，**无 `error_code`**（4 个动作统一返回工单状态视图 `{ id, ticket_no, status }`）：

```json
{
  "code": 200,
  "message": "操作成功",
  "data": { "id": "uuid", "ticket_no": "REP-20261102-0007", "status": "cancelled" },
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

错误——`data` 固定 `null`，`details` 仅参数校验错误出现：

```json
{
  "code": 409,
  "error_code": "INVALID_STATE_TRANSITION",
  "message": "当前状态 completed 不允许执行 cancel",
  "data": null,
  "request_id": "req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

## 5.1 学生取消工单（`POST /api/v1/repairs/{ticket_id}/cancel`）

### 5.1.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/repairs/{ticket_id}/cancel`，方法 `POST`，权限"工单本人"（对齐 `api.md` §5.1）。
   a. 验收条件：当未携带有效令牌访问时 → 返回 401 `UNAUTHORIZED`（含统一包络 + `request_id`）。
2. **身份来源**：操作者恒为当前认证用户；仅当"当前 `user_id` 为该工单 `creator_id`"时允许；禁止请求传入 `creator_id`/`user_id`。
   a. 验收条件：当学生取消**他人**工单时 → 拒绝（按 §11 P1-R7 口径，建议 404，不泄露存在性）。
3. **允许状态**：仅当工单处于**允许取消的状态**（待确认，建议默认 `submitted`/`accepted`）时允许取消；目标状态为 `cancelled`。
   a. 验收条件：当工单处于允许状态时 → 置为 `cancelled` 并写事件，返回 200。
   b. 验收条件：当工单处于**不允许状态**（如 `processing`/`pending_confirmation`/`completed`/`rejected`/`cancelled`）时 → 409 `INVALID_STATE_TRANSITION`，无副作用。
4. **处置原因**：可选携带取消原因（字段名待确认，建议 `reason`）；原因写入事件 `remark`（空则写入默认文案"学生取消工单"）。
   a. 验收条件：当携带 `reason` 且长度合法时 → 事件 `remark` 为该原因；当超过长度上限时 → 400 `VALIDATION_ERROR`（`details` 指明字段）。
5. **事件追加**：取消必须写入一条事件（`old_status`=原状态、`new_status`=`cancelled`、`operator_id`=本人、`remark`=原因/默认文案）。
   a. 验收条件：当取消成功时 → `GET /repairs/{ticket_id}/events` 末条为新事件。
6. **幂等与并发**：并发下同一工单仅允许一次成功取消；后到者 409。
   a. 验收条件：当两请求并发取消同一工单时 → 仅一成功，另一 409，事件数只增 1。
7. **禁止项**：禁止提供通用 `PATCH status`；禁止学生取消非本人工单；禁止在校验失败时产生事件。

**请求体（拟改点，见 §12 C-P1）：**

```json
{ "reason": "重复报修，信息填写有误" }
```

> `reason` 可选、字段名与长度上限待确认（见 §11 P1-R6/P1-R8）；建议 ≤ 200 字符。

### 5.1.2 交互流程

```plantuml
@startuml
actor "学生（工单本人）" as U
participant "报修 API/服务" as APP
participant "领域状态机(domain)" as DOM
participant "PostgreSQL(事务)" as DB

U -> APP : POST /repairs/{id}/cancel（Bearer, reason?）
APP -> APP : 校验路径 UUID / 请求体（非法 → 400）
APP -> DB : 读取工单（find_by_id）
alt 工单不存在 或 非本人
    APP --> U : 404 NOT_FOUND（不泄露存在性）
else 本人
    APP -> DOM : 判定 (当前状态, Cancel, Owner)
    alt 允许
        APP -> DB : BEGIN → 条件更新 status=cancelled → 插入事件 → COMMIT
        APP --> U : 200 { id, ticket_no, status: cancelled }
    else 不允许 / 终态
        DOM --> APP : NotAllowed
        APP --> U : 409 INVALID_STATE_TRANSITION（无副作用）
    end
else 并发冲突
    APP --> U : 409 INVALID_STATE_TRANSITION
end
@enduml
```

### 5.1.3 异常场景

1. **未认证**
   a. 触发条件：无有效令牌。
   b. 系统行为：鉴权中间件拒绝，业务逻辑不执行。
   c. 用户感知：401 + `UNAUTHORIZED`。
2. **路径 `ticket_id` 非法**
   a. 触发条件：`{ticket_id}` 非 UUID。
   b. 系统行为：前置校验在鉴权前 fail-fast。
   c. 用户感知：400 + `VALIDATION_ERROR`（`details.field=ticket_id`）。
3. **非本人/不存在**
   a. 触发条件：工单不存在或 `creator_id` 非当前用户。
   b. 系统行为：按不可见处理，不写事件。
   c. 用户感知：404 + `NOT_FOUND`。
4. **状态不允许取消**
   a. 触发条件：工单处于不可取消状态（如 `processing`/`completed`）。
   b. 系统行为：状态机拒绝，无副作用。
   c. 用户感知：409 + `INVALID_STATE_TRANSITION`。
5. **原因超长**
   a. 触发条件：`reason` 超过上限。
   b. 系统行为：参数校验失败，不访问数据库。
   c. 用户感知：400 + `VALIDATION_ERROR`。
6. **数据库不可用**
   a. 触发条件：数据库不可达（含 `db=None` 降级态）。
   b. 系统行为：返回受控错误，不崩溃。
   c. 用户感知：503 + `SERVICE_UNAVAILABLE`。

## 5.2 管理员退回工单（`POST /api/v1/admin/repairs/{ticket_id}/reject`）

### 5.2.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/admin/repairs/{ticket_id}/reject`，方法 `POST`，权限"服务管理员"（`service_admin`/`system_admin`；对齐 `api.md` §5.1）。
   a. 验收条件：当未认证访问时 → 401；当学生或 `knowledge_admin` 访问时 → 403 `FORBIDDEN`。
2. **授权范围**：仅当目标工单落在当前管理员**授权学校/校区范围**内时允许（复用 `can_operate_repair`/`managed_school_ids`）；范围外按不可见处理。
   a. 验收条件：当管理员退回未授权范围工单时 → 404（按 §11 P1-R7 口径，不泄露存在性）。
3. **允许状态**：仅当工单处于**允许退回的状态**（待确认，建议默认 `submitted`/`accepted`/`processing`）时允许；目标状态为 `rejected`。
   a. 验收条件：当工单处于允许状态时 → 置为 `rejected` 并写事件，返回 200。
   b. 验收条件：当工单处于 `pending_confirmation`/`completed`/`rejected`/`cancelled` 时 → 409 `INVALID_STATE_TRANSITION`，无副作用。
4. **退回原因（必填）**：请求体必须携带原因（字段名待确认，建议 `reason`）；原因写入事件 `remark`。
   a. 验收条件：当缺失 `reason` 或为空时 → 400 `VALIDATION_ERROR`（`details` 指明 `reason`）。
   b. 验收条件：当 `reason` 合法时 → 事件 `remark` 为该原因。
5. **事件追加**：退回必须写入一条事件（`old`=原状态、`new`=`rejected`、`operator_id`=管理员、`remark`=原因）。
   a. 验收条件：当退回成功时 → 事件末条为新退回事件，且学生可在 `GET /repairs/{ticket_id}`/`events` 看到。
6. **禁止项**：禁止绕过原因直接退回；禁止退回授权范围外/不存在工单；禁止非法状态下产生事件。

**请求体（拟改点，见 §12 C-P2）：**

```json
{ "reason": "该故障不属于后勤维修范围，请联系网络中心" }
```

> `reason` 必填、字段名与长度上限待确认（见 §11 P1-R6/P1-R8）；建议 ≤ 500 字符。

### 5.2.2 交互流程

```plantuml
@startuml
actor "服务管理员" as ADM
participant "报修 API/服务" as APP
participant "领域状态机(domain)" as DOM
participant "PostgreSQL(事务)" as DB

ADM -> APP : POST /admin/repairs/{id}/reject（Bearer, reason）
APP -> APP : 校验路径 UUID / reason 必填与长度（非法 → 400）
APP -> DB : 读取工单（find_by_id）
alt 不存在 或 超出授权范围
    APP --> ADM : 404 NOT_FOUND（不泄露存在性）
else 在范围内
    APP -> DOM : 判定 (当前状态, Reject, RepairAdmin)
    alt 允许
        APP -> DB : BEGIN → 条件更新 status=rejected → 插入事件(remark=reason) → COMMIT
        APP --> ADM : 200 { id, ticket_no, status: rejected }
    else 不允许 / 终态
        APP --> ADM : 409 INVALID_STATE_TRANSITION（无副作用）
    end
end
@enduml
```

### 5.2.3 异常场景

1. **未认证** → 401 `UNAUTHORIZED`。
2. **角色不符**（学生 / `knowledge_admin`） → 403 `FORBIDDEN`。
3. **超范围/不存在** → 404 `NOT_FOUND`（不泄露存在性）。
4. **缺失/超长 `reason`** → 400 `VALIDATION_ERROR`（`details` 指字段）。
5. **状态不允许退回** → 409 `INVALID_STATE_TRANSITION`，无副作用。
6. **并发** → 一成功，另一 409。
7. **数据库不可用** → 503 `SERVICE_UNAVAILABLE`。

## 5.3 管理员分派处理人（`POST /api/v1/admin/repairs/{ticket_id}/assign`）

### 5.3.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/admin/repairs/{ticket_id}/assign`，方法 `POST`，权限"服务管理员"（对齐 `api.md` §5.1；标注"初赛可选"）。
   a. 验收条件：当未认证访问时 → 401；当学生/`knowledge_admin` 访问时 → 403。
2. **授权范围**：仅当工单落在管理员授权范围内时允许；范围外按不可见处理。
   a. 验收条件：当管理员分派未授权范围工单时 → 404。
3. **请求体（分派对象）**：必须携带 `assignee_id`（被分派用户 UUID，字段名待确认）。
   a. 验收条件：当缺失或非法 `assignee_id` 时 → 400 `VALIDATION_ERROR`（`details` 指字段）。
4. **分派对象校验（待确认）**：被分派用户必须存在且具备报修管理身份（建议默认：须为 `service_admin`/`system_admin` 且覆盖该工单学校范围）；校验规则与失败口径**待确认**（见 §11 P1-R5）。
   a. 验收条件：当被分派对象不满足约束时 → 拒绝（建议 400/404，按 §11 定稿）。
5. **状态与写入**：分派**是否改变工单状态**待确认；建议默认**不改变状态**，仅更新 `assignee_id` 并写入一条分派事件（事件 `old_status`=`new_status`=当前状态，`remark` 记录"分派给 {目标}"）。
   a. 验收条件：当分派成功时 → 工单 `assignee_id` 更新，状态不变，事件末条为分派事件。
6. **幂等与并发**：重复分派同一目标应当幂等（不产生重复事件，或按 §11 定稿）；并发分派以条件更新处理。
   a. 验收条件：当重复分派同一目标时 → 事件不重复增加（按 §11 定稿）。
7. **禁止项**：禁止把任意 `user_id` 直接写为处理人不做校验；禁止分派范围外工单。

**请求体（拟改点，见 §12 C-P3）：**

```json
{ "assignee_id": "uuid" }
```

> 是否允许"取消分派（置空）"、是否附带 `remark`、是否要求目标在范围内，均待确认（见 §11 P1-R5/P1-R6）。

### 5.3.2 交互流程

```plantuml
@startuml
actor "服务管理员" as ADM
participant "报修 API/服务" as APP
participant "领域状态机(domain)" as DOM
participant "PostgreSQL(事务)" as DB

ADM -> APP : POST /admin/repairs/{id}/assign（Bearer, assignee_id）
APP -> APP : 校验路径 UUID / assignee_id 必填（非法 → 400）
APP -> DB : 读取工单（find_by_id）
alt 不存在 或 超出授权范围
    APP --> ADM : 404 NOT_FOUND
else 在范围内
    APP -> DOM : 判定 (当前状态, Assign, RepairAdmin)
    alt 允许
        APP -> DB : 校验被分派人（一次查询）
        APP -> DB : BEGIN → 更新 assignee_id → 插入分派事件 → COMMIT
        APP --> ADM : 200 { id, ticket_no, status: <不变> }
    else 不允许（如终态）
        APP --> ADM : 409 INVALID_STATE_TRANSITION
    end
end
@enduml
```

### 5.3.3 异常场景

1. **未认证** → 401；**角色不符** → 403。
2. **超范围/不存在** → 404。
3. **缺失/非法 `assignee_id`** → 400 `VALIDATION_ERROR`。
4. **被分派对象不满足约束** → 按 §11 P1-R5 定稿（建议 400/404），不写事件。
5. **状态不允许分派** → 409（若定稿为"终态不可分派"）。
6. **并发** → 以条件/幂等定稿处理。
7. **数据库不可用** → 503。

## 5.4 管理员重开工单（`POST /api/v1/admin/repairs/{ticket_id}/reopen`）

### 5.4.1 业务规则

1. **契约路径与权限**：路径 `/api/v1/admin/repairs/{ticket_id}/reopen`，方法 `POST`，权限"服务管理员"（对齐 `api.md` §5.1）。
   a. 验收条件：当未认证访问时 → 401；当学生/`knowledge_admin` 访问时 → 403。
2. **授权范围**：仅当工单落在管理员授权范围内时允许；范围外按不可见处理。
   a. 验收条件：当管理员重开未授权范围工单时 → 404。
3. **允许状态与目标状态（待确认）**：仅当工单处于 `rejected`/`cancelled`（争议工单）时允许重开；**目标状态待确认**（建议默认 `processing`，回到"处理中"）。若同时允许从 `completed` 重开，须另行定稿。
   a. 验收条件：当工单处于 `rejected`/`cancelled` 时 → 置为定稿目标状态并写事件，返回 200。
   b. 验收条件：当工单处于其他状态（如 `submitted`/`accepted`/`processing`/`pending_confirmation`）时 → 409 `INVALID_STATE_TRANSITION`，无副作用。
4. **重开理由**：可选或必带理由（待确认，建议**必带** `reason`，与退回对称）；理由写入事件 `remark`。
   a. 验收条件：当缺失理由（若定稿必填）时 → 400 `VALIDATION_ERROR`。
5. **事件追加**：重开必须写入一条事件（`old`=原状态、`new`=目标状态、`operator_id`=管理员、`remark`=理由）。
   a. 验收条件：当重开成功时 → 事件末条为重开事件。
6. **与终态口径一致**：`reopen` 的存在意味着 `rejected`/`cancelled` **不是绝对终态**；须在 §5.5 明确 `is_terminal` 语义并保持一致（避免"既说终态又允许重开"的矛盾）。
   a. 验收条件：当审查状态机时 → `is_terminal` 与允许迁移矩阵无矛盾。
7. **禁止项**：禁止从正常推进中/终态（`completed`，除非定稿允许）重开；禁止重开范围外工单。

**请求体（拟改点，见 §12 C-P2）：**

```json
{ "reason": "学生申诉证据充分，重新安排维修" }
```

### 5.4.2 交互流程

```plantuml
@startuml
actor "服务管理员" as ADM
participant "报修 API/服务" as APP
participant "领域状态机(domain)" as DOM
participant "PostgreSQL(事务)" as DB

ADM -> APP : POST /admin/repairs/{id}/reopen（Bearer, reason?）
APP -> APP : 校验路径 UUID / reason（非法 → 400）
APP -> DB : 读取工单（find_by_id）
alt 不存在 或 超出授权范围
    APP --> ADM : 404 NOT_FOUND
else 在范围内
    APP -> DOM : 判定 (当前状态, Reopen, RepairAdmin)
    alt 允许（rejected/cancelled）
        APP -> DB : BEGIN → 条件更新 status=<目标> → 插入事件 → COMMIT
        APP --> ADM : 200 { id, ticket_no, status: <目标> }
    else 不允许
        APP --> ADM : 409 INVALID_STATE_TRANSITION
    end
end
@enduml
```

### 5.4.3 异常场景

1. **未认证** → 401；**角色不符** → 403。
2. **超范围/不存在** → 404。
3. **缺失/超长理由** → 400 `VALIDATION_ERROR`。
4. **状态不允许重开** → 409 `INVALID_STATE_TRANSITION`，无副作用。
5. **并发** → 一成功，另一 409。
6. **数据库不可用** → 503。

## 5.5 状态机扩展与领域纯规则（本轮核心）

### 5.5.1 业务规则

1. **受控状态集合不变**：仍仅 `submitted`、`accepted`、`processing`、`pending_confirmation`、`completed`、`rejected`、`cancelled`（对齐 `api.md` §5.3）；禁止自由字符串（DB CHECK + 领域枚举双重保证）。
   a. 验收条件：当检查状态取值时 → 均属上述集合。
2. **B5-S1 主链保持不变**：`submitted→accepted→processing→pending_confirmation→completed` 五条迁移的行为与角色判定**不得改变**。
   a. 验收条件：当回归 B5-S1 用例时 → 全部仍通过。
3. **P1 允许迁移矩阵（建议默认，待确认矩阵细节见 §11）**：

   | 动作 | 触发者 | 原状态 | 新状态 |
   |---|---|---|---|
   | `cancel` | 工单本人（`Owner`） | `submitted` / `accepted`（待确认） | `cancelled` |
   | `reject` | 授权管理员（`RepairAdmin`） | `submitted` / `accepted` / `processing`（待确认） | `rejected` |
   | `assign` | 授权管理员（`RepairAdmin`） | 非终态（状态是否变化待确认） | 同原状态（建议默认） |
   | `reopen` | 授权管理员（`RepairAdmin`） | `rejected` / `cancelled`（待确认） | `processing`（待确认） |

   a. 验收条件：当发起上表任一迁移且前置成立时 → 迁移成功并写事件。
4. **禁止迁移不变**：跳级、倒退、终态再变更（`completed → *`）、角色不符的学生/管理员越权动作必须拒绝。
   a. 验收条件：当发起禁止迁移时 → 409 `INVALID_STATE_TRANSITION`（角色不符为 403），不修改数据、不写事件。
5. **终态口径**：`completed` 仍为绝对终态；`rejected`/`cancelled` 是否为终态须与"重开"一致定稿（建议：**二者允许重开**，故 `is_terminal` 不包含它们；见 §11 P1-R4）。
   a. 验收条件：当审查状态机时 → `is_terminal` 与矩阵口径一致，无矛盾。
6. **角色判定优先保留**：先判终态 → 再判 `(current, action)` 是否允许 → 最后判角色（与既有 `next_status` 顺序一致，保证 409 vs 403 区分）。
   a. 验收条件：当角色不符但迁移本身非法时 → 返回 409（先命中 NotAllowed）；当迁移合法但角色不符时 → 403（WrongActor）。
7. **事务原子性 / 事件不可变 / 并发控制**：延续 B5-S1（每次"改数据 + 写事件"同事务；事件只追加；按原状态条件更新，并发冲突 409）。
   a. 验收条件：当并发或事务中途失败时 → 无部分写入、无重复事件。
8. **纯函数约束**：P1 迁移合法性与目标状态推导必须是 `domain` 层纯规则（不依赖 HTTP/sqlx），可独立单测。
   a. 验收条件：当编写单测时 → 无需数据库即可覆盖 P1 允许/禁止矩阵。
9. **禁止项**：禁止在 Handler 内判定迁移；禁止以字符串魔法值散落状态；禁止新增允许客户端任意设 `status` 的通用接口。

### 5.5.2 交互流程

```plantuml
@startuml
participant "报修 API/服务(application)" as APP
participant "领域状态机(domain::next_status)" as DOM
participant "PostgreSQL(事务)" as DB

APP -> APP : 取身份与范围（AuthContext）
APP -> DB : 读取工单（find_by_id）
APP -> APP : 归约操作者类别（Owner / RepairAdmin；不可见 → 404）
APP -> DOM : next_status(当前状态, P1 动作, 类别)
DOM --> APP : Ok(目标状态) / Err(NotAllowed | WrongActor | TerminalState)
alt Ok
    APP -> DB : BEGIN → 条件更新 → 插入事件 → COMMIT
    APP --> APP : 返回权威工单状态
else Err
    APP --> APP : 403（WrongActor）或 409（NotAllowed/TerminalState）；无副作用
end
@enduml
```

### 5.5.3 异常场景

1. **非法 P1 迁移** → 409 `INVALID_STATE_TRANSITION`，无副作用。
2. **角色不符** → 403 `FORBIDDEN`，无副作用。
3. **并发竞争** → 409，无副作用、无重复事件。
4. **事务中途失败** → 回滚，数据与事件均不变化。
5. **状态机与 DB 约束不一致** → 视为设计缺陷，须以"领域规则 + 数据库约束"双重保证。

---

# 6. 数据约束

> 本章定义**逻辑约束**（字段业务含义、取值范围、格式、关联、唯一/必填），不含数据库字段类型、存储方式、索引实现细节。

## 6.1 报修工单（Repair Ticket，本轮复用并新增使用字段）

对应既有 `repair_tickets` 表；本轮**不新增列**，仅启用既有 `assignee_id`。

1. **status**：受控七值之一；本轮新增可达值 `rejected`、`cancelled`，并可由 `reopen` 从 `rejected`/`cancelled` 迁出。
2. **assignee_id**：可为空 UUID；`assign` 动作写入，指向被分派用户；本轮启用（B5-S1 未驱动）。
3. **creator_id**：工单归属者；`cancel` 的隔离键（`creator_id = 当前 user_id`）。
4. **school_id** / **campus_id**：工单归属；`reject`/`assign`/`reopen` 的授权范围判定依据。
5. **updated_at**：任何 P1 变更必须刷新（对齐既有 `apply_transition` 行为）。

## 6.2 工单事件（Repair Ticket Event，本轮复用）

对应既有 `repair_ticket_events` 表；本轮**不新增列**。

1. **old_status** / **new_status**：受控七值（`old_status` 可为空）；`assign` 若不改状态则 `old_status = new_status =` 当前状态。
2. **operator_id**：本次动作的操作者（学生本人或管理员）。
3. **remark**：`cancel`/`reject`/`reopen` 的原因/默认文案；`assign` 的分派说明（如"分派给 {目标}"）。
4. **created_at**：事件时间；事件集合按时间单调递增，只追加、不可更新/删除。

## 6.3 迁移与索引约束（本轮）

1. **本轮不新增任何迁移**：不创建 `0005_*.sql`，不改写 `0001`–`0004`（对齐 `database.md` §8 与迁移不可变原则）。
2. **不新增表、不新增列、不新增约束**：本轮完全复用既有表结构。
3. **索引充分性（结论：既有索引已覆盖本轮查询模式）**：
   a. P1 动作均先按 `repair_tickets.id` 主键读取、按主键条件更新 → 命中主键索引。
   b. 事件插入使用既有 `repair_ticket_events`（无查询需求）。
   c. 若 `assign` 需按被分派人校验身份，走既有 `users`/`user_roles` 主键/唯一索引（详见设计阶段）。
   d. 验收条件：当审查本轮 SQL 时 → 无新增全表扫描模式。
4. **若后续确需新索引/新表/新列**：编号顺延为 **`0005_*.sql`**（命名 `0005_<简短描述>.sql`，如 `0005_repair_p1_transitions.sql`），且**必须先**更新 `database.md` 逻辑模型并评审（对齐 `database.md` §10 变更流程）；本轮不触发此路径。
5. **禁止在迁移中写种子数据**（对齐 `database.md` §9）。

---

# 7. 分层落地与模块设计（约束性要求，具体签名由设计阶段确定）

> 本章为**约束性落地要求**（边界与职责），不含具体函数签名/字段类型；具体设计由 spec-design 阶段细化。

## 7.1 分层职责（沿用既有四件套，最小扩展）

1. **`domain`（纯规则，不含 axum/sqlx/argon2）**：
   a. **扩展 `TransitionAction`**：新增 `Cancel`、`Reject`、`Assign`、`Reopen` 四值（`src/domain/repair.rs`）。
   b. **扩展 `next_status`**：在既有允许矩阵中追加 P1 分支（含角色判定）；保持既有判定顺序与错误分类。
   c. **明确 `is_terminal` 口径**：与"重开"一致（建议 `rejected`/`cancelled` 非终态；见 §11 P1-R4）。
   d. **处置原因校验纯函数（如需）**：`reason` 长度/必填的领域规则可下沉为纯校验函数并单测。
   e. 端口层：如需为 `assign` 新增仓储能力，在 `domain/ports.rs` 追加方法（复用既有 `RepoError`/`RepoResult`，**不新增错误类型**）。
2. **`application`（`RepairService` 扩展）**：
   a. **扩展 `transition` 编排**：支持**调用方自定义 `remark`**（`cancel`/`reject`/`reopen` 的原因），保持既有默认文案语义不破坏 B5-S1。
   b. **新增 `assign` 编排**：可见性/范围判定 → 被分派对象校验（待确认）→ 事务内"更新 `assignee_id` + 写分派事件"。
   c. 统一错误语义（403/404/409/400/503/500），不暴露 SQLx 实体。
3. **`infrastructure`**：
   a. 以 SQLx **运行时 API** 实现 `assign`（字面量 SQL + 参数绑定；事务内更新 `assignee_id` + 插入事件；`db=None` → `Unavailable`）。
   b. **复用**既有 `apply_transition` 服务 `cancel`/`reject`/`reopen`（均只改 `status`）。
   c. SQL 全参数绑定，**禁用 `sqlx::query!`/`query_as!` 编译期宏**；行结构**绝不用作 API 响应**。
4. **`api`**：
   a. 新增 4 个**薄 Handler**（≤40 行且不含业务计算）+ 4 个请求 DTO（`CancelRequest`/`RejectRequest`/`AssignRequest`/`ReopenRequest`；或复用统一 `DispositionRequest`）。
   b. 响应**复用**既有 `TicketStatusDto`（`{ id, ticket_no, status }`），避免新字段漂移。
   c. 请求体校验（`reason` 长度/必填、`assignee_id` 格式）为薄层解析，规则判定在 `application`/`domain`。
5. **`state`**：**无需改动**（复用既有 `repair` 服务实例与装配）。
6. **`router`**：在既有 **`repair_routes`** 分组**追加 4 条**路由（复用既有 `auth_guard` + 既有 `validate_repair_request` 前置校验）；不改既有分组与层序。

## 7.2 依赖方向约束

1. `api` → `application` → `domain`；`infrastructure` 实现 `domain` 端口。
2. `domain` 不得依赖 axum/sqlx/argon2/reqwest。
3. `application` 不依赖 axum 请求对象，不暴露数据库实体。
4. 状态机与业务规则不得出现在 Handler 与 `main.rs`。

## 7.3 代码规模与公共文件

1. Handler ≤40 行且无业务计算；普通 Rust 源文件建议 ≤400 行（注意 `api/repair.rs`、`application/repair.rs` 增长；若超限须拆分或说明）。
2. 若改动 `src/api/repair.rs`、`src/api/router.rs`、`src/domain/repair.rs`、`src/domain/ports.rs`、`src/application/repair.rs`、`src/infrastructure/repair_repo.rs` 等**公共/共享文件**，须在交付汇报中**逐文件显式声明**（改了什么、为什么、影响面）（对齐 `task-board.md` §8.3）。

---

# 8. 错误语义与状态码、安全与日志脱敏

## 8.1 状态码与错误码映射（本轮全部复用既有通用码，不新增领域码）

| 场景 | HTTP | error_code | 说明 |
|---|---|---|---|
| 成功动作 | 200 | ——（成功无 `error_code`） | `data` 为工单状态视图 |
| 角色不符（学生越权 / `knowledge_admin`） | 403 | `FORBIDDEN` | 复用既有 `WrongActor`→403 映射 |
| 请求体/路径参数非法（`reason` 超长/缺失、`assignee_id` 非法） | 400 | `VALIDATION_ERROR` | 携带 `details`（字段级原因） |
| 未认证 / 令牌无效 | 401 | `UNAUTHORIZED` | 鉴权中间件统一出口 |
| 工单不存在或不可见（非本人/超范围） | 404 | `NOT_FOUND` | 复用既有可见性口径（不泄露存在性） |
| 非法迁移 / 终态再变更 / 并发冲突 | 409 | `INVALID_STATE_TRANSITION` | 复用既有 `NotAllowed`/`TerminalState`/`Conflict` 映射 |
| 未注册方法/路径（如 `GET .../cancel`） | 404 | `NOT_FOUND` | `fallback(not_found)` 统一出口 |
| 数据库不可用 / `db=None` | 503 | `SERVICE_UNAVAILABLE` | 不得 panic |
| 事务内部错误 | 500 | `INTERNAL_ERROR` | 脱敏，不泄露 SQL/堆栈 |

> **是否需要新增 `REPAIR_*` 领域码**：B5-S1 的 C-R1/C-R12 曾讨论 `REPAIR_NOT_FOUND`；**当前实现使用通用 `NOT_FOUND`**。本轮**沿用既有实现口径**（不新增领域码），以避免改动 `src/error.rs`；如需一致化，另开批次并纳入 §12 评审（见 C-P5）。

## 8.2 安全约束（红线）

1. 身份与范围只来自 `AuthContext`；请求体/路径中的身份字段一律忽略。
2. `cancel` 恒以本人限定；`reject`/`assign`/`reopen` 恒校验授权范围；不得因参数读取他人/跨校数据。
3. 被分派对象必须经服务端校验（不能把任意 `user_id` 作为处理人）。
4. 错误响应不携带 SQL、堆栈、连接串、内部路径、资源存在性细节（对齐 `api.md` §1.3）。
5. 密钥/凭据只走后端环境变量，不进入源码、日志、响应（对齐 `development-rules.md` §10）。

## 8.3 日志与脱敏

1. 记录：P1 动作完成（`request_id`、动作、工单号、操作者角色）、越权拒绝、非法迁移、并发冲突、数据库异常（错误摘要）。
2. 不记录：完整令牌、密码、`DATABASE_URL`、敏感个人字段明文。
3. 日志格式与既有 `tracing` 使用方式一致，便于链路追踪。

---

# 9. 测试策略与可执行验收判据

> 区分**可执行（无需真实库）**与**需真实容器/数据库**（须给出容器网络内或 `docker exec` 的可靠执行路径）。Docker 不可达导致的阻塞项须**如实标注**（对齐 `testing.md` §1）。

## 9.1 单元测试（可执行，无需数据库）

1. **P1 允许迁移矩阵**：`(current, action, actor)` 合法组合返回正确目标状态（含 `cancel`/`reject`/`assign`/`reopen`）。
2. **P1 禁止迁移**：跳级/倒退/终态再变更/角色不符分别返回 `NotAllowed`/`TerminalState`/`WrongActor`。
3. **终态口径**：`completed` 为终态；`rejected`/`cancelled` 按定稿口径断言（建议允许重开）。
4. **处置原因校验**：`reason` 必填（`reject`/`reopen` 按定稿）与长度上限的纯校验。
5. **回归**：B5-S1 五条主链迁移与错误分类用例**仍通过**。
6. **验收条件**：当运行 `cargo test --locked` 时 → 上述用例通过。

## 9.2 无库降级 API 测试（可执行，扩展 `tests/repair_api.rs`）

> 复刻既有 `test_state()`（死端口 `127.0.0.1:59999`）+ `spawn_server()`（`127.0.0.1:0` + `axum::serve` + `reqwest`）。

1. **未登录 401**：4 个 P1 端点无 `Authorization` → 401 `UNAUTHORIZED`（含统一包络 + `request_id`）。
2. **路径非法 400**：`/repairs/not-a-uuid/cancel`、`/admin/repairs/not-a-uuid/reject` → 400 `VALIDATION_ERROR`（前置校验，鉴权前 fail-fast）。
3. **数据库不可用 503**：携带形态合法令牌访问 4 个端点 → 503 `SERVICE_UNAVAILABLE`，**不 panic**。
4. **未注册方法/路径 404**：`GET /repairs/{id}/cancel`、`PATCH /admin/repairs/{id}/reject` → fallback 统一 404；既有 `patch_not_implemented` 仍返回 404。
5. **回归**：既有 11 个报修端点、`/health`、`/me`、课表端点、`/me/dashboard` 行为不变。
6. **验收条件**：当运行 `cargo test --locked --test repair_api` 时 → 上述用例通过。

> **如实标注：** 无数据库时**无法完成鉴权**，故"真实状态流转""范围隔离""并发冲突""事件追加"**不能在无库场景断言**，须在真实库场景验证（§9.3），**不得伪报**。

## 9.3 真实数据库用例（`#[ignore]`，需真实容器/数据库）

1. **用例合并为一个**（避免并发用例互相干扰），含 `purge_fixtures` 自清理 + 自建 fixture：
   - 报修分类（本校）+ 多状态工单（`submitted`/`accepted`/`processing`/`pending_confirmation`/`completed`/`rejected`/`cancelled`）；
   - **本人**与**他人**工单（验证隔离）；
   - 授权范围管理员（`demo_service_admin`，global）+ 可选**第二学校**工单与受限管理员（验证范围拒绝）。
2. **断言清单（覆盖 `testing.md` §3.2 REP 用例并新增 P1 项）**：
   a. **REP-P1-01 取消**：学生取消本人 `submitted` 工单 → 200 `cancelled`；事件末条为取消事件、`remark`=原因。
   b. **REP-P1-02 取消失败**：取消本人 `completed` 工单 → 409 `INVALID_STATE_TRANSITION`；取消他人工单 → 404。
   c. **REP-P1-03 退回**：管理员退回范围内 `processing` 工单（带 `reason`） → 200 `rejected`；事件 `remark`=原因；学生可见。
   d. **REP-P1-04 退回校验**：缺 `reason` → 400；学生/`knowledge_admin` 调用 → 403；超范围工单 → 404。
   e. **REP-P1-05 分派**：管理员分派范围内工单给合法处理人 → 200 且 `assignee_id` 更新、状态不变、事件末条为分派事件。
   f. **REP-P1-06 分派校验**：非法 `assignee_id` → 400；不满足身份约束的被分派人 → 按定稿拒绝。
   g. **REP-P1-07 重开**：管理员重开 `rejected`/`cancelled` 工单 → 200 且目标状态正确、事件末条为重开事件。
   h. **REP-P1-08 重开校验**：重开 `processing`/`completed`（若不允许）工单 → 409；超范围 → 404。
   i. **REP-P1-09 并发**：并发对同一工单执行同一 P1 动作 → 仅一成功、另一 409、事件只增 1。
   j. **REP-P1-10 身份伪造**：请求体/路径携带 `creator_id`/`user_id` → 仍按令牌用户/范围判定。
   k. **REP-P1-11 回归**：B5-S1 主链（受理→开始→请求确认→确认完成）与既有列表/详情/事件**无回归**。
3. **验收条件**：当对运行中的 `campuslife-db` 执行 `--ignored` 用例时 → 上述断言全部通过并记录真实输出。

## 9.4 可靠执行路径（真实库）

> **关键约束：** 不得在宿主经 `127.0.0.1:5432` 直连（存在连到宿主 PostgreSQL 18 而非容器的风险）。须让**测试进程与数据库处于同一容器网络**，或改用容器内取证通道。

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

## 9.5 干净库迁移回归（需真实容器/数据库）

1. `docker compose -f deploy/compose.yaml down -v` 后 `up -d`，确认容器 `healthy`；启动后端触发 `run_migrations`。
2. 断言：`0001`→`0004` 依序成功（**本轮无新迁移**，为回归验证）；`/api/v1/health` 200；既有端点无回归。
3. `docker exec campuslife-db psql ... -c "\dt"` 确认既有表未被破坏（**不新增表**）。

## 9.6 验证分层总表

| 类别 | 状态（当前环境） | 命令 |
|---|---|---|
| 编译与格式 | **可执行** | `cargo fmt --all --check` / `cargo check --offline --locked` |
| 领域纯规则单测 | **可执行** | `cargo test --offline --locked` |
| 无库降级 API 测试 | **可执行** | `cargo test --offline --locked --test repair_api` |
| 真实库 `#[ignore]` 用例 | **需真实容器/数据库**（当前 Docker 不可达 → **阻塞**，待恢复后执行） | 见 §9.4 方式 A/B |
| 干净库迁移回归 | **需真实容器/数据库**（当前 **阻塞**） | `docker compose -f deploy/compose.yaml down -v && up -d` |
| 容器编排静态校验 | **可执行** | `docker compose -f deploy/compose.yaml config` |
| 越界改动自检 | **可执行** | `git diff --stat` / `git status --short` |

> **阻塞标注：** 当前 agent 沙箱内 Docker daemon 不可达（`desktop-linux`/`default` 命名管道缺失），§9.3/§9.5 的**真实库项标记为"阻塞/未执行"**，待 Docker 恢复后按 §9.4 执行，**不得伪报**。

---

# 10. 分阶段实施顺序与每步验收判据

```text
S1 基线确认（分支/工作区）→ S2 状态机扩展（domain）→ S3 assign 仓储扩展（infrastructure）
      → S4 RepairService 扩展（application）→ S5 API 层（DTO + 4 薄 Handler）
      → S6 路由注册 → S7 无库降级测试 → S8 真实库 #[ignore] 用例
      → S9 干净库迁移回归 → S10 质量门槛与交付汇报
```

1. **S1 基线确认**：确认 `main` 分支、工作区干净，记录"直接在主分支开发"的裁定。
   - 判据：`git branch --show-current` = `main`；`git status --short` 无输出。
2. **S2 状态机扩展（`domain/repair.rs`）**：扩展 `TransitionAction`（+4）、`next_status` 矩阵、`is_terminal` 口径、处置原因校验纯函数；补单测。
   - 判据：`cargo test --offline --locked` 通过；`grep -rnE "axum|sqlx" src/domain/repair.rs` 无匹配。
3. **S3 `assign` 仓储扩展（`infrastructure/repair_repo.rs` + `domain/ports.rs`）**：新增分派方法（事务内更新 `assignee_id` + 插入事件）；SQL 全绑定；`db=None` → `Unavailable`。
   - 判据：`cargo check --offline --locked` 通过；`grep -nE "query!|query_as!" src/infrastructure/repair_repo.rs` 无匹配。
4. **S4 `RepairService` 扩展（`application/repair.rs`）**：`transition` 支持自定义 `remark`；新增 `assign` 编排（范围判定 + 被分派人校验 + 错误映射）。
   - 判据：`cargo check --offline --locked` 通过；业务逻辑不在 Handler。
5. **S5 API 层（`api/repair.rs`）**：4 个请求 DTO + 4 个薄 Handler（复用 `TicketStatusDto`）；请求体薄校验。
   - 判据：`cargo check --offline --locked` 通过；每个 Handler ≤40 行。
6. **S6 路由注册（`api/router.rs`）**：在既有 `repair_routes` 分组**追加 4 条** `.route(...)`。
   - 判据：`git diff -- src/api/router.rs` 仅新增 4 行路由；既有分组与层序零改动；`state.rs`/`error.rs` 无改动。
7. **S7 无库降级测试**（§9.2，扩展 `tests/repair_api.rs`）。
   - 判据：`cargo test --offline --locked --test repair_api` 通过；随机端口；含 `#[ignore]` 标注。
8. **S8 真实库用例**（§9.3，`#[ignore]`）。
   - 判据：对运行中 `campuslife-db` **实执行一次**并记录真实结果；或**如实标注"阻塞/未执行"**。
9. **S9 干净库迁移回归**（§9.5）。
   - 判据：`0001`→`0004` 依序成功；health 200；无回归；或标注阻塞。
10. **S10 质量门槛与交付汇报**：
    - `cargo fmt --all --check`、`cargo check --offline --locked`、`cargo test --offline --locked` 全通过；
    - `git diff --stat` 确认改动仅限允许范围（`domain/repair.rs`、`domain/ports.rs`、`application/repair.rs`、`infrastructure/repair_repo.rs`、`api/repair.rs`、`api/router.rs`、`tests/repair_api.rs`）；未新增 crate；未改 `project/docs/`、前端、`Dockerfile`/compose、`0001`–`0004`、`src/error.rs`、`src/state.rs`；
    - 公共文件扩展逐文件披露；四类验证结论（编译/格式、无库测试、真实库测试、干净库迁移）**分别标注**；
    - **显式区分"B5-S1 已实现的主链"与"本轮 P1 新增分支"**。

---

# 11. 待确认决策点与缺失输入清单

> 以下一律保持"待确认"，**不得擅自定稿**；给出建议默认供评审。

| 编号 | 事项 | 状态 | 对本轮的影响 | 建议默认（待用户确认） |
|---|---|---|---|---|
| **P1-R1** | 特性分支基线（仓库无 `develop`） | **待确认** | 决定开发分支 | 沿用既往裁定"**直接在主分支 `main` 开发**"；若改判 `feature/*` 须重新裁定 |
| **P1-R2** | `cancel` 允许的状态集合 | **缺失输入** | 决定取消状态机矩阵与断言 | 建议 `submitted`/`accepted` 可取消；`processing` 起不可学生取消（改为走退回/重开） |
| **P1-R3** | `reject` 允许的状态集合 | **缺失输入** | 决定退回矩阵与断言 | 建议 `submitted`/`accepted`/`processing` 可退回；`pending_confirmation` 起不可退回 |
| **P1-R4** | `reopen` 允许的源状态与目标状态；`rejected`/`cancelled` 是否终态 | **缺失输入** | 决定重开矩阵、`is_terminal` 口径与断言 | 建议源=`rejected`/`cancelled`，目标=`processing`；二者**允许重开**故非终态；`completed` 是否可重开另行定稿 |
| **P1-R5** | `assign` 是否改变状态；被分派对象的身份约束与失败口径 | **缺失输入** | 决定分派矩阵、校验与断言 | 建议**不改状态**（仅设 `assignee_id` 并写事件）；被分派人须为 `service_admin`/`system_admin` 且覆盖工单范围；失败建议 400/404（待定稿） |
| **P1-R6** | 三个动作请求体字段名与必填性（`reason`/`assignee_id`/是否支持清空分派） | **契约缺失** | 决定请求 DTO 与 400 触发点 | 建议 `cancel.reason?`、`reject.reason`（必填）、`assign.assignee_id`（必填；清空另行定稿）、`reopen.reason`（必填） |
| **P1-R7** | 越权/不可见口径（403 vs 404）在 P1 动作间的一致性 | **缺失输入** | 决定断言 | 建议沿用 B5-S1：**不可见资源 → 404**（不泄露存在性）；**已认证但角色不符（学生越权/`knowledge_admin`）→ 403**；须与既有列表/详情/事件口径一致 |
| **P1-R8** | `reason` 长度上限 | **缺失输入** | 决定 400 触发点 | 建议 `cancel.reason ≤ 200`、`reject.reason/reopen.reason ≤ 500` 字符 |
| **P1-R9** | `assign` 事件 `old_status=new_status=当前状态` 的语义是否可接受 | **待确认** | 决定事件表语义与前端时间轴展示 | 建议接受（"状态不变的分派事件"）；或为分派新增事件类型字段（须迁移，本轮不触发） |
| **P1-R10** | 是否新增 `REPAIR_*` 领域细分码 | **待确认** | 决定是否改动 `src/error.rs` | 建议**本轮不新增**（沿用通用码），与 B5-S1 实现一致；一致化另开批次（见 §12 C-P5） |
| **P1-R11** | 是否扩展 `seed_demo` 提供报修 P1 演示数据 | **缺失输入** | 影响真实库验证便利性 | 建议真实库用例**自建 fixture**（不改 `seed_demo`），或后续单独扩展并标注 demo |
| **P1-R12** | 分派是否要求"目标在工单学校范围内"（跨校分派是否允许） | **缺失输入** | 决定分派校验与断言 | 建议**要求覆盖工单学校范围**（拒绝跨校分派），与范围隔离原则一致 |
| **P1-R13** | `reopen` 是否需要保留原退回原因链（多次退回/重开的事件可读性） | **待确认** | 影响前端时间轴与审计 | 建议事件只追加即可（无需额外字段）；前端按时间轴展示 |
| **D03** | 单校/双校数据范围 | `OPEN` | 影响范围隔离测试 | 默认严格隔离；fixture 建议含第二学校以验证跨范围拒绝 |
| **D11** | 实际后勤工单对接 | `BLOCKED` | 本轮不涉及 | 保持 `BLOCKED`；本轮以可运行原型为准 |
| **0005 编号** | 迁移序号与文件名（若后续确需） | 本轮不触发 | 决定命名 | 若需则 `0005_repair_p1_transitions.sql`（须先更新 `database.md` 并评审） |

**缺失输入 / 需新增依赖授权项：**

1. **无需新增依赖**：本轮全部能力由既有依赖（`axum`/`sqlx`/`uuid`/`serde`/`chrono`）承担；预计**零新增 crate**。若实施中发现确需新增，必须**先停下**并标注"需用户授权"。
2. **依赖恢复项（环境）**：真实库验证依赖 Docker daemon 可达（当前**阻塞**）；须待 `campuslife-db` 可用后执行 §9.3/§9.5。
3. **与前序批次无关的未决项**：D01/D02（模型供应商与向量维度）、D05（课表数据来源）、D09（文件存储）等**本轮不涉及**，但其状态影响 B6/B7 的启动（见 §1.4.1）。

---

# 12. 契约拟改点（仅供评审，本轮**不实际改写** `project/docs/`）

> 依据"契约文档允许优先修改以对齐实现，但须显式列出拟改点并提请评审"的规则。以下为**建议改动**，须经评审后另行实施。**本轮不实际改写** `project/docs/`。

## 12.1 本阶段（报修 P1）拟改点

| 编号 | 位置 | 现状 | 拟改点（建议） | 理由 |
|---|---|---|---|---|
| **C-P1** | `api.md` §5.1 / §5 | `cancel` 端点**无请求体示例**（仅有"在允许状态下取消工单"） | 补充 `cancel` 请求体示例（建议 `{ "reason"?: string }`）与允许状态说明 | 使实现与契约一致，前端类型可对齐 |
| **C-P2** | `api.md` §5.1 / §5 | `reject`/`reopen` 仅文字"退回工单并说明原因"，**无请求体示例** | 补充 `reject`/`reopen` 请求体示例（建议 `{ "reason": string }`，必填） | 明确"原因"字段名与必填性 |
| **C-P3** | `api.md` §5.1 / §5 | `assign` 仅文字"分配处理人（初赛可选）"，**无请求体示例** | 补充 `assign` 请求体示例（建议 `{ "assignee_id": uuid }`）与是否改状态说明 | 明确分派契约与语义 |
| **C-P4** | `api.md` §5.3 / `database.md` §5 | "建议初赛状态转换"图含 `rejected`/`cancelled` 分支，但**未定义各动作的源/目标状态与角色** | 明确 P1 动作矩阵（源状态、目标状态、触发者），并注明"`reopen` 使 `rejected`/`cancelled` 可迁出" | 防止状态机实现与图形歧义；`database.md` §5 亦建议同步 |
| **C-P5** | `api.md` §1.4 / `src/error.rs` | 报修场景 `error_code` 使用通用码；B5-S1 的 C-R1 曾讨论 `REPAIR_NOT_FOUND`，**未登记** | 明确"报修 404 用通用 `NOT_FOUND`"或登记 `REPAIR_*` 领域码（二选一并一致化） | 消除示例与登记表不一致 |
| **C-P6** | `api.md` §5.1 | 4 个 P1 端点**无响应示例**（字段名/结构） | 补充统一响应示例（建议复用 `{ id, ticket_no, status }`） | 与 B5-S1 状态类端点响应保持一致 |

> 上述改动**本轮不实施**；实施前须同步前端类型与测试（对齐 `api.md` §13、`development-rules.md` §8）。

## 12.2 关于 `dashboard_summary` 遗留拟改点（`C-D1`–`C-D8`）是否本轮一并回写

> 用户问询：是否需要在本轮一并回写 `dashboard_summary` 遗留的 `C-D1`–`C-D8`（`api.md` §3.3 的 `school_name` 空值语义、`today_schedule` 元素对齐 §4.4、未实现字段占位标注等）。

**结论：本轮不回写，建议单独立项评审。** 理由：

1. **本轮是报修 P1 阶段**，`C-D1`–`C-D8` 属**首页聚合契约**，与报修 P1 **无功能耦合**；一并回写会混入无关改动，违反"只改当前阶段需要的文件"与"最小改动"原则。
2. 本轮**不在代码层触碰 `dashboard`**；若回写其契约而代码不变，会造成"文档先于代码"的时序不一致（`C-D1`–`C-D8` 恰好是"实现已落地、待文档对齐"的项，应由契约维护人在合适批次统一处理）。
3. `C-D8`（`GET /me` 的 `school_name` 既有差异）本身**跨模块**，更需要独立评审。

**建议**：将 `C-D1`–`C-D8` 保留在 `dashboard_summary` 的评审清单中，由契约维护人在"契约对齐批次"统一处理（可与 §12.1 的 `C-P1`–`C-P6` 合并为一次评审）。本轮仅在本文档**交叉引用**，不作实际改写。

---

# 13. 本轮不做项（Out of Scope，汇总）

1. 课程 CRUD / 课表导入（BE19/BE20，`api.md` §4.3/§4.5）。
2. B6 AI Provider / 文档入库（BE09 + BE27–BE34，`api.md` §6）。
3. B7 RAG / Agent（BE35–BE43，`api.md` §7）。
4. 公告 / 通知 / 个人清单（BE44–BE46，`api.md` §8/§9）。
5. B2 其余业务表（BE09/BE10/BE12）。
6. 管理端 dashboard / 统计（`api.md` §10）。
7. 报修附件（`attachment_ids`）落库（沿用 B5-S1 决定）。
8. 前端学生/管理端页面与 Mock（前端负责）。
9. 通知/消息推送。
10. 新迁移、`0001`–`0004` 改写、`project/docs/` 实际改写、前端/`Dockerfile`/compose 改动。
11. 实际后勤系统对接（D11）；任何种子数据写入 migration。
12. 通用 `PATCH status` 接口（保持显式 404）。