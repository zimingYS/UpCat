# 认证与权限（auth_and_permission）实现方案设计

> **特性标识：** auth_and_permission
> **文档类型：** 技术设计（Design，"怎么做"；架构与接口，不含逐行实现）
> **需求基线：** `.codeartsdoer/specs/auth_and_permission/spec.md`（V1.1）
> **契约基线：** `project/docs/api.md`（1.2/1.3/1.4/1.5、第 3 章）、`architecture.md`（§4 依赖方向）、`database.md`（§1/§2/§7/§8/§9）、`development-rules.md`（§2.1/§6/§9/§10）、`deployment.md`（§4/§5/§9）、`testing.md`（§3.1 AUTH 系列）、`task-board.md`（B3、§8.3）
> **存量基线：** `backend_foundation`（已完成 B1 + BE06/BE07 机制 + `0001_core_entities.sql`；本目录无 design.md）
> **前置结论：** 本轮**仅授权新增 `argon2`**，其余依赖冻结；建立本地 Docker Compose 沙箱（PostgreSQL + pgvector），使迁移与认证可真实执行验证。
> **约束：** 本文只做设计，不修改任何代码或 `project/docs/` 契约文档；涉及契约偏差或未决项一律保持"待确认"，不擅自定稿。

---

# 一、需求与存量功能关系分析

本章以 `project/backend` 的**真实代码现状**为准（非 spec 描述），判定每条需求与存量实现的匹配程度，作为增量设计的基础。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 判定依据：功能语义与存量代码**完全或高度**重合，无需改造或仅需接入即可复用。匹配度四档：100%（直接可用）/75%（主体可用，需小幅修正）/50%（机制在、语义待补）/25%（仅骨架）。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 统一成功/错误响应包络（含 `request_id`） | `ApiResponse<T>`、`ApiErrorBody` | `src/error.rs:90-121` | 100% |
| 业务码枚举（含 401/403 业务码） | `ErrorCode` 已含 `Unauthorized`/`Forbidden`（值 `UNAUTHORIZED`/`FORBIDDEN`） | `src/error.rs:13-58` | 100% |
| `HTTP 状态码 ↔ 业务码`映射（本轮子集） | `AppError::status_code/error_code`（400/404/500/503） | `src/error.rs:178-195` | 75% |
| 请求追踪标识生成/沿用/回显 | `RequestId` + `request_id` 中间件 | `src/error.rs:60-88`、`src/api/middleware.rs:12-25` | 100% |
| `/api/v1` 前缀与统一 404 包络 | `build_router` + `fallback(not_found)` | `src/api/router.rs:17-33,53-55` | 100% |
| 配置加载与 fail-fast（必填项报错不 panic） | `AppConfig::from_env`/`from_vars` | `src/config.rs:56-141` | 100% |
| 配置敏感值脱敏（`DATABASE_URL`） | `impl Debug for AppConfig` | `src/config.rs:26-45` | 100% |
| 惰性连接池（DB 不可用仍可启动） | `create_lazy_pool` | `src/infrastructure/database.rs:11-17` | 100% |
| 迁移机制唯一来源 | `run_migrations`（`sqlx::migrate!`） | `src/infrastructure/database.rs:22-24` | 100% |
| 账号/角色/授权范围/学生资料表 | `0001_core_entities.sql` | `migrations/0001_core_entities.sql:6-59` | 100% |
| 进程/数据库健康检查 | `health`、`health_database` | `src/api/health.rs:25-66` | 100% |
| CORS 白名单、请求体上限、TraceLayer | `build_cors`、`RequestBodyLimitLayer` | `src/api/router.rs:18-50` | 100% |
| HTTP 集成测试方式（真实回环 + reqwest） | `spawn_server`（禁用 tower oneshot） | `tests/health_api.rs:23-33` | 75% |

**结论：** 认证所需的**横切底座（包络/错误码/追踪/路由/配置/连接池/迁移）已就绪**，`0001` 已提供账号、角色范围与资料表；本轮主要是**补齐错误变体 + 会话表 + 认证业务实现 + API + 沙箱**，无需重构底座。

### 1.1.2 需要扩展的功能

> 判定依据：存量已有机制主体，但需求语义（401/403、认证配置、受保护路由、认证依赖装配）尚未覆盖，需在**不破坏既有契约**前提下增量改造。

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---|---|---|---|
| `AppError` 表达 401/403（±409） | `AppError` 仅 `BadRequest/Validation/NotFound/ServiceUnavailable/Internal` | **差异**：`ErrorCode::Unauthorized/Forbidden` 已预留但无对应 `AppError` 变体，无法产出 401/403 | 在 `src/error.rs` 新增 `Unauthorized`/`Forbidden`（及可选 `Conflict`）变体，补齐 `status_code`/`error_code`/`message`/`details` 分支与构造方法；不改变既有变体语义 |
| 认证相关配置项 | `AppConfig` 无认证字段 | **差异**：缺令牌有效期、Argon2 参数（内存/迭代/并行度）配置；`missing_optional_uses_defaults` 测试断言字段集 | 在 `src/config.rs` 增字段 + 安全默认 + 解析校验（非法值报 `InvalidValue`，不静默降级安全）；同步 `from_vars` 与既有测试；同步 `.env.example` |
| 受保护路由与匿名白名单 | `build_router` 仅挂 `/health*` | **差异**：无鉴权中间件、无受保护路由、无白名单机制 | 在 `src/api/router.rs` 增加"公开路由（`/health*`、`/auth/login`）显式白名单 + 受保护子路由叠加鉴权层"；`/me`、`/auth/logout` 归入受保护 |
| 认证依赖装配 | `AppState { config, db }` | **差异**：无密码哈希端口/令牌端口的实例 | 在 `src/state.rs` 扩展 `AppState`，注入 `Arc<dyn PasswordHasher>` 与 `Arc<dyn TokenService>`（infrastructure 实现）；保持 `Clone`、只读 |
| 迁移编号递增 | 仅 `0001_core_entities.sql` | **差异**：无会话表 | 新增 `migrations/0002_auth_sessions.sql`；**不改写 `0001`** |
| `.env.example` 认证项 | 无认证配置项 | **差异**：样例缺认证变量 | 追加令牌 TTL 与 Argon2 参数占位（无真实密钥） |
| 依赖清单 | 无 `argon2` | **差异**：spec 5.1 要求 Argon2 哈希 | 仅新增 `argon2`（见 2.5），其余冻结 |
| 集成测试骨架复用 | `tests/health_api.rs` 起真实回环 | **差异**：无认证链路测试 | 新增 `tests/auth_api.rs`，复用回环 + reqwest 方式 |

### 1.1.3 需要新增的功能或接口

> 判定依据：存量代码**完全没有**对应实现。按业务模块分组，标注输入/输出/核心逻辑与依赖关系。

**（A）沙箱编排（`project/backend/database/`，本轮环境前置，解除真实执行阻塞）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `compose.yaml`（当前 0 字节空文件） | 环境变量占位（`.env`） | 可 `up -d` 的 PostgreSQL+pgvector 容器 | 固定镜像标签 + 健康检查 + 命名卷 + 端口可配置 | Docker 29.9.2；镜像已在本机 |
| 扩展初始化脚本 | 容器初始化钩子 | `vector` 扩展可用 | `CREATE EXTENSION IF NOT EXISTS vector`（幂等，不写业务数据） | 沙箱服务 |
| 演示种子脚本（**待确认**） | 一次性生成的真实 Argon2 哈希 | demo 账号/学校/角色 | 独立脚本、demo 标记、可重复装载、不混入 migration | Argon2 实现；D03 双校范围 |

**（B）domain 层（新实体/值对象/端口，不依赖 axum/sqlx/具体实现）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `User`/`Credential` 领域模型 | 账号行 | 领域对象（statem 语义） | 表达 `id/username/status`（哈希不暴露给上层） | 无 |
| `Session` 领域模型 | 会话行 | 领域对象 | 有效期/撤销判定（纯函数） | 无 |
| `Role` 受控枚举 + `Scope` 值对象 | 角色/范围行 | 结构化授权 | 四角色枚举、范围（学校/校区）表达 | 无 |
| `CurrentUser` 上下文模型 | 认证结果 | 只读身份上下文 | `user_id/roles/scope`，请求内不可变 | 角色/范围 |
| `PasswordHasher` 端口 trait | 明文/哈希 | 哈希/校验结果 | 校验端口（具体实现属 infrastructure） | 无 |
| `TokenService` 端口 trait | 生成/校验/撤销请求 | 不透明令牌/校验结果 | 令牌生成与指纹计算端口 | 无 |
| 授权判定规则 | 角色+范围+资源归属 | 允许/拒绝 | 学生本人隔离、管理员范围隔离 | 角色/范围 |
| 仓储端口 trait（账号/角色/资料/会话） | 查询条件 | 领域对象 | 由 infrastructure 实现 | 无 |

**（C）application 层（用例编排，经端口调用存储与哈希/令牌）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| 登录用例 `login` | 账号名+密码 | 令牌+用户摘要 | 查账号→校验状态→Argon2 verify（不存在账号走等价校验路径）→签发会话令牌→返回 | 仓储端口、PasswordHasher、TokenService |
| 登出用例 `logout` | 当前会话令牌 | 撤销结果 | 按令牌指纹撤销会话（幂等） | 会话仓储、TokenService |
| 取当前用户 `current_user` | 令牌 | `CurrentUser` | 按指纹解析会话有效性→加载角色/范围/资料 | 会话/角色/资料仓储 |
| 凭据校验（内部） | 明文+哈希 | 通过/失败 | 统一失败语义，不泄露账号存在性 | PasswordHasher |
| 授权判定用例 | `CurrentUser`+目标范围 | 允许/拒绝 | 调用 domain 规则 | domain 规则 |

**（D）infrastructure 层（外部能力适配）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `Argon2PasswordHasher` | 明文/哈希+配置参数 | 哈希/校验结果 | Argon2id 生成与 verify；参数来自配置 | `argon2` crate |
| `OpaqueTokenService` | 生成/指纹请求 | 随机令牌/指纹 | 用 `uuid` 生成随机不透明令牌，SHA-256 等计算指纹（**仅存指纹**） | 待确认（见 2.11） |
| SQLx 账号仓储 | username/id | `Credential` | 运行时 API 查询（禁用编译期宏） | `sqlx` |
| SQLx 角色/范围/资料仓储 | user_id | `Role`/`Scope`/资料 | 一次查询解析身份+角色+范围 | `sqlx` |
| SQLx 会话仓储 | 令牌指纹/user_id | `Session` | 插入/撤销/按指纹查询有效会话 | `sqlx` |

**（E）api 层（HTTP 适配）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
|---|---|---|---|---|
| `POST /auth/login` Handler | JSON `{username,password}` | 登录包络 | DTO 校验→调用登录用例→包络 | application |
| `POST /auth/logout` Handler | Bearer | 撤销包络 | 取上下文令牌→调用登出用例 | application |
| `GET /me` Handler | Bearer | 用户资料包络 | 取 `CurrentUser`→组装 `me` DTO | application |
| `AuthContext` 提取器/extractor | 请求扩展 | `CurrentUser` | 从扩展读取已注入的认证上下文 | 中间件 |
| 鉴权中间件 | Bearer 头+请求 | 放行/401 | 解析 Bearer→令牌校验→注入上下文 | TokenService、会话仓储 |
| auth/me DTO | 请求/响应 | JSON | 与 `api.md` 第 3 章字段对齐（类型安全、无 `any`） | 无 |

## 1.2 存量功能详细分析

> 仅分析与本轮设计强相关的存量约束，不复述代码逻辑。

### 1.2.1 统一包络与错误模型（`src/error.rs`）

- **接口契约**：`ApiResponse<T>{success,code,message,data,request_id}`；`ApiErrorBody{success,code,message,details?,request_id}`；`AppError::into_api(RequestId)->ApiError` 实现 `IntoResponse`，是错误统一出口。
- **约束/扩展点**：`ErrorCode::Unauthorized/Forbidden/Conflict` **已定义但无触发路径**；`AppError` 为**封闭枚举**，新增变体需同时改 `status_code`/`error_code`/`message`/`details`/构造方法五处，否则编译期分支不穷尽会报错（Rust 强制穷尽 match，改错会被编译器拦住，属正向约束）。
- **副作用**：`into_api` 会克隆 `details`，响应实体不含内部信息，是脱敏天然边界。
- **关键边界**：`RequestId::parse_or_generate` 限制字符集与长度（`src/error.rs:82-88`），鉴权中间件产生的错误**必须**经 `into_api` 绑定 `request_id`，不得绕过（spec 5.3.1-6）。

### 1.2.2 配置与状态（`src/config.rs`、`src/state.rs`）

- **接口契约**：`AppConfig` 字段为**公开只读**并被 `from_vars` 单点填充；`AppState` 已 `#[derive(Clone)]` 且持有 `Arc<AppConfig>`。
- **约束**：新增字段会**破坏既有测试** `missing_optional_uses_defaults`（`src/config.rs:167-177`）的"默认值集合"断言——需同步扩测。
- **扩展点**：`from_vars(|key| ...)` 的闭包注入设计使**配置单元测试无需真实环境变量**，新增认证配置项沿用此模式即可纯逻辑测试。
- **约束（DB 降级）**：`create_lazy_pool` 返回 `Option<PgPool>`，`db=None` 是合法状态；认证用例**必须**处理"无池"路径（不能 `unwrap`）。

### 1.2.3 路由与中间件（`src/api/router.rs`、`src/api/middleware.rs`）

- **接口契约**：`build_router(state)->Router`；中间件以 `.layer(from_fn(request_id))` 最外层注入 `Extension<RequestId>`，Handler 用 `Extension(request_id)` 读取（见 `health.rs:25,42`）。
- **约束**：当前 `api` 子 Router 以 `Router<AppState>` 声明、`with_state(state)` 收口；新增受保护路由需在**同一 `nest("/api/v1", ...)` 下**装配，鉴权层应作用于受保护子集而非合并后的全局层（避免误伤 `/health*` 与登录）。
- **扩展点**：`not_found` fallback 已从 `Extension` 读 `request_id`，鉴权 401 也应复用同一注入方式。
- **禁止**：Handler 不得自行读环境变量或建池（`state.rs:3-4` 模块注释明确）。

### 1.2.4 迁移与数据（`migrations/0001_core_entities.sql`）

- **接口契约**：`sqlx::migrate!("./migrations")` 编译期嵌入，按文件名前缀编号**字典序**执行。
- **约束**：`0001` **已执行/已共享，不得改写**（`database.md:140`、spec 4.5.3）；`users.password_hash text NOT NULL` 已就位；`user_roles(user_id,role,scope_type,scope_id)` 唯一约束支持"角色+范围"（`0001:34-42`）；`student_profiles(user_id UNIQUE, school_id, college, major, grade)` 支持 `/me` 资料返回（`0001:44-56`）。
- **差距**：`users.status` 为 `text DEFAULT 'active'`，无枚举约束——本轮以**应用层受控判断**处理，不新增库级 check（避免改写 `0001`）。
- **关键边界**：`student_profiles.grade` 为 `text`，而 `api.md` 3.2 示例 `grade` 为数字 `2026`；DTO 需按契约输出，实现取舍见 2.11 待确认。

### 1.2.5 依赖与测试现状（`Cargo.toml`、`tests/`）

- **约束**：`edition 2024`；**禁止 `sqlx::query!` 编译期宏**（无 `.sqlx` 离线数据），一律 `sqlx::query`/`query_as` 运行时 API；`reqwest 0.13` 已在依赖，集成测试可起真实回环。
- **约束**：测试用 `127.0.0.1:0` 随机端口（`health_api.rs:25-31`），**不占用固定端口**；认证集成测试须沿用，避免与沙箱 5432 冲突无关的端口争用。
---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

展示认证模块与外部的交互边界（节点只到接口级，标注协议）。

```plantuml
@startuml
skinparam componentStyle rectangle

actor "学生/管理员" as U
component "前端应用 / API 网关" as FE
component "Docker 沙箱\npgvector/pgvector:pg16" as SBX

rectangle "CampusLife 后端（Rust + Axum）" as BE {
  component "HTTP 入口\n/api/v1/*" as HTTP
}

database "PostgreSQL(+vector 扩展)\nusers/user_roles/\nstudent_profiles/auth_sessions" as DB
component "cargo / rustfmt 工具链" as CI

U --> FE : 账号密码 / 携带令牌
FE --> HTTP : REST JSON (Authorization: Bearer)\nfreq: 每次受保护请求
HTTP --> FE : 统一包络(200/401/403/503) + request_id
SBX --> DB : 容器内 PostgreSQL
HTTP --> DB : SQLx 运行时查询/事务\ntimeout ≤ DATABASE_CONNECT_TIMEOUT_SECONDS
CI --> BE : cargo check / test / fmt\n(联网拉取 argon2 一次)
@enduml
```

> 说明：沙箱仅用于本地开发/验证，非生产形态；不接入模型/Embedding 服务；Kafka/Redis/独立向量库不引入（`architecture.md` §7.2）。数据库访问一律经 `AppState.db` 连接池，超时受既有配置约束。

### 2.1.2 服务/组件总体架构

模块划分与依赖方向（**单向**：`api → application → domain`；`infrastructure` 实现 `domain/application` 定义的端口）。

```plantuml
@startuml
skinparam componentStyle rectangle

package "api（HTTP 适配）" {
  [auth_handler] as AH
  [me_handler] as MH
  [auth_middleware] as AMW
  [auth_dto] as DTO
  [auth_extractor\nAuthContext] as EXT
}

package "application（用例编排）" {
  [LoginUseCase] as LU
  [LogoutUseCase] as LO
  [CurrentUserUseCase] as CU
}

package "domain（纯业务规则）" {
  interface "PasswordHasher" as PH
  interface "TokenService" as TS
  interface "AccountRepo" as AR
  interface "SessionRepo" as SR
  interface "ProfileRepo" as PR
  [Role/Scope] as RS
  [Session 有效性规则] as SRULE
  [授权判定规则] as AUTHZ
}

package "infrastructure（外部适配）" {
  [Argon2PasswordHasher] as APH
  [OpaqueTokenService] as OTS
  [SqlxAccountRepo] as SAR
  [SqlxSessionRepo] as SSR
  [SqlxProfileRepo] as SPR
}

AH --> LU : 调用(每请求1次)
MH --> CU
LO --> LO
AMW --> TS
AMW --> SR
LU --> PH
LU --> TS
LU --> AR
LU --> SR
CU --> SR
CU --> AR
CU --> PR
AUTHZ ..> RS
SRULE ..> RS
APH ..|> PH : 实现
OTS ..|> TS
SAR ..|> AR
SSR ..|> SR
SPR ..|> PR
@enduml
```

**职责与配置：**

| 组件 | 职责 | 关键约束 |
|---|---|---|
| `auth_handler`/`me_handler` | HTTP 适配、DTO 映射、包络 | ≤ 40 行，无业务逻辑（`development-rules.md` §3） |
| `auth_middleware` | Bearer 解析、令牌校验、注入上下文 | 401 经统一包络；不误伤公开路由 |
| `AuthContext` extractor | 从 `Extension<CurrentUser>` 读身份 | 缺失即 401；不信任请求体 |
| 三个 UseCase | 编排：查账号→校验→签发/撤销/解析 | 依赖端口 trait，不依赖 axum |
| `domain` 端口/规则 | 角色枚举、范围、会话有效性、授权 | 不依赖 axum/sqlx/argon2 |
| `infrastructure` | Argon2、令牌、SQLx 仓储 | 运行时 API；不自定义业务规则 |

**配置项（`AppConfig` 增量，来源环境变量，敏感项不入日志）：**

| 配置项 | 默认 | 说明 |
|---|---|---|
| `AUTH_TOKEN_TTL_SECONDS` | **待确认**（见 2.11） | 访问令牌有效期 |
| `AUTH_ARGON2_MEMORY_KIB` | 安全基线（**待确认具体值**） | Argon2 内存代价 |
| `AUTH_ARGON2_ITERATIONS` | 安全基线（**待确认**） | 迭代次数 |
| `AUTH_ARGON2_PARALLELISM` | 安全基线（**待确认**） | 并行度 |

### 2.1.3 实现设计文档

**（1）登录流程（含防账号枚举分支）**

```plantuml
@startuml
start
:POST /auth/login;
:DTO 校验(username/password 非空且长度合法);
if (校验失败?) then (是)
  :400 VALIDATION_ERROR / BAD_REQUEST;
  stop
endif
:按 username 查账号;
if (账号不存在 或 status 非 active?) then (是)
  :执行等价 Argon2 verify(等值时延，防枚举);
  :记认证失败日志(不含密码);
  :401 UNAUTHORIZED(统一语义);
  stop
endif
if (Argon2 verify 失败?) then (是)
  :记失败日志;
  :401 UNAUTHORIZED;
  stop
endif
:生成不透明令牌 + 计算指纹;
:写入 auth_sessions(指纹,user_id,issued_at,expires_at);
:组装 user 摘要(roles/scope);
:200 + access_token + expires_at + user;
stop
@enduml
```

> 分支标注：①校验失败→不查库；②账号不存在/非 active 与密码错误**同码同文案**且走等价哈希路径（spec 5.1.3、AUTH-02）；③哈希格式非法视为校验失败→401，**不得 500**（spec 5.1.3-4）；④数据库不可用→503（见 2.9 降级）。

**（2）受保护请求鉴权与撤销**

```plantuml
@startuml
start
:受保护请求(GET /me, POST /auth/logout);
if (route 在公开白名单?) then (是)
  :直接进入 Handler;
  stop
endif
:解析 Authorization: Bearer;
if (缺失/格式非法?) then (是)
  :401 UNAUTHORIZED;
  stop
endif
:计算令牌指纹;
:按指纹查会话(含用户状态/角色/范围);
if (会话不存在/已撤销?) then (是)
  :401 UNAUTHORIZED;
  stop
endif
if (已过期?) then (是)
  :401 UNAUTHORIZED;
  stop
endif
if (用户非 active?) then (是)
  :401 UNAUTHORIZED(会话联动);
  stop
endif
:注入 CurrentUser 到请求扩展;
:进入 Handler;
:Handler 从扩展读身份(忽略请求体 user_id);
stop
@enduml
```

> 撤销：`/auth/logout` 将当前会话标记 `revoked_at`（或状态置撤销）；再次访问→401（AUTH 撤销断言）。授权（403/404）在**用例/领域规则**层执行，不在中间件；认证（401）与授权（403）职责分离（spec 5.3.1-4）。

## 2.2 接口设计

### 2.2.1 总体设计

**接口分类：** ①对外 HTTP（`/auth/login`、`/auth/logout`、`/me`）——稳定；②内部 Rust 端口 trait（`PasswordHasher`/`TokenService`/仓储）——稳定，供用例注入；③领域错误 `AppError`——扩展 401/403（±409）。

**接口清单总览：**

| 类型 | 名称 | 契约来源 | 稳定性 |
|---|---|---|---|
| HTTP | `POST /api/v1/auth/login` | `api.md` 3.1 | 稳定 |
| HTTP | `POST /api/v1/auth/logout` | `api.md` 第 3 章 | 稳定 |
| HTTP | `GET /api/v1/me` | `api.md` 3.2 | 稳定 |
| Rust trait | `PasswordHasher` | 本设计 | 稳定 |
| Rust trait | `TokenService` | 本设计 | 稳定 |
| Rust trait | `AccountRepo`/`SessionRepo`/`ProfileRepo` | 本设计 | 稳定 |
| 枚举 | `AppError` 401/403（±409） | `api.md` 1.4 | 稳定 |

**变更策略：** 破坏性 HTTP 变更升级 `/api/v2`（`api.md` 1.1）；端口 trait 变更须同步用例与实现；`AppError` 新增变体须同步五处 match 分支（编译器强制穷尽）。

### 2.2.2 接口清单

**（1）HTTP：`POST /api/v1/auth/login`（公开，P0）**

- 请求：`LoginRequest { username: String, password: String }`。
- 成功 `200`：`data { access_token: String, token_type: "Bearer", expires_at: RFC3339, user { id, username, display_name, roles: Vec<Role>, school_id, campus_id } }`。
- 前置条件：无（公开）。
- 后置条件：成功时写入一条 `auth_sessions` 记录（仅存令牌指纹）。
- 异常映射：`400 VALIDATION_ERROR`（参数缺失/非法）、`401 UNAUTHORIZED`（账号不存在/密码错误/状态不可用/哈希非法，统一语义）、`503 SERVICE_UNAVAILABLE`（数据库不可用）。
- 调用示例：

```bash
curl -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"demo_student","password":"<演示口令>"}'
```

**（2）HTTP：`POST /api/v1/auth/logout`（登录用户，P0）**

- 请求：无体，携带 `Authorization: Bearer <token>`。
- 成功 `200`：`data { revoked: true }`（语义：服务端已撤销当前会话）。
- 前置条件：有效令牌（受保护）。
- 后置条件：当前会话被撤销，后续同令牌访问→401。
- 异常映射：`401 UNAUTHORIZED`（未认证/令牌无效）。
- 幂等：重复登出按"已撤销"处理（是否返回 200 或 401 见 2.11 待确认，须与文档一致）。

**（3）HTTP：`GET /api/v1/me`（登录用户，P0）**

- 请求：无体，携带 Bearer。
- 成功 `200`：`data { id, username, display_name, student_no?, school_id, school_name?, campus_id?, college?, major?, grade?, roles: Vec<Role> }`。
- 前置条件：有效令牌。
- 后置条件：无副作用（只读）。
- 异常映射：`401 UNAUTHORIZED`。
- 权限：`id/roles/school_id` 等**不可由学生自改**（本轮不实现 `PATCH /me`，若请求→404）。

**（4）Rust 端口 trait（签名级，不含实现体）**

```rust
// domain：凭据校验端口（实现位于 infrastructure）
pub trait PasswordHasher: Send + Sync {
    fn hash(&self, password: &str) -> Result<String, HashError>;
    fn verify(&self, password: &str, stored_hash: &str) -> Result<bool, HashError>;
}

// domain：令牌端口（不透明令牌 + 指纹）
pub trait TokenService: Send + Sync {
    /// 生成新令牌；返回 (明文令牌, 指纹, 过期时间)
    fn issue(&self) -> IssuedToken;
    /// 由明文令牌计算指纹（用于存储与查询，不存明文）
    fn fingerprint(&self, token: &str) -> String;
}

// domain：仓储端口（由 infrastructure 的 SQLx 实现）
pub trait AccountRepo: Send + Sync {
    async fn find_credential_by_username(&self, username: &str) -> RepoResult<Option<Credential>>;
    async fn find_by_id(&self, user_id: Uuid) -> RepoResult<Option<Account>>;
}
pub trait SessionRepo: Send + Sync {
    async fn insert(&self, session: &NewSession) -> RepoResult<()>;
    async fn find_active_by_fingerprint(&self, fingerprint: &str) -> RepoResult<Option<SessionView>>;
    async fn revoke_by_fingerprint(&self, fingerprint: &str) -> RepoResult<bool>;
}
pub trait ProfileRepo: Send + Sync {
    async fn find_profile(&self, user_id: Uuid) -> RepoResult<Option<Profile>>;
    async fn find_roles_and_scope(&self, user_id: Uuid) -> RepoResult<Vec<RoleAssignment>>;
}
```

> 类型安全约束：`Role` 为受控枚举（非 `String`）；DTO 与数据库实体分离（`api.md` 13.3）；不使用 `any`/字符串 Map 承载身份；`RepoResult` 为具名错误，向上映射统一 `AppError`。

**（5）`AppError` 扩展（错误码映射，对齐 `api.md` 1.4）**

| 变体（新增） | HTTP | 业务码 | 用途 |
|---|---|---|---|
| `Unauthorized` | 401 | `UNAUTHORIZED` | 未认证/令牌无效/凭据错误 |
| `Forbidden` | 403 | `FORBIDDEN` | 已认证但越权 |
| `Conflict`（**可选，待确认**） | 409 | `CONFLICT` | 并发/幂等冲突 |
## 2.3 数据模型

### 2.3.1 设计目标

- 支持"服务端可撤销会话"：令牌可服务端失效，重启后未撤销且未过期会话按存储判定有效。
- 与领域术语一致（Session/Token Identifier）；与存量 `0001` 表对齐，**不改写 `0001`**。
- 性能目标：会话校验**一次查询**完成身份+角色+范围解析（spec 4.1.2），避免多次往返。
- 兼容：仅新增对象、只增不改既有结构与既有 API；容量为本地/初赛规模，不为过早优化建冗余索引。
- **不创建 pgvector 向量列/索引**（D02 未决）。

### 2.3.2 模型实现

**领域对象类图（仅属性/方法签名，关系标注多重性；技术字段如 id/created_at 不出现在领域类图中）：**

```plantuml
@startuml
class Credential {
  username : Username
  status : AccountStatus
  password_hash_ref : HashRef
}
class Account {
  id : UserId
  username : Username
  display_name : DisplayName
}
class RoleAssignment {
  role : Role
  scope : Scope
}
class Role <<enumeration>> {
  Student
  ServiceAdmin
  KnowledgeAdmin
  SystemAdmin
}
class Scope {
  scope_type : ScopeType
  scope_id : Option<ScopeId>
}
class Session {
  user_id : UserId
  expires_at : Instant
  revoked : bool
  is_valid(now) : bool
}
class CurrentUser {
  user_id : UserId
  roles : List<RoleAssignment>
  scope : List<Scope>
}
class Profile {
  student_no : Option<StudentNo>
  school_id : Option<SchoolId>
  college : Option<String>
  major : Option<String>
  grade : Option<String>
}
Credential "1" --> "0..1" Account : 解析
Account "1" --> "0..*" RoleAssignment : 拥有
RoleAssignment "1" *-- "1" Role
RoleAssignment "1" *-- "1" Scope
Account "1" --> "0..*" Session : 发起
Account "1" --> "0..1" Profile : 对应
CurrentUser "1" o-- "1..*" RoleAssignment : 来源
Session ..> CurrentUser : 校验产出
@enduml
```

**持久化：`migrations/0002_auth_sessions.sql`（编号按 `database.md` §8 递增；**内容要点**如下，完整 DDL 在实现阶段落地）：**

| 字段 | 类型（建议） | 约束 | 说明 |
|---|---|---|---|
| `id` | uuid | PK, default `gen_random_uuid()` | 会话标识 |
| `user_id` | uuid | NOT NULL, FK→`users(id)` ON DELETE CASCADE | 归属账号 |
| `token_fingerprint` | text | NOT NULL, **UNIQUE** | 令牌指纹（**不可逆**，不存明文） |
| `issued_at` | timestamptz | NOT NULL default `now()` | 签发时间 |
| `expires_at` | timestamptz | NOT NULL | 过期时间（可判定） |
| `revoked_at` | timestamptz | NULL | 非空即已撤销 |
| `last_used_at` | timestamptz | NULL（可选） | 最近使用时间 |
| `client_info` | text | NULL（可选） | 非敏感客户端标识（**禁存密码/明文令牌**） |

**索引/约束要点：** `UNIQUE(token_fingerprint)`（按指纹查会话，支撑一次查询）；`INDEX(user_id)`（撤销用户全部会话/联动）；有效期与撤销判定在应用层以 `expires_at`/`revoked_at` 表达，**不引入库级触发器**。**不建向量列**。

**身份解析查询（语义，非 SQL 文本）：** 按 `token_fingerprint` 命中会话后，联查 `users.status` + `user_roles(role,scope_type,scope_id)` + `student_profiles`，一次性产出 `CurrentUser` 与 `Profile`，满足 spec 4.1.2"一次查询解析"目标；具体 SQL 形态在实现阶段定稿（运行时 API，禁用编译期宏）。

**`users.password_hash` 使用：** 仅 `AccountRepo` 读取原始哈希交由 `PasswordHasher::verify`；哈希**不进入** `Account`/`CurrentUser`/任何 DTO。

**演示种子（是否提供**待确认**，见 2.11）：** 若提供，使用独立脚本（如 `project/backend/database/seed_demo.sql`），**不混入 migration**；demo 账号 `password_hash` 为**真实一次性生成的 Argon2id 哈希**（禁止明文/禁止硬编码明文口令）；覆盖至少两个学校以验证范围隔离（D03 默认严格隔离）；不含真实学生个人信息（`database.md` §9）。

## 2.4 沙箱设计与编排

> 目标：补齐 `project/backend/database/compose.yaml`（当前 0 字节空文件），提供**可离线启动**的 PostgreSQL + pgvector，使 `0001`/`0002` 迁移与认证端到端可**真实执行验证**。与 `deployment.md` §5/§9/§10、`database.md` §8/§9 保持一致。

**`compose.yaml` 设计（字段级，不含真实密钥）：**

| 项 | 设计 | 依据 |
|---|---|---|
| 服务名 | `db`（单一数据库服务） | spec 7.2.2 |
| 镜像 | `pgvector/pgvector:pg16`（**固定标签，禁 `latest`**） | `deployment.md` §9；镜像已在本机 |
| 容器名 | `campuslife-db`（稳定可复现） | spec 7.2.2 |
| 端口映射 | `"${POSTGRES_PORT:-5432}:5432"`（宿主端口可配置，冲突改 `55432`） | spec 7.1.4 |
| 命名卷 | `campuslife_pgdata:/var/lib/postgresql/data`（持久，重建不丢） | spec 7.2.5 |
| 环境变量 | `POSTGRES_USER`/`POSTGRES_PASSWORD`/`POSTGRES_DB` 来自 `.env`（占位符 `change_me`，**不硬编码真实密钥**） | spec 4.3.7 |
| 健康检查 | `pg_isready -U ${POSTGRES_USER} -d ${POSTGRES_DB}`，含 interval/timeout/retries | spec 4.2.5、7.2.3 |
| 初始化脚本 | 挂载 `./initdb/*.sql` 到 `docker-entrypoint-initdb.d`（幂等 `CREATE EXTENSION IF NOT EXISTS vector;`，不写业务数据） | spec 7.3.1/7.3.2 |
| 网络 | 默认网络，仅本机访问，不额外暴露端口 | spec 7.2.7 |
| 重启策略 | `unless-stopped`（开发便利，非生产语义） | — |

**启动/停止/迁移方式：**

```powershell
# 从仓库根目录；凭据由 .env 提供（不提交）
docker compose -f project/backend/database/compose.yaml up -d
docker compose -f project/backend/database/compose.yaml ps      # 期望 healthy
# 迁移：唯一来源 = 应用启动时 sqlx::migrate!("./migrations")
$env:DATABASE_URL="postgres://campuslife:change_me@localhost:5432/campuslife"
cargo run    # 观察迁移日志
# 停止
docker compose -f project/backend/database/compose.yaml down
# 停止并清空数据（谨慎）
docker compose -f project/backend/database/compose.yaml down -v
```

**迁移执行唯一来源：** 沿用 `backend_foundation` 既有约定——`src/infrastructure/database.rs::run_migrations`（启动时若库可达则执行）。沙箱**不**另行 `sqlx migrate run`，避免两套冲突（`database.md` §8、`development-rules.md` §9、README 现有约定）。

**与契约一致性：** ①镜像标签固定、Compose 启动命令、健康检查排查与 `deployment.md` 一致；②编号递增、不改写已执行迁移、干净库可执行、种子独立标记 demo 与 `database.md` 一致；③不引入 Redis/Kafka/独立向量库（`architecture.md` §7.2）。

**契约偏差提示（**不擅自修改**）：** 沙箱补齐后，`deployment.md` §5"compose.yaml 目前为空位占位，尚未可用"与 `architecture.md` §3"目前为空占位"的**现状描述将过时**；按 spec 7.6.4 须**单独提请更新契约并经评审**后再同步，本轮仅在交付说明中提示，不改 `project/docs/`。

## 2.5 依赖变更方案（`argon2`）

> 本轮**唯一授权新增**的 crate，用于解除 BE13 阻塞。

| 项 | 内容 |
|---|---|
| 新增 crate | `argon2`，版本策略 `0.6`（实测 crates.io `argon2 = "0.6.0"`） |
| feature 选择 | **默认 feature 集**（含 `password-hash` 的 `rand`/`std` 能力用于盐生成）；不额外开启非必要 feature，减少供应链面 |
| 算法 | **Argon2id**（`argon2::Argon2::default()` 或显式 `Argon2id`），输出形如 `$argon2id$...` |
| 传递依赖 | 引入 `password-hash`、`base64ct` 等，属 `argon2` 常规依赖，**无需单独授权**（spec 5.1.4） |
| 影响文件 | `project/backend/Cargo.toml`（新增依赖项）、`project/backend/Cargo.lock`（同步锁定） |
| 必须保持冻结 | 其余依赖（含 `jsonwebtoken`、其它哈希/缓存/中间件库）**一律不新增**；如需引入须另行提请确认 |

**构建路径：**

```powershell
# 工作目录：project/backend
cargo add argon2@0.6        # 联网一次，更新 Cargo.toml + Cargo.lock
cargo check --locked        # 验证编译（含新增依赖）
cargo test --locked         # 验证测试
cargo check --offline       # 依赖缓存后可离线编译
```

- 首次拉取 `argon2` 及传递依赖**需联网**（实测 crates.io 可达）；此后依赖缓存下可 `--offline`。
- `--offline` 在依赖未缓存时**不适用**，不得伪报。
- `Cargo.toml`/`Cargo.lock` 变更须由项目负责人审核（`task-board.md` 8.3、`development-rules.md` §6）。
- **兼容性：** 只增不改既有 API 契约与调用方；`Cargo.lock` 同步锁定后 `--locked` 可复现。
## 2.6 分层与模块设计

**模块清单（在既有 `src/{api,application,domain,infrastructure}` 模块内新增文件，不拆额外 crate，符合 `architecture.md` §4）：**

| 层 | 新增/修改文件 | 内容 | 依赖方向 |
|---|---|---|---|
| `domain` | 新增 `domain/{user.rs, auth.rs, ports.rs}`（或等价组织） | `User`/`Credential`/`Session`/`Role`/`Scope`/`CurrentUser`；`PasswordHasher`/`TokenService`/仓储端口 trait；会话有效性与授权规则 | 不依赖 axum/sqlx/argon2 |
| `application` | 新增 `application/auth.rs`（登录/登出/取当前用户用例） | 编排用例，经端口调用；统一失败语义 | 依赖 `domain` 端口 |
| `infrastructure` | 新增 `infrastructure/{auth_repo.rs, password.rs, token.rs}` | SQLx 仓储、Argon2 实现、令牌实现 | 实现 `domain` 端口 |
| `api` | 新增 `api/auth.rs`（Handler+DTO）、`api/auth_middleware.rs`（中间件+extractor） | HTTP 适配、Bearer 解析、上下文提取、包络 | 依赖 `application` |
| 基础 | 修改 `error.rs`（+401/403/±409）、`config.rs`（+认证配置）、`state.rs`（+端口实例）、`api/router.rs`（+受保护路由与白名单） | 扩展底座 | — |
| 迁移 | 新增 `migrations/0002_auth_sessions.sql` | 会话表 | — |
| 沙箱 | 修改 `database/compose.yaml`、新增 `database/initdb/*.sql`、（待确认）`database/seed_demo.sql` | 编排与初始化 | — |

**不变量（Invariants）：**

1. 业务逻辑**不入** Handler：Handler 只做 DTO 校验、调用用例、映射包络（spec 5.7）。
2. `domain` **不引用** `axum`/`sqlx`/`argon2`；`PasswordHasher`/`TokenService` 为 trait，实现在 `infrastructure`。
3. 身份只能来自认证上下文；`user_id`/`role`/`school_id` **禁止**从请求体/查询参数取值（`api.md` 1.5）。
4. `AppState` 只提供只读依赖（配置、连接池、端口实例）；Handler 不得建池/读环境变量。
5. 令牌**明文不落库**：仅存指纹；密码**明文不落库/不入日志/不入响应**。
6. 数据库访问一律**运行时 API**（`sqlx::query`/`query_as`），**禁用** `sqlx::query!` 编译期宏。

**装配示意（`AppState` 扩展语义，非完整代码）：**

```text
AppState {
  config    : Arc<AppConfig>          // 既有
  db        : Option<PgPool>          // 既有
  hasher    : Arc<dyn PasswordHasher> // 新增（infrastructure::Argon2PasswordHasher）
  tokens    : Arc<dyn TokenService>   // 新增（infrastructure::OpaqueTokenService）
  accounts  : Arc<dyn AccountRepo>    // 新增（infrastructure::SqlxAccountRepo）
  sessions  : Arc<dyn SessionRepo>    // 新增
  profiles  : Arc<dyn ProfileRepo>    // 新增
}
```

> 装配顺序：`Argon2PasswordHasher::from_config(&config)` → `OpaqueTokenService` → 各 SQLx 仓储（持 `db` 的 `Arc`/`PgPool` 克隆）。`db=None` 时仓储在调用期返回具名"库不可用"错误，由用例映射为 503，不 panic。

## 2.7 鉴权与授权设计

**路由与白名单（显式匿名白名单，其余默认受保护）：**

| 路径 | 归类 | 鉴权 | 授权 |
|---|---|---|---|
| `GET /api/v1/health`、`/health/database` | 公开 | 无 | 无 |
| `POST /api/v1/auth/login` | 公开 | 无 | 无 |
| `POST /api/v1/auth/logout` | 受保护 | 需有效令牌 | 本人会话 |
| `GET /api/v1/me` | 受保护 | 需有效令牌 | 本人 |

> 实现要点：**公开路由显式挂载**，受保护路由单独叠加鉴权中间件（`route_layer`），避免对 `/health*`、登录误加鉴权；新增接口未显式标公开即默认受保护（spec 5.3.1-5）。

**当前用户上下文注入：** 鉴权中间件解析 Bearer → 校验会话 → 构造 `CurrentUser` → 以 `Extension<CurrentUser>`（或专用 extractor `AuthContext`）注入请求扩展（复用既有 `Extension` 注入范式）。Handler 通过 `AuthContext` 提取器读取；**缺失即 401**；上下文在请求生命周期内只读（spec 6.5.4）。

**角色与范围隔离：**

- 角色为受控枚举（`student`/`service_admin`/`knowledge_admin`/`system_admin`），非受控值拒绝/忽略并记录（spec 5.4.1-1）。
- 授权按"角色 + 范围（学校/校区）"判定，**不做全局放行**；学生仅本人数据；管理员仅授权范围内。
- **401/403 语义：** 未认证→401 `UNAUTHORIZED`；已认证但越权→403 `FORBIDDEN`（"不可见"策略下可 404 `NOT_FOUND`，语义选择**待确认**，见 2.11）。
- 本轮无管理端业务 API，管理员范围隔离能力以**授权判定的集成/单元测试**覆盖（spec 10.4 AUTH-04/AUTH-06）。
- 越权拒绝记录结构化日志（`request_id` + 用户 + 目标资源类型），**不含敏感内容**。

**`AppError` 扩展方案：** 在 `src/error.rs` 为 `AppError` 增加 `Unauthorized{message}`、`Forbidden{message}`（±`Conflict{message}`），并在 `status_code`/`error_code`/`message`/`details`/构造方法补齐分支；`Unauthorized→401/UNAUTHORIZED`、`Forbidden→403/FORBIDDEN`。既有 400/404/500/503 语义**不变**。

## 2.8 安全设计

| 主题 | 设计 | 依据 |
|---|---|---|
| Argon2 参数 | **Argon2id**；内存/迭代/并行度来自配置且**不低于安全基线**；具体基线值**待确认**（见 2.11）；非法/过弱配置**启动期可读报错或回落安全默认**，不静默降级安全 | spec 5.1.1-5、5.1.3-5 |
| 密码存储 | 仅存 `$argon2id$...` 哈希，带盐；查不到账号时**执行等价哈希校验**防时序枚举 | spec 5.1.1-3、AUTH-02 |
| 令牌生成 | 使用**已在依赖中的 `uuid`**（`v4`）生成高熵不透明令牌；**不新增** `jsonwebtoken`/`hmac`/`sha2` 直接依赖 | spec 5.2.1、5.1.4 |
| 令牌存储 | 服务端**只存指纹**（不可逆），明文仅在登录响应下发一次；查会话按指纹 | spec 6.6.2 |
| 有效期与撤销 | `expires_at` 明确；登出置 `revoked_at`；过期/撤销后→401；账号非 active 时其会话应失效（联动） | spec 5.2.1-2/3/5 |
| 日志脱敏 | 禁止记录密码、完整令牌、`DATABASE_URL`、SQL/堆栈、内部路径；可记录令牌**前缀/指纹** | spec 4.3.5、4.3.6 |
| 错误脱敏 | 401/403 响应与日志不含 SQL/堆栈/连接串/账号存在性/令牌内容；401 三者（不存在/密码错/禁用）**统一文案** | spec 5.6.1-2/3 |
| 配置密钥 | 密钥/凭据只来自环境变量；`.env` 已由根 `.gitignore` 忽略（`.gitignore` 第 18–20 行），`.env.example` 不含真实密钥 | spec 4.3.5 |
| 沙箱凭据 | 沙箱账号/密码仅本地开发，经 `.env` 提供；`compose.yaml` 可提交部分用占位符；不得用于生产 | spec 4.3.7 |
| 令牌传递 | `Authorization: Bearer <token>`（`api.md` 1.1） | — |

> **指纹计算依赖提示：** 若不新增哈希 crate，指纹可基于"随机令牌本身的高熵 + 数据库唯一约束"直接存令牌（等价于不可枚举的随机凭据），或使用 `argon2` 传递依赖 `password-hash`/`base64ct` 不提供的通用摘要能力；**具体指纹算法待确认**（见 2.11），不得为求指纹而擅自新增未授权 crate。
## 2.9 测试方案

**统一验证命令（工作目录 `project/backend`）：**

```powershell
cargo fmt --all --check
cargo check --locked
cargo check --offline
cargo test --locked
```

**（1）单元测试（无数据库、无沙箱依赖，纯逻辑）**

| 对象 | 用例 | 验收断言 |
|---|---|---|
| `error.rs` | 401/403（±409）变体 → 状态码/业务码 | 401→`UNAUTHORIZED`、403→`FORBIDDEN`；响应不含敏感信息 |
| `config.rs` | 认证配置默认值/非法值 | 缺省回落安全默认；非法值报 `InvalidValue`，不 panic |
| Argon2 实现 | 生成→`$argon2id$` 且非明文；正确密码→通过；错误密码→失败；同密码两次→哈希不同 | 带盐、可验证（spec 10.2.3） |
| 令牌实现 | 合法/非法/篡改令牌指纹解析与拒绝 | 不涉及真实存储（spec 10.2.6） |
| 会话有效性规则 | 未过期→有效；过期→无效；撤销→无效 | 纯函数 |
| 授权规则 | 学生本人 vs 他人；管理员范围内 vs 跨范围 | 允许/拒绝正确 |

**（2）集成测试（HTTP，真实回环 + `reqwest`，禁用 tower oneshot）**

- 新增 `tests/auth_api.rs`，沿用 `tests/health_api.rs` 的 `127.0.0.1:0` + `tokio::spawn` + `reqwest` 范式。
- **降级集（无沙箱）**：数据库不可达时 `POST /auth/login`→503；`GET /me`（无令牌）→401；`GET /me`（伪造令牌）→401；未知路径→404；响应含统一包络与 `request_id`，标注"无数据库环境（降级）"。
- **真实沙箱集（需 Docker 沙箱 + 真实 PostgreSQL）**：见下，**必须真实执行并分别留存证据**（命令/响应/日志，脱敏）。

**（3）真实沙箱验证项（对齐 `testing.md` §3.1 与 spec 10.4）**

| 项 | 场景 | 预期 |
|---|---|---|
| 迁移 | 干净库按序执行 `0001`→`0002` | 成功；表/约束符合 `database.md` |
| AUTH-01 | 正确演示凭据登录 | 200 + 有效令牌 + 用户摘要 |
| AUTH-02 | 错误密码 | 401，不泄露账号是否存在 |
| AUTH-03 | 无令牌访问 `/me` | 401 `UNAUTHORIZED` |
| AUTH-04 | 学生访问管理端能力 | 403 `FORBIDDEN`（以授权判定集成测试覆盖） |
| AUTH-05 | 请求体伪造 `user_id` | 服务端仍按令牌用户处理 |
| AUTH-06 | 跨学校/校区读取 | 按范围拒绝或返回不可见（403/404 按 2.11 决策） |
| 撤销 | 登出后再用同令牌访问 `/me` | 401 |
| 过期 | 过期令牌访问 | 401 |
| 沙箱自身 | `up -d` 后 healthy；重启持久；`vector` 扩展可用；凭据不在可提交文件明文 | 全部满足 |

**验收标准与标注规则：** ①编译/格式/测试门槛全绿；②**沙箱真实验证与无库降级必须分别标注**，未启动沙箱时不得声明"登录真实可用"；③未执行/环境阻塞项标为**阻塞/未执行**，禁止伪报（`testing.md` §1、spec 10.7）。

## 2.10 分阶段实施步骤与验收判据

> 交付顺序与依赖：A1/A2/A3/A4 可并行；A5 依赖 A4；A6 依赖 A1；A7 依赖 D08 决策；A8 需 A6/A7 至少其一；A10 需 A7/A8。

| 阶段 | 目标 | 主要产出 | 验收判据（可执行） | 回滚/风险点 |
|---|---|---|---|---|
| **A1** | 依赖变更 | `Cargo.toml`/`Cargo.lock` 新增 `argon2` | `cargo check --locked` 通过；无其它新 crate | 回滚：移除依赖；风险：首次需联网拉取 |
| **A2** | 错误模型扩展 | `error.rs` 增 401/403（±409） | `cargo test --locked error` 通过；响应脱敏 | 风险：需同步五处 match；编译器强制穷尽即可兜住 |
| **A3** | 认证配置项 | `config.rs` + `.env.example` 增认证配置 | `cargo test --locked config` 通过；无硬编码密钥 | 风险：既有默认值测试需同步扩测 |
| **A4** | 沙箱编排 | `compose.yaml` + `initdb/*.sql` | `docker compose ... up -d` 可启动且 healthy；`vector` 扩展可用 | 风险：宿主端口冲突（改 `55432`）；镜像已在本机可离线 |
| **A5** | 会话数据模型 | `0002_auth_sessions.sql` | 干净沙箱库按序执行成功；`cargo check --locked` 通过 | 风险：不得改写 `0001`；编号须经负责人分配 |
| **A6** | 凭据校验（BE13） | `infrastructure/password.rs` + `domain` 端口 | 沙箱真实验证 AUTH-01/02；单元测试通过 | 风险：Argon2 参数未定（用可配置 + 安全默认） |
| **A7** | 会话与令牌（D08） | `infrastructure/token.rs` + 会话仓储 | 签发/校验/撤销；过期与撤销后 401；**需沙箱真实验证** | **依赖 D08 决策**；风险：指纹算法未定（待确认） |
| **A8** | 认证中间件与上下文（BE14） | `api/auth_middleware.rs` | 受保护路由统一鉴权；伪造 `user_id` 无效；白名单生效；401 一致 | 风险：层序错误导致误放行（AUTH-03 覆盖） |
| **A9** | 授权检查（BE15） | `domain` 授权规则 + 用例 | 范围隔离生效；越权可追踪；**需沙箱真实验证 AUTH-06** | 风险：403/404 语义未定（见 2.11） |
| **A10** | 认证 API（BE16） | `api/auth.rs`（login/logout/me） | 与 `api.md` 第 3 章一致；包络与 `request_id` 正确 | 风险：`grade` 类型差异（见 2.11） |
| **A11** | 测试与验收 | 单元 + 集成 + 沙箱验证 | 编译/格式/测试门槛通过；真实验证与降级分别标注 | 风险：无沙箱时相关项须标阻塞 |
| **A12** | 归档 | `project/backend/README.md` 说明 | 标注不做清单、待确认决策点、阻塞项、降级说明 | 风险：不得出现"已上线"失实表述 |

**通用回滚原则：** 每阶段独立可编译；A1（依赖）与 A5（迁移）为**只能前进**的关键点——A1 回滚即移除依赖，A5 若已执行则**不改写**、以新迁移修正（`database.md` §8）。

## 2.11 待确认决策点与缺失输入清单

> 以下项**保持"待确认"**，**不得**由本设计擅自定稿。实现前需用户确认；缺失时采用"可配置 + 安全默认 + 如实标注"策略，但**不得**以不安全替代冒充完成。

| 编号 | 事项 | 状态 | 对本设计的影响 | 建议默认（待确认） |
|---|---|---|---|---|
| D08 | 令牌机制与撤销策略 | OPEN（首要） | 决定令牌方案/有效期/退出语义 | **服务端会话 + 不透明令牌**（`uuid` 生成）；备选 JWT 需另行授权 `jsonwebtoken` |
| 新增-B1 | 密码哈希方案 | 已决策：`argon2`（Argon2id） | 解除 A6 阻塞 | 依 `api.md` 第 3 章 |
| 新增-B8 | 沙箱方案 | 已决策：Compose + `pgvector/pgvector:pg16` | 解除真实执行阻塞 | 端口默认 5432，冲突改 55432 |
| 新增-B2 | 迁移编号/命名 | 建议值 | 决定新增迁移文件名 | `0002_auth_sessions.sql`（编号待统一分配） |
| 新增-B3 | 令牌有效期默认值 | **缺失输入** | 影响 `expires_at` 与安全 | 待用户确认；缺失用内部安全默认并如实体现 |
| 新增-B4 | 越权语义：403 vs 404（不可见） | **缺失输入** | 影响 A9 与测试断言 | 建议：明确越权 403；资源不存在/不可见 404 |
| 新增-B5 | 数据库不可用时鉴权：401 vs 503 | **缺失输入** | 影响 A8 降级策略 | 建议：无法确认身份→503，避免误判为未登录 |
| 新增-B9 | Argon2 参数具体值 | **缺失输入** | 影响登录耗时与安全 | 可配置 + 安全默认（不低于基线） |
| 新增-B10 | 是否提供演示账号与种子 | **缺失输入** | 影响 AUTH 系列真实验证 | 建议提供 demo 学生/管理员（独立脚本、真实哈希、标注 demo） |
| 新增-B11 | 沙箱宿主端口与凭据 | **缺失输入** | 影响 `DATABASE_URL` 与启动 | 默认 5432；冲突改 55432；凭据经 `.env` |
| — | 令牌**指纹算法** | **缺失输入** | 影响令牌存储形态 | 不新增未授权 crate 前提下选定（见 2.8 提示） |
| — | 重复登出语义（200 幂等 vs 401） | 待确认 | 影响 `/auth/logout` 断言 | 建议按幂等 200，须与文档一致 |
| — | 是否新增 409 `CONFLICT` | 待确认 | 影响错误模型 | 按需最小引入 |
| — | `student_profiles.grade`（`text`）与 `api.md` 3.2 `grade`（数字）差异 | **缺失输入** | 影响 `/me` DTO | 建议 DTO 按契约输出，转换策略待确认；**不改写 `0001`** |
| D03 | 单校/双校数据范围 | OPEN | 影响范围隔离默认与种子 | 默认严格隔离；种子若提供需覆盖≥2 学校 |
| D07 | 认证模型 | OPEN→收敛为账号登录 | 决定登录契约 | 演示账号 + 服务端 Argon2 哈希 |
| 新增-B7 | 审计记录方式（是否落 `audit_logs`） | 待确认 | 影响是否新增审计表 | 建议本轮仅结构化日志，审计表延后 |
| 新增-B6 | 是否纳入 `PATCH /me`、管理端用户/角色 API | 待确认 | 影响范围 | 建议延后（`PATCH /me`→404） |
| D02/D02b/D09/D13 | Embedding 维度/zhparser/存储/部署 | OPEN | 本轮不涉及 | 保持不涉及；沙箱仅启用扩展，不建向量列 |

**缺失输入清单（需用户提供）：** ①令牌有效期默认值；②越权 403/404 选择；③数据库不可用降级 401/503 选择；④Argon2 三参数具体值；⑤是否提供演示账号与种子；⑥沙箱宿主端口与凭据；⑦令牌指纹算法取向；⑧`grade` 字段类型对齐策略。

**契约偏差提请（单独评审，本轮不改文档）：** `deployment.md` §5、`architecture.md` §3 中 `compose.yaml`"空占位/尚未可用"现状描述在 A4 后过时；`.env.example`、`docs` 中若干"尚未创建"表述亦需同步。按 spec 7.6.4，须**先提请更新契约并评审**，再同步实现。

---

> **本设计只输出实现方案，不修改任何代码或 `project/docs/` 契约；令牌机制（D08）、令牌有效期、越权语义、数据库不可用降级语义、Argon2 参数、种子与沙箱端口/凭据等仍为未决项，须经用户确认后方可定稿实现。下一步的 tasks.md 由 spec-task-agent 负责。**