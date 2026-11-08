# CampusLife 后端（project/backend）

> Rust 2024 + Axum 0.8 + Tokio + SQLx 0.9（运行时 API，无编译期数据库依赖）+ PostgreSQL 16/pgvector。

## 1. 架构分层

```text
src/
├── main.rs                # 二进制入口：装配 State、启动迁移、可选 MIGRATE_ONLY 模式
├── lib.rs                 # 库根：模块声明 + 集成测试入口
├── config.rs              # 环境配置加载，fail-fast（DATABASE_URL 必填）
├── error.rs               # AppError/ErrorCode；RepoError → AppError 统一映射（repo_error_to_app）
├── state.rs               # AppState：连接池 + 各 Service 装配
├── seed.rs                # 演示数据装载（幂等，SEED_DEMO_ON_START 控制）
├── api/                   # HTTP 层：Handler 只做参数提取/校验/鉴权上下文/响应转换
├── application/           # 用例编排：业务流程与授权判定，不依赖 axum/sqlx
├── domain/                # 领域模型与规则；ports.rs 集中定义全部仓储/Provider 端口（trait）
└── infrastructure/        # 外部能力实现：SQLx 仓储、密码哈希、令牌、AI/Embedding、文件存储
    └── db_error.rs        # SQLx 错误 → RepoError 统一映射（map_db_error / map_db_error_conflict）
```

**错误模型**：`RepoError`（domain/ports.rs）→ `repo_error_to_app()` → `AppError`。数据库详情只进
`tracing::error!` 日志，不返回客户端（500 脱敏）；连接层失败 → 503；约束冲突 → 409（业务包装器
再翻译为具体校验文案，如「名称已存在」）。

**分层铁律**：api 不写 SQL、不直接碰 `state.db`；application 不 import axum/sqlx；domain 不依赖
任何外部框架。新增仓储端口一律进 `domain/ports.rs`，实现在 `infrastructure/`。

## 2. 已实现模块

| 模块 | 内容 |
|---|---|
| 认证权限 | 登录/注册/验证码/登出/会话；Bearer 中间件 + AuthContext；角色范围 student/teacher/admin |
| 院校库 | 院校/专业/录取分数 CRUD、标签绑定、学生收藏 |
| 求职 | 职位 CRUD、发布/关闭、分面检索、状态机 |
| 知识库 RAG | 文档上传/解析/切分/向量化（可选）、关键词兜底检索、重新入库 |
| 通知/标签/学习目标 | 消息列表已读、标签字典、study_targets |
| 管理端 | 用户管理、文档统计、聚合看板 |
| Ingestion worker | 解析 → 切分 → 向量化后台流水线（INGESTION_WORKER_ENABLED） |

接口清单以 `../docs/contract/openapi.yaml` 为准（43 个路由操作）；`../docs/contract/check_routes.py`
可与 `src/api/router.rs` 双向比对。

## 3. 配置

`DATABASE_URL` 必填（缺失时非 0 退出）。其余均有安全默认值，常用项：

| 变量 | 默认 | 说明 |
|---|---|---|
| `APP_HOST` / `APP_PORT` | `127.0.0.1` / `8080` | 监听地址（容器内必须 `0.0.0.0`） |
| `APP_ENV` | `development` | `production` 时默认关闭演示种子 |
| `SEED_DEMO_ON_START` | 非 production 为 true | 启动装载演示数据（幂等） |
| `AUTH_TOKEN_TTL_SECONDS` | `86400` | 会话令牌有效期 |
| `AUTH_ARGON2_*` | `m=19456,t=2,p=1` | Argon2id 参数 |
| `CAPTCHA_ENABLED` | true | 登录验证码开关 |
| `MAX_DOCUMENT_SIZE_MB` / `MAX_REQUEST_BODY_MB` | 20 / 25 | 上传与请求体上限 |
| `CHUNK_MAX_CHARS` / `CHUNK_OVERLAP_CHARS` / `CHUNK_MIN_CHARS` | 1000 / 120 / 50 | 切分参数 |
| `INGESTION_WORKER_*` | 见 config.rs | worker 并发/心跳/重试 |
| `AI_BASE_URL` / `AI_API_KEY` / `AI_CHAT_MODEL` / `AI_EMBEDDING_MODEL` / `AI_EMBEDDING_DIMENSIONS` | 空 | 模型服务（OpenAI 兼容）；不配则检索走关键词兜底 |
| `STORAGE_ROOT` | `./storage` | 语料文件存储目录（须持久化） |
| `CORS_ALLOWED_ORIGINS` | 空 | 额外跨域白名单 |
| `MIGRATE_ONLY` | 空 | `1`/`true` 时只执行迁移后退出（同步工作流用） |

本地开发复制 `.env.example` 为 `.env` 填写（`.env` 不入库）。

## 4. 本地运行

```powershell
cd project/backend
cp .env.example .env   # 填 DATABASE_URL 等
cargo run              # 监听 127.0.0.1:8080
```

推荐直接用仓库根的统一工作流（自动起数据库、构建、迁移）：

```powershell
.\project\scripts\sync.ps1            # 全栈
.\project\scripts\sync.ps1 -Action db-sync   # 只同步数据库
```

## 5. 数据库迁移

- 唯一入口：启动时 `sqlx::migrate!("./migrations")`（编译期嵌入二进制，**改 SQL 必须重建镜像**）。
- 14 个迁移；`0010/0011` 为重构升级（新增表 + 清理旧表），须与重构代码同批合并。
- 独立迁移模式：`MIGRATE_ONLY=1` 启动只跑迁移并退出，失败即非 0 码（`project/scripts/sync.ps1` 的
  db-sync 用它做 fail-fast）。
- 排障：`docker logs campuslife-backend | grep 迁移`；核对
  `SELECT version, success FROM _sqlx_migrations ORDER BY version;`。详见 `../deploy/README.md`。

## 6. 测试与质量门槛

```powershell
cargo fmt --all --check                  # 格式
cargo clippy --all-targets -- -D warnings
cargo test --locked                      # 约 49 个用例
```

- 集成测试（`tests/`）**不依赖真实数据库**：`DATABASE_URL` 指向本机未监听端口，验证「数据库
  不可用」降级行为；需要真实 PostgreSQL 的用例以 `#[ignore]` 标注。
- 以上三项与前端检查共同构成 CI 门槛（`.github/workflows/ci.yml`），PR 必须全绿。

## 7. 镜像

多阶段构建（`project/deploy/Dockerfile.backend`）：builder 用 `rust:1.98-slim-bookworm`（sqlx 0.9 MSRV
下限 1.94），runtime 为 `debian:bookworm-slim` 非 root（uid 10001）。占位编译层防 mtime 陷阱，
改 Dockerfile 时勿改回 `src/main.rs` 占位。构建验证红线：日志须出现 `Compiling backend v0.1.0`。
