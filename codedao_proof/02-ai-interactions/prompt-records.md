# 码道任务指令（Prompt）原文摘录

> 本文件从 `.codeartsdoer/specs/`（已原样复制到 `../03-dev-process/specs/`）的 9 份 `spec.md` 头部提取**真实的任务指令元数据**。
> 每条记录对应一次"人向码道下达特性开发任务"的交互输入；产出物（spec.md / design.md / tasks.md 三件套）在同名目录下可查。
> 摘录原则：只摘原文，不改写；原文过长处以「……」标注。

---

## 指令 01：后端基础框架（backend_foundation）

- **特性标识：** `backend_foundation`
- **任务编号：** B1（BE01–BE05）及其前置的 B0 事实性修正
- **契约基线：** `project/docs/api.md`、`architecture.md`、`database.md`、`development-rules.md`、`task-board.md`、`open-decisions.md`、`testing.md`、`deployment.md`
- **本轮结论（指令原文）：** "先交付'可运行、可编译、可测试'的基础框架与 P0 健康检查 API；业务 API 一律延后"
- **交付物：** `spec.md`（38KB）+ `tasks.md`（33KB），落地 20 项测试通过的底座

## 指令 02：认证与权限（auth_and_permission）

- **特性标识：** `auth_and_permission`
- **任务编号：** B3（BE13–BE16），并将"会话数据模型"作为 B2 机制（BE06/BE07）的最小延伸
- **上一阶段：** `backend_foundation`（已完成 B0 事实修正 + B1 + BE06/BE07 机制 + `0001_core_entities.sql`，20 项测试通过）
- **本轮结论（指令原文，V1.1）：** "在既有'认证与授权安全底座'之上，**解锁此前两大阻塞并落地可运行沙箱**：①**新增 `argon2` crate 实现 Argon2 密码哈希**；②**建立本地 Docker Compose 沙箱（PostgreSQL + pgvector……"
- **交付物：** `spec.md`（70KB）+ `design.md`（52KB）+ `tasks.md`（27KB）

## 指令 03：课表查询第一批（schedule_query）

- **特性标识：** `schedule_query`
- **任务编号：** B4-S1（BE08 + BE17 + BE18）
- **契约基线（指令原文，节选）：** "`project/docs/api.md`（§4 课程与日程：4.1/4.2/4.3/4.4）、`project/docs/database.md`（§2 核心实体、§3 主要关系、§4 课表数据约束……）、`project/docs/architecture.md`（§4 后端依赖方向、§5.3 课表查询 Agent、§7 架构约束）、`project/docs/development-rules.md`（§2.1 Rust 后端分层、§3 文件与函数规模……）、`project/docs/task-board.md`（B2 BE08、B4 BE17/BE18、§2.2 DoD、§8.4 每日集成检查、§9.2 权限测试）、`project/docs/testing.md`（§2 测试层级、§3.2 课表 SCH-01…SCH-08、§6 PR 门槛、§7 发布前验收）……"
- **交付物：** `spec.md`（61KB）+ `design.md`（72KB）+ `tasks.md`（38KB）

## 指令 04：校园报修第一批（repair_ticket）

- **特性标识：** `repair_ticket`
- **任务编号：** B5-S1（BE22 + BE23 + BE24 + BE25 + BE26 之 P0 部分）
- **契约基线（指令原文，节选）：** "`project/docs/api.md`（§1.2 统一成功响应、§1.3 统一错误响应、§1.4 状态码与业务错误码、§1.5 角色与数据权限、§5 校园报修：5.1 清单 / 5.2 创建请求 / 5.3 工单状态 / 5.4 列表筛选 / 5.5 工单创建与 Agent 确认、§13 前后端联调规则、§14 最小 API 交付清单）……"
- **交付物：** `spec.md`（111KB）+ `design.md`（84KB）+ `tasks.md`（58KB）；落地 11 端点 + `0004_repair_entities.sql`

## 指令 05：报修工单 P1 工作流（repair_workflow_p1）

- **特性标识：** `repair_workflow_p1`
- **任务编号：** B5-S2（BE26；衔接已完成 B5-S1 报修第一批 11 端点与 `0004_repair_entities.sql`）
- **交付物：** `spec.md`（81KB）+ `design.md`（83KB）+ `tasks.md`（59KB）

## 指令 06：学生首页聚合（dashboard_summary）

- **特性标识：** `dashboard_summary`
- **任务编号：** B4-S2（BE21；衔接已完成 B4-S1 课表查询与 B5-S1 报修第一批）
- **契约基线（指令原文，节选）：** "`project/docs/api.md`（§1.1 基础规则、§1.2 统一成功响应、§1.3 统一错误响应、§1.4 状态码与业务错误码、§1.5 角色与数据权限、§3.3 首页聚合数据、§4.4 周课表响应、§14 最小 API 交付清单）……"
- **交付物：** `spec.md`（66KB）+ `design.md`（74KB）+ `tasks.md`（55KB）

## 指令 07：基础设施加固（infra_hardening）

- **特性标识：** `infra_hardening`
- **对应阶段：** 初赛冲刺阶段 0 收尾
- **分支约定（指令原文）：** `feature/infra-hardening`
- **本轮结论（指令原文）：** "完成三项互不依赖的基础设施加固——请求追踪标识规范化、演示账号种子初始化、本地编排容器自愈，使演示与联调环境'可复现、可重置、可自恢复'"
- **交付物：** `spec.md`（24KB）+ `design.md`（26KB）+ `tasks.md`（12KB）

## 指令 08：容器化（docker_configuration）

- **特性标识：** `docker_configuration`
- **任务编号：** BE52
- **前序特性（指令原文）：** "`backend_foundation`（已完成，含 B1 + 迁移机制 + 健康检查）、`auth_and_permission`（S1–S13 已实现，含 `project/backend/database/compose.yaml` 数据库沙箱）"
- **本轮结论（指令原文）：** "为后端、前端与全栈编排补齐**容器化能力**（后端镜像、前端镜像、`.dockerignore`、分层 Compose、开发与生产两种……）"
- **环境实况（指令原文，tasks.md）：** "Docker CLI `29.9.2` / Compose `v5.6.1` / Buildx 可用、`pgvector/pgvector:pg16` 已在本机；**Docker Desktop daemon（`dockerDesktopLinuxEngine`）不可达** → `docker build` / `compose up` 实测**阻塞**。"
- **硬约束（指令原文，节选）：** "不改业务代码与路由；不改写既有迁移（`0001`/`0002`）；不改 `project/docs/` 契约；不新增/升级 Rust crate 与 npm 包；密钥只走环境变量/Secret，`.env` 不入镜像；**不伪造构建/运行/测试结论**。"
- **交付物：** `spec.md`（63KB，860 行）+ `design.md`（50KB，634 行）+ `tasks.md`（34KB）

## 指令 09：知识库入库与 AI Provider（knowledge_ingestion）

- **特性标识：** `knowledge_ingestion`
- **任务编号：** B6（BE27–BE34；衔接已完成 B1 基础框架、B3/B3.5 认证与验证码、B4-S1 课表、B4-S2 首页聚合、B5-S1 报修工单、B5-S2 报修 P1、infra_hardening、docker_configuration）
- **契约基线（指令原文，节选）：** "`project/docs/plans/任务看板与开发路线.md`（§3 B6/B7 依赖、§4 B6 任务表、§7 冲刺节奏、§12 风险）、`project/docs/plans/API接口契约.md`（§1 响应约定与分页、§6 规章文档与知识库、§7 仅边界声明）、`project/docs/plans/数据库设计.md`（§3.5 知识库表、§7 文档版本与知识片段、§8 一致性、§9 索引建议、§10 migration 规范）、`project/docs/plans/AI与Agent详细设计.md`（§2 文档处理与检索链路、§7.3–7.5 模型异常与安全）……"
- **本轮结论（指令原文，节选）：** "落地 B6 全量（BE27–BE34）……**不实现 B7 的检索接口、`/assistant/chat`、引用校验、Agent 与对话持久化**"
- **交付物：** `spec.md`（85KB）+ `design.md`（83KB）+ `tasks.md`（46KB）

---

## 指令结构的共同特征（供答辩讲解）

9 条指令均包含以下要素，这是 SDD 流程可复现的关键：

| 要素 | 作用 | 示例 |
|---|---|---|
| 特性标识 | 规格目录命名与追溯键 | `docker_configuration` |
| 任务编号 | 与任务看板的路线对应 | B6 / BE27–BE34 |
| 契约基线 | 锁定"哪些文档是唯一基准、哪些章节相关" | `project/docs/api.md`（§1.2、§5……） |
| 上一阶段结论 | 声明前置依赖已完成的边界 | "B5-S1 报修第一批 11 端点已完成" |
| 本轮结论/范围 | 明确做什么、**不做什么** | "不实现 B7 的检索接口……" |
| 硬约束 | 禁止项清单（安全/契约/真实性红线） | "不伪造构建/运行/测试结论" |
