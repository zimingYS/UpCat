# 后端基础框架与基础 API 需求规格

> **特性标识：** backend_foundation
> **文档类型：** 需求规格（Spec，"做什么"，不含实现细节）
> **契约基线：** `project/docs/api.md`、`architecture.md`、`database.md`、`development-rules.md`、`task-board.md`、`open-decisions.md`、`testing.md`、`deployment.md`
> **对应后端路线：** `task-board.md` 的 B1（BE01–BE05）及其前置的 B0 事实性修正
> **本轮结论：** 先交付"可运行、可编译、可测试"的基础框架与 P0 健康检查 API；业务 API 一律延后

---

# 1. 组件定位

## 1.1 核心职责

本组件负责搭建 CampusLife 后端服务的基础框架与基础 API，实现"进程可启动、配置可校验、请求可追踪、错误可统一、数据库可连通、迁移可执行"的最小可运行底座。

## 1.2 核心输入

1. 进程启动时的环境变量与 `.env` 配置：来自部署环境的 `DATABASE_URL`、监听地址/端口、日志级别、文件存储与上传上限等（来源：部署机器环境变量；内容：运行参数）。
2. 客户端对基础 API 的 HTTP 请求：`GET /api/v1/health`、`GET /api/v1/health/database`（来源：前端、运维探针、测试；内容：无请求体）。
3. 数据库连通性与迁移状态：来自 PostgreSQL + SQLx 的连接结果与迁移执行结果（来源：数据库；内容：连接可用性、迁移版本号）。
4. 上游构建/检查指令：`cargo fmt --all --check`、`cargo check --locked`、`cargo check --offline`、`cargo test --locked`（来源：开发者/CI；内容：编译与测试触发信号）。

## 1.3 核心输出

1. 返回给调用方的统一 JSON 响应：`success`、`code`、`message`、可选 `details`、`request_id`（目标：所有基础 API 调用方）。
2. 统一错误响应：不可预期错误不返回 SQL、堆栈、连接串、密钥或内部路径（目标：所有调用方）。
3. 结构化运行日志：启动、配置校验、请求处理、数据库连通性等事件的 tracing 日志，携带 `request_id`（目标：运维/排障）。
4. 数据库 schema 变更：通过 SQLx migration 在目标数据库上创建核心主体结构（目标：PostgreSQL）。
5. 进程退出信号：配置缺失或关键依赖不可用时 fail-fast 退出并给出可读原因（目标：部署脚本/运维）。

## 1.4 职责边界

**本轮明确负责（In Scope）：**

1. 配置加载与 fail-fast 校验（对应 BE02）。
2. 共享应用状态装配（对应 BE03）。
3. 路由装配、请求追踪、统一错误映射（对应 BE04）。
4. `GET /api/v1/health` 与 `GET /api/v1/health/database`（对应 BE05）。
5. 数据库连接池与 SQLx migration 机制、首个 migration（对应 BE06/BE07 的机制部分）。
6. 必要的 B0 事实性修正（见 1.4.1）。

**本轮明确不负责（Out of Scope，延后到后续阶段）：**

1. 认证与个人信息 API（`/auth/login`、`/auth/logout`、`/me`、`/me/dashboard`）→ 延后至 B3。
2. 课程与日程 API（`/semesters/*`、`/schedule/*`、`/courses*`、导入任务）→ 延后至 B4。
3. 报修 API（`/repair-categories`、`/repairs*`、`/admin/repairs*`）→ 延后至 B5。
4. 知识库与文档 API（`/admin/documents*`、`/admin/knowledge/*`）→ 延后至 B6。
5. AI 助手与对话 API（`/assistant/*`、`/conversations*`、`/messages/*/feedback`）、Agent 工具与待确认动作 → 延后至 B7。
6. 公告、通知、清单、管理端统计、Agent 配置与评测 API → 延后至 B8。
7. 业务表的完整物理建模与索引落地（课表、工单、文档、对话等）→ 由对应阶段负责；本轮数据库仅落 B2/BE07 范围内的核心主体机制。
8. 文件上传处理、文档解析、Embedding、pgvector 向量列与索引 → 未决（见第 7 章），本轮不做。
9. 前端任何改动。
10. 任何伪造规章内容、依据、测试结果或"已上线"结论。

**禁止项（防止职责蔓延）：**

1. 禁止在基础框架中实现任何业务规则（如课表冲突、工单状态机）。
2. 禁止在 Handler 中直接拼接 SQL、承载业务编排或创建数据库连接池。
3. 禁止把数据库实体直接作为公开 API 响应。
4. 禁止用固定假数据冒充真实业务数据。
5. 禁止在日志、响应或文档中输出密钥、连接串、Token 或学生隐私数据。

### 1.4.1 需先修正的事实性问题（作为本轮验收前置条件）

> 以下为基于仓库现状复核确认的偏差，属于"必须先修正的事实性问题"，应作为本轮交付内容的一部分。

1. `project/backend/src/infrastructure/moc.rs` 命名疑为 `mod.rs` 笔误：应修正为合法模块入口，避免模块目录缺少声明。
2. `project/backend/src/lib.rs` 为空且未声明任何模块：应声明 `config`、`error`、`state`、`api`、`application`、`domain`、`infrastructure`、`worker` 等模块，使库可被 `cargo check` 编译。
3. `project/backend/src/main.rs` 仅 `println!("Hello, world!")`：应改为启动异步运行时、加载配置、装配状态、启动 HTTP 服务的最小入口。
4. `project/backend/migrations/此部分是数据库迁移` 为 0 字节且文件名非法：该占位文件使 `sqlx migrate` 无法识别，应在首个合法 migration 建立时移除/替换为递增编号文件（如 `0001_*.sql`）。
5. `project/backend/database/compose.yaml` 为 0 字节：本地数据库编排不可用，应在部署阶段补齐或明确标注为待办（本轮可标注，不强制交付）。
6. `project/backend/src/api/router.rs` 等目标文件尚未创建（`task-board.md` 已标注为"目标文件"）：本轮需创建路由装配入口。

---

# 2. 领域术语

**基础框架（Backend Foundation）**
: 指后端服务在承载任何业务之前必须具备的运行底座，包含配置、状态、路由、日志、错误、健康检查与迁移机制。

**应用状态（Application State）**
: 指在进程内被所有 Handler 共享的只读运行依赖集合（如数据库连接池、配置实例），由启动流程集中装配，Handler 不得自行创建。

**配置项（Configuration Item）**
: 指通过环境变量或 `.env` 提供给后端的运行参数，具有名称、来源、是否必填与默认值等属性。

**必需配置（Required Configuration）**
: 指缺失时进程必须拒绝启动并给出可读原因的配置项；其缺失属于 fail-fast 场景。

**统一响应包络（Unified Response Envelope）**
: 指所有普通 JSON API 共用的外层结构 `success / code / message / data / request_id`，与 `project/docs/api.md` 第 1.2、1.3 节一致。

**业务码（Business Code）**
: 指在统一响应包络 `code` 字段中返回的语义化字符串标识，与 HTTP 状态码协同表达错误语义。

**请求追踪标识（request_id）**
: 指用于串联一次请求全过程日志与响应的唯一标识，客户端可携带，服务端缺失时生成，并在响应中回显。

**迁移（Migration）**
: 指通过 SQLx migrations 维护、编号递增、可在干净数据库按顺序执行的数据库结构变更脚本。

**学校隔离（School Isolation）**
: 指与学校/校区相关的数据必须带明确归属或适用范围，服务端据此执行数据可见性约束的业务原则。

---

# 3. 角色与边界

## 3.1 核心角色

1. 前端开发者：通过基础 API 与契约消费后端状态，依据 `project/docs/api.md` 对接。
2. 运维/部署人员：负责配置环境变量、启动服务、探活与排障。
3. 测试员：验证健康检查、错误码、配置校验、无数据库时的降级行为。
4. 项目负责人/后端：维护基础框架与公共契约，审核公共文件变更。

## 3.2 外部系统

1. PostgreSQL（含 pgvector 扩展，目标态）：本组件与其建立连接、执行迁移、探测连通性。
2. 上游构建/检查工具链（cargo、rustfmt）：触发编译、格式检查与测试。
3. 前端静态服务 / API 网关（目标态）：将 `/api/v1/*` 请求转发至本组件，并执行 CORS 约束。
4. 大模型与 Embedding 服务（外部 Provider，目标态）：本轮不接入；配置项可预留，缺失不影响本轮启动（见第 7 章决策点）。

## 3.3 交互上下文

```plantuml
@startuml
skinparam componentStyle rectangle

actor "前端开发者/前端应用" as FE
actor "运维/部署人员" as OPS
actor "测试员" as QA

rectangle "CampusLife 后端基础框架\n(Backend Foundation)" as CORE

database "PostgreSQL\n(+pgvector 目标态)" as DB
component "构建/检查工具链\n(cargo / rustfmt)" as CI

FE --> CORE : 调用 GET /api/v1/health\nGET /api/v1/health/database
OPS --> CORE : 提供配置/启动/探活
QA --> CORE : 验证健康检查与错误码
CI --> CORE : cargo check / test / fmt
CORE --> DB : 连接池 / 迁移 / 连通性探测
CORE ..> FE : 统一 JSON 响应 + request_id
CORE ..> OPS : 结构化日志 / 启动失败原因
@enduml
```

> 说明：图中"模型/Embedding 服务"本轮未接入，故不纳入上下文；其接入决策见第 7 章。

---

# 4. DFX 约束

## 4.1 性能

1. `GET /api/v1/health` 在进程就绪后，其处理不得依赖数据库往返，P95 响应时间应当 ≤ 50ms（本地开发机基线）。
2. `GET /api/v1/health/database` P95 响应时间应当 ≤ 500ms；探测须带超时，禁止无限等待。
3. 单个后端进程在空闲态内存占用应当 ≤ 200MB（开发基线，可作为提示线而非硬门禁）。
4. 编译检查 `cargo check --locked` 在依赖已缓存环境下应当可离线完成（`--offline`）。

## 4.2 可靠性

1. 当数据库不可用时，进程应当仍可启动，`/health` 返回 200，`/health/database` 返回 503，禁止 panic 或崩溃。
2. 配置缺失时进程应当 fail-fast，退出码非 0，且输出可读的缺失项说明。
3. 服务启动应当幂等：重复启动不得产生互相冲突的迁移执行。

## 4.3 安全性

1. 基础 API 本轮为公开读接口，但响应与日志禁止包含数据库连接串、API Key、Token、内部文件路径或堆栈。
2. 密钥与凭证只能来自后端环境变量，禁止进入 Git、前端包、日志或文档。
3. 错误响应不得向客户端泄露 SQL 语句或内部实现细节。

## 4.4 可维护性

1. 所有请求日志必须携带 `request_id`，并至少包含方法、路径、状态码、耗时。
2. 日志级别应可通过 `RUST_LOG` 配置；默认级别应当可用且不产生明显噪声。
3. 公共文件（`Cargo.toml`、`main.rs`、`state.rs`、`api/`、统一错误响应）变更须由项目负责人审核（对齐 `task-board.md` 8.3）。

## 4.5 兼容性

1. API 前缀固定 `/api/v1`，破坏性变更须升级版本号，不得静默改变既有字段语义（对齐 `api.md` 第 1.1 节）。
2. 迁移一旦在共享环境执行不得改写，修正须通过新 migration 完成（对齐 `database.md` 第 8 章）。

---

# 5. 核心能力

> 本章描述本组件对外提供的业务能力。所有验收条件采用"当[场景]时 → 系统应[行为]"表述。

## 5.1 服务启动与配置装配

### 5.1.1 业务规则

1. **必需配置 fail-fast**：系统必须在启动阶段读取并校验必需配置项，缺失或非法时拒绝启动。
   a. 验收条件：当缺失必需配置（例如数据库连接地址）时 → 系统应以非 0 退出码终止，并输出明确的缺失项名称与修复提示，不进入监听状态。
2. **默认值填充**：未提供的可选配置项必须使用约定的安全默认值。
   a. 验收条件：当未提供监听端口配置时 → 系统应使用默认端口启动，并在启动日志中记录实际生效值。
3. **配置只读集中装配**：配置实例在启动后必须只读，并由统一入口装配进应用状态。
   a. 验收条件：当 Handler 需要配置时 → 应通过共享状态读取，禁止 Handler 自行重新读取环境变量或创建连接池。
4. **禁止硬编码密钥**：任何密钥、凭证不得以硬编码形式出现在源码或提交文件中。
   a. 验收条件：当源码或提交内容被检查时 → 不应存在明文密钥/连接串（示例占位符除外）。

**配置项清单（环境变量名、必填/默认、缺失输入标记）：**

| 配置项 | 来源 | 本轮必填 | 默认值 | 说明/缺失输入标记 |
|---|---|---|---|---|
| `APP_ENV` | 环境变量 | 否 | `development` | 运行环境标识 |
| `APP_HOST` | 环境变量 | 否 | `127.0.0.1` | 监听地址 |
| `APP_PORT` | 环境变量 | 否 | `8080` | 监听端口 |
| `RUST_LOG` | 环境变量 | 否 | `info,tower_http=info` | 日志级别 |
| `DATABASE_URL` | 环境变量 | **是** | 无 | 缺失即 fail-fast；【缺失输入】具体连接串由部署方提供 |
| `DATABASE_MAX_CONNECTIONS` | 环境变量 | 否 | 待定（建议 10） | 【缺失输入】待确认 |
| `DATABASE_CONNECT_TIMEOUT_SECONDS` | 环境变量 | 否 | 待定（建议 5） | 【缺失输入】待确认 |
| `STORAGE_ROOT` | 环境变量 | 否 | `./storage` | 本轮不产生实际存储使用 |
| `MAX_DOCUMENT_SIZE_MB` | 环境变量 | 否 | `20` | 与 `api.md` 第 12 节一致，本轮预留 |
| `MAX_IMAGE_SIZE_MB` | 环境变量 | 否 | `5` | 与 `api.md` 第 12 节一致，本轮预留 |
| `CORS_ALLOWED_ORIGINS` | 环境变量 | 否 | 待定 | 【缺失输入】开发/演示允许来源待确认 |
| `AI_PROVIDER` / `AI_BASE_URL` / `AI_API_KEY` / `AI_CHAT_MODEL` / `AI_EMBEDDING_MODEL` / `AI_EMBEDDING_DIMENSIONS` / `AI_REQUEST_TIMEOUT_SECONDS` | 环境变量 | 否（本轮） | 无 | 【缺失输入】本轮不接入模型，是否解析校验待确认（见第 7 章） |

> 配置变量命名以最终配置实现为准，交付时应同步创建 `.env.example`（可提交）并在 `.gitignore` 中确保 `.env` 被忽略。

### 5.1.2 交互流程

```plantuml
@startuml
actor "运维/部署人员" as OPS
participant "后端进程" as APP
participant "PostgreSQL" as DB

OPS -> APP : 提供环境变量并启动
APP -> APP : 加载并校验配置
alt 必需配置缺失/非法
    APP --> OPS : 输出缺失项说明并以非0退出
else 配置合法
    APP -> DB : 初始化连接池（可达时）
    APP -> DB : 执行待运行迁移
    APP --> OPS : 记录启动日志（含生效配置）
    APP -> APP : 开始监听 HTTP
end
@enduml
```

### 5.1.3 异常场景

1. **必需配置缺失**
   a. 触发条件：`DATABASE_URL` 未设置或格式非法。
   b. 系统行为：启动阶段校验失败，记录错误日志，不启动监听。
   c. 用户感知：进程退出，日志明确指出缺失/非法配置项。
2. **端口被占用**
   a. 触发条件：配置端口已被占用。
   b. 系统行为：绑定失败，捕获错误并记录。
   c. 用户感知：进程退出，日志给出端口绑定失败原因。
3. **数据库暂不可达**
   a. 触发条件：启动时数据库不可连接。
   b. 系统行为：记录警告，按策略决定是否继续（本轮要求：进程可继续启动，健康检查如实反映）。
   c. 用户感知：`/health` 正常，`/health/database` 返回 503 与 `SERVICE_UNAVAILABLE`。

## 5.2 数据库连接与迁移机制

### 5.2.1 业务规则

1. **连接池集中管理**：数据库连接池必须由启动装配统一创建并注入共享状态。
   a. 验收条件：当任意 Handler 处理请求时 → 应从共享状态获取连接池，禁止各自新建。
2. **迁移来源唯一**：数据库结构变更必须只通过 SQLx migrations 维护，且不应存在两处互相冲突的迁移执行方式。
   a. 验收条件：当在干净数据库上启动/迁移时 → 迁移应按编号顺序执行成功，且不重复冲突执行。
3. **迁移文件合法**：migration 文件必须使用递增编号与简短描述命名，且不得包含 0 字节或非合法命名文件。
   a. 验收条件：当执行迁移时 → 不存在的非法占位文件不应导致解析失败；首个合法文件应可被识别并执行。
4. **学校隔离前置**：涉及学校/校区的核心主体必须具备明确归属字段/适用范围约束，为后续数据权限提供依据。
   a. 验收条件：当设计任何学校/校区相关数据时 → 必须存在明确的归属或适用范围表达，禁止无归属的全局数据。

**首个 migration 的范围（逻辑层面）：**

- 目标主体（对齐 `database.md` 第 2 章、`task-board.md` BE07）：学校、校区、登录账号、用户角色与授权范围、学生资料。
- 逻辑约束（可验证，非物理 DDL）：
  1. 校区必须归属于唯一学校；
  2. 登录账号用户名必须唯一；
  3. 用户角色必须能表达"角色 + 授权范围（学校/校区）"，禁止仅用单一字符串角色表达全部授权；
  4. 学生资料必须归属唯一账号，并可归属学校；
  5. 学校/校区相关主体必须携带明确归属，满足学校隔离要求。
- **物理设计边界**：具体表名、字段类型、索引与向量列属于设计阶段，须遵循 `project/docs/database.md` 第 7、8 章；pgvector 向量列与索引在本轮**不创建**（依赖 Embedding 维度决策）。

### 5.2.2 交互流程

```plantuml
@startuml
participant "后端进程" as APP
participant "迁移执行器(SQLx)" as MIG
participant "PostgreSQL" as DB

APP -> MIG : 请求执行迁移
MIG -> DB : 读取已应用迁移版本
MIG -> DB : 按编号顺序应用未执行迁移
DB --> MIG : 执行结果
MIG --> APP : 迁移完成 / 失败原因
@enduml
```

### 5.2.3 异常场景

1. **迁移执行失败**
   a. 触发条件：迁移 SQL 在目标库执行失败（如权限不足、结构冲突）。
   b. 系统行为：记录失败迁移编号与原因，不静默忽略。
   c. 用户感知：启动/迁移阶段输出可读错误，系统不进入"假装成功"状态。
2. **数据库不可用**
   a. 触发条件：连接池无法建立连接。
   b. 系统行为：记录警告，健康检查与后续数据库依赖能力如实降级。
   c. 用户感知：`/health/database` 返回 503。

## 5.3 统一响应与错误模型

### 5.3.1 业务规则

1. **统一成功包络**：所有普通 JSON API 必须返回 `success / code / message / data / request_id` 结构。
   a. 验收条件：当任意基础 API 成功返回时 → 响应体包含 `success=true`、`code`、`message`、`data`、`request_id`。
2. **统一错误包络**：所有错误响应必须返回 `success / code / message / 可选 details / request_id`。
   a. 验收条件：当请求触发错误时 → 响应体包含 `success=false`、对应 `code`、可读 `message`、`request_id`。
3. **细节脱敏**：`details` 可省略，且禁止包含 SQL、堆栈、API Key、连接串或内部文件路径。
   a. 验收条件：当返回错误响应时 → 响应体与日志中不出现上述敏感信息。
4. **HTTP 状态码与业务码映射一致**：错误映射必须与 `project/docs/api.md` 第 1.4 节一致。
   a. 验收条件：当发生某类错误时 → 返回的状态码与业务码符合下表映射。

**HTTP 状态码与业务码映射（对齐 `api.md` 1.4）：**

| HTTP | 语义 | 业务码 |
|---:|---|---|
| 200 | 查询/更新成功 | `OK` |
| 201 | 创建成功 | `CREATED` |
| 202 | 异步任务已接受 | `ACCEPTED` |
| 400 | 参数或请求格式错误 | `BAD_REQUEST`、`VALIDATION_ERROR` |
| 401 | 未登录或凭证无效 | `UNAUTHORIZED` |
| 403 | 已登录但无权限 | `FORBIDDEN` |
| 404 | 资源不存在或不可见 | `NOT_FOUND` |
| 409 | 状态冲突/重复提交 | `CONFLICT`、`INVALID_STATE_TRANSITION` |
| 413 | 上传文件过大 | `FILE_TOO_LARGE` |
| 415 | 文件类型不支持 | `UNSUPPORTED_FILE_TYPE` |
| 422 | 业务规则无法满足 | `BUSINESS_RULE_VIOLATION` |
| 429 | 请求过于频繁 | `RATE_LIMITED` |
| 500 | 未预期服务端错误 | `INTERNAL_ERROR` |
| 502/503/504 | 外部服务异常/不可用/超时 | `MODEL_PROVIDER_ERROR`、`SERVICE_UNAVAILABLE`、`UPSTREAM_TIMEOUT` |

> 本轮需落地的最小错误码集合：`OK`、`BAD_REQUEST`、`VALIDATION_ERROR`、`NOT_FOUND`、`INTERNAL_ERROR`、`SERVICE_UNAVAILABLE`；其余码需在统一错误模型中**预留定义**，供后续业务阶段复用。

### 5.3.2 交互流程

```plantuml
@startuml
actor "调用方" as C
participant "后端基础框架" as APP
C -> APP : HTTP 请求
APP -> APP : 处理 / 命中错误
alt 成功
    APP --> C : 200 + 成功包络(code=OK)
else 可预期业务/参数错误
    APP --> C : 对应状态码 + 错误包络
else 未预期错误
    APP -> APP : 记录错误日志(含 request_id)
    APP --> C : 500 + code=INTERNAL_ERROR (脱敏)
end
@enduml
```

### 5.3.3 异常场景

1. **未预期内部错误**
   a. 触发条件：Handler/服务发生 panic 或未知错误。
   b. 系统行为：捕获并转换为 500，记录完整日志（服务端侧），对外脱敏。
   c. 用户感知：`500` + `code=INTERNAL_ERROR` + 可读 `message`。
2. **未知路由**
   a. 触发条件：请求不存在的路径。
   b. 系统行为：返回统一错误包络。
   c. 用户感知：`404` + `code=NOT_FOUND`。
3. **请求体格式错误（预留）**
   a. 触发条件：JSON 解析失败。
   b. 系统行为：返回统一错误包络。
   c. 用户感知：`400` + `code=BAD_REQUEST` 或 `VALIDATION_ERROR`。

## 5.4 健康检查

### 5.4.1 业务规则

1. **进程健康检查**：`GET /api/v1/health` 必须在不依赖数据库的情况下返回进程存活状态。
   a. 验收条件：当数据库不可用但进程存活时 → 该接口返回 200 且 `success=true`。
2. **数据库连通性检查**：`GET /api/v1/health/database` 必须探测数据库连通性且不泄露连接信息。
   a. 验收条件：当数据库连通正常时 → 返回 200，`data` 表明数据库正常，且不含连接串。
   b. 验收条件：当数据库不可用时 → 返回 503 + `code=SERVICE_UNAVAILABLE`，不 panic。
3. **版本可读**：健康检查响应应包含应用版本等非敏感信息。
   a. 验收条件：当调用 `/health` 时 → `data` 包含如 `version` 的非敏感字段。
4. **禁止返回敏感配置**：健康检查禁止返回密钥、连接串或完整配置。
   a. 验收条件：当检查响应内容时 → 不含敏感配置项。
5. **系统信息接口（可选，P1）**：`GET /api/v1/system/info` 属 `api.md` 第 2 节 P1，本轮**默认不实现**；若实现须为管理员权限且不暴露敏感配置。
   a. 验收条件：当本轮未实现该接口时 → 请求返回 404 且不误报成功（允许延后）。

**本轮 API 清单：**

| 方法 | 路径 | 权限 | 优先级 | 用途 | 请求 | 成功响应 | 错误码 |
|---|---|---|---|---|---|---|---|
| GET | `/api/v1/health` | 公开 | P0 | 进程健康检查 | 无 | 200，`data:{status:"ok", version}` | 500 `INTERNAL_ERROR` |
| GET | `/api/v1/health/database` | 公开/部署可限制 | P0 | 数据库连通性检查 | 无 | 200，`data:{status:"ok", database:"up"}` | 503 `SERVICE_UNAVAILABLE` |

**响应示例（`GET /api/v1/health`）：**

```json
{
  "success": true,
  "code": "OK",
  "message": "服务正常",
  "data": { "status": "ok", "version": "0.1.0" },
  "request_id": "8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11"
}
```

### 5.4.2 交互流程

```plantuml
@startuml
actor "调用方/探针" as C
participant "后端基础框架" as APP
participant "PostgreSQL" as DB

C -> APP : GET /api/v1/health
APP --> C : 200 OK（不访问数据库）

C -> APP : GET /api/v1/health/database
APP -> DB : 连通性探测(带超时)
alt 连通
    DB --> APP : 正常
    APP --> C : 200 + data.database=up
else 不可用/超时
    APP --> C : 503 + SERVICE_UNAVAILABLE
end
@enduml
```

### 5.4.3 异常场景

1. **数据库探测超时**
   a. 触发条件：数据库响应超过设定超时。
   b. 系统行为：判定为不可用，记录日志。
   c. 用户感知：503 + `SERVICE_UNAVAILABLE`。
2. **健康检查路径错误**
   a. 触发条件：请求 `/api/v1/healthz` 等未定义路径。
   b. 系统行为：返回统一错误包络。
   c. 用户感知：404 + `NOT_FOUND`。
3. **并发探活压力**
   a. 触发条件：探针高频调用 `/health/database`。
   b. 系统行为：探测带超时与连接复用，不无限排队。
   c. 用户感知：超时场景如实返回 503，不拖垮进程。

## 5.5 请求追踪与日志

### 5.5.1 业务规则

1. **request_id 生成与回显**：系统必须为每个请求确定一个 `request_id`；客户端已提供时沿用，未提供时生成。
   a. 验收条件：当请求未携带追踪标识时 → 系统生成 `request_id`，并在响应包络中回显。
   b. 验收条件：当请求携带追踪标识时 → 系统沿用该标识并在响应中回显。
2. **结构化请求日志**：每个请求必须记录可追踪日志，至少含方法、路径、状态码、耗时与 `request_id`。
   a. 验收条件：当请求完成时 → 日志包含上述字段且 `request_id` 与响应一致。
3. **日志脱敏**：日志禁止记录密钥、Token、连接串或不必要的个人敏感数据。
   a. 验收条件：当检查日志内容时 → 不含上述敏感信息。
4. **启动日志**：进程启动必须记录生效配置（脱敏）与监听地址。
   a. 验收条件：当进程启动成功时 → 日志包含监听地址与生效环境等非敏感信息。

### 5.5.2 交互流程

```plantuml
@startuml
actor "调用方" as C
participant "后端基础框架" as APP
C -> APP : 请求(可携带 request_id)
APP -> APP : 解析/生成 request_id
APP -> APP : 记录请求进入日志
APP -> APP : 处理请求
APP -> APP : 记录完成日志(状态码,耗时,request_id)
APP --> C : 响应(回显 request_id)
@enduml
```

### 5.5.3 异常场景

1. **客户端提供非法 request_id**
   a. 触发条件：追踪标识格式异常。
   b. 系统行为：按规则生成新的合法标识或安全忽略。
   c. 用户感知：响应中始终有合法 `request_id`。
2. **日志初始化失败**
   a. 触发条件：日志订阅器初始化失败。
   b. 系统行为：以安全默认配置退避或明确报错。
   c. 用户感知：进程不静默运行在无日志状态。

## 5.6 路由与上下文装配

### 5.6.1 业务规则

1. **路由分层**：路由必须按 `/api/v1` 前缀组织，公共中间件（追踪、CORS、限制）集中装配。
   a. 验收条件：当访问基础 API 时 → 路径均为 `/api/v1` 前缀且中间件生效。
2. **CORS 受控**：跨域允许来源必须来自配置白名单，不得任意放开。
   a. 验收条件：当来源不在白名单时 → 不授予跨域访问。
3. **模块边界约束（依赖方向）**：代码必须遵守既定分层职责与依赖方向，并把业务逻辑移出 Handler。
   a. 验收条件：当审查模块职责时 → 符合下表边界；业务逻辑不在 `main.rs`/Handler 中。

**模块职责与依赖方向（约束，非实现）：**

| 层 | 本轮职责 | 禁止事项 |
|---|---|---|
| `api` | 路由、HTTP DTO、参数校验、状态码与响应转换、统一错误映射 | 复杂业务规则、直接拼接 SQL、业务编排 |
| `application` | 用例编排入口（本轮基本为空，仅保留边界） | 依赖 Axum 请求对象、暴露数据库实体 |
| `domain` | 领域实体与规则承载（本轮基本为空） | 依赖 HTTP、SQLx 或具体模型 SDK |
| `infrastructure` | 数据库连接池、迁移、外部能力适配（本轮最小） | 擅自定义业务规则 |
| `worker` | 异步/耗时任务承载（本轮仅保留边界，不启动长任务） | 将长任务阻塞在 HTTP 请求中 |

> 依赖方向：`api -> application -> domain`；`infrastructure -> domain/ports`。`infrastructure/moc.rs` 需修正为合法模块入口（见 1.4.1）。

### 5.6.2 交互流程

```plantuml
@startuml
actor "调用方" as C
participant "后端基础框架" as APP
C -> APP : /api/v1/* 请求
APP -> APP : CORS 校验
APP -> APP : request_id 处理
APP -> APP : 路由分发到 Handler
APP -> APP : 转换统一响应/错误
APP --> C : 响应
@enduml
```

### 5.6.3 异常场景

1. **CORS 来源被拒**
   a. 触发条件：浏览器从非白名单来源发起跨域请求。
   b. 系统行为：不授予跨域访问。
   c. 用户感知：浏览器侧跨域失败；服务端不因此崩溃。
2. **过载保护（可选）**
   a. 触发条件：请求量超过限制阈值。
   b. 系统行为：按配置限流或限体积。
   c. 用户感知：`429 RATE_LIMITED` 或 `413 FILE_TOO_LARGE`（与 `api.md` 一致）。

---

# 6. 数据约束

> 本章仅记录领域对象的逻辑约束（字段业务含义、取值范围、唯一性、必填性），不涉及物理表结构、类型或索引设计。

## 6.1 学校（School）

1. **标识（id）**：必须唯一标识一所学校。
2. **名称（name）**：必填，展示用名称。
3. **编码（code）**：应为可识别编码；是否全局唯一待确认。
4. **时区（timezone）**：必须明确，用于本地日期/节次语义。

## 6.2 校区（Campus）

1. **标识（id）**：必须唯一。
2. **所属学校（school_id）**：必填，必须指向存在的学校（学校隔离要求）。
3. **名称（name）**：必填。
4. **编码（code）**：必填且在校内唯一（建议）。

## 6.3 登录账号（User Account）

1. **标识（id）**：必须唯一。
2. **用户名（username）**：必填且全局唯一。
3. **密码存储（password_hash）**：只保存安全哈希，禁止保存明文。
4. **状态（status）**：必须表达账号可用性（本轮仅定义字段语义，具体取值待设计阶段确认）。

## 6.4 用户角色与授权范围（User Role & Scope）

1. **用户（user_id）**：必填，指向账号。
2. **角色（role）**：必须为受控枚举，至少覆盖 `student`、`service_admin`、`knowledge_admin`、`system_admin`（对齐 `api.md` 1.5）。
3. **授权范围（scope_type/scope_id）**：必须能表达角色作用的学校/校区范围，禁止仅用单一字符串角色替代授权范围。

## 6.5 学生资料（Student Profile）

1. **用户（user_id）**：必填，指向账号。
2. **学号（student_no）**：在适用学校范围内唯一（若使用）。
3. **所属学校（school_id）**：必填，用于学校隔离。
4. **学院（college）、专业（major）、年级（grade）、班级（class_name）**：仅保存演示与业务必需字段。

## 6.6 配置对象（Configuration）

1. **名称**：配置项名称必须与第 5.1.1 节清单一致。
2. **必填性**：必需配置缺失必须导致 fail-fast；可选配置缺失必须回落到默认值。
3. **敏感性**：密钥/凭证类配置只允许来自环境变量，禁止入库、入前端、入日志。

## 6.7 统一响应对象（Unified Response）

1. **success**：布尔，必填。
2. **code**：字符串业务码，必填，取值来自第 5.3.1 节映射。
3. **message**：可读提示，必填。
4. **details**：可选，禁止携带敏感信息。
5. **request_id**：必填，用于追踪，须与响应头/日志一致。

---

# 7. 本次仍需用户确认的决策点与缺失输入

> 下列事项在 `open-decisions.md` 中仍为 OPEN/BLOCKED，禁止擅自定稿或假设为已实现。本轮基础框架可先以"不依赖这些决策"的方式推进，但涉及下列内容的部分须待确认。

| 编号 | 事项 | 状态 | 对本轮的影响 | 建议默认（待确认） |
|---|---|---|---|---|
| D07 | 认证模型（账号登录 vs 匿名会话） | OPEN | 影响未来鉴权中间件边界；本轮不实现 | 演示账号 + 服务端密码哈希 |
| D08 | Token 机制与撤销策略 | OPEN | 影响未来中间件与错误码语义 | 明确有效期 + 服务端可撤销 |
| D02 | Embedding 维度与模型 | OPEN | 决定 pgvector 向量列维度；本轮不建向量列 | 先验证一个模型再固定 |
| D02b | 是否引入 zhparser 中文分词 | OPEN | 影响检索实现；本轮不涉及 | 待定 |
| — | 是否采用 SSE 流式接口 | OPEN | 影响未来 `/assistant/chat`；本轮不涉及 | 待定 |
| D03 | 单校/双校数据范围（科文学院 vs 江苏师范大学） | OPEN | 影响学校隔离默认范围与本轮 migration 种子 | 默认严格隔离 |
| D09 | 上传文件存储方式 | OPEN | 影响 `STORAGE_ROOT` 语义；本轮不使用 | 受控本地目录抽象 |
| D13 | 部署平台与域名/HTTPS | OPEN | 影响 CORS 与端口配置 | 先保证本地可复现 |
| — | `CORS_ALLOWED_ORIGINS` 具体允许来源 | **缺失输入** | 影响跨域白名单默认值 | 待提供 |
| — | 首个 migration 的编号/命名 | **缺失输入** | 影响迁移文件命名 | 建议 `0001_*.sql` 递增 |
| — | 迁移执行方式（启动时自动 vs CLI `sqlx migrate run`） | **缺失输入** | 决定"迁移来源唯一"的实现策略 | 待确认，避免两处冲突 |
| — | `compose.yaml` 数据库镜像、版本、账号密码 | **缺失输入** | 影响本地数据库编排 | 需部署方提供 |
| — | `DATABASE_MAX_CONNECTIONS` / 连接超时默认值 | **缺失输入** | 影响连接池默认值 | 待确认 |
| — | `GET /api/v1/system/info` 是否纳入本轮 | **待确认** | 若是则需管理员权限；否则延后 | 建议本轮延后 |
| — | 本轮是否解析/校验 `AI_*` 配置项（不接入） | **待确认** | 影响配置校验严格度 | 建议预留但不强制必填 |

## 7.1 需明确标注的边界

1. 不得把 Mock/演示数据说成真实学校系统数据。
2. 不得声称已获得教务/后勤系统授权或接口，除非确有可验证接入。
3. 未接入真实模型的功能须标注为"Mock/待接入/未验证"，不得标记为真实上线。

---

# 8. 本轮实施顺序与阶段验收判据

> 下列顺序为**交付顺序与验收判据**（需求层面的可验证目标），具体任务分解由 design/tasks 阶段产出。

| 阶段 | 目标 | 验收判据（可执行） |
|---|---|---|
| S1 | 事实性修正与模块声明 | `infrastructure/moc.rs` 修正为合法模块入口；`lib.rs` 声明全部模块；`cargo check --locked` 编译通过 |
| S2 | 配置加载与 fail-fast | 缺失 `DATABASE_URL` 时进程非 0 退出并输出缺失项；提供合法配置时启动成功；`cargo test --locked` 覆盖配置校验单测 |
| S3 | 统一错误模型 | 错误包络结构与第 5.3 节一致；HTTP 状态码/业务码映射测试通过；响应不含敏感信息 |
| S4 | 应用状态装配 | 连接池与配置集中注入共享状态；Handler 不自行创建连接池（代码审查通过） |
| S5 | 路由、追踪与日志 | 路由前缀为 `/api/v1`；每请求生成/回显 `request_id`；请求日志含方法/路径/状态码/耗时 |
| S6 | 健康检查 API | `/api/v1/health` 返回 200 与统一包络；`/api/v1/health/database` 连通返回 200、不可用返回 503 |
| S7 | 数据库与迁移机制 | 干净库可执行首个合法 migration；非法占位文件被移除/替换；无两处冲突迁移 |
| S8 | 测试与离线验收 | 见第 9 章验收标准，全部可执行且结果真实 |

## 8.1 不阻塞但需记录的事项

1. `compose.yaml` 补齐属于部署阶段，本轮可标注为待办。
2. `system/info` 接口若未实现，须在交付说明中明确标记为延后。

---

# 9. 测试策略与可执行验收标准

## 9.1 编译与格式门槛（Rust，对齐 `development-rules.md` 与 `task-board.md` §8.4）

1. `cargo fmt --all --check` 应当通过。
2. `cargo check --locked` 应当通过。
3. 依赖已缓存时，`cargo check --offline` 应当通过（沙箱无外网，不得引入需联网的新依赖）。
4. `cargo test --locked` 应当通过。

## 9.2 单元测试（无数据库、无模型依赖）

1. 配置校验：缺失必需项 / 非法项 → 返回明确错误，不 panic。
2. 默认值填充：未提供可选项 → 使用约定默认值。
3. 错误映射：各类错误 → 对应 HTTP 状态码与业务码正确。
4. 响应包络：成功/错误结构字段完整且脱敏。

## 9.3 无数据库 / 无模型时的降级验收

1. 当数据库不可用时 → 进程可启动，`/api/v1/health` 返回 200，`/api/v1/health/database` 返回 503 + `SERVICE_UNAVAILABLE`（对齐 `testing.md` INF-03）。
2. 本轮不接入模型服务时 → 基础框架启动与健康检查不受影响。
3. 任何启用降级的测试须标记为"无数据库/无模型环境"，不得报告为真实服务通过（对齐 `testing.md` 第 1 节）。

## 9.4 集成/接口验收（对齐 `testing.md` INF-01、INF-02）

1. INF-01：`GET /api/v1/health` 返回 200 与统一响应。
2. INF-02：数据库正常时 `/health/database` 成功且不暴露连接串。
3. 未定义路径返回 404 + `NOT_FOUND`。

## 9.5 验收声明规则

1. 未实际执行、被环境阻塞或仅 Mock 的项目必须分别标记，不得报告为真实通过。
2. 本轮不产生任何"业务功能已完成"的声明。

---

# 10. 补充说明与变更记录

> 本规格以 `project/docs/` 现有文档为契约基线；若实现与契约不一致，须先更新契约并评审，再调整实现（对齐 `AGENTS.md` 第 5、7 章）。

| 版本 | 日期 | 说明 |
|---|---|---|
| V1.0 | 2026-10-30 | 建立"后端基础框架与基础 API"需求规格，界定本轮范围、配置清单、错误模型、基础 API、日志追踪、首个迁移范围、测试与验收判据及待确认决策点 |