# 容器化（Docker 配置）编码任务规划

> **特性标识：** docker_configuration
> **文档类型：** 编码任务规划（Tasks，"按什么顺序做、如何验收"）
> **需求基线：** `.codeartsdoer/specs/docker_configuration/spec.md`（V1.0，860 行）
> **设计基线：** `.codeartsdoer/specs/docker_configuration/design.md`（V1.0，634 行）
> **契约基线：** `project/docs/deployment.md`（§4 环境变量、§5 启动数据库、§9 构建与容器发布、§10 故障排查）、`architecture.md`（§3 技术职责、§6 部署拓扑、§7 架构约束）、`database.md`（§8 migration 规范、§9 种子与隐私）、`development-rules.md`（§2 模块边界、§10 安全规范、§13 Git 与 PR）、`task-board.md`（BE52、QA09、§8.3、§8.4）、`testing.md`（§1、§7）、`open-decisions.md`（D13）
> **工作目录（除特别说明）：** 仓库根 `E:\code\AAA`
> **环境实况（本轮实测复核）：** Docker CLI `29.9.2` / Compose `v5.6.1` / Buildx 可用、`pgvector/pgvector:pg16` 已在本机；**Docker Desktop daemon（`dockerDesktopLinuxEngine`）不可达** → `docker build` / `compose up` 实测**阻塞**。
> **硬约束：** 不改业务代码与路由；不改写既有迁移（`0001`/`0002`）；不改 `project/docs/` 契约；不新增/升级 Rust crate 与 npm 包；密钥只走环境变量/Secret，`.env` 不入镜像；不伪造构建/运行/测试结论。

---

## 现状复核（作为任务范围依据）

| 项 | 实测现状 | 任务影响 |
|---|---|---|
| `Dockerfile` / `.dockerignore` / `deploy/` | **仓库内完全没有** | S1–S5 为**新增**交付物 |
| 数据库沙箱 | `project/backend/database/compose.yaml` 已就绪（服务 `db`、容器名 `campuslife-db`、`pgvector/pgvector:pg16`、命名卷 `campuslife_pgdata`、`pg_isready` 健康检查、`./initdb:ro` 挂载） | S4 **引用/包含**，不重造；避开同名服务/容器/卷 |
| 后端启动 | `src/main.rs` 绑定 `APP_HOST:APP_PORT`（默认 `127.0.0.1:8080`） | 容器内**必须覆盖 `APP_HOST=0.0.0.0`** |
| 后端迁移 | `sqlx::migrate!("./migrations")` **编译期嵌入**，启动时执行，失败仅告警继续启动 | 构建上下文**必须含 `migrations/`**；容器**不另跑** `migrate` |
| 后端 DB 访问 | 禁用 `sqlx::query!`、无 `.sqlx` 离线缓存、惰性连接池 | 镜像**构建不需数据库** |
| 后端 TLS | `sqlx`/`reqwest` 用 rustls | 运行镜像**不需**系统 OpenSSL |
| 健康检查端点 | `GET /api/v1/health`（不依赖 DB）、`GET /api/v1/health/database`（DB 连通性 503） | 容器探针**只用** `/api/v1/health` |
| 前端构建 | `npm run build` → `dist/`；`engines.node` = `^22.18.0 \|\| >=24.12.0`；**无 nginx 配置、无 proxy、无 API 基址** | S3 新增静态服务与 SPA 回退/反代 |
| 路由模式 | `createWebHistory(import.meta.env.BASE_URL)` | 静态服务**必须支持 SPA 回退** |
| 环境变量样例 | `project/backend/.env.example`、`database/.env.example` 已存在；根 `.gitignore` 已忽略 `.env`/`.env.*`（保留 `!.env.example`） | S6 仅在既有样例**追加/更新** |
| 工具限制 | Write 写 `.yaml` 触发校验缺陷（可先写 `.txt` 再重命名）；环境禁用 CMD（用 PowerShell） | 写入交付说明注意事项 |

---

## 依赖顺序总览

```text
S1 构建上下文治理(.dockerignore 后端/前端) ─┬───────────────┐
                                             ↓               ↓
S2 后端多阶段镜像(Dockerfile.backend)   S3 前端多阶段镜像(Dockerfile.frontend + Nginx)
                                             └──────┬────────┘
                                                    ↓
S4 基础编排·开发模式全栈(compose.yaml + include 沙箱)
                                                    ↓
S5 生产覆盖层(compose.prod.yaml)          S6 配置与密钥(.env.example 增量)
                                                    ↓
                              S7 不依赖 daemon 的验证（可执行）
                                                    ↓
                              S8 容器实测（daemon 不可用 → 阻塞/未执行）
                                                    ↓
                              S9 交付说明与待确认决策点归档
```

- S1 与 S6 相互无强依赖，可并行先做。
- S2 / S3 依赖 S1（`.dockerignore` 决定构建上下文范围）。
- S4 依赖 S2 / S3 的镜像定义与既有沙箱资产。
- S5 依赖 S4（覆盖层只表达差异）。
- S7 依赖 S1–S6 的**静态产物**（不依赖 daemon）。
- S8 依赖 S2–S5，且**仅在 daemon 恢复后**执行；不恢复则标注阻塞。
- S9 依赖 S1–S8 的结论。

---

## S1 构建上下文治理（`.dockerignore`）

- **目标：** 为后端与前端各自补齐 `.dockerignore`，使构建上下文**排除密钥与无关产物**、后端**保留 `migrations/`**；与根 `.gitignore` 语义对齐但独立生效。
- **涉及文件（新增）：** `project/backend/.dockerignore`、`project/frontend/.dockerignore`。
- **依赖：** 无。
- **子任务：**
  - [ ] S1.1 新增 `project/backend/.dockerignore`：排除 `target/`、`.env`、`.env.*`（保留 `!.env.example`）、`.git`、`*.log`、`test-data/`、`tests/`（如属测试产物）、`storage/`、临时文件；**显式不排除** `migrations/`（不得出现 `migrations` 或 `*.sql` 的排除规则）、`src/`、`Cargo.toml`、`Cargo.lock`。
  - [ ] S1.2 新增 `project/frontend/.dockerignore`：排除 `node_modules/`、`dist/`、`dist-ssr/`、`.env`、`.env.*`（保留 `!.env.example`）、`.git`、`coverage/`、`*.log`、`.eslintcache`、`*.tsbuildinfo`；保留 `package.json`、`package-lock.json`、`src/`、`public/`、`index.html`、`vite.config.ts`、`tsconfig*.json`。
  - [ ] S1.3 确认**数据库沙箱资产不进入应用镜像上下文**：后端上下文根为 `project/backend/`，`database/initdb/`、`database/compose.yaml` 与后端应用层解耦（`database/` 位于后端上下文内时须确认其必要性与排除策略，避免将沙箱资产打入镜像）。
- **验收标准：** 两个 `.dockerignore` 存在；后端未排除 `migrations/`；两者均排除 `.env`/`target/`/`node_modules/`/`dist/`；构建上下文不包含任何密钥文件。
- **验证命令（PowerShell，可执行）：**
```powershell
# 工作目录：E:\code\AAA
Get-Content project/backend/.dockerignore
Get-Content project/frontend/.dockerignore
# 断言：后端忽略文件中不得出现排除 migrations 的规则
Select-String -Path project/backend/.dockerignore -Pattern 'migrations' -Quiet   # 期望 False
# 断言：两处均排除 .env
Select-String -Path project/backend/.dockerignore -Pattern '(^|\s)\.env' -Quiet # 期望 True
Select-String -Path project/frontend/.dockerignore -Pattern 'node_modules' -Quiet # 期望 True
```

---

## S2 后端多阶段镜像定义（`Dockerfile.backend`）

- **目标：** 产出可运行 `/api/v1/*` 的**多阶段**后端镜像定义：builder 阶段编译 release（编译期嵌入迁移），runtime 阶段仅含**二进制**、**非 root** 运行、**固定标签**基础镜像；构建**不依赖数据库**。
- **涉及文件（新增）：** `deploy/Dockerfile.backend`（位置**待确认 C6**，默认 `deploy/`）。
- **依赖：** S1。
- **子任务：**
  - [ ] S2.1 builder 阶段：`FROM` **固定标签** Rust 工具链镜像（兼容 edition 2024，**版本待确认 C8**，禁 `latest`）；安装编译所需最小系统包；**不安装** OpenSSL 开发包（rustls 不需要）。
  - [ ] S2.2 builder 依赖缓存层（C9 默认方案）：先 `COPY Cargo.toml Cargo.lock ./` → `cargo fetch --locked`（必要时配占位 `src/main.rs`/`lib.rs` 触发依赖层编译）→ 再 `COPY . .` → `cargo build --release --locked`；确保 `migrations/` 进入上下文以完成编译期嵌入。
  - [ ] S2.3 runtime 阶段：`FROM` **固定标签**精简基础镜像（候选 `debian:bookworm-slim` 或 distroless，**待确认 C8**）；**创建非 root 用户并 `USER` 切换**；`COPY --from=builder` **仅复制后端二进制**（迁移已编译期嵌入，无需复制源码/`migrations/`）；`EXPOSE` 容器内端口（默认 8080，可经 `APP_PORT` 覆盖）；定义启动命令（运行二进制，**不执行**独立 `sqlx migrate run`）。
  - [ ] S2.4 镜像内**禁止**出现 `.env`、真实密钥、源码目录或工具链；启动命令与 `CMD/ENTRYPOINT` 不写入任何敏感值。
  - [ ] S2.5 探针策略：因 runtime 精简镜像可能无 `curl`/`wget`，将健康检查实现置于**编排层**（`CMD-SHELL` + 镜像内可用探针或静态探针工具，**待确认**）；Dockerfile 内 `HEALTHCHECK` 与否按此决策统一。
- **验收标准（静态检查）：** `Dockerfile.backend` 为多阶段；所有 `FROM` 使用固定版本标签（无 `latest`）；runtime 为非 root（存在 `USER` 非 root 指令）；构建命令含 `--release --locked`；**无** `.env` 的 `COPY`/`ADD`；无真实密钥；无独立 `migrate` 调用。
- **验证命令：**
```powershell
# 静态检查（可执行）
Select-String -Path deploy/Dockerfile.backend -Pattern '^FROM'          # 每行均为固定标签
Select-String -Path deploy/Dockerfile.backend -Pattern 'latest' -Quiet # 期望 False
Select-String -Path deploy/Dockerfile.backend -Pattern 'COPY.*\.env' -Quiet # 期望 False
Select-String -Path deploy/Dockerfile.backend -Pattern 'cargo build --release --locked' -Quiet # 期望 True
# 后端本地 release 编译（可执行；不依赖容器，验证容器化改动未破坏编译）
cargo build --release --locked --manifest-path project/backend/Cargo.toml
# 构建镜像（阻塞/未执行，原因：daemon 不可达）
# docker build -f deploy/Dockerfile.backend -t campuslife-backend:<tag> project/backend
```

---

## S3 前端多阶段镜像定义 + 静态服务（Nginx，SPA 回退 + `/api` 反代）

- **目标：** 产出前端**多阶段**镜像定义：build 阶段可复现构建 → `dist/`，serve 阶段以静态服务提供页面（**SPA 回退**）并将 `/api` **反代**到后端服务；**非 root**、固定标签；镜像不含 `node_modules`/源码/服务端密钥。
- **涉及文件（新增）：** `deploy/Dockerfile.frontend`、前端静态服务配置（`deploy/nginx/default.conf` 或 `deploy/nginx.conf`，**位置待确认 C6**）。
- **依赖：** S1。
- **子任务：**
  - [ ] S3.1 build 阶段：`FROM` **固定标签** Node 镜像，版本**须满足 `engines` `^22.18.0 || >=24.12.0`**（**具体版本待确认 C8**，禁 `latest`）；`COPY package.json package-lock.json ./` → `npm ci`（基于锁文件，**不用**忽略锁文件的安装方式）→ `COPY . .` → `npm run build` → 产出 `dist/`。
  - [ ] S3.2 serve 阶段：`FROM` **固定标签**静态服务镜像（推荐 Nginx，**待确认 C4/C8**）；`COPY --from=build` 的 `dist/` 到静态根目录；复制静态服务配置。
  - [ ] S3.3 静态服务配置：①**SPA 回退** `try_files $uri $uri/ /index.html`（支持 `createWebHistory`）；②**`/api` 反代**到后端服务名（`http://backend:8080`，保留 `/api` 前缀，**待确认 C7**）；③静态缓存头（带 hash 资源长缓存、`index.html` 不缓存/短缓存）。
  - [ ] S3.4 以**非 root** 运行静态服务（Nginx 非 root 变体或自建用户）；运行时临时目录经 `tmpfs`（详见 S5）。
  - [ ] S3.5 安全：静态产物与运行时配置**不含**任何服务端密钥；**不把** `vite dev server` 作为生产静态服务；镜像运行命令使用静态服务而非开发服务器。
- **验收标准（静态检查）：** `Dockerfile.frontend` 为多阶段；所有 `FROM` 固定标签；build 阶段使用 `npm ci`；serve 阶段复制 `dist/`；静态服务配置含 SPA 回退与 `/api` 反代规则；runtime 非 root；无真实密钥。
- **验证命令：**
```powershell
# 静态检查（可执行）
Select-String -Path deploy/Dockerfile.frontend -Pattern '^FROM'
Select-String -Path deploy/Dockerfile.frontend -Pattern 'latest' -Quiet          # 期望 False
Select-String -Path deploy/Dockerfile.frontend -Pattern 'npm ci' -Quiet          # 期望 True
Select-String -Path deploy/Dockerfile.frontend -Pattern 'npm install|npm i ' -Quiet # 期望 False
Select-String -Path deploy/nginx/default.conf -Pattern 'try_files.*index\.html' -Quiet # 期望 True
Select-String -Path deploy/nginx/default.conf -Pattern 'proxy_pass.*backend' -Quiet    # 期望 True
# 前端本地构建（可执行；不依赖容器）
npm ci --prefix project/frontend
npm run build --prefix project/frontend        # 期望产出 project/frontend/dist/
# 构建镜像（阻塞/未执行，原因：daemon 不可达）
# docker build -f deploy/Dockerfile.frontend -t campuslife-frontend:<tag> project/frontend
```

---

## S4 基础编排：开发模式全栈（`deploy/compose.yaml` + 复用既有沙箱）

- **目标：** 一条命令按 **数据库健康 → 迁移（后端启动内执行）→ 后端就绪 → 前端可用** 的顺序启动全栈；**复用**既有 `database/compose.yaml` 作为**唯一**数据库服务来源；服务命名不与 `db`/`campuslife-db`/`campuslife_pgdata` 冲突。
- **涉及文件（新增）：** `deploy/compose.yaml`（**位置待确认 C6**）。
- **依赖：** S2、S3。
- **子任务：**
  - [ ] S4.1 **单一数据库来源**：以 Compose `include:` 引入 `project/backend/database/compose.yaml`（本机 Compose `v5.6.1` 支持）；若目标环境不支持 `include`，退化为多文件叠加 `docker compose -f project/backend/database/compose.yaml -f deploy/compose.yaml ...`（同一 project、服务名唯一）；**禁止**复制粘贴数据库服务定义。
  - [ ] S4.2 新增 `backend` 服务：引用 S2 镜像（`build.context: ../project/backend`、`dockerfile` 相对上下文指向 `deploy/Dockerfile.backend`）；注入 `APP_HOST=0.0.0.0`、`APP_PORT`、`DATABASE_URL`（**容器内指向服务名 `db:5432`**）等既有同名变量；`depends_on: db: { condition: service_healthy }`；定义健康检查 `GET /api/v1/health`（含 interval/timeout/retries，**宽限期待确认**）。
  - [ ] S4.3 新增 `frontend` 服务：引用 S3 镜像；`depends_on: backend`（若后端定义健康检查则用 `condition: service_healthy`，更严格推荐）；开发模式端口映射到本机（**端口待确认 C2**，前端默认 80）。
  - [ ] S4.4 **网络**：定义专用命名网络（如 `campuslife`），`db`/`backend`/`frontend` 均接入，服务间通过**服务名**互访；数据库端口仅开发模式映射本机。
  - [ ] S4.5 **卷**：数据库沿用命名卷 `campuslife_pgdata`（来自 include，不重复定义）；后端 `STORAGE_ROOT` 本轮未使用，如启用再加独立卷（**不与其混用**）。
  - [ ] S4.6 **命名稳定**：`backend`/`frontend` 可显式容器名（如 `campuslife-backend`/`campuslife-frontend`）；数据库容器名保持 `campuslife-db`；在交付说明中标注"仅数据库沙箱"与"全栈编排"**因固定容器名不能同时运行**，二者共享同一数据库服务。
  - [ ] S4.7 环境变量仅来自 `.env`/宿主环境/变量替换，可提交部分**只含占位符与默认值**。
- **验收标准（静态检查）：** 数据库服务定义**唯一来源**（include 引用，无重复冲突定义）；网络/卷/端口/`depends_on`/健康检查声明齐全；启动顺序为 DB→后端→前端；无真实密钥。
- **验证命令（PowerShell）：**
```powershell
# 静态解析（本环境尝试执行；若因 daemon 阻塞则标注「阻塞」）
docker compose -f deploy/compose.yaml config
# 断言：数据库服务来自 include（无重复定义）
Select-String -Path deploy/compose.yaml -Pattern 'include:' -Quiet        # 期望 True
Select-String -Path deploy/compose.yaml -Pattern 'pgvector/pgvector:pg16' -Quiet # 期望 False（不复制）
Select-String -Path deploy/compose.yaml -Pattern 'APP_HOST\s*[:=]\s*"?0\.0\.0\.0' -Quiet # 期望 True
# 全栈启动（阻塞/未执行，原因：daemon 不可达）
# docker compose -f deploy/compose.yaml up -d
# docker compose -f deploy/compose.yaml ps
```

---

## S5 生产覆盖层（`deploy/compose.prod.yaml`）

- **目标：** 以**覆盖层**（仅表达差异，不复制整套）定义生产形态：引用**已构建镜像（固定标签）**、**非 root**、只读根 + `tmpfs`、**不对外暴露数据库端口**、重启策略与资源约束、密钥以变量引用注入。
- **涉及文件（新增）：** `deploy/compose.prod.yaml`（**位置待确认 C6**）。
- **依赖：** S4。
- **子任务：**
  - [ ] S5.1 `backend`/`frontend` 引用已构建镜像（`image: campuslife-backend:<tag>` / `campuslife-frontend:<tag>`，**固定版本标签，禁 `latest`**）；**不挂载源码**。
  - [ ] S5.2 **非 root 与最小权限**：`user` 显式非 root；`read_only: true`；`tmpfs` 提供必要临时目录（如 `/tmp`、Nginx 运行目录）。
  - [ ] S5.3 **数据库端口不对外**：覆盖/移除 `db` 的宿主机端口映射（生产仅内网可达）；可选 `ports` 仅绑定 `127.0.0.1`（如需本机访问）。
  - [ ] S5.4 **重启策略与资源约束**：`restart: unless-stopped`（**待确认 C10**）；`deploy.resources.limits`（内存/CPU 上限**待确认 C10**）；未确认值以占位/注释标注，不得瞎定。
  - [ ] S5.5 **密钥经环境变量/平台 Secret**：敏感值以变量引用出现（**无明文**）；生产模式密钥来源（`.env` vs 平台 Secret）**待确认（依赖 D13）**。
  - [ ] S5.6 **日志可观测**：服务日志输出到 stdout/stderr，可被 `compose logs`/平台采集；不写入容器内易失路径。
- **验收标准（静态检查）：** 生产编排引用固定标签镜像；非 root；只读 + `tmpfs`；无 DB 端口公网映射；存在重启策略与资源约束（或明确标注"待确认"）；无明文密钥。
- **验证命令：**
```powershell
# 静态解析（本环境尝试执行；若因 daemon 阻塞则标注「阻塞」）
docker compose -f deploy/compose.yaml -f deploy/compose.prod.yaml config
Select-String -Path deploy/compose.prod.yaml -Pattern 'latest' -Quiet          # 期望 False
Select-String -Path deploy/compose.prod.yaml -Pattern 'read_only\s*:\s*true' -Quiet # 期望 True
Select-String -Path deploy/compose.prod.yaml -Pattern 'restart' -Quiet          # 期望 True
# 生产启动（阻塞/未执行，原因：daemon 不可达）
# docker compose -f deploy/compose.yaml -f deploy/compose.prod.yaml up -d
```

---

## S6 配置与密钥注入（`.env.example` 增量 + 安全红线）

- **目标：** 在**既有**两处 `.env.example` 上**追加/更新**容器化所需项（后端容器内连接示例、前端 API 基址示例、`APP_HOST` 容器注释），保持向后兼容且**不含真实值**；变量名与 `src/config.rs`/沙箱一致。
- **涉及文件（修改）：** `project/backend/.env.example`、`project/backend/database/.env.example`。
- **依赖：** 无（可与 S4 并行）。
- **子任务：**
  - [ ] S6.1 在 `project/backend/.env.example` 追加：容器内连接示例（`DATABASE_URL=postgres://campuslife:change_me@db:5432/campuslife`，注释说明容器内用服务名、宿主场景仍用 `localhost`）与 `APP_HOST=0.0.0.0` 的容器注释；保留既有宿主默认（`127.0.0.1`）与占位口令 `change_me`（**不写真实密钥**）。
  - [ ] S6.2 在 `project/backend/database/.env.example` 追加注释：说明全栈编排与既有沙箱**共享同一 `db` 服务**、`POSTGRES_PORT` 可配置；不改变既有 4 个占位变量语义。
  - [ ] S6.3 **变量一致性**：核对所有新注入变量名与 `src/config.rs:94-132`、`database/compose.yaml:13-17` **完全一致**，无自造别名。
  - [ ] S6.4 前端 API 寻址示例：若采用"反代"（C7 默认），前端无需基址环境变量，仅在前端样例/说明中注明"同源 `/api` 由静态服务反代"；若改"基址注入"，**回到 design 更新并说明构建期/运行期取舍**（**待确认 C7**）。
  - [ ] S6.5 **密钥安全红线复核清单**（用于 S7 扫描）：可提交文件（`Dockerfile.*`、Compose、`.env.example`、`deploy/README.md`）仅含占位符；`.env` 已被 `.gitignore` 忽略（根 `.gitignore:18-20`）；密钥不得出现在镜像标签、容器名或注释中。
- **验收标准（静态检查）：** 样例文件原地更新（未新建冲突样例）；变量名与实现一致；无真实密钥；`.env` 仍被忽略。
- **验证命令：**
```powershell
Select-String -Path project/backend/.env.example -Pattern '@db:5432' -Quiet      # 期望 True
Select-String -Path project/backend/.env.example -Pattern 'APP_HOST=0\.0\.0\.0' -Quiet # 期望 True
# 密钥泄露扫描：期望仅命中占位（change_me/replace_me），无真实值
rg -n "(password|passwd|secret|api[_-]?key|DATABASE_URL\s*=\s*postgres://[^\s]*:)" deploy project/backend/.env.example project/backend/database/.env.example
# .env 仍被忽略
git check-ignore -v project/backend/.env project/backend/database/.env
```

---

## S7 不依赖 daemon 的验证（可在本环境执行）

- **目标：** 在本环境（**无需 Docker daemon**）执行全部静态/本地类验证，并**如实记录**结果。
- **涉及文件：** 无（产出验证记录，写入 S9 交付说明）。
- **依赖：** S1–S6。
- **子任务：**
  - [ ] S7.1 后端本地编译校验：`cargo fmt --all --check`、`cargo check --locked`、`cargo build --release --locked`（工作目录 `project/backend`）；同时执行既有 `cargo test --locked` 确认容器化改动**未破坏**既有编译/测试。
  - [ ] S7.2 前端本地构建校验：`npm ci` + `npm run build`（工作目录 `project/frontend`）→ 期望产出 `dist/`。
  - [ ] S7.3 镜像定义静态检查：多阶段、`FROM` 均固定标签、无密钥、非 root（生产）、无 `.env` 的 `COPY`、无独立 `migrate` 调用（S2/S3 验证命令）。
  - [ ] S7.4 构建上下文检查：两处 `.dockerignore` 排除 `.env`/`target/`/`node_modules/`/`dist/`；后端**未排除** `migrations/`（S1 验证命令）。
  - [ ] S7.5 密钥泄露扫描：在 `deploy/`、`.env.example` 上执行 `rg` 扫描；仅允许占位值。
  - [ ] S7.6 变量一致性检查：比对编排/样例变量名与 `src/config.rs`。
  - [ ] S7.7 编排静态解析：尝试 `docker compose -f deploy/compose.yaml config`（含 include）与生产覆盖 `-f ... -f compose.prod.yaml config`；**若无语法/引用错误则记录通过；若该命令实际需要 daemon 而失败，则标注「阻塞」**（不得记为通过）。
- **验收标准：** S7.1–S7.7 全部执行并留痕；每项标记为「通过」或「阻塞/未执行」；无伪报。
- **验证命令（汇总，PowerShell）：**
```powershell
# 后端（工作目录：E:\code\AAA）
cargo fmt --all --check --manifest-path project/backend/Cargo.toml
cargo check --locked --manifest-path project/backend/Cargo.toml
cargo build --release --locked --manifest-path project/backend/Cargo.toml
cargo test --locked --manifest-path project/backend/Cargo.toml
# 前端
npm ci --prefix project/frontend
npm run build --prefix project/frontend
# 静态/上下文/密钥/变量
Get-Content project/backend/.dockerignore; Get-Content project/frontend/.dockerignore
rg -n "(password|passwd|secret|api[_-]?key|DATABASE_URL\s*=\s*postgres://[^\s]*:)" deploy project/backend/.env.example project/backend/database/.env.example
# 编排静态解析（可能因 daemon 阻塞）
docker compose -f deploy/compose.yaml config
docker compose -f deploy/compose.yaml -f deploy/compose.prod.yaml config
```

---

## S8 容器实测（因 daemon 不可用 → **阻塞/未执行**）

- **目标：** 待 Docker daemon 恢复后，补齐镜像构建、全栈启动、健康检查与启动顺序、端到端联调等**实测**证据；**未恢复前一律标注「阻塞/未执行」**，不得报告为通过。
- **涉及文件：** 无（产出实测证据，写入 S9 交付说明）。
- **依赖：** S2–S5；前置条件：`dockerDesktopLinuxEngine` 可达。
- **子任务（当前均标注「阻塞/未执行」）：**
  - [ ] S8.1 **阻塞/未执行**：构建后端/前端镜像 `docker build -f deploy/Dockerfile.backend ...`、`docker build -f deploy/Dockerfile.frontend ...`。
  - [ ] S8.2 **阻塞/未执行**：全栈启动与停止 `docker compose -f deploy/compose.yaml up -d` / `down`（与生产覆盖层）。
  - [ ] S8.3 **阻塞/未执行**：健康检查与启动顺序实测（DB `pg_isready` healthy → 后端迁移 → 后端 `/api/v1/health` → 前端就绪）。
  - [ ] S8.4 **阻塞/未执行**：镜像体积、构建耗时、依赖缓存效果实测。
  - [ ] S8.5 **阻塞/未执行**：端到端联调（前端页面加载、SPA 子路由直达、`/api` 反代、`/api/v1/health`/`/api/v1/health/database` 穿透）。
  - [ ] S8.6 **阻塞/未执行**：非 root 运行、只读文件系统、资源约束的实际生效验证。
- **阻塞声明格式（统一）：** 「**阻塞/未执行** — 原因：`dockerDesktopLinuxEngine` 不可达（Docker Desktop 未运行）；恢复后按 S8.1–S8.6 逐项补测。」
- **验收标准：** 上述各项**明确标注**阻塞/未执行与原因；**禁止**使用"已验证/已通过/已上线"等表述。
- **验证命令（daemon 恢复后执行；当前不执行）：**
```powershell
docker build -f deploy/Dockerfile.backend -t campuslife-backend:0.1.0 project/backend
docker build -f deploy/Dockerfile.frontend -t campuslife-frontend:0.1.0 project/frontend
docker compose -f deploy/compose.yaml up -d
docker compose -f deploy/compose.yaml ps
Invoke-RestMethod http://127.0.0.1:8080/api/v1/health
Invoke-RestMethod http://127.0.0.1:8080/api/v1/health/database
docker compose -f deploy/compose.yaml logs --no-log-prefix
docker compose -f deploy/compose.yaml down
```

---

## S9 交付说明与待确认决策点归档

- **目标：** 归档容器化交付说明：运行命令、命名约定、已知限制、待确认项、工程注意事项、契约偏差提请；列出本轮不做内容。
- **涉及文件（新增）：** `deploy/README.md`（**位置待确认 C6**）。
- **依赖：** S1–S8。
- **子任务：**
  - [ ] S9.1 列出**运行命令**（开发/生产/仅数据库沙箱三种模式的 `build`/`up`/`down`/`logs`/`ps`），标注各命令当前是否阻塞。
  - [ ] S9.2 列出**命名约定**（镜像/服务/容器/网络/卷）与**互斥提示**（沙箱与全栈不能同时运行）。
  - [ ] S9.3 列出**已知限制**与**阻塞声明**（daemon 不可达导致的构建/运行/健康检查类未执行项），区分"静态检查通过/本地构建通过/容器实测通过"三类结论。
  - [ ] S9.4 逐条列出**待确认决策点**（C1–C12、D13，见下节），标注"待确认"，未擅自定稿。
  - [ ] S9.5 记录**工程注意事项**：①Write 工具写 `.yaml` 触发校验缺陷（先写 `.txt` 再重命名）；②环境禁用 CMD，命令统一用 PowerShell；③不得提交 `.env`/密钥/`target/`/`node_modules/`/数据库数据目录。
  - [ ] S9.6 **契约偏差提请**（单独评审，本轮**不改** `project/docs/`）：`deployment.md` §5/§9 与 `architecture.md` §3 关于"`compose.yaml` 空占位、Dockerfile 尚未创建"的现状描述将随本轮交付过时；`.env.example`/README 中"尚未配置 proxy"等表述需同步。按 `development-rules.md` §13、`task-board.md` §8.3，须先提请更新契约并评审。
- **验收标准：** 交付说明含命令、命名、限制、阻塞声明、待确认项、工程注意、契约偏差提请；无失实"已上线/已验证"表述。
- **验证命令：** 人工复核（文档完整性 + 无失实表述）；`git status` 确认未提交密钥类文件。

---

## 验证与阻塞标注规范（贯穿 S7/S8）

| 类别 | 判定 | 标注方式 | 代表项 |
|---|---|---|---|
| 静态检查通过 | 不需 daemon 的文件级检查 | 「静态检查通过」 | Dockerfile 多阶段/固定标签、`.dockerignore` 范围、SPA 回退/反代规则存在 |
| 本地构建通过 | 宿主工具链构建 | 「本地构建通过」 | `cargo build --release`、`npm run build` |
| 容器实测通过 | 需 daemon 的构建/运行/探活 | 「容器实测通过」 | `docker build`、`compose up`、健康检查 |
| 阻塞/未执行 | 环境不具备执行条件 | 「**阻塞/未执行** + 原因」 | 全部 S8 项（`dockerDesktopLinuxEngine` 不可达） |

**规则：** 未执行或被阻塞项**不得**报告为通过；禁止伪报（对齐 `testing.md` §1、spec §4.6/§9）。

---

## 待确认决策点（保持"待确认"，不得擅自定稿）

| 编号 | 事项 | 状态 | 建议默认（待确认） | 影响任务 |
|---|---|---|---|---|
| C1 | 应用镜像命名与镜像仓库 | 缺失输入 | 本地 `campuslife-backend`/`campuslife-frontend`，无 registry 前缀 | S2/S3/S5 |
| C2 | 对外端口（前端/后端） | 缺失输入 | 前端 `80`、后端容器内 `8080`，宿主可覆盖 | S3/S4 |
| C3 | 是否多阶段构建 | 建议**是** | 后端/前端均多阶段 | S2/S3 |
| C4 | 前端静态托管方式 | 缺失输入 | Nginx（对齐 `deployment.md` §9） | S3 |
| C5 | 是否纳入数据库容器 | 缺失输入 | 纳入（引用既有沙箱定义） | S4 |
| C6 | 编排/Dockerfile 放置位置（根目录 vs `deploy/`） | 缺失输入 | `deploy/`（推荐）；`.dockerignore` 必须位于上下文根 | S1–S5、S9 |
| C7 | 前端 API 寻址：反代 vs 基址注入（构建期/运行期） | 缺失输入 | **反代 `/api`**（同源，减少 CORS 依赖） | S3/S6 |
| C8 | 基础镜像具体版本（Rust/Node/Nginx）与 runtime 变体 | 缺失输入 | Rust 兼容 edition 2024 的固定版本；Node 满足 `engines`；Nginx 固定版本；runtime 候选 `debian-slim`/distroless | S2/S3 |
| C9 | 依赖缓存实现方式 | 待确认 | **分层复制清单 + `cargo fetch`**（不引入 cargo-chef） | S2 |
| C10 | 生产资源上限与重启策略 | 缺失输入 | `restart: unless-stopped`；内存/CPU 上限待定 | S5 |
| C11 | 开发模式是否挂载源码热重载 | 待确认 | 可选；不作为生产形态 | S4 |
| C12 | 是否引入健康等待脚本 | 待确认 | 用 Compose 健康条件，不自造等待脚本 | S4 |
| — | 后端容器健康检查宽限期（迁移耗时） | 缺失输入 | 依实测设定，缺失期间如实标注待定 | S4 |
| — | 生产密钥注入（`.env` vs 平台 Secret） | 待确认（依赖 D13） | 本地 `.env`；生产按平台 Secret | S5/S6 |
| D13 | 部署平台与域名/HTTPS | OPEN | 先保证本地 Compose 可复现 | S5 |

**缺失输入清单（需用户提供）：** ①镜像命名与仓库；②对外端口；③前端静态托管方式；④是否纳入数据库容器；⑤编排/Dockerfile 位置；⑥前端 API 寻址方式；⑦基础镜像具体版本与 runtime 变体；⑧生产资源上限与重启策略；⑨健康检查宽限期。

---

## 本轮不做（Out of Scope）

1. 任何业务代码改动（`project/backend/src/`、`project/frontend/src/` 业务逻辑与路由）。
2. 既有迁移改写（`0001_core_entities.sql`、`0002_auth_sessions.sql`）。
3. `project/docs/` 契约文档修改（如需更新须单独提请评审）。
4. 新依赖引入/升级（Rust crate 与 npm 包）。
5. CI/CD 流水线搭建。
6. 生产级平台适配（Kubernetes、云托管、Serverless、网关集群、TLS 自动签发——D13 未决）。
7. 真实模型服务、真实学校系统与业务 API 的容器化。
8. 数据库初始化之外的种子数据。
9. 性能压测与容量规划（仅定义资源约束红线）。
10. 任何伪造的构建/运行/健康检查结论。

---

## 边界与安全红线（禁止项）

1. 禁止在 `Dockerfile`、`.dockerignore`、任何 Compose 文件或镜像层写入真实密钥/口令/`DATABASE_URL`/API Key/Token。
2. 禁止将 `.env`、`target/`、`node_modules/`、`dist/`、数据库数据目录、`codedao_proof/`、`ppt/`、`readme/` 纳入镜像构建上下文。
3. 禁止容器内以 root 长期运行对外服务（生产模式）。
4. 禁止在 Compose 中把数据库端口直接暴露到公网（生产模式）。
5. 禁止使用 `latest` 或不固定标签作为基础镜像/服务镜像的唯一依据。
6. 禁止删除或篡改既有 `database/compose.yaml` 的沙箱语义。
7. 禁止绕过健康检查直接依赖"容器已启动即已就绪"的假设。
8. 禁止把因 daemon 不可用而未执行的构建/运行项报告为通过。

---

## 文档状态

| 项 | 说明 |
|---|---|
| 特性 | `docker_configuration` |
| 文档 | `tasks.md`（编码任务规划，V1.0） |
| 位置 | `.codeartsdoer/specs/docker_configuration/tasks.md` |
| 需求基线 | `spec.md`（V1.0，860 行） |
| 设计基线 | `design.md`（V1.0，634 行） |
| 环境实况 | Docker CLI `29.9.2` / Compose `v5.6.1` 可用；daemon 不可达（构建/运行/健康检查类验证阻塞） |
| 约束 | 未修改任何代码与 `project/docs/` 契约；未决项保持"待确认" |