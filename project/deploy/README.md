# 升学猫 UpCat 容器化交付说明（project/deploy/）

> 特性：`docker_configuration`。文档基线：`spec.md` / `design.md` / `tasks.md`（`.codeartsdoer/specs/docker_configuration/`）。

## 交付物

| 文件 | 作用 |
|---|---|
| `project/deploy/Dockerfile.backend` | 后端多阶段镜像（builder 编译 release；runtime 仅二进制、非 root） |
| `project/deploy/Dockerfile.frontend` | 前端多阶段镜像（build → `dist/`；serve 为非 root Nginx） |
| `project/deploy/Dockerfile.ai` | Python AI 服务镜像（`project/ai-service`，FastAPI + LangGraph，非 root） |
| `project/deploy/compose.yaml` | 全栈编排（开发/基础层），`include` 复用数据库沙箱 |
| `project/deploy/compose.prod.yaml` | 生产覆盖层（固定镜像、非 root、只读 + tmpfs、不暴露 DB 端口） |
| `project/deploy/.env.example` | AI 密钥与内网令牌样例（复制为 `project/deploy/.env`，已被 gitignore） |
| `project/backend/.dockerignore` | 后端构建上下文治理（保留 `migrations/`） |
| `project/frontend/.dockerignore` | 前端构建上下文治理 |
| `project/frontend/nginx/default.conf` | 静态服务配置（SPA 回退 + `/api` 反代 + 缓存） |

> 说明（偏离 C6 默认）：Nginx 配置放在**前端构建上下文内**（`project/frontend/nginx/default.conf`），
> 因为 Docker `COPY` 只能读取构建上下文内的文件，`project/deploy/nginx/` 无法被 `project/frontend` 上下文的镜像 COPY。
> Dockerfile 仍按 C6 默认放在 `project/deploy/`。

## 运行命令

```powershell
# 仅数据库沙箱（沿用既有，语义不变）
docker compose --env-file project/backend/database/.env -f project/backend/database/compose.yaml up -d

# 全栈（开发/基础层）——必须在 project/deploy/ 目录执行（build 的 include 相对路径按 CWD 解析）
cd project/deploy
docker compose -f compose.yaml up -d --build

# 全栈（生产覆盖层：使用已构建镜像，不重新构建）
docker compose -f project/deploy/compose.yaml -f project/deploy/compose.prod.yaml up -d --no-build

# 状态 / 日志 / 停止
docker compose -f project/deploy/compose.yaml ps
docker compose -f project/deploy/compose.yaml logs --no-log-prefix
docker compose -f project/deploy/compose.yaml down
```

若 Compose 版本不支持 `include`，退化为多文件叠加：

```powershell
docker compose -f project/backend/database/compose.yaml -f project/deploy/compose.yaml up -d
```

## 命名约定与互斥

| 项 | 值 |
|---|---|
| 服务名 | `db`（来自 include）、`backend`、`frontend` |
| 容器名 | `upcat-db`、`upcat-backend`、`upcat-frontend` |
| 网络 | `upcat` |
| 卷 | `campuslife_pgdata`（沿用沙箱） |
| 镜像 | `upcat-backend:1.4.0`、`upcat-frontend:1.4.0`（固定标签，禁 `latest`） |

**互斥提示：** 数据库容器名固定为 `upcat-db`，因此"仅数据库沙箱"与"全栈编排"**不能同时运行**，二者共享同一数据库服务。

## 命名与兼容（v1.4.0 正式命名）

项目正式命名为 **UpCat**（中文「升学猫」），仓库已由 `zimingYS/AAA` 更名为 `zimingYS/UpCat`。v1.4.0 起品牌可见层统一为 `upcat-*`：

| 已统一 | 值 |
|---|---|
| 容器名 | `upcat-db` / `upcat-backend` / `upcat-frontend` / `upcat-ai` / `upcat-redis` |
| 本地镜像 | `upcat-{backend,ai,frontend}:1.4.0` |
| GHCR 镜像 | `ghcr.io/zimingys/upcat-{backend,ai,frontend}:v1.4.0` |
| Compose 网络 | `upcat` |
| 版本号 | Cargo / package.json / OpenAPI / FastAPI / 运行时 `graph_version` 均为 `1.4.0` |

**下列旧名刻意保留，属于数据兼容标识，不得为「统一命名」而修改：**

| 保留项 | 原因 |
|---|---|
| `POSTGRES_USER` / `POSTGRES_DB` = `campuslife`、`DATABASE_URL` 默认值 | 运行库已建好，改库名等于换库，全部业务数据不可见 |
| 命名卷 `campuslife_pgdata` / `campuslife_storage` | 卷键名决定 Docker 实际卷名；改名会生成空卷，丢失数据库与上传语料 |
| `migrations/*.sql` 历史原文（含 `0028` 里的「校智通」守卫条件） | 迁移文件按内容与 SHA 校验，改写会造成 `VersionMismatch` 或重复执行 |
| `campuslife_session_*` 指纹盐、`campuslife_seed_demo` 锁键、`campuslife_*` 临时目录前缀 | 改盐值会使既有会话令牌失效；属内部实现标识 |
| `campus_id` 数据契约、`job_type=campus`（校招枚举） | 业务枚举，与品牌名无关 |

**从旧版本升级（容器名变更）：** 旧容器仍是 `campuslife-*`，直接 `up -d` 会新建 `upcat-*` 容器并可能与旧容器争用端口。先在 `project/deploy` 下停掉旧编排，再启动新版：

```bash
cd project/deploy
docker compose -f compose.yaml down            # 切勿加 -v，卷必须保留
docker rm -f campuslife-db campuslife-backend campuslife-frontend campuslife-ai campuslife-redis 2>/dev/null || true
docker compose -f compose.yaml up -d --build
```

卷名与库名均未变，数据、迁移记录与上传文件原样保留；`docker compose ps` 应显示 `upcat-*` 五个容器。

## 端口

| 服务 | 容器内 | 宿主（可覆盖） |
|---|---|---|
| backend | `8080`（`APP_PORT`） | `${BACKEND_PORT:-8080}` |
| frontend | `8080`（非 root Nginx） | `${FRONTEND_PORT:-80}` |
| db | `5432` | `${POSTGRES_PORT:-5432}`（生产覆盖层不映射） |

## 配置与密钥

- 变量名与 `src/config.rs` 一致（`APP_HOST`、`DATABASE_URL`、`AUTH_*` 等）；容器内 `APP_HOST=0.0.0.0`、`DATABASE_URL` 指向服务名 `db:5432`。
- 密钥只经环境变量/Secret；`.env` 不入镜像（`.dockerignore` 已排除）；可提交文件仅含占位（`change_me`）。
- 生产密钥来源（`.env` vs 平台 Secret）**待确认（依赖 D13）**。

### 密钥自检（AI 报「尚未配置模型密钥」时先跑这个）

`.env` 不入库，新克隆的仓库必须自己建。配完 key 仍提示未配置，用脚本一次定位卡在哪一环（只读、不打印完整密钥）：

```bash
# macOS / Linux / Git Bash
bash project/deploy/scripts/doctor.sh

# Windows PowerShell（脚本为 UTF-8 带 BOM，请勿转存为无 BOM）
powershell -ExecutionPolicy Bypass -File .\project\deploy\scripts\doctor.ps1
```

脚本按 `文件 → 变量 → Compose 插值 → 容器内实际值 → 健康 → 日志` 六段检查，末段直接给结论。常见三类：`.env` 不存在或名字写成 `.env.example`；`.env` 不在 `project/deploy/` 下或变量名写成 `DEEPSEEK_API_KEY`；改完只 `restart` 没 `up -d` 重建。

## 已知限制与阻塞声明

| 类别 | 结论 |
|---|---|
| 静态检查通过 | Dockerfile 多阶段/固定标签/非 root、`.dockerignore` 范围、SPA 回退与 `/api` 反代规则存在 |
| 本地构建通过 | 后端 `cargo build --release --locked`；前端 `npm run build` |
| 容器实测通过 | **已通过（2026-10-31，后端负责人，Docker 29.9.2）**：`compose up -d` 全栈 db/backend healthy、frontend up；后端直连/经 Nginx 反代/SPA 首页均 200；空卷启动迁移自动落地 7 张表；`BACKEND_PORT`/`FRONTEND_PORT` 端口覆盖实测通过；`cargo test --locked` 49 通过 |
| 阻塞/未执行 | 镜像体积/缓存实测、端到端业务联调（课表/报修等业务未实现）、非 root/只读生产层生效验证、干净机器首次 clone、镜像仓库分发、多架构镜像 |

> 未执行项不得报告为"已通过"。完整使用文档（部署运行步骤、排障指引）见 `readme/部署运行步骤说明.md`。

## 待确认决策点（保持"待确认"，未擅自定稿）

C1 镜像命名/仓库；C2 对外端口；C4 前端静态托管方式；C5 是否纳入 DB 容器（当前**已纳入**并复用沙箱）；C6 编排/Dockerfile 位置（当前 `project/deploy/`，Nginx 配置例外见上）；C7 前端 API 寻址（当前**反代 `/api`**）；C8 基础镜像具体版本与 runtime 变体（当前 Rust **`1.94-slim-bookworm`**——2026-10-31 实测：sqlx 0.9 MSRV 1.94，1.89 构建失败；Node `24-bookworm-slim`、Nginx `nginxinc/nginx-unprivileged:1.27-alpine`）；C9 依赖缓存方式（分层复制清单 + **`src/bin/placeholder.rs` 占位编译**——2026-10-31 实测：占位 `src/main.rs` 会因 COPY 保留旧 mtime 导致 cargo 跳过真实编译，打出占位二进制）；C10 生产资源上限/重启策略；C11 开发热重载；C12 是否引入健康等待脚本；后端健康检查宽限期；生产密钥来源；D13 部署平台与域名/HTTPS。

## 构建期网络契约（2026-11-06 实测）

前端构建曾因反复访问 `registry.npmjs.org`（`package-lock.json` 含 800+ tarball）在网络不佳时超时。现把网络出口收敛到唯一一步：

| 阶段 | 网络 | 机制 |
|---|---|---|
| `npm ci` | 仅缓存缺失时联网 | `RUN --mount=type=cache,target=/root/.npm` + **offline-first**：缓存命中走 `npm ci --offline`（零请求），未命中才回退 `--prefer-offline --fetch-retries=5`；`--no-audit --no-fund --update-notifier=false` 关掉额外出站 |
| `npm run build`（vite + vue-tsc） | **强制断网** | `RUN --network=none`，任何插件偷偷联网会立即失败而非挂起 |

可选加速：在 `project/deploy/.env` 设 `NPM_REGISTRY=<镜像源>`（经 `compose.yaml` 的 `build.args` 注入），只影响 `npm ci` 一层；默认官方源，不改锁文件。

**实测记录（Docker 29.9.2 / buildx 0.38.1 / BuildKit，当时在迁移前的 `deploy/` 下执行；2026-11-10 目录已迁至 `project/deploy/`）**：

| 场景 | `npm ci` | `npm run build`（断网） | 结果 |
|---|---|---|---|
| 缓存冷（首次 / 新机器） | 联网 52.8s，699 包 | 9.0s | 通过 |
| 依赖层重建（改源码 / Dockerfile 下层 / 构建参数），cache mount 保留 | **offline hit，10s，零网络请求** | 7.2s | 通过，整轮 21s |
| `build --no-cache`（人为极端场景） | offline miss → 回退联网 2m | 7.9s | 通过，但仍会联网 |

> `--no-cache` 会让 BuildKit **连 cache mount 一并作废**，属非日常操作，该场景仍联网一次（有 5 次有界重试）。日常重建命中离线缓存，不再访问网页。三种场景下 `RUN --network=none npm run build` 均通过，证明 vite / vue-tsc 阶段无需外网。

## 数据库迁移排障（2026-11-06 实测）

迁移由 `sqlx::migrate!("./migrations")` **编译期嵌入二进制**，启动时按版本顺序在事务里执行；改了 `migrations/*.sql` 必须重建后端镜像才生效。排障顺序：

1. `docker logs upcat-backend | grep 迁移` —— 成功是 `数据库迁移检查完成`，失败是 ERROR 级 `数据库迁移失败：后续版本迁移已跳过…`。
2. `docker exec upcat-db psql -U campuslife -d campuslife -c "SELECT version, description, success FROM _sqlx_migrations ORDER BY version;"` —— 核对最大 version 是否等于 `migrations/` 里最后一个编号。
3. `/api/v1/health` 是**进程级**探针，不访问数据库、不反映 schema 状态；迁移失败时它仍返回 200，别据此判断"服务正常"。

已知陷阱：任一版本失败会**中止其后全部迁移**，症状往往不是迁移本身，而是后续迁移才新增的列缺失（如登录 500 `column u.display_name does not exist`）。2026-11-06 的 0008 就是一次性快照种子 SQL，硬编码的 school/user/notice UUID 在其它库不存在，外键冲突导致 0009（`users.display_name`）永远不执行。该迁移已改为保留版本位的空迁移，按既定约定演示数据统一由 `src/seed.rs` 装载。

> 兼容性：若某环境**曾成功应用过旧版 0008**，本改动会触发 sqlx checksum 不匹配（VersionMismatch）。此时需在该库确认演示数据后，按需删除 `_sqlx_migrations` 中 version=8 的记录或对齐迁移内容；本项目当前库 0008 从未成功应用（只到 version 7），无此问题。

## 重构升级迁移（2026-11-08，0010/0011）

`migrations/` 新增两个追加迁移，把既有库**原地升级**为重构后的表结构（29 张业务表）：

| 迁移 | 内容 |
|---|---|
| `0010_rebuild_upgrade.sql` | 新增升学/求职/内容/AI 全部新表（uuid 主键）；`users` 补 `role` 列并从 `user_roles` 回填；`student_profiles` 补画像列；`notifications` 放开 type CHECK；`document_chunks` 补 HNSW；新表统一挂 `updated_at` 触发器 |
| `0011_rebuild_cleanup.sql` | 删除被替换的旧表（办事大厅/待办/公告/字典/校区/角色等 11 张）；`applications`/`application_events` 按求职语义同名重建 |

### 团队升级步骤（不需要重置数据库）

```powershell
git pull
cd project/deploy
docker compose -f compose.yaml up -d --build backend   # 重启时迁移自动执行
```

- 3 个内置账号（student/teacher/admin）在 `users` 表中原样保留，升级后照常登录。
- 旧表数据（办事申请、公告、待办等演示数据）会随 0011 删除，属预期行为。
- 验证：`docker logs upcat-backend | grep 迁移` 应无 ERROR；或
  `docker exec upcat-db psql -U campuslife -d campuslife -c "SELECT version, success FROM _sqlx_migrations ORDER BY version DESC LIMIT 2;"`
  应看到 0010、0011 且 success = t。
- 详细设计与差异说明：`project/docs/rebuild/02-数据库设计.md` 第八节。

> ⚠️ **发布纪律**：0011 删除的表被旧 backend 代码查询（登录读 `user_roles`），因此这两个迁移必须与重构后的 backend 代码**同一批合并**。在重构代码就绪前，不要单独把它们推到会被人拉取构建的分支。

## 工程注意事项

1. 本环境 Write 工具写 `.yaml` 会触发校验缺陷，可用"先写 `.txt` 再重命名"规避。
2. 本环境禁用 CMD，命令统一用 PowerShell（如 `Invoke-RestMethod` 探活）。
3. 禁止提交 `.env`、密钥、`target/`、`node_modules/`、数据库数据目录。

## 契约偏差提请（已处理）

原提请：`deployment.md` §5/§9 与 `architecture.md` §3 关于"`compose.yaml` 为空占位、Dockerfile 尚未创建"的描述，以及 `.env.example` 中"尚未配置 proxy"等表述，已随本轮交付而过时。
**处理结果（2026-10-31）**：部署使用文档已由项目负责人按实测结果重写（后并入 plans/环境配置与部署指南.md），按实测结果重写（Docker 一键全栈、双 `.env` 配置、端口覆盖、日常开发循环、故障排查、逐项验证记录）；架构文档的同步修订已随 plans 体系落地。

## 本轮不做

业务代码/路由改动；既有迁移改写；`project/docs/` 契约修改；新依赖引入/升级；CI/CD；K8s/云平台/TLS 网关；真实模型与学校系统容器化；种子数据；压测；任何伪造的构建/运行/健康检查结论。

## AI 服务与密钥

`compose.yaml` 多了第 5 个服务 `ai`（容器 `upcat-ai`，Python FastAPI + LangGraph）：

- **不映射宿主端口**，只在 `upcat` 网络内可达；前端永远不直连它。
- 调用链：`浏览器 → /api/v1/ai/chat/stream（Rust，鉴权/落库）→ ai:8000/internal/chat/stream → DeepSeek`。
- 检索回调 Rust `POST /api/v1/internal/tools/rag`，带 `X-Internal-Token`；未配置 `INTERNAL_TOKEN` 时该接口 503。

配置（`project/deploy/.env`，复制 `.env.example` 后填写）：

```
LLM_BASE_URL=https://api.deepseek.com/v1
LLM_MODEL=deepseek-chat
LLM_API_KEY=sk-...            # 未填时对话只回"引擎未配置"提示，其他功能不受影响

# 向量化（Rust 侧直连，可与对话供应商不同）
AI_BASE_URL=https://api.siliconflow.cn/v1
AI_API_KEY=sk-...
AI_EMBEDDING_MODEL=BAAI/bge-m3
AI_EMBEDDING_DIMENSIONS=1024   # 必须与 document_chunks.embedding 列一致
RAG_MIN_SCORE=0.45             # 向量相关性门槛（余弦），0 关闭；同一文档只留最高分片段

INTERNAL_TOKEN=<openssl rand -hex 16>
```

改完 `docker compose -f project/deploy/compose.yaml up -d ai backend` 即可生效（只重启这两个）。

配好 `AI_*` 后，老语料不需要「先归档再重新入库」：打开 `/admin/knowledge` 点**补齐向量**，
或直接调 `POST /api/v1/admin/documents/embeddings/backfill`。它只写 `embedding` 三列，
不重切分、不改文档状态，幂等可重复执行（`remaining > 0` 时再点一次）。

> 检索是**向量 + 关键词 RRF 融合**（`mode=hybrid`），不是纯向量：小语料下纯余弦会把
> 「宿舍熄灯」召回成无关文档，融合后精确词与同义表述都能命中。

自检：

```bash
docker exec upcat-ai python -c "import urllib.request,json;print(json.load(urllib.request.urlopen('http://127.0.0.1:8000/health')))"
docker compose -f project/deploy/compose.yaml logs --no-log-prefix ai | tail
```
