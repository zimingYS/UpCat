# CampusLife 开发、构建与部署指南

> 版本：V1.0｜适用：Windows 开发环境及 Docker 部署｜实际版本以仓库锁文件和镜像标签为准

## 1. 部署边界

本指南描述目标开发/演示流程。只有在对应脚本、Dockerfile、Compose 配置经过实际验证后，才能将其视为可用的一键部署能力。

初赛建议拓扑：

- Vue 3 前端构建为静态文件。
- Rust Axum API 提供后端接口。
- PostgreSQL 启用 pgvector 扩展。
- Chat 和 Embedding 由后端访问配置好的模型服务。
- 上传文档保存在受控文件存储目录；数据库保存元数据和索引。

## 2. 开发环境

| 工具 | 用途 | 版本来源 |
|---|---|---|
| Git | 版本管理 | 团队确认的稳定版本 |
| Rustup + Rust | Rust 编译工具链 | `rust-toolchain.toml`（若已创建） |
| MSVC C++ Build Tools | Windows Rust MSVC 构建依赖 | Visual Studio Installer |
| Node.js + npm | Vue/Vite 开发 | `.nvmrc`、`package-lock.json` |
| Docker Desktop | 本地运行 PostgreSQL/pgvector | 团队固定镜像和 Compose |
| VS Code / 其他 IDE | 编辑与调试 | 团队推荐，不强制 |

版本不应在多份文档中重复手工维护。Rust 依赖以 `Cargo.lock` 为准，Node 依赖以 `package-lock.json` 为准，容器以 `compose.yaml` 的固定标签为准。

## 3. 获取代码

```powershell
git clone <团队仓库地址>
cd CampusLife
git switch develop
git pull origin develop
```

不要在 `project/frontend/` 或 `project/backend/` 中再次执行 `git init`。整个项目使用根目录一个 Git 仓库。

## 4. 环境变量

实际变量名必须与 `backend` 配置代码一致。以下是建议模板，不是已经验证的代码配置；`.env.example` 当前尚未创建，实现时应同步创建并更新。

```dotenv
APP_ENV=development
APP_HOST=127.0.0.1
APP_PORT=8080
RUST_LOG=info,tower_http=info

DATABASE_URL=postgres://campuslife:change_me@localhost:5432/campuslife

# 模型供应商信息仅保存在后端环境中
AI_PROVIDER=compatible
AI_BASE_URL=https://<provider-endpoint>
AI_API_KEY=replace_me
AI_CHAT_MODEL=replace_me
AI_EMBEDDING_MODEL=replace_me
AI_EMBEDDING_DIMENSIONS=replace_me
AI_REQUEST_TIMEOUT_SECONDS=30

# 文件存储
STORAGE_ROOT=./storage
MAX_DOCUMENT_SIZE_MB=20
MAX_IMAGE_SIZE_MB=5
```

规则：

- `.env.example` 目前尚未创建，可以提交；实际 `.env` 必须加入 `.gitignore`。注意：当前根 `.gitignore` 尚未忽略 `.env`，需先补齐后再提交任何本地 `.env`。
- 不把真实密钥发到群聊、写进截图、Prompt、PPT 或日志。
- 前端环境变量只能包含公开配置，例如 API base URL；禁止放模型 API Key 或数据库凭证。
- `AI_EMBEDDING_DIMENSIONS` 必须与所选模型输出一致；未确认前不要固定 pgvector 向量维度。
- URL、模型名、存储目录等变量名以最终配置实现为准。

## 5. 启动数据库

`project/backend/database/compose.yaml` 目前为空占位，尚未可用；补齐后从仓库根目录执行：

```powershell
docker compose -f project/backend/database/compose.yaml up -d
docker compose -f project/backend/database/compose.yaml ps
```

确认镜像包含所需 pgvector 扩展，并通过数据库客户端验证：

```sql
SELECT version();
CREATE EXTENSION IF NOT EXISTS vector;
SELECT extname FROM pg_extension WHERE extname = 'vector';
```

注意：上面的 `CREATE EXTENSION` 应由初始化脚本或 migration 在具备权限时执行。生产环境不应由普通应用账号随意创建扩展。

## 6. 初始化后端

```powershell
cd project/backend
cargo check --locked
cargo test --locked
cargo run
```

如果项目使用 `sqlx migrate run` 或启动时 migration runner，应以代码中真实实现的方案为准。不要在两个地方重复执行互相冲突的迁移。

检查：

```powershell
Invoke-RestMethod http://127.0.0.1:8080/api/v1/health
Invoke-RestMethod http://127.0.0.1:8080/api/v1/health/database
```

接口路径和端口以 `project/docs/api.md` 与本机环境变量为准。

## 7. 初始化前端

```powershell
cd project/frontend
npm ci
npm run dev
```

构建：

```powershell
npm run build
```

如已配置类型检查、ESLint、Prettier，则在提交前运行相应脚本。若未配置，不要假定这些命令已存在。

开发环境建议通过 Vite proxy 将 `/api` 转发至 Rust 后端，避免每个页面硬编码服务地址。当前 `project/frontend/vite.config.ts` 尚未配置 proxy。

## 8. 完整本地运行顺序

1. 启动 Docker 数据库。
2. 配置后端 `.env`。
3. 执行数据库迁移。
4. 启动 Rust API。
5. 安装并启动 Vue 前端。
6. 使用 demo 账号登录。
7. 验证首页、课表、报修、RAG 问答和管理端入口。

只有上述流程在干净开发环境中完成验证后，才可以在 README 或提交材料中称为“可复现部署”。

## 9. 构建与容器发布

推荐按以下顺序完善部署文件（以下文件当前均尚未创建）：

- `deploy/Dockerfile.backend`
- `deploy/Dockerfile.frontend`
- `project/backend/database/compose.yaml`
- 根目录或 `deploy/compose.yaml`

数据库数据使用持久卷；密钥使用环境变量或部署平台 Secret；生产服务使用非 root 用户；前端静态资源通过 Nginx 或网关提供；API 仅暴露必要端口。

镜像标签必须固定版本，不使用 `latest` 作为团队可复现构建的唯一依据。

## 10. 故障排查

| 现象 | 检查方向 |
|---|---|
| Docker 无法启动 | Docker Desktop、WSL 2、虚拟化和服务状态 |
| 数据库连接失败 | 容器状态、端口、用户名、密码、数据库名、连接 URL |
| migration 失败 | 扩展权限、migration 顺序、已存在结构冲突 |
| `cargo check` 失败 | toolchain、MSVC、依赖锁文件和网络 |
| `npm ci` 失败 | Node 版本、锁文件一致性、npm registry 网络 |
| 前端 404/CORS | Vite proxy、API base URL、CORS 配置 |
| 模型 API 失败 | Endpoint、密钥、模型名称、余额/配额、网络、超时 |
| 向量维度错误 | Embedding 模型维度与 pgvector 列定义不一致 |
| 文档无法解析 | 文件真实类型、编码、PDF 是否扫描件、解析器支持范围 |

排障日志不得包含完整密钥、密码、Token 或不必要的学生数据。

## 11. 演示环境注意事项

- 使用可公开授权或团队自行制作的演示数据。
- 至少准备一个学生账号和一个管理员账号，使用不同权限。
- 模型服务必须在演示前实际验证；准备模型不可用时的诚实降级说明，但不得把缓存答案冒充实时推理。
- 演示数据库与开发数据库隔离。
- 关闭不必要的管理端公网访问。
- 现场网络不稳定时，提前验证缓存/备用演示方式，并明确标注非实时数据。
