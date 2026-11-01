# CampusLife 开发、构建与部署指南（使用文档）

> 版本：V2.0｜适用：Windows 开发环境及 Docker 部署｜实际版本以仓库锁文件和镜像标签为准
> 维护人：后端负责人｜所有命令均以"验证记录"一节标注的状态为准，未验证的命令不得当作通过。

## 1. 文档定位

本文是项目**唯一权威使用文档**，覆盖：新人首次配置、一键启动、日常开发循环、故障排查。容器交付细节（镜像构成、命名约定、生产覆盖层）见 [`deploy/README.md`](../../deploy/README.md)；API 契约以 [`api.md`](api.md) 为准。

## 2. 前置依赖

| 软件 | 版本要求 | 是否必需 | 说明 |
|---|---|---|---|
| Docker Desktop | 最新稳定版（WSL 2 后端） | **必需** | Rust / Node / PostgreSQL 全部在容器内，本机无需安装工具链 |
| Git | 团队确认的稳定版本 | **必需** | 版本管理 |
| SSH key | 绑定各人 GitHub 账号 | **必需** | 仓库为 SSH 地址；无 key 可改用 HTTPS URL clone |
| Rust | **≥ 1.94**（rustup） | 可选 | 仅"本机直跑后端/跑单测"需要。下限来自 sqlx 0.9 的 MSRV（2026-10-31 构建实测确认） |
| Node.js + npm | **≥ 22.18**（`package.json` engines） | 可选 | 仅"本机跑前端 HMR"需要；容器路径使用 Node 24 |
| MSVC C++ Build Tools | Visual Studio Installer | 可选 | 仅 Windows 本机编译 Rust 时需要 |

版本不在多份文档中手工维护：Rust 依赖以 `project/backend/Cargo.lock` 为准，Node 依赖以 `project/frontend/package-lock.json` 为准，容器基础镜像以 `deploy/Dockerfile.*` 与 `deploy/compose.yaml` 为准。

## 3. 新人首次配置（从 GitHub 克隆）

### 3.1 获取代码

```powershell
git clone git@github.com:zimingYS/AAA.git
cd AAA
git switch develop
git pull origin develop
```

仓库为 Monorepo（`project/backend`、`project/frontend`、`project/docs`、`deploy`），**不要在子目录再次 `git init`**。

### 3.2 复制两个本地配置（模板已在库中，`.env` 本身被 gitignore）

```powershell
# 后端配置（DATABASE_URL 是唯一必填项，默认值即可直接运行）
Copy-Item project/backend/.env.example project/backend/.env

# 数据库沙箱凭据
Copy-Item project/backend/database/.env.example project/backend/database/.env
```

注意：

- **两个 `.env` 保持默认值（`change_me`）即可跑通**。全栈编排从 `deploy/` 启动时读 `deploy/.env`（不存在），`POSTGRES_*` 走 Compose 默认值；只改 `database/.env` 对全栈路径不生效。要改数据库密码，必须同步修改 `project/backend/.env` 的 `DATABASE_URL`。
- 前端无需配置：`.env.development` / `.env.production` 已在 Git 中跟踪，克隆即得。

### 3.3 一键启动（**必须在 `deploy/` 目录执行**）

```powershell
cd deploy
docker compose -f compose.yaml up -d --build
```

- 首次需要数分钟：拉取 4 个基础镜像 → Rust release 全量编译（300+ crate）→ `npm ci`（699 包）→ Vite 构建。
- 数据库迁移由 backend 容器启动时自动执行（sqlx 编译期嵌入，无需手工 `migrate run`）；pgvector 扩展由 `initdb` 脚本在空卷首次初始化时启用。
- 之后日常增量：改业务代码只重编应用 crate，**实测约 9 秒**。

> **为什么必须 `cd deploy`**：`docker compose build` 委托 Buildx bake 后，`include` 的相对路径按当前工作目录解析；在仓库根执行会因路径解析错误失败（`up` 不受影响，但统一从 `deploy/` 执行最稳妥）。

### 3.4 端口冲突时覆盖宿主端口（已实测）

8080/80 被其他程序占用时（本机曾被 Steam 占用 8080）：

```powershell
# PowerShell
$env:BACKEND_PORT=8081; $env:FRONTEND_PORT=8082; docker compose -f compose.yaml up -d --build
```

```bash
# Git Bash
BACKEND_PORT=8081 FRONTEND_PORT=8082 docker compose -f compose.yaml up -d --build
```

2026-10-31 实测：覆盖后 `8081` 直连后端、`8082` 前端及经 Nginx 反代的 `/api` 均返回 200。若本机还要跑前端 HMR，需同步修改 `project/frontend/.env.development` 的 `VITE_SERVER` 端口。

### 3.5 验证（三条探活 + 状态检查）

```powershell
curl http://localhost/api/v1/health            # 经 Nginx 反代 → 200 {"status":"ok",...}
curl http://localhost:8080/api/v1/health       # 后端直连 → 200 同 payload
curl -o NUL -s -w "%{http_code}`n" http://localhost/   # 前端 SPA → 200
docker compose -f compose.yaml ps              # db / backend healthy，frontend up
```

## 4. 环境变量

变量名与 `project/backend/src/config.rs` 严格一致。模板文件（可提交，仅含占位符）：

- `project/backend/.env.example`：后端全部变量，**仅 `DATABASE_URL` 必填**，其余有安全默认值；缺失必填项时启动即报错并指明变量名（fail-fast，不静默使用默认值）。
- `project/backend/database/.env.example`：`POSTGRES_USER` / `POSTGRES_PASSWORD` / `POSTGRES_DB` / `POSTGRES_PORT`。
- `project/frontend/.env.development` / `.env.production`：已在库中，仅公开配置。

规则：

- 实际 `.env` 必须留在本地（根 `.gitignore` 已忽略 `.env` 与 `.env.*`，仅豁免 `.env.example`）。
- 不把真实密钥发到群聊、写进截图、Prompt、PPT 或日志。
- 前端环境变量只含公开配置；模型 API Key、数据库凭证只允许出现在后端环境。
- `AI_EMBEDDING_DIMENSIONS` 必须与所选模型输出一致；**未确认前不要固定 pgvector 向量维度**（待决策 D02）。
- 模型相关变量（`AI_PROVIDER` / `AI_BASE_URL` / `AI_API_KEY` / `AI_CHAT_MODEL` / `AI_EMBEDDING_MODEL`）为预留项，当前轮次未接入，不强制必填。
- 图形验证码：`CAPTCHA_ENABLED`（默认 `true`）、`CAPTCHA_TTL_SECONDS`（默认 300，下限 60）、`CAPTCHA_LENGTH`（默认 4，范围 4-6）。`CAPTCHA_ENABLED=false` 时登录忽略验证码字段（仅演示/联调）。

## 5. 启动方式 A：Docker 一键全栈（推荐，已实测）

见 §3.3–3.5。拓扑：`db`（PostgreSQL 16 + pgvector）→ `backend`（Rust release，非 root）→ `frontend`（静态文件 + 非 root Nginx，`/api` 反代到后端）。服务间经 `campuslife` 网络以服务名寻址；数据库数据持久化在卷 `campuslife_pgdata`。

**互斥约束**：数据库容器名固定为 `campuslife-db`，"仅数据库沙箱"与"全栈编排"不能同时运行，二者共享同一数据库服务。

停止与清理：

```powershell
docker compose -f compose.yaml down      # 停止（保留数据卷）
docker compose -f compose.yaml down -v   # 停止并删除数据卷（下次启动从空库重新迁移）
```

## 6. 启动方式 B：本机直跑（单模块开发用）

适合只改后端或只改前端、不想重建镜像的场景。**端到端未在本文档撰写时实测**（命令与配置已核对；全栈路径为已验证路径）。

```powershell
# 1. 仅起数据库（保留全栈已建好的数据也可复用：全栈运行时 db 已暴露在 localhost:5432）
docker compose --env-file project/backend/database/.env -f project/backend/database/compose.yaml up -d

# 2. 本机跑后端（需 Rust ≥ 1.94）
cd project/backend
cargo run
# 监听 127.0.0.1:8080；迁移随启动自动执行

# 3. 本机跑前端 HMR（需 Node ≥ 22.18）
cd project/frontend
npm ci
npm run dev
# .env.development 的 VITE_SERVER=http://127.0.0.1:8080 指向本机后端；
# 若后端使用了非默认端口，同步修改该值
```

## 7. 日常开发循环

```powershell
# 改后端/前端代码后（增量构建，后端实测约 9 秒）
cd deploy
docker compose -f compose.yaml build
docker compose -f compose.yaml up -d

# 改 migrations/*.sql 后同样必须重新 build —— sqlx::migrate! 为编译期嵌入，
# 不重新编译，新迁移不会进入二进制。

# 提交前质量门禁（后端，当前 49 个测试全绿）
cd project/backend
cargo fmt --all --check
cargo check --locked
cargo test --locked

# 前端门禁
cd project/frontend
npm run build    # 含 vue-tsc 类型检查，类型错误会直接失败
```

分支纪律：从 `develop` 切 `feature/<模块>-<任务>`，一个任务一个短期分支，通过 PR 合并；详见 `task-board.md` §8。公共文件（`Cargo.toml` / `Cargo.lock` / `state.rs` / `main.rs` / `api/` / migration / 认证 / compose）由项目负责人审核。

## 8. 完整本地运行顺序

1. 装 Docker Desktop，克隆仓库，切到 `develop`。
2. 复制两个 `.env`（保持默认值）。
3. `cd deploy` 执行 `docker compose -f compose.yaml up -d --build`。
   - 宿主机或 Docker Desktop 重启后容器会自动恢复（`restart: unless-stopped`）。
4. 按 §3.5 验证探活与容器状态。
5. 演示账号由 `cargo run --bin seed_demo` 一键生成（账号清单与初始密码见 `backend/test-data/README.md`，首次部署后应按部署说明修改）。
6. 按 §7 循环开发。

## 9. 构建与容器发布

- 镜像标签固定版本（`campuslife-backend:0.1.0` / `campuslife-frontend:0.1.0`），不使用 `latest`。
- 生产覆盖层：`docker compose -f deploy/compose.yaml -f deploy/compose.prod.yaml up -d --no-build`（固定镜像、只读根文件系统 + tmpfs、不暴露数据库端口；未实测，使用前需验证）。
- 数据库数据使用持久卷；密钥使用环境变量或部署平台 Secret；生产服务非 root。
- 镜像仓库/注册中心、CI 自动构建、多架构（linux/arm64）为后续事项，当前团队日常以"每人本机构建"为准。

## 10. 故障排查

| 现象 | 检查方向 |
|---|---|
| `docker compose build` 报 include 路径错误 | 在仓库根执行了 build；改为 `cd deploy` 后执行（bake 按 CWD 解析 include） |
| backend 容器 exit 0、无日志、体积异常小 | 镜像中是被跳过的占位二进制；确认 Dockerfile 占位源为 `src/bin/placeholder.rs`（对 mtime 免疫），重新 build |
| 依赖编译报 `rustc 1.89 is not supported ... requires 1.94` | builder 基础镜像必须是 `rust:1.94-slim-bookworm`（sqlx 0.9 MSRV） |
| 拉取基础镜像 EOF / 502 | 镜像源故障；`docker pull` 直连重试（守护进程会回退）；持续失败时在 Docker Desktop 检查镜像源配置 |
| 镜像层写入 I/O 错误 | 检查 Docker 数据盘所在分区空间（Windows 默认在 C 盘 `AppData\Local\Docker`）；空间不足时在 Settings → Resources → Advanced 迁移 Disk image location |
| 8080/80 被占用 | 用 `BACKEND_PORT` / `FRONTEND_PORT` 覆盖（§3.4）；前端 HMR 同步改 `VITE_SERVER` |
| "仅数据库沙箱"和"全栈"有一个起不来 | 容器名固定 `campuslife-db`，二者互斥；先 `down` 另一个 |
| 本机 `cargo run` 连不上 localhost:5432 | `project/backend/.env` 的 `DATABASE_URL` 密码与数据库实际密码不一致（改过 `database/.env` 需两边同步） |
| 改了 migration 但行为没变 | migration 是编译期嵌入，必须重新 `build` |
| 前端页面标题为默认值 | `.dockerignore` 排除了 `.env.production` 导致 `VITE_WEB_TITLE` 未注入（已知 cosmetic 问题，不阻塞功能） |
| 数据库连接失败 | 容器状态、端口、用户名、密码、数据库名、连接 URL |
| 前端 404/CORS | Nginx 反代规则、API base URL、`CORS_ALLOWED_ORIGINS` |
| 模型 API 失败 | Endpoint、密钥、模型名称、配额、超时（当前轮次未接入模型） |
| 宿主机重启后服务未恢复 | 确认 Docker Desktop 开机自启 + restart 策略 |

排障日志不得包含完整密钥、密码、Token 或不必要的学生数据。

## 11. 演示环境注意事项

- 使用可公开授权或团队自行制作的演示数据，明确标识。
- 至少准备一个学生账号和一个管理员账号，使用不同权限。
- 模型服务必须在演示前实际验证；准备模型不可用时的诚实降级说明，不得把缓存答案冒充实时推理。
- 演示数据库与开发数据库隔离。
- 关闭不必要的管理端公网访问。
- 现场网络不稳定时，提前验证缓存/备用演示方式，并明确标注非实时数据。

## 12. 验证记录

> 依 `development-rules.md` 与 `AGENTS.md`：未执行的命令不得写成通过。以下为实际执行记录。

**验证环境**：Windows + Docker 29.9.2 + Compose v5.6.1；本机 Rust 1.98.0、Node v22.22.2。
**验证人/日期**：后端负责人，2026-10-31。

| 项 | 状态 | 证据 |
|---|---|---|
| `cargo fmt --all --check` / `cargo check --locked` / `cargo test --locked` | ✅ 通过 | lib 38 + auth_api 7 + health_api 4，共 49 通过；2 个真实数据库用例标记 `#[ignore]` |
| 后端镜像构建 | ✅ 通过 | `Compiling backend v0.1.0`，release 编译约 8.65s |
| 前端镜像构建 | ✅ 通过 | `npm ci`（699 包）+ vue-tsc 类型检查 + vite 构建 |
| `compose up -d` 全栈启动 | ✅ 通过 | db / backend healthy，frontend up |
| 端到端探活 | ✅ 通过 | 后端直连、经 Nginx 反代、SPA 首页均 200 |
| 数据库迁移自动落地 | ✅ 通过 | 空卷启动后 public schema 7 张表（含 `_sqlx_migrations`），pgvector 扩展就绪 |
| 端口覆盖（`BACKEND_PORT` / `FRONTEND_PORT`） | ✅ 通过 | 8081/8082 覆盖后直连与反代均 200 |
| 增量构建 | ✅ 通过 | 改业务代码后仅重编应用 crate，约 9s |

**未验证项（使用前需自行验证，不得引用为通过）**：干净机器首次 clone 全流程；本机直跑路径（§6）端到端；生产覆盖层 `compose.prod.yaml`；镜像仓库推送与拉取分发；多架构镜像。

## 13. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| V1.0 | 2026-10-30 | 规划版：目标流程与模板（多项文件标注"尚未创建"） |
| V2.0 | 2026-10-31 | 按实测结果重写：Docker 一键全栈、双 `.env` 配置、端口覆盖、日常循环、故障排查补充本次实测问题；验证状态逐项标注 |
