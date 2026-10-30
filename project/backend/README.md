# CampusLife 后端（project/backend）

> Rust + Axum + Tokio + SQLx + PostgreSQL/pgvector。当前实现**基础框架 + 健康检查 API**（`backend_foundation` 阶段），业务 API 尚未实现。

## 已实现（本轮）

- 库结构：`lib.rs` 声明 `api`/`application`/`domain`/`infrastructure`/`worker`/`config`/`error`/`state`。
- 配置加载与 fail-fast：`src/config.rs`（`DATABASE_URL` 必填，缺失时报明项名并以非 0 退出，不 panic）。
- 统一响应包络与错误模型：`src/error.rs`（成功/错误包络、业务码与 HTTP 状态码映射，字段对齐 `project/docs/api.md` 1.2/1.3/1.4）。
- 共享状态：`src/state.rs`（配置 + 惰性连接池，数据库不可用时仍可启动）。
- 路由与中间件：`src/api/router.rs`、`src/api/middleware.rs`（`/api/v1` 前缀、`x-request-id`、TraceLayer、CORS 白名单、请求体上限、统一 404）。
- 健康检查：`GET /api/v1/health`（200，不访问数据库）、`GET /api/v1/health/database`（数据库不可用时 503 `SERVICE_UNAVAILABLE`）。
- 迁移机制：`src/infrastructure/database.rs`（`sqlx::migrate!("./migrations")`）；首个迁移 `migrations/0001_core_entities.sql`（学校、校区、账号、角色与授权范围、学生资料）。
- 测试：配置/错误/状态/中间件单元测试，以及 `tests/health_api.rs` HTTP 集成测试（无数据库降级）。

## 运行

```powershell
cd project/backend
cp .env.example .env   # 按需填写 DATABASE_URL 等
cargo run
```

默认监听 `127.0.0.1:8080`；未提供 `DATABASE_URL` 时以非 0 退出并提示缺失项。

## 验证命令

```powershell
cargo fmt --all --check
cargo check --locked
cargo check --offline
cargo test --locked
```

## 数据库迁移

- 来源唯一：启动时若数据库可达则执行 `sqlx::migrate!("./migrations")`；失败记录原因但不静默忽略。
- 迁移文件命名：`0001_core_entities.sql`（编号命名仍待后端负责人统一确认）。
- **迁移真实执行验证需真实 PostgreSQL**；当前环境无可用数据库，此项标记为**阻塞/未执行**，未伪报通过。

## 本轮不做（Out of Scope）

认证/个人信息、课程/日程、报修、知识库/文档、AI 助手/对话、公告/通知/清单/管理统计/Agent 配置与评测 API；业务表完整物理建模与索引；文件上传、文档解析、Embedding 与 pgvector 向量列/索引；SSE；`GET /api/v1/system/info`；前端任何改动。

## 待确认决策点

认证模型（D07）、Token 机制与撤销（D08）、Embedding 维度与模型（D02）、是否引入 zhparser（D02b）、是否采用 SSE、单校/双校范围（D03）、上传存储方式（D09）、部署平台与域名/HTTPS（D13）、`CORS_ALLOWED_ORIGINS` 具体来源、迁移编号与执行方式、`compose.yaml` 镜像与账号、连接池默认值、`AI_*` 是否解析校验。

## 已知限制

- 无数据库环境：`/api/v1/health` 返回 200、`/api/v1/health/database` 返回 503，属降级行为，不代表真实服务连通。
- 未接入任何模型服务，`AI_*` 仅预留。
- `database/compose.yaml` 仍为空占位（待部署阶段补齐）。
- 依赖已冻结，本轮未新增任何 crate。