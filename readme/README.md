# CampusLife 项目文档入口

> 一站式 AI 智慧校园服务平台｜Rust + Axum + Vue 3 + TypeScript + PostgreSQL + pgvector

本仓库文档用于统一产品范围、技术架构、API 契约、开发规范、任务分工、测试与比赛交付。**文档是开发约定，不代表其中所有功能已经实现。** 实际完成状态以代码、测试记录和任务看板为准。

## 1. 必读顺序

所有成员和编程 Agent 开始任务前，按以下顺序阅读：

1. [`AGENTS.md`](./AGENTS.md)：Agent 执行任务时必须遵守的项目指令。
2. [`../project/docs/设计方案.md`](../project/docs/设计方案.md)：产品定位、功能范围和总体设计。
3. [`../project/docs/development-rules.md`](../project/docs/development-rules.md)：团队代码与协作规范。
4. [`../project/docs/api.md`](../project/docs/api.md)：前后端接口契约。
5. [`../project/docs/task-board.md`](../project/docs/task-board.md)：当前开发任务、负责人、依赖和验收标准。

## 2. 文档目录

| 文件 | 用途 | 主要维护人 |
|---|---|---|
| `AGENTS.md` | 编程 Agent 项目级指令 | 项目负责人 |
| `project/docs/设计方案.md` | 产品需求与总体设计 | 项目负责人 |
| `project/docs/api.md` | API 请求、响应、权限与错误契约 | 项目负责人，前端/测试评审 |
| `project/docs/task-board.md` | 任务分解、开发路线与进度 | 项目负责人 |
| `project/docs/development-rules.md` | Rust、Vue、数据库、Git 和代码质量规范 | 项目负责人 |
| `project/docs/architecture.md` | 系统分层、依赖方向和核心数据流 | 项目负责人/后端 |
| `project/docs/database.md` | 数据实体、关系、约束和迁移约定 | 后端负责人 |
| `project/docs/deployment.md` | 本地开发、环境变量、构建与部署 | 后端负责人，前端协作 |
| `project/docs/testing.md` | 测试策略、用例和质量门槛 | 测试员，开发者协作 |
| `project/docs/demo-script.md` | 演示流程、测试账号准备和答辩提示 | PPT/文档/汇报负责人 |
| `project/docs/codearts-evidence.md` | 华为云码道开发证据留存规范 | 全体成员，文档负责人汇总 |
| `project/docs/open-decisions.md` | 待确认的技术与业务决策 | 项目负责人组织确认 |

## 3. 文档冲突时的处理顺序

- 产品范围冲突：以最新批准的《设计方案》为准。
- API 字段、路径或状态冲突：以最新批准的 `api.md` 为准，但代码实现不一致时必须发起变更，不可私自偏离。
- 代码风格和协作冲突：以 `development-rules.md` 为准。
- 具体工作范围、负责人和优先级：以任务看板为准。
- 新的技术决定：记录在 `open-decisions.md`，确认后同步修改受影响文档。

任何文档变更都应通过 Git 提交和 PR 审核。不得只在聊天中改变约定而不更新仓库文档。

## 4. 项目当前边界

- 学生服务端：校园首页、AI 助手、课表、报修、规章与办事、公告、个人中心。
- 管理端：文档/知识库管理、报修工单管理、课程与公告管理、Agent 配置和评估（按初赛时间分阶段实现）。
- AI：RAG 问答、可控工具调用、来源校验、无依据拒答。
- 数据：演示数据必须明确标识；不得暗示已接入学校真实教务或后勤系统。
- 外部依赖：模型 API、正式校规文件、学校接口和正式身份认证都必须在取得可用凭证或授权后才能声称已接入。

## 5. 开发前快速检查

在仓库根目录运行对应命令：

```powershell
# Rust 后端
cd project/backend
cargo fmt --all --check
cargo check --locked
cargo test --locked

# Vue 前端
cd project/frontend
npm ci
npm run build
```

如果项目尚未配置某个脚本（例如 `type-check` 或 `lint`），先在 `package.json` 中真实配置后再将其加入 CI；不要把未运行的命令写成通过。

## 6. 版本信息

- 文档基线：2026-10-30
- 产品：CampusLife
- 初赛计划截止：2026-11-11（以赛事平台最终通知为准）
- 技术选型：Rust 2024、Axum、Tokio、SQLx、PostgreSQL/pgvector、Vue 3、TypeScript、Vite
