# 升学猫 UpCat

> **UpCat · 智慧校园升学就业系统**  
> **版本：v1.4.0**

[![CI](https://github.com/zimingYS/UpCat/actions/workflows/ci.yml/badge.svg)](https://github.com/zimingYS/UpCat/actions/workflows/ci.yml)
[![CD](https://github.com/zimingYS/UpCat/actions/workflows/cd.yml/badge.svg)](https://github.com/zimingYS/UpCat/actions/workflows/cd.yml)

**升学猫（UpCat）** 是一套面向大学生、就业指导教师和平台管理员的智慧校园升学就业系统。项目围绕学生从自我认知到升学就业决策的完整过程，构建集信息服务、智能咨询、职业规划、简历管理与就业数据分析于一体的综合平台。

系统以「**了解自身 → 确定方向 → 制定计划 → 求职与升学 → 确认去向**」为核心业务主线，融合 AI 多智能体、知识库检索、实时交互与数据可视化等技术，提供从信息获取到决策辅助的一站式服务。

**核心能力：**

- **AI 多智能体协作：** 基于 LangGraph 实现意图路由、智能体协作与工具调用。
- **知识库增强检索：** 基于 PostgreSQL + pgvector 构建 RAG 检索体系，支持知识召回与来源引用。
- **执行过程可视化：** 展示 LangGraph 执行轨迹，增强 AI 任务处理过程的可观察性。
- **实时智能对话：** 支持 SSE 流式响应与多轮对话交互。
- **智能简历分析：** 支持简历解析、信息提取与结构化处理。
- **双向人岗匹配：** 从学生能力与岗位需求两个维度提供匹配分析。
- **实时消息通知：** 通过 WebSocket 实现实时通知与状态推送。
- **数据分析看板：** 基于 ECharts 展示升学就业相关统计信息。

---

## 项目概览

| 项目 | 信息 |
|---|---|
| 中文名称 | 升学猫 |
| 英文名称 | **UpCat** |
| 完整名称 | 升学猫 UpCat · 智慧校园升学就业系统 |
| 当前版本 | `v1.4.0` |
| GitHub 仓库 | [zimingYS/UpCat](https://github.com/zimingYS/UpCat) |
| 项目类型 | 全栈智慧校园应用 |
| 核心架构 | Vue 3 + Rust + Python + PostgreSQL + Redis |

### 技术架构

项目采用前后端分离与 AI 服务独立部署的架构，将业务处理、智能任务执行和数据存储进行职责隔离。

| 层级 | 核心技术 | 主要职责 |
|---|---|---|
| 前端应用 | Vue 3.5、TypeScript 6、Vite 8 | 页面交互、业务展示与状态管理 |
| UI 与可视化 | Element Plus、UnoCSS、ECharts 6、AntV G6 5 | 组件布局、数据看板与执行轨迹展示 |
| 前端状态管理 | Pinia | 全局状态与业务状态管理 |
| 业务后端 | Rust 2024、Axum 0.8、Tokio | 核心业务逻辑、API、权限与实时通信 |
| 数据访问 | SQLx 0.9、PostgreSQL | 数据持久化与数据库访问 |
| 身份安全 | Argon2id | 密码哈希与身份认证安全 |
| AI 服务 | Python 3.11、FastAPI、LangGraph | AI 工作流、智能体编排与工具调用 |
| AI 数据校验 | Pydantic | 请求、响应及事件数据校验 |
| 向量检索 | pgvector、HNSW、bge-m3 | 知识向量存储与相似度检索 |
| 缓存与消息 | Redis 7 | 缓存及相关运行时数据管理 |
| 实时通信 | SSE、WebSocket | 流式对话与实时消息推送 |
| 容器交付 | Docker、Docker Compose | 服务容器化与多环境编排 |
| CI/CD | GitHub Actions、GHCR | 自动化检查、镜像构建与发布 |

**服务职责边界：**

- **Vue 前端：** 负责用户交互、业务页面展示和数据可视化。
- **Rust 业务后端：** 负责核心业务规则、身份权限、数据库读写及 API 服务。
- **Python AI 服务：** 负责智能体编排、知识检索与 AI 任务执行，通过事件流向业务后端提供处理结果，不直接写入业务数据表。
- **PostgreSQL / pgvector：** 负责关系型业务数据与知识向量的统一存储。
- **Redis：** 提供缓存及相关运行时数据支持。

---

## 项目命名与兼容性

项目仓库原名为 `zimingYS/AAA`，已于 **2026-11-14** 正式更名为 `zimingYS/UpCat`。

目前，品牌可见层的命名已统一为 UpCat：

| 范围 | 当前命名 |
|---|---|
| 容器 | `upcat-*` |
| 镜像 | `upcat-*:1.4.0` |
| GHCR 镜像仓库 | `ghcr.io/zimingys/upcat-*` |
| Docker Compose 网络 | `upcat` |
| OpenAPI / 运行时版本号 | `1.4.0` |

**数据兼容标识暂不改名。**

数据库名、数据卷名及历史迁移标识等仍保留原有名称。这些标识涉及已有数据的定位与兼容，直接修改可能导致既有数据无法被当前服务正确识别。

相关命名规则、兼容原因与操作注意事项见 [`project/deploy/README.md`](project/deploy/README.md) 中的「命名与兼容」章节。

---

## 目录结构

```text
UpCat/
├── .github/
│   └── workflows/             # GitHub Actions CI/CD 工作流
│
├── project/                   # 完整工程源码
│   ├── frontend/              # Vue 3 前端应用
│   ├── backend/               # Rust 业务后端
│   │   ├── migrations/        # 数据库迁移
│   │   ├── database/          # 数据库沙箱
│   │   └── tests/             # 后端测试
│   ├── ai-service/            # Python AI 服务
│   ├── deploy/                # 容器化部署与运行配置
│   │   ├── Dockerfile.*
│   │   ├── compose*.yaml
│   │   └── scripts/
│   └── docs/                  # 架构设计、接口契约与技术文档
│
├── readme/                    # 项目交付与使用文档
│   ├── README.md              # 文档总入口
│   ├── install.sh             # 一键安装脚本
│   ├── 部署运行步骤说明.md
│   ├── 数据集与开源组件说明.md
│   └── CONTRIBUTING.md        # 贡献与质量门禁说明
│
├── ppt/                       # 项目介绍 PPT
│
├── codedao_proof/             # 码道 AI Coding 开发过程证据
│
└── README.md                  # 项目主页
```

### 文档入口

为便于快速了解项目，建议按照以下顺序阅读：

| 文档 | 内容 |
|---|---|
| [`readme/README.md`](readme/README.md) | 项目文档总入口与阅读指引 |
| [`project/docs/项目介绍.md`](project/docs/项目介绍.md) | 产品定位、系统能力与功能落地状态 |
| [`project/docs/contract/00-契约文档总索引.md`](project/docs/contract/00-契约文档总索引.md) | API 接口契约与相关规范 |
| [`readme/部署运行步骤说明.md`](readme/部署运行步骤说明.md) | 环境依赖、部署流程与问题排查 |
| [`readme/CONTRIBUTING.md`](readme/CONTRIBUTING.md) | 开发规范、质量门禁与发布流程 |
| [`project/deploy/README.md`](project/deploy/README.md) | 容器部署、服务配置与命名兼容说明 |

---

## 快速开始

项目提供一键安装脚本，支持交互式选择 Docker 部署或原生开发模式。

### 1. 环境准备

- Git
- Docker Desktop / Docker Engine（Docker 部署模式）
- Bash 环境（Linux、macOS 或 Windows WSL / Git Bash）
- 对应语言运行环境（原生开发模式）

具体版本要求与依赖安装方式见 [`readme/部署运行步骤说明.md`](readme/部署运行步骤说明.md)。

### 2. 一键安装

在仓库根目录执行：

```bash
# 交互式安装（推荐）
# 1. Docker 模式
# 2. 原生开发模式
bash readme/install.sh

# 无交互 Docker 部署
bash readme/install.sh --docker --no-prompt
```

### 3. 手动启动全栈服务

如需直接使用 Docker Compose 启动全栈服务：

```bash
cd project/deploy
docker compose -f compose.yaml up -d --build
```

> **注意：** 必须在 `project/deploy` 目录下执行上述命令。项目使用了 Compose `include` 配置，相关 `build` 路径与配置引用依赖当前工作目录，不能随意从仓库根目录执行。

### 4. 服务访问地址

默认本地访问入口如下：

| 服务 | 地址 | 说明 |
|---|---|---|
| 前端应用 | [http://localhost](http://localhost) | Docker 部署时使用生产容器端口 `80` |
| 前端开发服务 | [http://localhost:5173](http://localhost:5173) | 原生开发模式 |
| 后端 API | [http://localhost:8080/api/v1](http://localhost:8080/api/v1) | Rust 业务 API |
| PostgreSQL | `localhost:15432` | 全栈 Compose 编排 |
| PostgreSQL | `localhost:5432` | 仅数据库沙箱模式 |

### 5. 演示账号

| 用户角色 | 账号 | 密码 |
|---|---|---|
| 学生 | `student` | `abc123456` |
| 教师 | `teacher` | `abc123456` |
| 管理员 | `admin` | `abc123456` |

> 演示账号登录需要通过图形验证码。上述账号仅用于本地演示与测试，请勿在生产环境中使用默认口令。

更多环境配置、手动启动命令和常见问题处理，见 [`readme/部署运行步骤说明.md`](readme/部署运行步骤说明.md)。

---

## 质量门禁与自动化发布

项目使用 GitHub Actions 构建自动化质量检查与持续交付流程。

### CI：持续集成

向 `main` 分支推送代码时，自动触发 CI 工作流。

| 检查模块 | 质量检查 |
|---|---|
| 前端 | ESLint、oxlint、TypeScript 类型检查、生产构建 |
| Rust 后端 | `cargo fmt`、Clippy、自动化测试 |
| Python AI 服务 | unittest 单元测试 |
| API 契约 | 接口契约一致性检查 |
| Docker Compose | 多层 Compose 配置校验 |
| 总体门禁 | `CI 通过` 汇总检查 |

其中，`CI 通过` 是统一的必需检查项（Required Check），用于汇总各模块检查结果，作为代码合并与持续集成的质量门槛。

### CD：持续交付

推送符合 `v*` 规则的 Git Tag 时，自动触发 CD 工作流。

发布流程主要包括：

1. 构建 Rust 后端、Python AI 服务和 Vue 前端镜像。
2. 将构建产物推送至 GitHub Container Registry（GHCR）。
3. 根据发布配置，可选择触发自动部署。

镜像命名规则：

```text
ghcr.io/zimingys/upcat-backend:1.4.0
ghcr.io/zimingys/upcat-ai:1.4.0
ghcr.io/zimingys/upcat-frontend:1.4.0
```

### 本地复现质量检查

以下命令用于在本地复现主要 CI 检查。建议在对应模块目录下执行。

**前端：**

```bash
cd project/frontend

npx eslint . --max-warnings=0
npm run type-check
npm run build-only
```

**Rust 后端：**

```bash
cd project/backend

cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

**Python AI 服务：**

```bash
cd project/ai-service

python -m unittest discover -s tests -v
```

> **注意：** 本地质量检查应保持只读。不要使用 `npm run lint` 代替上述 ESLint 检查，该脚本包含 `--fix`，可能自动修改源代码。

详细质量门禁、分支协作和发版规范见 [`readme/CONTRIBUTING.md`](readme/CONTRIBUTING.md)，具体工作流配置见 [`.github/workflows/`](.github/workflows/)。

---

## 项目说明

本仓库是升学猫 UpCat 的比赛作品交付仓库，包含完整工程源码、技术文档、部署配置及开发过程材料。

项目文档中的功能描述与「落地状态」以实际代码实现和测试记录为准。对于尚未完成、未验证或受运行环境限制的功能，应以对应文档和测试结果为依据，不将设计方案等同于已交付能力。

以下目录为项目开发过程与比赛材料的重要组成部分：

- `.codeartsdoer/specs/`：码道 AI Coding 项目规范与开发过程文件。
- `codedao_proof/`：码道使用记录、开发证据及比赛佐证材料。

**请勿擅自改写或删除上述开发过程证据。**

---

## 许可证

Copyright 2026 UpCat Contributors

本项目的原创代码采用 [Apache License 2.0](./LICENSE) 许可。第三方组件、字体和素材仍适用各自的许可证，相关说明见[数据集与开源组件说明](./readme/数据集与开源组件说明.md)。

---

<p align="center">
  <strong>UpCat · 让升学与就业规划更清晰</strong>
</p>
