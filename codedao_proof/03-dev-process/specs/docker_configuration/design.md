# 容器化（Docker 配置）实现方案设计

> **特性标识：** docker_configuration
> **文档类型：** 技术设计（Design，"怎么做"；架构与接口契约，不含逐行实现）
> **需求基线：** `.codeartsdoer/specs/docker_configuration/spec.md`（V1.0，860 行）
> **契约基线：** `project/docs/deployment.md`（§4 环境变量、§5 启动数据库、§6 初始化后端、§7 初始化前端、§9 构建与容器发布、§10 故障排查）、`architecture.md`（§3 技术职责、§6 部署拓扑、§7 架构约束）、`database.md`（§8 迁移规范、§9 种子与隐私）、`development-rules.md`（§2 模块边界、§8 API 规范、§10 安全规范、§13 Git 与 PR）、`task-board.md`（BE52、§8.3、§8.4）、`testing.md`（§1、§7）、`open-decisions.md`（D13）
> **存量基线（已复核，以现状为准）：** `backend_foundation`（B1 + 迁移机制 + 健康检查）、`auth_and_permission`（S1–S13 + `project/backend/database/compose.yaml` 数据库沙箱）
> **环境实况（2026-10-31 复核）：** Docker CLI `29.9.2`、Compose `v5.6.1` 可用；**daemon 不可达**（`npipe:////./pipe/dockerDesktopLinuxEngine` 打不开，Docker Desktop 未运行）。
> **约束：** 本文只做设计，不改动任何代码或 `project/docs/` 契约文档；不改写既有迁移；不新增无关依赖。凡涉未决输入一律保持"待确认"，不擅自定稿。

---

# 一、需求与存量功能关系分析

本章以 `project/backend`、`project/frontend`、`project/backend/database/` 的**真实文件现状**为准（非 spec 引用描述），判定每条容器化需求与存量资产的匹配程度。所有"存量功能"均标注到文件（必要时到行号）。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能（可直接复用）

> 判定依据：功能语义与存量代码/文件**完全或高度**重合，无需改造即可被容器化设计复用。匹配度四档：100%（直接可用）/ 75%（主体可用，需小幅修正）/ 50%（机制在、语义待补）/ 25%（仅骨架）。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 数据库服务编排（PostgreSQL + pgvector） | `db` 服务：`campuslife-db`、`pgvector/pgvector:pg16`、命名卷 `campuslife_pgdata`、`pg_isready` 健康检查、`restart: unless-stopped`、`${POSTGRES_PORT:-5432}` 端口 | `project/backend/database/compose.yaml:8-29` | 100% |
| 数据库扩展初始化（幂等） | `CREATE EXTENSION IF NOT EXISTS vector;` 只读挂载进 initdb | `project/backend/database/initdb/01_extensions.sql:2` | 100% |
| 迁移机制（编译期嵌入、启动时执行、单一入口） | `run_migrations`（`sqlx::migrate!("./migrations")`） | `project/backend/src/infrastructure/database.rs:22-24`；`src/main.rs:26-35` | 100% |
| 迁移脚本（容器构建需打包） | `0001_core_entities.sql`、`0002_auth_sessions.sql` | `project/backend/migrations/` | 100% |
| 构建不依赖数据库（禁用编译期宏、无 `.sqlx` 离线缓存） | 全仓无 `sqlx::query!` 宏使用，仅运行时 API | `project/backend/src/**`（`Cargo.toml:29` 仅启用 `macros` 特性） | 100% |
| 运行镜像无需系统 OpenSSL | `sqlx` 启用 `tls-rustls-ring-webpki`；`reqwest` 启用 `rustls` | `project/backend/Cargo.toml:22-37` | 100% |
| 惰性连接池（DB 不可用仍可启动，探针不依赖 DB） | `create_lazy_pool`（`connect_lazy`，不做真实连接） | `project/backend/src/infrastructure/database.rs:11-17`；`src/state.rs:26-49` | 100% |
| 进程健康端点（容器探针可用） | `GET /api/v1/health`（不访问数据库，返回 200 包络） | `project/backend/src/api/health.rs:25-34`；`src/api/router.rs:34` | 100% |
| 数据库连通性端点（辅助排障，非探针） | `GET /api/v1/health/database`（失败/超时返回 503，不暴露连接串） | `project/backend/src/api/health.rs:40-66` | 100% |
| 配置加载与 fail-fast（缺失必需项非 0 退出） | `AppConfig::from_env`/`from_vars` + `main.rs` 捕获错误返回 `ExitCode(1)` | `src/config.rs:80-134`；`src/main.rs:14-20` | 100% |
| 配置敏感值脱敏（`DATABASE_URL` 不进日志） | `impl Debug for AppConfig`（`<redacted>`） | `src/config.rs:34-57` | 100% |
| 容器监听地址可经环境变量覆盖 | `app_host` 读取 `APP_HOST`（默认 `127.0.0.1`），`main.rs` 以 `host:port` 绑定 | `src/config.rs:95`；`src/main.rs:38-46` | 100% |
| 前端构建产物（静态，可直接进 Nginx） | `npm run build` = `type-check` + `vite build` → `dist/` | `project/frontend/package.json:8,10,11` | 100% |
| 前端依赖安装可复现（有锁文件） | `package-lock.json` 存在（配 `npm ci`） | `project/frontend/package-lock.json` | 100% |
| 构建上下文治理基线（排除密钥与产物） | 根 `.gitignore` 已忽略 `.env`/`.env.*`（保留 `!.env.example`）、`node_modules`、`dist`、`project/backend/target` | `.gitignore:10,12,18-20,45` | 75% |
| 环境变量样例（注入基线） | `project/backend/.env.example`、`database/.env.example`（仅占位，无真实密钥） | 两处 `.env.example` | 75% |

**结论：** 容器化所需的**运行时底座（配置、惰性池、迁移嵌入、rustls、健康端点、监听可覆盖）与数据库沙箱资产已就绪且可直接复用**；本轮主要是**新增镜像定义、静态服务配置、分层编排与构建上下文治理**，无需改动业务代码，也无需在构建期引入数据库依赖。

### 1.1.2 需要扩展的功能

> 判定依据：存量已有机制主体，但容器化语义（跨容器寻址、静态托管、反代、注入清单）尚未覆盖，需在**不破坏既有契约**前提下增量扩展。

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---|---|---|---|
| 容器内数据库寻址 | `.env.example` 中 `DATABASE_URL` 指向 `localhost:5432`（宿主场景） | **差异**：容器内 `localhost` 指向自身，无法连到编排中的数据库服务；输入输出不变，仅目标主机变化 | 在编排/示例中提供 `db:5432` 形式的连接示例（`DATABASE_URL=postgres://campuslife:change_me@db:5432/campuslife`），宿主场景仍可用 `localhost` 版本；不改 `config.rs` |
| 容器内监听地址 | `APP_HOST` 默认 `127.0.0.1` | **差异**：`127.0.0.1` 在容器内仅本机可达，容器外/其他容器不可访问 | 编排中显式设 `APP_HOST=0.0.0.0`；端口沿用 `APP_PORT`；不改变路由与默认值 |
| `.env.example` 覆盖容器化项 | 两个既有 `.env.example` 仅含宿主场景项 | **差异**：缺"容器内连接示例""前端 API 基址示例"等容器化提示项 | 在既有文件上**追加注释与占位**（向后兼容，不新建冲突样例）；不写真实值 |
| 数据库服务定义复用（分层） | `compose.yaml` 为独立单服务文件 | **差异**：全栈编排需要"引用/包含"该定义而非复制；须避免与 `db`/`campuslife-db`/`campuslife_pgdata` 冲突 | 以 `deploy/` 为基础层 + 覆盖层（`compose.yaml` + `compose.dev.yaml`/`compose.prod.yaml`），通过 `include`/`-f` 引用既有沙箱；既有单跑用法不变 |
| 前端接口寻址（当前无 proxy、无基址） | `vite.config.ts` 无 `server.proxy`；前端无 `api/` 客户端与基址变量 | **差异**：需求 5.2.5 要求"反代（推荐）/基址注入"之一，存量两种都没有 | 采用**同源反代**：静态服务把 `/api` 前缀转发到后端服务名；不改前端业务源码，仅新增静态服务配置（必要时预留基址注入作为待确认备选） |
| 前端 SPA 回退 | History 路由已就绪（`createWebHistory`），但无静态服务配置 | **差异**：静态服务缺"非静态路径回退入口页"规则 | 新增静态服务配置（Nginx）`try_files ... /index.html`；不改 `router/index.ts` |
| 构建上下文忽略规则 | 根 `.gitignore` 覆盖大多项，但非 `.dockerignore` | **差异**：`.dockerignore` 语法与作用域独立，须**显式保留** `migrations/` 且排除 `.env`/`target/`/`node_modules/` | 新增后端/前端各自 `.dockerignore`，与 `.gitignore` 语义对齐但独立生效 |

### 1.1.3 需要新增的功能或接口

> 判定依据：存量仓库中**完全没有**对应实现（复核确认无任何 `Dockerfile`、`.dockerignore`、`deploy/`）。按交付模块分组，标注输入/输出/核心逻辑与依赖。

**（A）后端镜像资产（`deploy/` 与 `project/backend/`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `Dockerfile.backend`（多阶段） | `project/backend/` 构建上下文（含 `migrations/`、`Cargo.lock`） | 可运行 `/api/v1/*` 的后端镜像 | builder 阶段编译 release；runtime 阶段仅复制产物 + 迁移目录；固定标签基础镜像；非 root；`EXPOSE` 端口 | Rust 工具链镜像、`migrations/` |
| 后端 `.dockerignore` | 构建上下文清单 | 最小化上下文（无 `.env`/`target/`） | 排除密钥与产物，**保留** `migrations/` | 无 |

**（B）前端镜像资产（`deploy/` 与 `project/frontend/`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `Dockerfile.frontend`（多阶段） | `project/frontend/` 构建上下文（含锁文件） | 可提供页面并反代 `/api` 的前端镜像 | build 阶段 `npm ci`+`npm run build`；runtime 阶段复制 `dist/` 到静态服务；SPA 回退；非 root | Node（满足 `engines`）、静态服务镜像 |
| 静态服务配置（SPA 回退 + `/api` 反代 + 静态缓存） | 运行时目标后端服务名 | 静态服务配置 | 非静态路径回退入口页；`/api` 反代后端；静态资源缓存头 | 后端服务名（编排） |
| 前端 `.dockerignore` | 构建上下文清单 | 最小化上下文（无 `node_modules/`/`dist/`/`.env`） | 排除依赖与产物，构建阶段镜像内安装/生成 | 无 |

**（C）编排资产（`deploy/`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 基础编排（开发模式） | 引用既有沙箱 + 后端 + 前端服务定义 | 一条命令起 DB→迁移→后端→前端 | 单一 DB 来源、专用网络、健康检查条件、宿主端口映射 | `database/compose.yaml`、镜像 |
| 覆盖层（生产模式） | 基础层 + 生产覆盖 | 非 root/只读/不暴露 DB 端口/标签固定的运行形态 | 覆盖只表达差异，不复制整套 | 基础层 |
| 服务命名与网络约定 | 既有 `db`/`campuslife-db` | 不冲突的服务名/容器名/网络名 | 明确命名约定，避免与沙箱冲突 | 既有沙箱 |

**（D）配置与交付说明**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `.env.example` 增量更新 | 既有两处样例 | 覆盖容器化项的样例 | 追加"容器内连接示例""前端基址示例"，不含真实值 | 无 |
| 容器化交付说明与验证记录 | 命令 + 结果 | 运行命令/已知限制/阻塞声明 | 区分"静态/本地/容器实测"，未执行项标注阻塞 | testing.md §1 |

## 1.2 存量功能详细分析

> 仅分析与本轮设计强相关的存量约束（接口契约、业务规则、约束条件），不复述代码逻辑、不逐行解读。

### 1.2.1 后端启动与监听（`src/main.rs`）

- **接口契约**：`main` 先 `AppConfig::from_env()`，失败打印并 `ExitCode(1)`（**不是 panic**）；随后 `AppState::new` → 迁移（若池存在）→ `build_router` → `TcpListener::bind("host:port")` → `axum::serve`。
- **约束**：监听地址取自 `config.app_host:app_port`。**默认 `127.0.0.1` 在容器内不可被外部访问**，容器运行必须覆盖 `APP_HOST=0.0.0.0`；这是"可达性覆盖"的唯一必要改动，不改路由。
- **副作用/时机**：迁移在监听前执行；迁移失败**仅告警并继续启动**（`tracing::warn!`），因此"数据库未就绪"不会导致容器退出，健康检查如实反映。

### 1.2.2 迁移机制（`src/infrastructure/database.rs` + `migrations/`）

- **接口契约**：`run_migrations(pool)` 内部 `sqlx::migrate!("./migrations").run(pool)`，**编译期嵌入**迁移文件。
- **约束**：①构建上下文**必须包含 `migrations/`**，否则编译期嵌入失败；②迁移**只能有"启动时执行"这一个入口**（`database.md` §8 禁止双入口），容器**不得**另跑 `sqlx migrate run`；③迁移在重启时**幂等**（SQLx 迁移表机制）。
- **依赖**：迁移依赖干净的 PostgreSQL + 既有扩展（`vector`）；本仓库迁移不含业务种子（`database.md` §9）。

### 1.2.3 配置加载（`src/config.rs`）

- **接口契约**：`from_env` 先 `dotenvy::dotenv()`（`.env` 兜底），再 `from_vars`；`DATABASE_URL` **必填**，其余有安全默认；数值项越界报 `InvalidValue`。
- **可注入变量清单（以代码为准）**：`APP_ENV`、`APP_HOST`、`APP_PORT`、`RUST_LOG`、`DATABASE_URL`、`DATABASE_MAX_CONNECTIONS`、`DATABASE_CONNECT_TIMEOUT_SECONDS`、`STORAGE_ROOT`、`MAX_DOCUMENT_SIZE_MB`、`MAX_IMAGE_SIZE_MB`、`CORS_ALLOWED_ORIGINS`、`AUTH_TOKEN_TTL_SECONDS`、`AUTH_ARGON2_MEMORY_KIB`、`AUTH_ARGON2_ITERATIONS`、`AUTH_ARGON2_PARALLELISM`。
- **约束**：容器注入**必须沿用同名变量**，禁止自造别名；`Debug` 已对 `DATABASE_URL` 脱敏（日志安全天然边界）。
- **注意**：`dotenvy` 会尝试读镜像内 `.env`（若误打包），因此**镜像内不得存在 `.env`**（`.dockerignore` 必须排除）。

### 1.2.4 健康检查与路由（`src/api/health.rs` + `src/api/router.rs`）

- **接口契约**：`/api/v1/health`（进程，200，不依赖 DB）与 `/api/v1/health/database`（DB 连通性，503 降级），均挂在 `.nest("/api/v1", ...)` 下。
- **约束**：容器**探针必须用 `/api/v1/health`**（避免 DB 抖动引发重启风暴，spec 5.8.1/5.1.1-10）；`/health/database` 仅作人工排障。CORS 白名单为空时不放开任何来源——若采用"同源反代"，前端与后端同源，**无需放开 CORS**（减少配置面）。

### 1.2.5 数据库沙箱（`project/backend/database/compose.yaml`）

- **现状**：服务 `db`；容器名 `campuslife-db`；镜像 `pgvector/pgvector:pg16`（固定标签）；端口 `${POSTGRES_PORT:-5432}:5432`；命名卷 `campuslife_pgdata:/var/lib/postgresql/data`；只读挂载 `./initdb:/docker-entrypoint-initdb.d:ro`；健康检查 `pg_isready`（interval 5s/timeout 3s/retries 10）；`restart: unless-stopped`。
- **约束**：①全栈编排必须**引用而非复制**该定义（spec 5.5.1，单一来源）；②不得改写其语义（spec 5.5.3）；③服务名 `db` / 容器名 `campuslife-db` / 卷 `campuslife_pgdata` 已被占用，新服务命名必须避让或**明确共享同一数据库服务**。
- **注意**：`database/.env` 真实文件存在（含占位口令），已被根 `.gitignore` 覆盖，**不得入镜像**。

### 1.2.6 前端构建与路由（`package.json` / `vite.config.ts` / `router/index.ts` / `index.html`）

- **接口契约**：`npm run build` → `type-check`（`vue-tsc --build`）+ `build-only`（`vite build`）→ `dist/`；`engines.node` 为 `^22.18.0 || >=24.12.0`。
- **约束**：①构建镜像的 Node 版本必须满足 `engines`；②`vite.config.ts` **无 proxy**、无 `base` 覆盖（默认 `/`）；③`createWebHistory(import.meta.env.BASE_URL)` 决定**静态服务必须支持 SPA 回退**；④`dist/` 由构建阶段生成，**不得**从宿主复制。
- **注意**：前端**当前无 API 客户端**，因此"反代 `/api`"是面向未来的同源约定；若后续改基址注入，须回到本设计更新（保持待确认）。

### 1.2.7 构建上下文与忽略规则（`.gitignore`）

- **现状**：已忽略 `.env`/`.env.*`（保留 `!.env.example`）、`node_modules`、`dist`、`dist-ssr`、`coverage`、`project/backend/target`、日志。
- **约束**：`.gitignore` **不等于** `.dockerignore`；容器构建须为后端/前端**各自**补齐 `.dockerignore`，且后端 `.dockerignore` **不得**排除 `migrations/`。
- **注意**：`project/backend/database/initdb/` 与 `compose.yaml` 不在后端镜像构建上下文（后端上下文仅 `project/backend/`），避免将数据库资产打入应用镜像。

---
# 二、增量设计方案

> 本章将需求转化为可落地的容器化设计。全文遵循"先整体后局部、接口/契约优先、每个决策附理由、不罗列多方案而不选择"。凡未决输入以"**待确认**"标注（汇总见 2.11）。本节**不给出完整可复制文件**，仅描述结构与关键指令序列（避免逐行实现）。

## 2.1 方案总览与范围

### 2.1.1 交付物总览

| 交付物 | 位置（推荐） | 作用 |
|---|---|---|
| 后端镜像定义 `Dockerfile.backend` | `deploy/` | 多阶段构建后端可运行镜像 |
| 后端构建上下文忽略 `project/backend/.dockerignore` | 后端上下文根 | 排除 `.env`/`target/`，**保留** `migrations/` |
| 前端镜像定义 `Dockerfile.frontend` | `deploy/` | 多阶段构建前端静态服务镜像 |
| 前端构建上下文忽略 `project/frontend/.dockerignore` | 前端上下文根 | 排除 `node_modules/`/`dist/`/`.env` |
| 静态服务配置（Nginx 或等价） | `deploy/nginx/` 或 `deploy/nginx.conf` | SPA 回退 + `/api` 反代 + 静态缓存 |
| 基础编排 `deploy/compose.yaml` | `deploy/` | 引用既有沙箱 + 后端 + 前端（开发可用） |
| 生产覆盖 `deploy/compose.prod.yaml` | `deploy/` | 非 root/只读/不暴露 DB/标签固定 |
| `.env.example` 增量 | 既有两处 | 追加容器化项占位 |
| 容器化交付说明 | `deploy/README.md`（待确认） | 命令/命名/限制/阻塞/工程注意 |

**落地位置与文件名均标注"待确认 C6"**（`deploy/` vs 根目录），推荐 `deploy/` 以对齐 `deployment.md` §9。

### 2.1.2 运行形态：开发模式与生产模式

- **开发模式**：以基础编排（`deploy/compose.yaml`）启动 DB→后端→前端；挂载源码/端口映射到本机，便于联调排障；**不作为生产形态**。前端可选以容器提供（反代）或保留宿主机 `vite dev`（C11 待确认）。
- **生产模式**：基础编排 + `deploy/compose.prod.yaml` 覆盖；引用已构建镜像（固定标签）、非 root、只读根文件系统 + `tmpfs` 临时目录、不对外暴露 DB 端口、重启策略与资源约束。
- **仅数据库沙箱模式**：沿用既有 `database/compose.yaml` 单跑，语义不变。

### 2.1.3 明确不做项（Out of Scope）

对齐 spec 1.4：不改业务代码与路由；不改写既有迁移；不改 `project/docs/` 契约；不新增 Rust/npm 依赖；不搭建 CI/CD；不接入 K8s/云平台/TLS 网关（D13 未决）；不容器化真实模型/学校系统；不写种子数据；不做压测；**不伪造构建/运行/健康检查结论**。禁止项（密钥入镜像、公网暴露 DB、root 长期运行、`latest` 标签、破坏沙箱语义、伪报通过）同 spec 1.4。

## 2.2 与现有资产的关系与落地位置

### 2.2.1 分层编排（Layered Compose）的做法

采用"**单一数据库来源 + 基础层 + 覆盖层**"：

1. **数据库来源唯一**：`deploy/compose.yaml` 通过 Compose 的 `include:` 机制引入既有 `project/backend/database/compose.yaml`，**不复制粘贴**其服务定义（spec 5.5.1）。若运行环境 Compose 版本不支持 `include`，则退化为 `docker compose -f project/backend/database/compose.yaml -f deploy/compose.yaml` 多文件叠加（同一 project，服务名唯一）。**推荐 `include`**（本机 Compose `v5.6.1` 支持），理由：定义来源单一、可读性高。
2. **基础层**（`deploy/compose.yaml`）：承载 `backend`、`frontend` 服务骨架、专用网络、服务间依赖；DB 来自 `include`。
3. **覆盖层**（`deploy/compose.prod.yaml`）：仅表达与基础层的差异（`user`、`read_only`、`tmpfs`、`deploy.resources`、`restart`、去掉宿主机 DB 端口映射、固定镜像标签）。**不复制整套服务定义**。

### 2.2.2 命名与冲突规避（关键）

既有沙箱已占用：服务名 `db`、容器名 `campuslife-db`、卷 `campuslife_pgdata`。设计约定：

- **服务名**：全栈编排中数据库服务沿用 `db`（与 include 一致，后端 `depends_on: db`）；新增服务名 `backend`、`frontend`（不与 `db` 冲突）。
- **容器名**：`backend`/`frontend` 可显式命名（如 `campuslife-backend`/`campuslife-frontend`）以稳定可读；**数据库容器名不改**（保持 `campuslife-db`）。
- **网络**：新增命名网络（如 `campuslife`），将 `db`、`backend`、`frontend` 接入；`db` 通过服务名 `db` 被后端访问。
- **卷**：沿用 `campuslife_pgdata`；后端 `STORAGE_ROOT` 本轮未使用，如启用再增独立卷（不与其混用）。
- **互斥提示（重要）**：因 `campuslife-db` 为**固定容器名**，"仅数据库沙箱"与"全栈编排"**不能同时运行**（会容器名冲突）。设计明确：二者**共享同一数据库服务**，任一时段只运行其一；这与 spec 5.5.3 异常场景 1 的处置一致。

### 2.2.3 文件放置与构建上下文的关系

- **`.dockerignore` 必须位于各构建上下文根的下一级**：`project/backend/.dockerignore`、`project/frontend/.dockerignore`（Docker 只认上下文根目录下的 `.dockerignore`）。
- **Dockerfile 位置**：推荐 `deploy/`（对齐 `deployment.md` §9）。此时 Compose `build` 需显式给出 `context: ../project/backend`（或 `../project/frontend`）与 `dockerfile`（相对 `context` 的路径，如 `../../deploy/Dockerfile.backend`）。
- **备选（待确认 C6）**：Dockerfile 与 `.dockerignore` 同放各上下文根（`project/backend/Dockerfile.backend`），路径更短、误配风险更低。两种方案的取舍已在 2.11 标注。

### 2.2.4 容器化逻辑模型（对象与关系）

```plantuml
@startuml
skinparam classAttributeIconSize 0
hide circle
class "Image" as IMG {
  +name: string
  +tag: string
  +role: backend|frontend|db
  +baseImageTag: string
}
class "BuildContext" as CTX {
  +rootPath: string
  +ignoreFile: string
  +includesMigrations: bool
}
class "Service" as SVC {
  +serviceName: string
  +containerName: string
  +imageRef: Image
  +healthCheck: string
  +restartPolicy: string
}
class "Volume" as VOL {
  +name: string
  +kind: named|bind|tmpfs
}
class "Network" as NET {
  +name: string
  +internal: bool
}
class "ConfigSource" as CFG {
  +envFile: string
  +secretBacked: bool
}

CTX "1" --> "1..*" IMG : builds
SVC "1" --> "1" IMG : references
SVC "1..*" --> "0..*" VOL : mounts
SVC "1..*" --> "1" NET : attaches
SVC "0..*" --> "1" CFG : injects
@enduml
```

> 说明：类图表达**逻辑对象**（镜像/上下文/服务/卷/网络/配置）及其多重性，不含技术字段（如 `id`、时间戳）。"单一 DB 来源"体现为 `db` 服务的 `Image` 由 `include` 唯一提供。

## 2.3 后端 Dockerfile 设计

### 2.3.1 多阶段结构（builder / runtime）

**builder 阶段（含完整 Rust 工具链）**，关键指令序列（结构描述，非完整文件）：

1. `FROM` 固定标签的 Rust 工具链镜像（如 `rust:<version>-slim`/`bookworm` 变体；**版本待确认 C8**）。
2. 安装编译所需最小系统包（如 `pkg-config`、`build-essential` 视需要；**不安装** OpenSSL 开发包——rustls 不需要）。
3. **依赖缓存层**：先 `COPY Cargo.toml Cargo.lock ./`，再执行 `cargo fetch --locked`（或配合占位 `src/main.rs`/`lib.rs` 触发依赖编译），使依赖层可被后续源码变更复用而**不失效**（spec 5.1.1-5）。
4. `COPY . .`（上下文含 `src/`、`migrations/`、`Cargo.lock`；**不含** `target/`、`.env`）。
5. `cargo build --release --locked`（`--locked` 保证与 `Cargo.lock` 一致）。

**runtime 阶段（最小镜像）**：

1. `FROM` 固定标签的精简运行时基础镜像（候选：`debian:bookworm-slim` 或 distroless cc 变体；**待确认 C8**）。
2. 创建并切换**非 root 用户**（`USER` 非 root；spec 5.1.1-9）。
3. `COPY --from=builder` **仅复制编译后的后端二进制**（如 `/app/backend`）。**无需**复制源码或 `migrations/` 目录——迁移已由 `sqlx::migrate!` **编译期嵌入二进制**。
4. `EXPOSE` 容器内端口（默认 8080，可经 `APP_PORT` 覆盖）。
5. 定义启动命令（运行二进制）。
6. 探针：runtime 精简镜像**可能无 `curl`/`wget`**；健康检查优先在**编排层**用 `CMD-SHELL` + 镜像内可用探针实现，或按需引入**静态探针工具**（权衡见 2.3.4，**待确认**）。

### 2.3.2 设计决策与理由

| 决策 | 选择 | 理由 |
|---|---|---|
| 多阶段 | **是** | 最终镜像不含工具链与构建残留，减小体积/攻击面（spec 5.1.1-1） |
| 依赖缓存 | 分层复制清单 + `cargo fetch` | 不引入 `cargo-chef` 等额外构建工具（C9 倾向），且不改运行时内容 |
| 构建期数据库 | **不连接** | 代码禁用 `sqlx::query!` 编译期宏（`Cargo.toml:29` 无离线宏需求），无需 `.sqlx`、无需 DB（spec 5.1.1-3） |
| 迁移文件 | 进**构建上下文**、**不进** runtime 产物 | 编译期嵌入二进制；上下文须含 `migrations/` 否则编译失败（spec 5.1.1-4） |
| TLS | 不装系统 OpenSSL | `sqlx`/`reqwest` 用 rustls（`Cargo.toml:22-37`），运行镜像无需系统 TLS 库 |
| 迁移入口 | 仅"启动时" | 唯一入口（`database.rs:22-24` + `main.rs:26-35`），容器**不另跑** `sqlx migrate run`（`database.md` §8） |
| 监听地址 | 编排注入 `APP_HOST=0.0.0.0` | 默认 `127.0.0.1` 容器外不可达（`config.rs:95`、`main.rs:38-46`） |
| 运行用户 | 非 root | 安全约束（spec 4.3.3） |

### 2.3.3 后端构建与启动流程

```plantuml
@startuml
participant "构建引擎" as BUILD
participant "builder 阶段" as B
participant "runtime 阶段" as R
participant "后端容器" as APP
participant "PostgreSQL(db)" as DB

BUILD -> B : COPY 清单 -> cargo fetch（依赖层缓存）
B -> B : COPY 上下文(含 migrations/) -> cargo build --release --locked
B --> R : 复制后端二进制
R --> BUILD : 后端镜像（无工具链/无源码）
APP -> DB : 启动时迁移（编译期嵌入，幂等）
APP --> APP : 监听 0.0.0.0:APP_PORT + /api/v1/health
@enduml
```

### 2.3.4 异常与边界

- **数据库未就绪**：沿用既有设计，进程可启动、迁移仅告警；`/api/v1/health` 200、`/api/v1/health/database` 503（`main.rs:26-35`、`health.rs:40-66`）。
- **探针工具缺失**：若 runtime 镜像无探针可执行文件，健康检查无法在容器内执行——须在编排层或镜像内提供（**待确认**，见 2.11）。
- **误排 `migrations/`**：编译期嵌入失败 → 构建/启动报错（配置缺陷，须修正 `.dockerignore`）。
- **镜像含密钥**：属安全缺陷，验证阶段（2.9）专项检测。

## 2.4 前端 Dockerfile 设计

### 2.4.1 多阶段结构（build / serve）

**build 阶段**：

1. `FROM` 固定标签的 Node 镜像，**版本须满足 `engines` `^22.18.0 || >=24.12.0`**（`package.json:42-44`；**具体版本待确认 C8**）。
2. `COPY package.json package-lock.json ./` → `npm ci`（基于锁文件的可复现安装；**不用**忽略锁文件的安装方式，spec 5.2.1-3）。
3. `COPY . .` → `npm run build`（= `vue-tsc --build` + `vite build`）→ 产出 `dist/`。

**serve 阶段**：

1. `FROM` 固定标签的静态服务镜像（推荐 Nginx，对齐 `deployment.md` §9；**待确认 C4/C8**）。
2. `COPY --from=build` 的 `dist/` → 静态根目录（如 `/usr/share/nginx/html`）。
3. 复制静态服务配置：**SPA 回退** `try_files $uri $uri/ /index.html`（支持 `createWebHistory`，`router/index.ts:5`）；**`/api` 反代** 到后端服务名（`http://backend:8080`，见 2.5）；**静态资源缓存头**（长缓存 + 入口页不缓存）。
4. 以**非 root** 运行静态服务（Nginx 非 root 变体或自建用户；`tmpfs` 供运行时临时目录）。

### 2.4.2 API 寻址方式（决策）

- **推荐：同源反代**（spec 5.2.5-a）。静态服务把 `/api` 前缀转发到后端服务名，使前端与后端**同源**，从而**无需**放开 `CORS_ALLOWED_ORIGINS`（`router.rs:52-67` 空白名单即不放开任何来源）。
- **备选：API 基址注入**（spec 5.2.5-b，构建期/运行期，**C7 待确认**）。若采用，须同步在 `CORS_ALLOWED_ORIGINS` 白名单放开对应来源。本轮**不改前端业务源码**（当前无 API 客户端），仅预留约定。
- **取舍**：反代对"前端尚未实现 API 调用"的现状更安全、配置面更小；基址注入的构建期/运行期取舍留待前端接入 API 时确认。

### 2.4.3 静态服务配置要点

| 配置 | 规则 | 目的 |
|---|---|---|
| SPA 回退 | 非静态资源路径 → 回退 `/index.html` | 支持 History 路由（spec 5.2.1-4） |
| API 反代 | `/api/` → `http://backend:8080/api/`（保留前缀） | 同源，规避 CORS |
| 静态缓存 | 带 hash 资源长缓存；`index.html` 不缓存/短缓存 | 正确性与性能 |
| 前端敏感配置 | 静态产物**不含**服务端密钥 | 安全（spec 5.2.1-7） |

## 2.5 编排设计

### 2.5.1 服务、网络、卷、端口

| 项 | 开发模式 | 生产模式 |
|---|---|---|
| 服务集合 | `db`（include 既有）+ `backend` + `frontend` | 同左 |
| 网络 | 专用命名网络，服务名互访 | 同左；DB 仅内网 |
| 卷 | `campuslife_pgdata`（db）；`STORAGE_ROOT` 卷（可选，本轮未用） | 同左 |
| DB 端口 | 允许映射到本机（`${POSTGRES_PORT:-5432}`，延续既有） | **禁止**映射到宿主机公网（spec 5.4.1-3） |
| 后端端口 | 映射到本机（**端口待确认 C2**）；容器内 `APP_PORT` | 仅内网/网关；容器内 `APP_PORT` |
| 前端端口 | 映射到本机（**待确认 C2**，默认 80） | 仅内网/网关 |
| 镜像来源 | 本地 `build` | 已构建镜像，**固定标签**（禁 `latest`） |

### 2.5.2 依赖与启动顺序

**顺序：数据库健康 → 后端启动并执行迁移 → 后端就绪 → 前端可用**（spec 5.8.1-5）。

- `backend`：`depends_on: db: { condition: service_healthy }`（沿用 `pg_isready`）。
- `frontend`：`depends_on: backend: { condition: service_started }`；若 `backend` 定义了 `healthcheck`（`/api/v1/health`）则用 `service_healthy`（更严格，推荐）。
- **探针选择**：`backend` 健康检查**必须**用 `/api/v1/health`（进程端点，不依赖 DB，spec 5.8.1-3）；不得用 `/api/v1/health/database`。

```plantuml
@startuml
[*] --> DBStarting : compose up
DBStarting --> DBHealthy : pg_isready 通过
DBHealthy --> BackendStarting : depends_on(condition: healthy)
BackendStarting --> Migrating : 启动时执行迁移（幂等）
Migrating --> BackendReady : /api/v1/health 通过
BackendReady --> FrontendStarting : depends_on(backend)
FrontendStarting --> FrontendReady : 静态服务就绪
FrontendReady --> [*]
note right of Migrating
  迁移失败仅告警并继续启动；
  /health 仍 200，/health/database 503
end note
@enduml
```

### 2.5.3 开发模式与生产模式差异

| 维度 | 开发模式 | 生产模式 |
|---|---|---|
| 源码挂载 | 可选（`volume` 挂载源码/热重载，**C11 待确认**） | 不挂载源码，用镜像内产物 |
| 运行用户 | 可为 root（本地） | **非 root**（spec 5.4.1-2） |
| 文件系统 | 可写 | **只读根 + `tmpfs`** 必要临时目录 |
| DB 端口 | 映射到本机 | **不映射** |
| 重启策略 | 可选 | `restart: unless-stopped`（**C10 待确认**） |
| 资源上限 | 不限 | `deploy.resources` 内存/CPU 上限（**C10 待确认**） |
| 镜像标签 | 可本地构建 | 固定版本标签 |

### 2.5.4 编排交互上下文（上下文视图）

```plantuml
@startuml
skinparam componentStyle rectangle
actor "开发者/运维" as OPS
rectangle "CampusLife 全栈编排(Compose)" as CORE {
  component "db\n(pgvector/pgvector:pg16)" as DB
  component "backend\n(/api/v1/*)" as APP
  component "frontend\n(静态服务 + /api 反代)" as WEB
}
OPS --> WEB : 浏览器访问前端(HTTP, 开发模式本机端口)
OPS --> APP : 直接探活 /api/v1/health
WEB --> APP : 反代 /api（服务名 backend:8080）
APP --> DB : SQL（服务名 db:5432）
@enduml
```

> 说明：节点只展示接口/服务身份，不展示内部结构；标注通信目标与协议。

### 2.5.5 编排组件总体架构（组件图）

```plantuml
@startuml
skinparam componentStyle rectangle
package "deploy/" {
  component "compose.yaml\n(基础层 + include 沙箱)" as BASE
  component "compose.prod.yaml\n(生产覆盖层)" as PROD
  component "Dockerfile.backend" as DFB
  component "Dockerfile.frontend" as DFF
  component "nginx 配置" as NGINX
}
package "project/backend/database/" {
  component "compose.yaml\n(db 服务唯一来源)" as SANDBOX
}
BASE ..> SANDBOX : include/引用
PROD ..> BASE : 覆盖差异
BASE --> DFB : build backend
BASE --> DFF : build frontend
DFF --> NGINX : 复制静态配置
@enduml
```

> 说明：依赖关系标注"引用/覆盖/build"用途；不展示文件内部字段。

---
## 2.6 容器化接口契约

> 本特性不含业务 HTTP API 新增。此处"接口"指**容器化交付物对外契约**（构建、运行、探活、注入、反代），是连接镜像、编排与部署方的稳定边界。

### 2.6.1 总体设计（契约分类）

| 契约 | 稳定性 | 消费方 | 变更策略 |
|---|---|---|---|
| 镜像构建契约（上下文/参数/产物） | 稳定 | 构建引擎、CI（未来） | 变更须更新交付说明 |
| 服务运行契约（服务名/端口/依赖/卷） | 稳定 | 编排消费者 | 变更须评审（`task-board.md` §8.3） |
| 健康检查契约（端点与条件） | 稳定 | 编排依赖判定 | 固定 `/api/v1/health` |
| 环境变量注入契约（变量名/语义） | 稳定 | 部署/运维 | **须与 `config.rs` 一致**，不得自造别名 |
| 静态服务反代契约（`/api` 语义） | 实验 | 前端、网关 | 与 C7 决策联动 |
| 编排命令契约（`build/up/down/logs/ps`） | 稳定 | 开发者/测试 | 变更须更新交付说明 |

### 2.6.2 契约清单

**（1）后端镜像构建契约**
- **签名（逻辑）**：`build(context="project/backend", dockerfile="deploy/Dockerfile.backend", args=?) -> image`
- **业务说明**：产出可运行 `/api/v1/*`、启动时执行迁移的最小后端镜像。
- **前置条件**：构建上下文含 `Cargo.toml`/`Cargo.lock`/`src/`/**`migrations/`**；可访问依赖源（仅冷构建需联网）。
- **后置条件**：镜像含后端二进制、非 root 可运行；**不含**源码/工具链/`.env`。
- **异常映射**：依赖拉取失败 → 构建失败非 0（不产出不完整镜像）；缺 `migrations/` → 编译/启动报错。
- **调用示例**：`docker build -f deploy/Dockerfile.backend -t campuslife-backend:<tag> project/backend`

**（2）前端镜像构建契约**
- **签名（逻辑）**：`build(context="project/frontend", dockerfile="deploy/Dockerfile.frontend", args=?) -> image`
- **业务说明**：产出静态产物 + SPA 回退 + `/api` 反代的静态服务镜像。
- **前置条件**：上下文含 `package.json`/`package-lock.json`/`src/`/`index.html`；Node 版本满足 `engines`。
- **后置条件**：运行阶段仅含 `dist/` 与静态服务；**不含** `node_modules/`、源码、服务端密钥。
- **异常映射**：Node 版本不符 → 构建失败；产物路径错误 → 静态服务 404。
- **调用示例**：`docker build -f deploy/Dockerfile.frontend -t campuslife-frontend:<tag> project/frontend`

**（3）服务运行契约**
- **签名（逻辑）**：`service(name, imageRef, dependsOn, healthCheck, ports, volumes)`；服务名 `db`/`backend`/`frontend`。
- **业务说明**：声明式描述服务集合和依赖，供 `up/ps/logs` 消费。
- **前置条件**：数据库服务唯一来源（include/引用）；命名不与 `db`/`campuslife-db`/`campuslife_pgdata` 冲突。
- **后置条件**：一条命令可按 顺序启动 DB→后端→前端。
- **异常映射**：命名冲突/端口占用 → `up` 失败并提示。

**（4）健康检查契约**
- **签名（逻辑）**：`healthCheck("GET /api/v1/health") -> healthy|unhealthy`
- **业务说明**：编排依赖判定后端就绪的依据；数据库用 `pg_isready`。
- **前置条件**：后端进程已监听；含 interval/timeout/retries（沿用沙箱风格）。
- **后置条件**：DB 不可用**不影响**该项通过（进程端点）。
- **异常映射**：误用 `/api/v1/health/database` → DB 抖动引发重启（缺陷，禁止）。

**（5）环境变量注入契约**（变量名与 `config.rs`/沙箱一致）
- **签名（逻辑）**：`inject(env: {"APP_HOST":"0.0.0.0", "DATABASE_URL":"postgres://...@db:5432/campuslife", ...})`
- **业务说明**：经 `.env`/环境变量/平台 Secret 向容器注入运行参数；密钥不入镜像。
- **前置条件**：`DATABASE_URL` 必填；其余有安全默认。
- **后置条件**：后端按注入配置运行；`APP_HOST=0.0.0.0` 使容器外可达。
- **异常映射**：`DATABASE_URL` 缺失 → fail-fast 非 0 退出（`main.rs:14-20`）。

**（6）静态服务反代契约**
- **签名（逻辑）**：`proxy("/api/*" -> "http://backend:8080/api/*")` 且 `fallback("/*" -> "/index.html")`
- **业务说明**：前端同源访问后端；直接访问子路由不 404。
- **前置条件**：编排中后端服务名为 `backend`、容器内端口 `APP_PORT`。
- **后置条件**：前后端同源，无需放开 CORS。
- **异常映射**：反代目标错误 → 接口失败；缺回退 → 子路由 404。

## 2.7 配置与密钥

### 2.7.1 环境变量清单（以 `config.rs` 与沙箱命名为准）

| 变量 | 角色 | 默认 | 容器注入要点 |
|---|---|---|---|
| `APP_ENV` | 环境标识 | `development` | 生产设 `production` |
| `APP_HOST` | 监听地址 | `127.0.0.1` | **容器内覆盖 `0.0.0.0`** |
| `APP_PORT` | 监听端口 | `8080` | 与反代/端口映射一致 |
| `RUST_LOG` | 日志级别 | `info,tower_http=info` | 生产可调 |
| `DATABASE_URL` | DB 连接（**必填**） | 无 | 容器内指向服务名 `db:5432` |
| `DATABASE_MAX_CONNECTIONS` | 池大小 | `10` | 按资源上限调整（待确认） |
| `DATABASE_CONNECT_TIMEOUT_SECONDS` | 连接超时 | `5` | 探针宽限参考 |
| `STORAGE_ROOT` | 文件存储 | `./storage` | 本轮未用；启用再加卷 |
| `MAX_DOCUMENT_SIZE_MB` | 上传上限 | `20` | 与反代/请求体限制一致 |
| `MAX_IMAGE_SIZE_MB` | 图片上限 | `5` | — |
| `CORS_ALLOWED_ORIGINS` | 跨域白名单 | 空 | 反代方案下**留空** |
| `AUTH_TOKEN_TTL_SECONDS` | 会话有效期 | `86400` | ≥60 |
| `AUTH_ARGON2_MEMORY_KIB` | Argon2 内存 | `19456` | ≥8192 |
| `AUTH_ARGON2_ITERATIONS` | Argon2 迭代 | `2` | ≥1 |
| `AUTH_ARGON2_PARALLELISM` | Argon2 并行 | `1` | ≥1 |
| `POSTGRES_USER/PASSWORD/DB/PORT` | 沙箱凭据/端口 | 占位/5432 | 经 `database/.env` 注入 |

> 变量名/语义**必须**与 `src/config.rs:94-132` 及 `database/compose.yaml:13-17` 一致；不得自造别名。

### 2.7.2 注入方式与主机名

- **来源**：开发模式用 `.env`（不入库、不入镜像）；生产模式用部署平台 Secret（依赖 D13）。
- **跨容器寻址**：`DATABASE_URL` 使用**服务名** `db:5432`（非 `localhost`）。
- **`.env` 不入镜像**：`.dockerignore` 必须排除 `.env`；`dotenvy` 的 `.env` 兜底仅在容器内无该文件时回退到环境变量。
- **`.env.example` 更新点**（增量、向后兼容）：在两处既有样例追加
  - 后端：容器内连接示例（`@db:5432`）与 `APP_HOST=0.0.0.0` 的容器注释；
  - 数据库：`POSTGRES_PORT` 说明补充"全栈编排共享同一 db 服务"的注释。

### 2.7.3 密钥与合规红线

- 密钥仅经环境变量/Secret；**禁止**写入 `Dockerfile`、Compose 可提交部分、镜像层、镜像标签、容器名或注释。
- 日志脱敏沿用既有：`AppConfig` 的 `Debug` 已对 `DATABASE_URL` 脱敏（`config.rs:34-57`）。

## 2.8 安全与合规

| 项 | 措施 | 依据 |
|---|---|---|
| 最小镜像 | 后端多阶段（仅二进制）；前端仅 `dist/`+静态服务 | spec 4.1.1/4.1.3 |
| 非 root | runtime 阶段创建非 root 用户并 `USER`；生产必须 | spec 4.3.3 |
| 只读文件系统 | 生产 `read_only: true` + `tmpfs`（`/tmp`、Nginx 运行目录） | spec 5.4.1-2 |
| DB 端口 | 生产**不映射**宿主机；仅内网可达 | spec 4.3.4 |
| 镜像标签 | 基础镜像与应用镜像固定版本，禁 `latest` | spec 4.3.5、`deployment.md` §9 |
| 密钥不泄露 | `.dockerignore` 排除 `.env`；验证期扫描；Secrets 注入 | spec 4.3.1/4.3.2 |
| 日志脱敏 | 沿用 `AppConfig` 脱敏；探针不输出连接串 | spec 4.3.6 |
| 构建上下文 | `.dockerignore` 排除 `target/`、`node_modules/`、`dist/`、`.env`、`.git`、文档产物；**保留** `migrations/` | spec 5.6 |
| 网络隔离 | 专用网络；生产禁 `network_mode: host` | spec 6.4 |
| 前端无敏感配置 | 静态产物与运行时配置不含服务端密钥 | spec 5.2.1-7 |

## 2.9 验证方案

> 严格区分"**静态检查通过**/**本地构建通过**/**容器实测通过**"三类，未执行或被阻塞项**不得**报告为通过（`testing.md` §1）。

### 2.9.1 可在本环境执行（不依赖 daemon）

| 项 | 命令（PowerShell） | 验收判据 |
|---|---|---|
| 后端格式/编译 | `cargo fmt --all --check`；`cargo check --locked`（`project/backend`） | 无输出错误；改动容器化文件不影响编译 |
| 前端本地构建 | `npm ci`；`npm run build`（`project/frontend`） | 成功产出 `dist/` |
| 镜像定义静态检查 | 人工/脚本检查 `Dockerfile.*` | 多阶段、`FROM` 均固定标签、无密钥、非 root、无 `.env` COPY |
| 构建上下文检查 | 检查两处 `.dockerignore` | 排除 `.env`/`target/`/`node_modules/`/`dist/`；后端**未排除** `migrations/` |
| 密钥泄露扫描 | `rg -n "(password|passwd|secret|api[_-]?key|DATABASE_URL\s*=\s*postgres://[^\s]*:)" deploy project/backend/.env.example project/backend/database/.env.example` | 仅命中占位（`change_me`/`replace_me`），无真实值 |
| 变量一致性检查 | 比对编排/样例变量名与 `config.rs` | 名称与语义一致，无自造别名 |
| 编排静态解析（若无需 daemon） | `docker compose -f deploy/compose.yaml config`（含 include） | 无语法/引用错误；**若因 daemon 阻塞则标注阻塞** |

### 2.9.2 因 daemon 不可用而阻塞（标注"阻塞/未执行"，原因：`dockerDesktopLinuxEngine` 不可达）

1. `docker build` 后端/前端镜像。
2. `docker compose up -d` 全栈启动与 `down`。
3. 健康检查与启动顺序实测（DB→迁移→后端→前端）。
4. 镜像体积、构建耗时、依赖缓存效果实测。
5. 端到端联调（前端页面、`/api` 反代、登录/健康穿透）。
6. 非 root、只读文件系统、资源约束的实际生效验证。

### 2.9.3 复现验证的恢复条件

daemon 恢复后，按 A6/A7（见 2.10）执行构建与启动，逐项补齐实测证据；**未恢复前不得宣称已构建/已启动**。

## 2.10 实施步骤（A1..An）、验收判据、风险与回滚

| 步骤 | 目标 | 产出 | 验收判据（可执行） | 风险点 | 回滚 |
|---|---|---|---|---|---|
| **A1** | 构建上下文治理 | `project/backend/.dockerignore`、`project/frontend/.dockerignore` | 静态检查：排除 `.env`/`target/`/`node_modules/`/`dist/`；**保留** `migrations/` | 误排 `migrations/` | 删除文件即回滚 |
| **A2** | 后端镜像定义 | `deploy/Dockerfile.backend` | 静态检查：多阶段、固定标签、非 root、构建命令含 `--locked` | 构建需联网 | 删除文件即回滚 |
| **A3** | 前端镜像定义 + 静态配置 | `deploy/Dockerfile.frontend`、静态服务配置 | 静态检查：多阶段、固定标签、SPA 回退、`/api` 反代、非 root | Node 版本不符 | 删除文件即回滚 |
| **A4** | 基础编排（开发模式） | `deploy/compose.yaml` | 静态检查：DB 单一来源（include）、命名不冲突、网络/卷/端口/依赖齐全 | 命名/端口冲突 | 删除覆盖层、保留沙箱 |
| **A5** | 生产覆盖层 | `deploy/compose.prod.yaml` | 静态检查：非 root、只读+tmpfs、无 DB 公网映射、标签固定、密钥为变量引用 | 权限/只读配置错误 | 不启用覆盖层（仅基础层） |
| **A6** | 配置与样例 | `.env.example` 增量 | 静态检查：变量名一致、无真实密钥、容器内连接示例使用服务名 | 样例与实现不一致 | `git checkout` 样例 |
| **A7** | 本地非容器验证 | 验证记录 | 执行 2.9.1 全部可执行项并记录结果 | 伪报通过 | 重新执行 |
| **A8** | 容器实测（daemon 恢复后） | 构建/启动/健康检查证据 | `build`/`up` 成功、健康检查通过、顺序正确 | daemon 不可用 → **标注阻塞** | `compose down` |
| **A9** | 交付说明归档 | `deploy/README.md` | 含命令、命名、限制、待确认项、工程注意 | 失实表述 | 修订文档 |

**通用回滚原则**：各步产物相互独立、可单独移除；**只能前进的关键点**——一旦引用既有沙箱，须保持其语义不变（调整以新增覆盖层实现）。

**工程注意事项（写入交付说明）**：
1. 本环境 Write 工具写入 `.yaml` 会触发校验缺陷，可用"先写 `.txt` 再重命名"规避。
2. 本环境禁止使用 CMD，脚本/命令示例统一用 PowerShell（`Invoke-RestMethod` 探活等）。

## 2.11 待确认决策点与缺失输入

> 以下一律保持"**待确认**"，不得擅自定稿（对齐 spec 第 7 章）。

| 编号 | 事项 | 状态 | 建议默认（待确认） | 影响的设计位置 |
|---|---|---|---|---|
| 新增-C1 | 应用镜像命名与仓库 | 缺失输入 | 本地 `campuslife-backend`/`campuslife-frontend`，无 registry 前缀 | 2.5.1、2.6.2 |
| 新增-C2 | 对外端口（前端/后端） | 缺失输入 | 前端 `80`、后端容器内 `8080`，宿主可覆盖 | 2.5.1 |
| 新增-C3 | 是否多阶段构建 | 建议**是** | 后端/前端均多阶段 | 2.3.1、2.4.1 |
| 新增-C4 | 前端静态托管方式 | 缺失输入 | Nginx（对齐 `deployment.md` §9） | 2.4.1 |
| 新增-C5 | 是否纳入数据库容器 | 缺失输入 | 纳入（引用既有沙箱定义） | 2.2.1 |
| 新增-C6 | 编排/Dockerfile 放置位置 | 缺失输入 | `deploy/`（本设计推荐）；`.dockerignore` 必须位于上下文根 | 2.2.3 |
| 新增-C7 | 前端 API 寻址：反代 vs 基址注入 | 缺失输入 | **反代 `/api`**（同源，减少 CORS 依赖） | 2.4.2、2.6.2(6) |
| 新增-C8 | 基础镜像具体版本（Rust/Node/Nginx）与 runtime 变体 | 缺失输入 | Rust 兼容 edition 2024 的固定版本；Node 满足 `engines`；Nginx 固定版本；runtime 候选 `debian-slim`/distroless | 2.3.1、2.3.4、2.4.1 |
| 新增-C9 | 依赖缓存实现方式 | 待确认 | **分层复制清单 + `cargo fetch`**（不引入 cargo-chef） | 2.3.1 |
| 新增-C10 | 生产资源上限与重启策略 | 缺失输入 | `restart: unless-stopped`；内存/CPU 上限待定 | 2.5.3 |
| 新增-C11 | 开发模式是否挂载源码热重载 | 待确认 | 可选；不作为生产形态 | 2.5.3 |
| 新增-C12 | 是否引入健康等待脚本 | 待确认 | 用 Compose 健康条件，不自造等待脚本 | 2.5.2 |
| — | 后端容器健康检查宽限期（迁移耗时） | 缺失输入 | 依实测设定，缺失期间如实标注待定 | 2.5.2 |
| — | 生产密钥注入（`.env` vs 平台 Secret） | 待确认（依赖 D13） | 本地 `.env`；生产按平台 Secret | 2.7.2 |
| D13 | 部署平台与域名/HTTPS | OPEN | 先保证本地 Compose 可复现 | 2.1.2、2.8 |

**缺失输入清单（需用户提供）：** ①镜像命名与仓库；②对外端口；③前端静态托管方式；④是否纳入数据库容器；⑤编排/Dockerfile 位置；⑥前端 API 寻址方式；⑦基础镜像具体版本与 runtime 变体；⑧生产资源上限与重启策略；⑨健康检查宽限期。

**契约偏差提请（单独评审，本轮不改文档）：** `deployment.md` §5/§9 与 `architecture.md` §3 关于"`compose.yaml` 为空占位、Dockerfile 尚未创建"的描述将随本轮交付而过时；`.env.example` 中"尚未配置 proxy"等表述亦需同步。按 `development-rules.md` §13 与 `task-board.md` §8.3，须**先提请更新契约并评审**，本轮仅在交付说明中提示。

---

# 附：文档状态

| 项 | 说明 |
|---|---|
| 特性 | `docker_configuration` |
| 文档 | `design.md`（实现方案设计，V1.0） |
| 位置 | `.codeartsdoer/specs/docker_configuration/design.md` |
| 需求基线 | `spec.md`（V1.0，860 行） |
| 环境实况 | Docker CLI `29.9.2` / Compose `v5.6.1` 可用；daemon 不可达（构建/运行类验证阻塞） |
| 约束 | 未修改任何代码与 `project/docs/` 契约；未决项保持"待确认" |