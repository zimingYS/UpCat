# 升学猫 UpCat 项目文档入口

[![CI](https://github.com/zimingYS/UpCat/actions/workflows/ci.yml/badge.svg)](https://github.com/zimingYS/UpCat/actions/workflows/ci.yml)
[![CD](https://github.com/zimingYS/UpCat/actions/workflows/cd.yml/badge.svg)](https://github.com/zimingYS/UpCat/actions/workflows/cd.yml)

> 升学猫 UpCat · 智慧校园升学就业系统｜Vue 3 + Rust（Axum/Tokio）+ Python/FastAPI + PostgreSQL + pgvector + Redis
>
> 正式项目名 **UpCat**（中文「升学猫」）｜仓库 [`zimingYS/UpCat`](https://github.com/zimingYS/UpCat)（原 `zimingYS/AAA`）｜版本 **v1.4.0**｜仓库首页说明见根目录 [`README.md`](../README.md)

本仓库文档用于统一产品范围、技术架构、API 契约、开发规范、任务分工、测试与比赛交付。**文档是开发约定，不代表其中所有功能已经实现。** 实际完成状态以代码、测试记录与 `project/docs/项目介绍.md` 的"落地状态（2026-11 核对）"为准。

## 1. 必读顺序

所有成员和编程 Agent 开始任务前，按以下顺序阅读：

1. [`AGENTS.md`](./AGENTS.md)：Agent 执行任务时必须遵守的项目指令。
2. [`../project/docs/项目介绍.md`](../project/docs/项目介绍.md)：产品定位、功能亮点与 2026-11 落地状态核对（权威事实来源）。
3. [`../project/docs/contract/00-契约文档总索引.md`](../project/docs/contract/00-契约文档总索引.md)：权威契约导航（含 [`openapi.yaml`](../project/docs/contract/openapi.yaml)、通用约定、事件、状态机、枚举字典）。
4. [`CONTRIBUTING.md`](./CONTRIBUTING.md)：协作流程、代码规范、完成定义与 CI 门禁。

## 2. 文档目录

| 文件 / 目录 | 用途 | 主要维护人 |
|---|---|---|
| `readme/AGENTS.md` | 编程 Agent 项目级指令 | 项目负责人 |
| `readme/CONTRIBUTING.md` | 团队协作与贡献指南 | 项目负责人 |
| `readme/install.sh` | 一键安装脚本（bash：Docker / 原生双模式，见 §4） | 项目负责人 |
| `readme/install.ps1` | 一键安装脚本（PowerShell：与 install.sh 功能对等，见 §4） | 项目负责人 |
| `readme/install.bat` | 一键安装脚本（批处理入口：Docker 一键安装，原生模式转交 install.ps1） | 项目负责人 |
| `readme/部署运行步骤说明.md` | 部署运行步骤与排障指引（比赛要求项） | 项目负责人 |
| `readme/数据集与开源组件说明.md` | 数据集与开源组件说明（比赛要求项） | 项目负责人 |
| `readme/码道应用总结.md` | 码道在项目开发中的应用总结（比赛要求项） | 文档负责人 |
| `project/docs/项目介绍.md` | 产品定位、功能亮点、技术栈与落地状态核对 | 项目负责人 |
| [`project/docs/架构与功能图.md`](../project/docs/架构与功能图.md) | 图集索引：系统架构图 + 三端功能结构图 + 项目目录图（三张 SVG 成品与 Mermaid 可编辑源） | 项目负责人 |
| `project/docs/contract/` | **权威接口契约**（总索引 / 通用约定 / 事件 / 状态机 / 枚举 / openapi.yaml / 路由核对脚本） | 项目负责人 |
| [`project/docs/testing/`](../project/docs/testing/README.md) | 测试报告、接口集合与执行截图（入口为该目录 README，含阅读顺序与缺陷汇总） | 测试负责人 |
| `codedao_proof/` | 码道开发过程证据（比赛材料，勿动） | 文档负责人 |
| `.codeartsdoer/specs/` | AI 开发过程规格证据（比赛材料，勿动） | 全体成员 |

## 3. 文档冲突时的处理顺序

- 产品范围与落地状态冲突：以 `project/docs/项目介绍.md` 的"落地状态（2026-11 核对）"为准。
- API 字段、路径或状态冲突：以 `project/docs/contract/`（通用约定 + `openapi.yaml`）为准；代码实现不一致时必须发起契约变更，不可私自偏离。
- 代码风格和协作冲突：以 [`CONTRIBUTING.md`](./CONTRIBUTING.md) 为准。
- 新的技术决定：通过 Issue / PR 提出并由项目负责人确认，确认后同步修改受影响文档。

任何文档变更都应通过 Git 提交和 PR 审核。不得只在聊天中改变约定而不更新仓库文档。

## 4. 一键安装与部署（比赛复现入口）

Windows（PowerShell / 双击）：

```powershell
powershell -ExecutionPolicy Bypass -File readme\install.ps1              # 交互菜单：1) Docker 模式（推荐） 2) 原生开发模式 0) 退出
powershell -ExecutionPolicy Bypass -File readme\install.ps1 --docker     # Docker 模式：检测三要素 -> 一键构建并首次运行 -> 打开前端
powershell -ExecutionPolicy Bypass -File readme\install.ps1 --native     # 原生开发模式：检测工具链 -> 安装 -> 首次构建 -> 首次运行
powershell -ExecutionPolicy Bypass -File readme\install.ps1 --no-prompt  # 无人值守：所有确认自动「是」，默认 Docker 模式
powershell -ExecutionPolicy Bypass -File readme\install.ps1 --install    # 兼容旧用法：等同 --native 且安装确认自动「是」
powershell -ExecutionPolicy Bypass -File readme\install.ps1 --help       # 用法说明
```

- 双击 `readme\install.bat` 即 Docker 模式一键安装（批处理入口，原生模式自动转交 install.ps1）。

Linux / macOS / git-bash：

```bash
bash readme/install.sh              # 交互菜单：1) Docker 模式（推荐） 2) 原生开发模式 0) 退出
bash readme/install.sh --docker     # Docker 模式：检测三要素 -> 一键构建并首次运行 -> 打开前端
bash readme/install.sh --native     # 原生开发模式：检测工具链 -> 安装 -> 首次构建 -> 首次运行
bash readme/install.sh --no-prompt  # 无人值守：所有确认自动「是」，默认 Docker 模式
bash readme/install.sh --install    # 兼容旧用法：等同 --native 且安装确认自动「是」
bash readme/install.sh --help       # 用法说明
```

- Docker 模式（推荐）：起数据库 → 构建镜像 → 起全栈（迁移与演示数据随后端启动自动执行）→ 等待健康 → 自动打开 `http://localhost`。
- 原生开发模式：数据库构建并同步数据 → 后端 `cargo build` → 前端 `npm ci + build` → 首次运行（起库 → 后端 → 前端 dev，日志落 `.run/logs/`）→ 打开 `http://localhost:5173`。
- 演示账号：`student` / `teacher` / `admin`，口令均为 `abc123456`，登录需图形验证码。
- 环境依赖明细与分步手动命令见 [`部署运行步骤说明.md`](./部署运行步骤说明.md)；数据集与开源组件见 [`数据集与开源组件说明.md`](./数据集与开源组件说明.md)。

## 5. 比赛提交结构（四件套 + 部署）

| 目录 | 内容 |
|---|---|
| `ppt/` | 作品整体介绍（`ppt/升学猫作品介绍/`，slidev 工具目录） |
| `project/` | 完整工程源码：`frontend`（Vue 3）、`backend`（Rust/Axum）、`ai-service`（Python/FastAPI + LangGraph）、`deploy`（容器化交付）、`docs`（契约与设计文档） |
| `codedao_proof/` | 码道开发证据：IDE 插件记录、AI 交互对话与 Prompt 截图、代码生成/重构/排错记录、控制台使用数据 |
| `readme/` | 作品说明文档：环境依赖与一键安装脚本、部署运行步骤、数据集与开源组件说明、码道应用总结 |

## 6. 项目当前边界（2026-11，与项目介绍.md 落地状态一致）

已落地：学生/教师/管理员三端角色路由、院校专业库、RAG 知识库（向量 + 关键词 RRF 融合）、资讯文章、简历审核、分析报告（`rule` / `llm` 双引擎）、智能体运行监控、AI 对话（SSE + LangGraph 注册表式意图路由）、AI 动作卡片（`/ai/confirm` 真实创建投递）、AI 反馈落库、PDF/Word 结构化解析、学生端简历 CRUD 与投递/面试/Offer 全链路、Redis 热点缓存、WebSocket 实时通知、师生咨询、ECharts 数据看板。

未落地（如实标注，不以演示数据冒充）：LLM 驱动的多智能体协作（当前为注册表式确定性意图路由 + 单链路工具编排，无 supervisor / handoff / 并行子 Agent）、接口契约覆盖（守门仍为信息型）；差距清单见 `project/docs/项目介绍.md`「落地状态」。

数据纪律：演示数据由种子机制装载（幂等、明确标识）；不得暗示已接入学校真实教务或就业系统。外部依赖（模型 API、学校接口、正式身份认证）必须在取得可用凭证或授权后才能声称已接入。

## 7. 开发前快速检查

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

## 8. 版本信息

- 文档基线：2026-11-14（v1.4.0 正式命名收尾）
- 产品：升学猫 **UpCat**（智慧校园升学就业系统），版本 `v1.4.0`，仓库 `zimingYS/UpCat`
- 命名口径：容器 / 镜像 / 网络 / GHCR 包统一 `upcat-*`；数据库名、命名卷与历史迁移保留旧 `campuslife*` 技术标识，详见 [`../project/deploy/README.md`](../project/deploy/README.md)「命名与兼容」
- 技术选型：Rust 2024（Axum 0.8 / Tokio / SQLx）、PostgreSQL/pgvector、Redis、Vue 3.5、TypeScript、Vite 8、Python 3.11（FastAPI + LangGraph）
