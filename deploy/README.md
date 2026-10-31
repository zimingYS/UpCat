# CampusLife 容器化交付说明（deploy/）

> 特性：`docker_configuration`。文档基线：`spec.md` / `design.md` / `tasks.md`（`.codeartsdoer/specs/docker_configuration/`）。

## 交付物

| 文件 | 作用 |
|---|---|
| `deploy/Dockerfile.backend` | 后端多阶段镜像（builder 编译 release；runtime 仅二进制、非 root） |
| `deploy/Dockerfile.frontend` | 前端多阶段镜像（build → `dist/`；serve 为非 root Nginx） |
| `deploy/compose.yaml` | 全栈编排（开发/基础层），`include` 复用数据库沙箱 |
| `deploy/compose.prod.yaml` | 生产覆盖层（固定镜像、非 root、只读 + tmpfs、不暴露 DB 端口） |
| `project/backend/.dockerignore` | 后端构建上下文治理（保留 `migrations/`） |
| `project/frontend/.dockerignore` | 前端构建上下文治理 |
| `project/frontend/nginx/default.conf` | 静态服务配置（SPA 回退 + `/api` 反代 + 缓存） |

> 说明（偏离 C6 默认）：Nginx 配置放在**前端构建上下文内**（`project/frontend/nginx/default.conf`），
> 因为 Docker `COPY` 只能读取构建上下文内的文件，`deploy/nginx/` 无法被 `project/frontend` 上下文的镜像 COPY。
> Dockerfile 仍按 C6 默认放在 `deploy/`。

## 运行命令

```powershell
# 仅数据库沙箱（沿用既有，语义不变）
docker compose --env-file project/backend/database/.env -f project/backend/database/compose.yaml up -d

# 全栈（开发/基础层）
docker compose -f deploy/compose.yaml up -d

# 全栈（生产覆盖层：使用已构建镜像，不重新构建）
docker compose -f deploy/compose.yaml -f deploy/compose.prod.yaml up -d --no-build

# 状态 / 日志 / 停止
docker compose -f deploy/compose.yaml ps
docker compose -f deploy/compose.yaml logs --no-log-prefix
docker compose -f deploy/compose.yaml down
```

若 Compose 版本不支持 `include`，退化为多文件叠加：

```powershell
docker compose -f project/backend/database/compose.yaml -f deploy/compose.yaml up -d
```

## 命名约定与互斥

| 项 | 值 |
|---|---|
| 服务名 | `db`（来自 include）、`backend`、`frontend` |
| 容器名 | `campuslife-db`、`campuslife-backend`、`campuslife-frontend` |
| 网络 | `campuslife` |
| 卷 | `campuslife_pgdata`（沿用沙箱） |
| 镜像 | `campuslife-backend:0.1.0`、`campuslife-frontend:0.1.0`（固定标签，禁 `latest`） |

**互斥提示：** 数据库容器名固定为 `campuslife-db`，因此"仅数据库沙箱"与"全栈编排"**不能同时运行**，二者共享同一数据库服务。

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

## 已知限制与阻塞声明

| 类别 | 结论 |
|---|---|
| 静态检查通过 | Dockerfile 多阶段/固定标签/非 root、`.dockerignore` 范围、SPA 回退与 `/api` 反代规则存在 |
| 本地构建通过 | 后端 `cargo build --release --locked`；前端 `npm run build` |
| 容器实测通过 | **无**（未执行） |
| 阻塞/未执行 | `docker build`、`compose up`、健康检查与启动顺序、镜像体积/缓存实测、端到端联调、非 root/只读生效验证 —— **原因：`dockerDesktopLinuxEngine` 不可达（Docker Desktop 未运行）** |

> 未执行项不得报告为"已通过"。daemon 恢复后按 `tasks.md` S8.1–S8.6 逐项补测。

## 待确认决策点（保持"待确认"，未擅自定稿）

C1 镜像命名/仓库；C2 对外端口；C4 前端静态托管方式；C5 是否纳入 DB 容器（当前**已纳入**并复用沙箱）；C6 编排/Dockerfile 位置（当前 `deploy/`，Nginx 配置例外见上）；C7 前端 API 寻址（当前**反代 `/api`**）；C8 基础镜像具体版本与 runtime 变体（当前 Rust `1.89-slim-bookworm`、Node `24-bookworm-slim`、Nginx `nginxinc/nginx-unprivileged:1.27-alpine`）；C9 依赖缓存方式（分层复制清单 + 占位源码编译）；C10 生产资源上限/重启策略；C11 开发热重载；C12 是否引入健康等待脚本；后端健康检查宽限期；生产密钥来源；D13 部署平台与域名/HTTPS。

## 工程注意事项

1. 本环境 Write 工具写 `.yaml` 会触发校验缺陷，可用"先写 `.txt` 再重命名"规避。
2. 本环境禁用 CMD，命令统一用 PowerShell（如 `Invoke-RestMethod` 探活）。
3. 禁止提交 `.env`、密钥、`target/`、`node_modules/`、数据库数据目录。

## 契约偏差提请（本轮不改 `project/docs/`，需单独评审）

`deployment.md` §5/§9 与 `architecture.md` §3 关于"`compose.yaml` 为空占位、Dockerfile 尚未创建"的描述，以及 `.env.example` 中"尚未配置 proxy"等表述，已随本轮交付而过时；按 `development-rules.md` §13、`task-board.md` §8.3，须先提请更新契约并评审。

## 本轮不做

业务代码/路由改动；既有迁移改写；`project/docs/` 契约修改；新依赖引入/升级；CI/CD；K8s/云平台/TLS 网关；真实模型与学校系统容器化；种子数据；压测；任何伪造的构建/运行/健康检查结论。