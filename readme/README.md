# 校智通 CampusLife · 作品说明文档

> 一站式 AI 智慧校园服务平台｜Rust（Axum/Tokio）+ Vue 3 + PostgreSQL/pgvector
>
> 本目录是比赛提交的「作品说明文档」，按要求分四部分组织；工程源码在 `../project/`，
> 作品介绍 PPT 在 `../ppt/`，码道使用证据在 `../codedao_proof/`。

## 文档导航（对应四项要求）

| # | 要求 | 文档 / 脚本 | 内容 |
|---|---|---|---|
| ① | 环境依赖说明与一键安装脚本 | [01-环境依赖与一键安装.md](01-环境依赖与一键安装.md)、[requirements.txt](requirements.txt)、[install.ps1](install.ps1) / [install.sh](install.sh) | 工具链版本要求、一键检查与安装 |
| ② | 部署运行步骤说明 | [02-部署运行步骤.md](02-部署运行步骤.md) | **Docker 构建流程（唯一推荐）+ 日常使用流程**、原生开发/生产覆盖层备选、验收清单 |
| ③ | 额外使用的数据集、开源组件说明 | [03-数据集与开源组件.md](03-数据集与开源组件.md) | 演示数据资产、开源组件清单与许可、模型服务说明 |
| ④ | 码道在项目开发中的应用总结 | [04-码道应用总结.md](04-码道应用总结.md) | 华为云码道规格驱动开发实践、成效与证据索引 |

## 30 秒复现（Docker 路径，唯一推荐构建方式）

```powershell
# Windows（仓库根执行）
pwsh readme/install.ps1                 # ① 检查/安装依赖
pwsh project/scripts/sync.ps1           # ② 起数据库 -> 构建镜像 -> 显式迁移 -> 起全栈
# 打开 http://localhost ，用 student / abc123456 登录（需输入图形验证码）
```

```bash
# Linux / macOS（仓库根执行）
bash readme/install.sh                  # ① 检查/安装依赖
cd project/deploy                       # ② 铁律：compose 相对路径按 CWD 解析
docker compose up -d db                 #    数据库
docker compose build                    #    构建后端 / 前端镜像
docker compose run --rm -e MIGRATE_ONLY=1 backend   # 显式迁移（fail-fast）
docker compose up -d                    #    起全栈
# 打开 http://localhost ，用 student / abc123456 登录（需输入图形验证码）
```

> 日常启停 / 日志 / 重新构建 / 清理的完整 Docker 使用流程见
> [02-部署运行步骤.md](02-部署运行步骤.md) 第 2 节。

## 提交包结构

```text
├── ppt/                 # 作品整体介绍 PPT（背景 / 功能架构 / 核心亮点 / 码道应用说明）
├── project/             # 完整工程源码（前端 + 后端 + 模型推理 + 部署脚本 + 设计文档）
│   ├── backend/         #   Rust 服务端（api/application/domain/infrastructure 分层）
│   ├── frontend/        #   Vue 3 前端
│   ├── deploy/          #   Dockerfile 与 compose（开发/生产两层）
│   ├── scripts/         #   sync.ps1 统一同步构建工作流（先同步数据库再构建）
│   └── docs/            #   接口契约 / 数据库设计 / RAG 设计 / 后续路线
├── codedao_proof/       # 码道使用证据（IDE 截图 / AI 对话 / 过程记录 / 控制台数据）
└── readme/              # 本目录（作品说明文档）
```

## 项目速览

| 项 | 值 |
|---|---|
| 产品名 | 校智通 CampusLife（校园规章与办事智能助手） |
| 技术栈 | Rust 2024 + Axum 0.8 + SQLx 0.9 + pgvector｜Vue 3.5 + Vite 8 + Element Plus + UnoCSS |
| 数据 | PostgreSQL 16 + pgvector（1024 维向量），38 张业务表，14 个迁移 |
| 质量门槛 | `cargo fmt/clippy -D warnings/test` + `vue-tsc/oxlint/eslint/build` + `compose config` |
| 演示账号 | `student` / `teacher` / `admin`，口令 `abc123456`（仅演示数据） |
