# 升学猫 UpCat 后端（project/backend）

> Rust + Axum + Tokio + SQLx + PostgreSQL/pgvector + Redis。智慧校园升学就业系统的业务后端：三端角色路由、RAG 知识库、职位闭环、简历审核、师生咨询、WebSocket 实时通知与 AI 对话 SSE 代理。

## 已实现（2026-11，与 `project/docs/项目介绍.md` 落地状态核对一致）

### 分层架构

- `api/`：HTTP Handler 只做参数提取、校验、鉴权上下文读取、调用应用服务与响应转换；`/api/v1` 前缀、`x-request-id`、TraceLayer、CORS 白名单、请求体上限、统一 404。
- `application/`：用例编排与业务流程。
- `domain/`：核心业务实体、状态与规则；**不依赖 axum/sqlx/argon2**（端口定义于 `domain/ports.rs`）。
- `infrastructure/`：SQLx 仓储、Argon2id 密码哈希、不透明令牌会话、模型 Provider、Embedding、文件解析、检索与存储。
- `worker/`：知识库入库异步任务（解析 → 切分 → 向量化；无 AI 配置时只切分，检索走关键词兜底）。

### 业务能力

- 认证与权限：服务端会话 + 不透明令牌（仅存指纹）、Argon2id 密码哈希、图形验证码、三端角色路由（student/teacher/admin）。
- 院校专业库 / 标签 / 知识库 / 职位闭环 / 账号与学生名单管理。
- 资讯文章（`articles` + `article_tags`）：草稿 / 发布 / 下架状态机、分类筛选、Markdown 正文。
- 简历审核（管理端）：待审优先列表、审核链时间线、通过 / 退回（退回强制填意见），单事务防并发。
- 分析报告：`rule` 引擎（大盘 + 简历实时聚合 → Markdown 模板），状态 `pending/running/done/failed`。
- 智能体运行监控：只读 `agent_runs`，`node_stats` 解析为节点链路时间线。
- RAG 向量检索：硅基流动 `BAAI/bge-m3`（1024 维）+ pgvector HNSW；**向量 + 关键词 RRF 融合**（`mode=hybrid`）；存量语料一键「补齐向量」。
- 平台运维：6 个健康探针并发、缓存键扫描与清理（限 `upcat:` 前缀）、系统信息（版本 / 依赖版本 / 在线连接数）。
- AI 对话：SSE 代理 `/api/v1/ai/chat/stream` → Python `ai-service`（FastAPI + LangGraph）；逐 token 上屏、会话与消息落库、每轮写 `agent_runs`；Python 只产事件流不写业务表。
- Redis 热点缓存（大盘与职位分面，TTL 60s + 写操作失效；未配置 `REDIS_URL` 自动降级直连数据库）。
- WebSocket 实时通知：一次性票据换连接（令牌不进 URL）、事件信封 `{type,event_id,seq,ts,payload}`、90s 心跳、按用户定向投递。
- 师生咨询：`consultations` + `consultation_messages`（迁移 0021）、双向已读水位聚合（不落计数器）。
- 演示种子数据：`SEED_DEMO_ON_START` 启动装载（幂等；默认 `APP_ENV != production` 开启）。

## 数据库迁移

- `migrations/` 共 20 个文件（编号至 0023），覆盖重构后的 20 张业务表 + LangGraph 状态持久化内部表。
- 迁移由 `sqlx::migrate!("./migrations")` **编译期嵌入二进制**，启动时按版本顺序在事务内自动执行；不存在"仅迁移"运行形态，改迁移须重建镜像。
- 演示数据由种子机制装载（幂等）；装载失败仅告警不阻断启动，可用 `cargo run --bin seed_demo` 重试。

## 本地数据库沙箱

`project/backend/database/compose.yaml`（PostgreSQL + pgvector，镜像 `pgvector/pgvector:pg16`）：

```powershell
# 仓库根目录
docker compose --env-file project/backend/database/.env -f project/backend/database/compose.yaml up -d
docker compose -f project/backend/database/compose.yaml ps   # 期望 healthy
```

凭据经 `database/.env` 提供（占位 `change_me`，`database/.env.example` 为可提交样例）。

## 运行

```powershell
cd project/backend
cp .env.example .env   # 按需填写 DATABASE_URL 等
cargo run
```

默认监听 `127.0.0.1:8080`；未提供 `DATABASE_URL` 时以非 0 退出。健康检查：`curl http://localhost:8080/api/v1/health`。

## 验证命令

```powershell
cargo fmt --all --check
cargo check --locked
cargo test --locked
# 需真实沙箱的集成用例（tests/ 下 auth_api/captcha_api/dashboard_api/health_api/knowledge_api/register_api）
cargo test --locked --test auth_api -- --ignored
```

## 已知限制（2026-11 现状）

- 未落地（对齐 `project/docs/项目介绍.md` ⏳ 清单）：多 Agent 分工与动作卡片（`/ai/confirm`）、报告 `llm` 引擎、PDF/Word 结构化解析、学生端简历 CRUD 与投递/面试/Offer 业务流；差距清单见 `project/docs/rebuild/08-后续使用与完善路线.md` §0。
- AI 对话依赖 `project/ai-service` 与 `LLM_API_KEY`；未配置时 `/api/v1/ai/chat/stream` 返回「引擎未配置」降级提示，不报 5xx。
- 向量化依赖 `AI_*` 配置；未配置时入库仍会切分，检索降级为关键词匹配。
- `/api/v1/health` 是进程级探针，不反映 schema 状态；迁移排障见 `project/deploy/README.md`「数据库迁移排障」。