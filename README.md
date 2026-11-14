# 升学猫 UpCat

> **UpCat** · 智慧校园升学就业系统｜版本 **v1.4.0**
> Vue 3 + Rust (Axum/Tokio/SQLx) + Python (FastAPI/LangGraph) + PostgreSQL/pgvector + Redis

[![CI](https://github.com/zimingYS/UpCat/actions/workflows/ci.yml/badge.svg)](https://github.com/zimingYS/UpCat/actions/workflows/ci.yml)
[![CD](https://github.com/zimingYS/UpCat/actions/workflows/cd.yml/badge.svg)](https://github.com/zimingYS/UpCat/actions/workflows/cd.yml)

面向大学生、就业指导教师与平台管理员的全栈项目，围绕「了解自身 → 确定方向 → 制定计划 → 求职与升学 → 确认去向」展开：AI 多智能体意图路由与工具调用、pgvector RAG 向量检索与来源引用、LangGraph 执行轨迹可视化、SSE 流式对话、AI 简历解析、双向人岗匹配、WebSocket 实时通知与 ECharts 数据看板。

## 项目命名

| 项 | 值 |
|---|---|
| 正式英文名 | **UpCat** |
| 中文名 | 升学猫 |
| 完整产品名 | 升学猫 UpCat · 智慧校园升学就业系统 |
| 仓库 | `zimingYS/UpCat`（原 `zimingYS/AAA`，已于 2026-11-14 更名） |
| 当前版本 | v1.4.0 |

品牌可见层（容器 `upcat-*`、镜像 `upcat-*:1.4.0`、GHCR 包 `ghcr.io/zimingys/upcat-*`、Compose 网络 `upcat`、OpenAPI/运行时版本号）已统一为 UpCat。数据库名、卷名、历史迁移等**数据兼容标识仍保留旧名**，改动会导致既有数据不可见，详见 [`project/deploy/README.md`](project/deploy/README.md) 的「命名与兼容」章节。

## 技术栈

| 层 | 技术 |
|---|---|
| 前端 | Vue 3.5 · TypeScript 6 · Vite 8 · Element Plus · UnoCSS · Pinia · ECharts 6 · AntV G6 5 |
| 业务后端 | Rust 2024 · Axum 0.8 · Tokio · SQLx 0.9 · Argon2id · WebSocket / SSE |
| AI 服务 | Python 3.11 · FastAPI · LangGraph · httpx · Pydantic（只产事件流，不写业务表） |
| 数据 | PostgreSQL 16 + pgvector（HNSW / 1024 维 bge-m3）、Redis 7、命名卷持久化 |
| 交付 | Docker 多阶段构建 · Compose 三层覆盖 · GitHub Actions CI/CD · GHCR |

## 目录结构

```
project/          完整工程源码
  frontend/       Vue 3 前端
  backend/        Rust 业务后端（含 migrations/、database/ 沙箱、tests/）
  ai-service/     Python AI 服务
  deploy/         容器化交付（Dockerfile.* / compose*.yaml / scripts/）
  docs/           契约、架构图、CI-CD 与依赖治理、重构设计
readme/           作品说明四件套：文档入口 / 一键安装 / 部署步骤 / 数据集与开源组件 / 码道总结
ppt/              作品介绍 PPT（slidep 工具链）
codedao_proof/    码道使用证据（比赛材料）
```

文档入口与必读顺序见 [`readme/README.md`](readme/README.md)，产品定位与落地状态见 [`project/docs/项目介绍.md`](project/docs/项目介绍.md)，接口契约见 [`project/docs/contract/00-契约文档总索引.md`](project/docs/contract/00-契约文档总索引.md)。

## 快速开始

```bash
# 交互菜单（推荐）：1) Docker 模式  2) 原生开发模式
bash readme/install.sh

# 或无人值守 Docker 模式
bash readme/install.sh --docker --no-prompt
```

手动启全栈（**必须在 `project/deploy` 下执行**，Compose `include`/build 相对路径按 CWD 解析）：

```bash
cd project/deploy
docker compose -f compose.yaml up -d --build
```

| 入口 | 地址 |
|---|---|
| 前端 | http://localhost （生产容器 80；原生开发 http://localhost:5173） |
| 后端 API | http://localhost:8080/api/v1 |
| 数据库 | localhost:15432（全栈编排）/ localhost:5432（仅数据库沙箱） |

演示账号：`student` / `teacher` / `admin`，口令均为 `abc123456`（登录需图形验证码）。详细环境依赖、手动命令与排障见 [`readme/部署运行步骤说明.md`](readme/部署运行步骤说明.md)。

## 质量门禁与发版

`main` 分支每次推送触发 CI：前端 ESLint/oxlint/type-check/build、后端 fmt/clippy/test、AI 服务 unittest、API 契约守门、Compose 三层配置校验，最终由 `CI 通过` 汇总为唯一 required check。打 `v*` tag 触发 CD，构建并推送 `upcat-{backend,ai,frontend}` 三镜像到 GHCR，可勾选自动部署。门禁与发版说明见 [`readme/CONTRIBUTING.md`](readme/CONTRIBUTING.md) 与 [`.github/workflows/`](.github/workflows/)。

本地复现门禁（只读，不用 `npm run lint`，它带 `--fix`）：

```bash
cd project/frontend && npx eslint . --max-warnings=0 && npm run type-check && npm run build-only
cd project/backend  && cargo fmt --all -- --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked
cd project/ai-service && python -m unittest discover -s tests -v
```

## 说明

本仓库为比赛作品交付库，文档中的「落地状态」以代码与测试记录为准；`.codeartsdoer/specs/` 与 `codedao_proof/` 为开发过程证据，请勿改写。
