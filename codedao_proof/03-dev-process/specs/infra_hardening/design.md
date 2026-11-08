# CampusLife 基础设施加固技术设计

> **特性标识：** infra_hardening
> **文档类型：** 技术设计（Design，"如何做"，不含逐行实现）
> **上游需求：** `.codeartsdoer/specs/infra_hardening/spec.md`
> **契约基线：** `project/docs/api.md`、`project/docs/deployment.md`、`project/docs/plans/API接口契约.md`、`project/docs/plans/数据库设计.md` §11、`project/docs/demo-script.md`、`project/docs/服务平台总览.md` §3.3、`project/docs/plans/发布检查清单.md`
> **对应分支：** `feature/infra-hardening`
> **范围：** 三项互不依赖的加固——request_id 前缀规范化、演示账号种子脚本、本地编排容器自愈；明确排除优雅退出、前端改动、migrations 结构改动。

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---------|---------|---------|--------|
| 请求追踪标识的读取、校验、注入与响应头回显 | `request_id` 中间件读取 `x-request-id`，合法则沿用否则生成，注入扩展并回显响应头 | `project/backend/src/api/middleware.rs:12-25` | 75% |
| 追踪标识合法性判定（允许 `_`） | `is_valid`：非空、长度 ≤128、字符集 `[A-Za-z0-9_-]` | `project/backend/src/error.rs:114-120` | 100% |
| 成功/错误响应包络携带 `request_id` | `ApiResponse<T>` 与 `ApiErrorBody` 均含 `request_id` 字段，由 `RequestId` 取值 | `project/backend/src/error.rs:122-167`、`326-345` | 100% |
| 客户端合法标识原样沿用 | `parse_or_generate` 合法即 `Self(value.to_string())`，不加前缀 | `project/backend/src/error.rs:102-107` | 100% |
| Argon2id 密码哈希（参数源自配置） | `Argon2PasswordHasher::from_config` 读取 `auth_argon2_*`，`hash` 自动随机盐 | `project/backend/src/infrastructure/password.rs:13-37` | 100% |
| 配置加载与 `.env` 兜底、fail-fast | `AppConfig::from_env` 先 `dotenvy::dotenv()` 再从环境变量加载，缺必填返回可读错误 | `project/backend/src/config.rs:97-100`、`168-180` | 100% |
| 登录、取当前用户、角色/资料加载 | `AuthService::login`/`current_user`；`SqlxAccountRepo`/`SqlxIdentityRepo` | `project/backend/src/application/auth.rs:74-247`、`project/backend/src/infrastructure/auth_repo.rs:44-245` | 100% |
| 受控角色枚举与授权范围模型 | `Role`（student/service_admin/knowledge_admin/system_admin）与 `Scope`（global/school/campus） | `project/backend/src/domain/user.rs:6-58` | 100% |
| 核心表结构（schools/campuses/users/user_roles/student_profiles） | migration 0001 建立上述表与唯一约束、外键 | `project/backend/migrations/0001_core_entities.sql:6-59` | 100% |
| 数据库连接池与迁移执行机制 | `create_lazy_pool`（惰性）、`run_migrations`（编译期嵌入） | `project/backend/src/infrastructure/database.rs:11-24` | 100% |
| db 服务容器自愈策略 | `restart: unless-stopped` 已存在于数据库编排与生产覆盖层 | `project/backend/database/compose.yaml:26`、`deploy/compose.prod.yaml:17`、`34` | 100% |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---------|---------|---------|---------|
| 服务端自行生成的 `request_id` 带 `req_` 前缀 | `RequestId::generate` 直接输出裸 `Uuid::new_v4().to_string()` | 输出格式差异：需新增固定前缀；`is_valid` 已允许 `_`，前缀不违反既有字符集 | 修改 `generate` 输出为 `req_` + uuid v4；同步更新 `middleware.rs:10` 注释为"生成带 `req_` 前缀的 uuid v4" |
| 演示账号种子装载能力 | 存量无种子能力，`project/backend/test-data/` 仅有占位说明 | 全新能力；但可复用配置加载、Argon2 哈希、领域角色枚举与既有表结构 | 新增独立 bin `seed_demo`，复用 `AppConfig::from_env`、`Argon2PasswordHasher`、`domain::user::Role` 语义，全部走运行时 `sqlx::query` |
| 本地全栈编排 backend/frontend 自愈 | `deploy/compose.yaml` 的 backend/frontend 无 `restart` 字段 | 两个 service 各缺自愈策略 | 两个 service 各补 `restart: unless-stopped`；数据库编排与生产覆盖层不改动 |
| 契约文档与代码一致性 | `api.md`/`API接口契约.md` 字段说明未提及前缀，16 处示例值为裸 uuid（`api.md` 8 处、`API接口契约.md` 8 处） | 文档描述与改造后行为不符 | 字段说明补充前缀语义；示例值统一改为 `req_` 前缀；`deployment.md` 种子与自愈说明同步 |
| 后端多 bin 下的默认运行目标 | 存量仅有 `src/main.rs`（bin 名 `backend`），`cargo run` 唯一 | 新增 `src/bin/seed_demo.rs` 后存在两个 bin target，`cargo run` 将无法自动判定目标 | `Cargo.toml [package]` 增加 `default-run = "backend"`，保持 `deployment.md` §6 的 `cargo run` 行为不变（非新增依赖） |

### 1.1.3 需要新增的功能或接口

**A. 请求追踪标识模块（无新增接口，仅行为扩展）**

1. 服务端生成值格式契约：`req_` 前缀 + uuid v4（输入：无；输出：带前缀标识；核心逻辑：`generate` 拼接前缀）。
2. 契约文档示例值与说明同步（无运行时接口）。
3. 依赖关系：无新增依赖，复用 `uuid`。

**B. 演示账号种子模块（新增 CLI 入口）**

1. `seed_demo` 可执行入口（bin）：输入 `DATABASE_URL` 及 Argon2 参数（经配置加载），输出终端结果与退出码。
2. 幂等装载子能力：演示学校（code=DEMO）、演示校区（主校区）、三类演示账号与角色授权范围、学生资料（学号 `2024DEMO001`）。
3. 依赖关系：依赖 `config`（配置）、`infrastructure::password`（哈希）、`infrastructure/database`（连接语义）、`domain::user`（角色语义）；不依赖 `api`/`application` 运行期装配。

**C. 本地编排自愈模块（新增配置项）**

1. `backend` 服务自愈配置项。
2. `frontend` 服务自愈配置项。
3. 依赖关系：仅 `deploy/compose.yaml` 内部；不改动 `database/compose.yaml` 与 `compose.prod.yaml`。

**D. 文档新增物**

1. `project/backend/test-data/README.md`：账号清单、初始口令、执行命令、幂等特性、与 `数据库设计.md` §11 的对应关系。

## 1.2 存量功能详细分析

### 1.2.1 请求追踪标识（`RequestId`）

- **接口契约**：`generate() -> RequestId`；`parse_or_generate(Option<&str>) -> RequestId`；`as_str() -> &str`。无异常返回，纯函数式。
- **业务规则**：`is_valid` 要求非空、`len() <= 128`、字符全部落在 `[A-Za-z0-9_-]`。合法客户端值原样沿用；否则回退生成。
- **扩展点**：无专用钩子；唯一生成入口为 `generate`，因此前缀改造点收敛、影响面小。
- **约束**：
  1. 生成值会被写入响应头 `x-request-id`（`HeaderValue::from_str`），`req_` 为 ASCII，安全合规。
  2. 长度上限 128 为字节长度；`req_` + 36 字符 uuid = 40 字符，远低于上限，不触界。
  3. `is_valid` 已允许 `_`，故客户端传入含下划线的合法标识仍原样沿用，**不得**因新增前缀而收紧判定（spec §4.5 兼容性要求）。

### 1.2.2 Argon2 密码哈希（`Argon2PasswordHasher`）

- **接口契约**：`from_config(&AppConfig) -> Self`；`hash(&str) -> Result<String, PortError>`；`verify(&str, &str) -> Result<bool, PortError>`。
- **业务规则**：算法 Argon2id、版本 V0x13；参数取自 `auth_argon2_memory_kib`/`iterations`/`parallelism`；`hash` 自动生成随机盐并输出 PHC 字符串（`$argon2id$...`）。
- **扩展点**：无。
- **约束**：配置层已对参数设安全下限（memory ≥ 8192、iterations ≥ 1、parallelism ≥ 1）。种子装载**必须**复用同一 `from_config`，否则哈希参数与注册/登录不一致，将导致演示口令无法通过校验（spec §5.2.1 第 6 条）。

### 1.2.3 用户与角色存储约束（种子幂等的关键约束）

- **唯一约束与可空列语义**：`user_roles` 定义 `UNIQUE (user_id, role, scope_type, scope_id)`，其中 `scope_id` **可空**；`users.username`、`schools.code`、`student_profiles.user_id`、`campuses(school_id, code)` 均为非空唯一键。
- **关键结论（设计判定依据）**：PostgreSQL 唯一约束对含 `NULL` 的行**不做去重**（`NULL` 互不相等）。因此管理员行的 `(user_id, role, 'global', NULL)` 无法通过 `ON CONFLICT (user_id, role, scope_type, scope_id)` 命中冲突。**种子脚本对角色行的幂等不能依赖唯一约束**，须采用"按用户先删后建"或等价的显式守卫策略（详见 §2.2.4）。
- **约束边界**：`users.status` 默认 `'active'`；`Account::is_active` 以 `status == "active"` 判定，登录要求账号处于可用状态，故种子须重置 `status='active'`。
- **外键依赖**：`campuses.school_id → schools.id`；`student_profiles.user_id → users.id`、`student_profiles.school_id → schools.id`（`ON DELETE SET NULL`）。种子写入顺序须先学校、后校区与资料。

### 1.2.4 编排与文档现状

- `deploy/compose.yaml` 由 `include: ../project/backend/database/compose.yaml` 引入 `db`，仅在其上补 `networks`；`backend`/`frontend` 均无 `restart`（待补），`db` 的自愈策略由其来源文件提供（不重复添加）。
- `deploy/compose.prod.yaml` 为生产覆盖层，`backend`/`frontend` 已含 `restart: unless-stopped`，本轮**不得改动**。
- 文档方面：`deployment.md` §8 第 5 步仍写"由后端负责人在数据库中准备"（待改为 `seed_demo`），§8 第 3 步与 §10 排障表缺自愈说明；`api.md`/`API接口契约.md` 的 `request_id` 说明与示例值待同步。

### 1.2.5 分层与依赖约束（设计红线）

- `domain` 不依赖 `sqlx`/`argon2`（`lib.rs` 分层声明：`api → application → domain`，`infrastructure` 提供适配）。
- 除既有 `argon2` 外不新增 crate 依赖。种子 bin 属于装配层（与 `main.rs` 同级），可使用 `infrastructure` 与 `config`，不向上依赖 `api`/`application`。
---

# 二、增量设计方案

> 设计取舍总原则：三项加固互不依赖、可独立实现与独立验证；追踪标识只改生成入口；种子能力以独立 CLI 落地、不改 migrations；自愈策略仅补两个缺失字段。

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
skinparam componentStyle rectangle

actor "运维/开发者" as OPS
actor "演示操作者" as DEMO
component "前端 / API 调用方" as FE

node "CampusLife 后端服务 (backend)" as APP
database "PostgreSQL (+pgvector)" as DB
node "Docker / Compose 运行时" as DOCKER
component "seed_demo (独立 bin)" as SEED

FE --> APP : HTTP 请求\n(可选 header: x-request-id)\n同步、高频
APP ..> FE : 统一响应包络\n(含 request_id, 头 x-request-id 回显)

DEMO --> APP : POST /auth/login\n(HTTPS/HTTP)
OPS --> SEED : 显式执行命令\ncargo run --bin seed_demo\n低频、手动
SEED --> DB : 幂等写入\n(sqlx 运行时查询, 单事务)
SEED ..> OPS : 终端结果 + 退出码

OPS --> DOCKER : docker compose up -d
DOCKER --> APP : 启动/重启容器\n(依据 restart 策略自动恢复)

APP --> DB : 业务查询\n(连接池, 惰性建立)
@enduml
```

> 说明：`seed_demo` 与后端服务**不共享进程**，仅共享同一数据库与同一配置/哈希语义；`request_id` 能力不依赖数据库往返。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle

package "api (适配层)" {
  component "api::middleware::request_id" as MW
}
package "error (跨层基础)" {
  component "error::RequestId" as RID
}
package "config (跨层基础)" {
  component "AppConfig::from_env" as CFG
}
package "infrastructure (外部适配)" {
  component "Argon2PasswordHasher" as HASH
  component "database::create_lazy_pool" as POOL
}
package "domain (纯领域)" {
  component "user::Role / Scope" as ROLE
  component "ports::PasswordHasher" as PORT
}
package "bin (装配层)" {
  component "seed_demo" as SEED
}
package "deploy (编排)" {
  component "compose.yaml (backend/frontend restart)" as COMPOSE
}

FE_NOTE [[ 说明 ]]
MW --> RID : generate/parse_or_generate\n每请求一次
MW ..> POOL : 间接（Handler 使用）
SEED --> CFG : 启动时一次
SEED --> HASH : 每账号一次 hash
SEED --> POOL : 启动时一次（真实连接）
HASH ..|> PORT : 实现
SEED ..> ROLE : 复用受控角色语义\n(引用取值常量/字符串)
COMPOSE ..> MW : 运行期容器自动恢复
@enduml
```

> 依赖频率说明：`MW → RID` 为每请求；`SEED → HASH` 为每个演示账号一次（共 3 次）；`SEED → CFG/POOL` 为启动时一次。`domain` 层保持零外部依赖。

### 2.1.3 实现设计文档

#### （1）请求追踪标识处理流程（含前缀扩展）

```plantuml
@startuml
start
:接收请求;
if (请求头含 x-request-id 且合法?) then (是)
  :原样沿用客户端标识;
else (否 / 缺失)
  :生成 "req_" + uuid v4;
endif
:注入请求扩展;
:执行业务 Handler;
:写入响应头 x-request-id;
:响应包络携带 request_id;
stop
@enduml
```

- 分支触发条件：合法性判定沿用 `is_valid`（非空、≤128、`[A-Za-z0-9_-]`）；判定规则**不因前缀变化**。
- 处理策略：仅"服务端生成"分支新增 `req_` 前缀；其余分支行为保持不变。

#### （2）种子装载流程（含失败回滚）

```plantuml
@startuml
start
:加载配置 (DATABASE_URL / Argon2 参数);
if (配置加载成功?) then (否)
  :打印可读错误; :退出码 1;
  stop
endif
:建立数据库连接 (运行时, 非编译期宏);
if (连接成功?) then (否)
  :打印可读错误; :退出码 1;
  stop
endif
:开启单事务;
:幂等写入 学校 / 校区 / 账号 / 角色 / 学生资料;
if (写入全部成功?) then (是)
  :提交事务;
  :打印结果摘要; :退出码 0;
else (否)
  :回滚事务 (不残留部分数据);
  :打印可读错误; :退出码 1;
endif
stop
@enduml
```

- **事务设计**：全部装载在单一事务内完成，任一步失败即整体回滚，满足 spec §5.2.3 异常场景 2"不写入部分数据、不静默成功"。
- **可重复执行**：每一步写入均采用幂等策略（见 §2.2.2 内部装载契约），连续两次执行结果一致、退出码均为 0，且管理员角色与账号状态被重置回既定值。

#### （3）种子幂等策略（关键设计决策）

由于 `user_roles` 的唯一约束含可空列 `scope_id`，PostgreSQL 对 `NULL` 行不做去重（详见 §1.2.3），因此角色行**不能**用 `ON CONFLICT` 实现幂等。设计采用按对象类型区分策略：

| 演示对象 | 唯一键（冲突判定依据） | 幂等策略 | 重置语义 |
|---|---|---|---|
| 演示学校 | `code = 'DEMO'` | `INSERT ... ON CONFLICT (code) DO UPDATE`（更新 `name`、`updated_at`） | 名称归一 |
| 演示校区 | `UNIQUE (school_id, code)` | `INSERT ... ON CONFLICT (school_id, code) DO UPDATE` | 名称归一 |
| 演示账号 | `username` | `INSERT ... ON CONFLICT (username) DO UPDATE`（重置 `password_hash`、`status='active'`、`updated_at`） | 口令与状态重置 |
| 用户角色（含 NULL scope） | **不可依赖唯一约束** | 按 `user_id` **先删除该用户的既有角色行，再按既定清单重建** | 授权范围重置，且不产生重复行 |
| 学生资料 | `user_id`（`UNIQUE`） | `INSERT ... ON CONFLICT (user_id) DO UPDATE`（重置 `student_no`、`school_id`、`updated_at`） | 绑定归一 |

- 决策理由：以"先删后建"替代角色行的 upsert，是因为 `scope_id IS NULL` 使唯一约束无法命中；该策略结果确定、无重复行、并天然具备"授权范围重置"能力，符合 spec §5.2.1 第 2/7 条。
- 兼容性影响：仅作用于三个演示账号的 `user_roles` 行，不影响其它用户；`ON DELETE CASCADE` 不触发（仅删角色行，未删用户）。

#### （4）演示对象与哈希约定

- 学校：名称"演示大学"、`code='DEMO'`（明确演示标识）。
- 校区：名称"主校区"、归属演示大学。
- 账号：`demo_student`（`student`，`scope_type='self'`、`scope_id=NULL`，与注册默认一致）；`demo_service_admin`（`service_admin`，`scope_type='global'`、`scope_id=NULL`）；`demo_knowledge_admin`（`knowledge_admin`，`scope_type='global'`、`scope_id=NULL`）。
- 初始口令：统一 `Demo@2026`，三账号共用；以 Argon2id 哈希落库（`Argon2PasswordHasher::from_config`，参数与注册/登录完全一致），禁止明文入库。
- 学生资料：绑定 `demo_student` 与演示大学，`student_no='2024DEMO001'`。

## 2.2 接口设计

### 2.2.1 总体设计

| 接口/契约 | 载体 | 变更类型 | 稳定性 | 说明 |
|---|---|---|---|---|
| `request_id` 响应字段契约 | 统一响应包络（`api.md` §1.2/§1.3） | 语义扩展（生成值新增前缀） | 稳定 | 字段名、位置、成功/错误共用语义**不变** |
| 后端入口 bin 契约 | `seed_demo` 可执行文件 | 新增 | 实验（仅开发/演示） | 独立 bin，显式执行 |
| 内部装载契约 | `seed_demo` → PostgreSQL | 新增 | 实验 | 幂等键与重置语义见 §2.1.3(3) |
| 编排自愈配置契约 | `deploy/compose.yaml` service 字段 | 新增字段 | 稳定 | 仅 backend/frontend |
| 文档契约 | `test-data/README.md`（新增）、`api.md`、`API接口契约.md`、`deployment.md` | 更新 | 稳定 | 与代码同步 |

命名与业务语言一致性：种子对象名沿用领域术语（学校/校区/账号/角色授权范围/学生资料），CLI 名称 `seed_demo` 与文档 `demo-script.md` 的"演示账号"表述一致。

### 2.2.2 接口清单

#### 接口 A：请求追踪标识契约

- **接口签名**（既有类型，行为扩展）：
  - `RequestId::generate() -> RequestId`
  - `RequestId::parse_or_generate(raw: Option<&str>) -> RequestId`
  - `RequestId::as_str(&self) -> &str`
- **业务说明**：串联一次请求的日志与响应；客户端可携带自有标识，服务端缺失/非法时生成带前缀标识。
- **前置条件**：无。
- **后置条件**：`generate()` 返回值的 `as_str()` 以 `req_` 开头；`parse_or_generate` 对合法输入返回与输入完全相同的字符串，对非法/缺失输入返回带前缀的生成值。
- **异常映射**：无异常返回；非法输入静默回退为生成值（不向客户端回显非法内容）。
- **调用示例**（真实命令，验证头回显与包络）：

```bash
# 未携带 x-request-id：响应体与响应头均应含 req_ 前缀值
curl -i http://localhost:8080/api/v1/health
# 期望：x-request-id: req_xxxxxxxx-xxxx-4xxx-xxxx-xxxxxxxxxxxx
#       "request_id":"req_xxxxxxxx-xxxx-4xxx-xxxx-xxxxxxxxxxxx"

# 携带合法 x-request-id：应原样沿用，不加前缀
curl -i -H "x-request-id: trace-001_XYZ" http://localhost:8080/api/v1/health
# 期望：x-request-id: trace-001_XYZ 且 "request_id":"trace-001_XYZ"
```

> 变更策略：`req_` 前缀为**新增格式**，客户端不应将 `request_id` 解析为 uuid 使用；若未来需要收紧/改变前缀，须先更新契约文档（破坏性变更升级 `/api/v2`）。为支撑一致性，`error.rs` 的 request_id 测试旁新增断言：`RequestId::generate().as_str().starts_with("req_")`。

#### 接口 B：`seed_demo` CLI 入口

- **接口签名**：`fn main() -> ExitCode`（bin 目标名 `seed_demo`，路径 `project/backend/src/bin/seed_demo.rs`）。
- **业务说明**：显式装载演示环境初始数据，可重复执行；仅开发/演示使用。
- **输入**：环境变量（含 `.env` 兜底）——`DATABASE_URL`（必填）、`AUTH_ARGON2_MEMORY_KIB`/`AUTH_ARGON2_ITERATIONS`/`AUTH_ARGON2_PARALLELISM`（可选，默认与后端一致）。
- **前置条件**：目标数据库已完成 migrations（表结构存在）；数据库可达。
- **后置条件**：演示学校/校区/三类账号与角色授权范围/学生资料处于既定状态；退出码 0。
- **异常映射**：
  - 配置缺失 → 可读错误信息，退出码 1；
  - 数据库不可达 → 可读错误信息，退出码 1；
  - 任一 SQL 失败 → 事务回滚 + 可读错误，退出码 1。
- **实现约束**：使用运行时 `sqlx::query`（**不使用编译期 `query!` 宏**，避免构建期依赖在线数据库）；哈希复用 `Argon2PasswordHasher::from_config`；种子**不由服务启动触发**。
- **调用示例**（真实命令）：

```bash
cd project/backend
cargo run --bin seed_demo
# 期望：输出"演示数据装载完成"类摘要，退出码 0；重复执行结果一致
```

> 关键配套变更：因新增第二个 bin，须在 `project/backend/Cargo.toml` 的 `[package]` 增加 `default-run = "backend"`，否则 `cargo run`（`deployment.md` §6 使用）会因多 bin 目标而无法自动判定。

#### 接口 C：内部装载契约（幂等键映射）

| 对象 | 写入目标表 | 冲突目标 | 更新列（重置项） |
|---|---|---|---|
| 演示学校 | `schools` | `(code)` | `name`, `updated_at` |
| 演示校区 | `campuses` | `(school_id, code)` | `name`, `updated_at` |
| 演示账号 | `users` | `(username)` | `password_hash`, `status='active'`, `updated_at` |
| 用户角色 | `user_roles` | 无（先 `DELETE WHERE user_id`，再插入既定清单） | 授权范围重置 |
| 学生资料 | `student_profiles` | `(user_id)` | `student_no`, `school_id`, `updated_at` |

> 依赖顺序：先 `schools` → 再 `campuses` 与 `users` → 再 `user_roles` 与 `student_profiles`；学校与账号的写入结果需回取主键（`RETURNING id`）供下游引用。

#### 接口 D：编排自愈配置契约

- **接口签名**（Compose service 字段）：`deploy/compose.yaml` 中 `services.backend.restart` 与 `services.frontend.restart` = `unless-stopped`。
- **业务说明**：宿主机/容器运行时重启后自动恢复本地全栈服务。
- **前置条件**：Docker Desktop 已开机自启（文档提示项，非配置强制）。
- **后置条件**：`docker compose config` 输出中 backend/frontend 均含 `restart: unless-stopped`。
- **异常映射**：不适用。
- **调用示例**（真实验证命令）：

```bash
cd deploy
docker compose config | grep -A14 "backend:"
# 期望：backend/frontend service 下出现 restart: unless-stopped
```

> 边界：不改动 `project/backend/database/compose.yaml`（db 已有策略）与 `deploy/compose.prod.yaml`（生产覆盖层已有策略）。

#### 接口 E：文档契约

| 文档 | 接口/内容 | 变更 |
|---|---|---|
| `project/docs/api.md` | §1.2/§1.3 的 `request_id` 字段说明与示例 | 说明补充前缀与 `x-request-id` 沿用语义；8 处示例值改为 `req_` 前缀 |
| `project/docs/plans/API接口契约.md` | §1 总则第 8 条 + §1.2/§1.3 示例 | 第 8 条后补格式说明；8 处示例值改为 `req_` 前缀 |
| `project/docs/deployment.md` | §8 第 5 步、§10 排障表 | 种子改为 `cargo run --bin seed_demo`；补自愈说明与排障行 |
| `project/backend/test-data/README.md` | 新增 | 账号清单、口令、命令、幂等特性、与 `数据库设计.md` §11 对应关系 |

## 2.3 数据模型

### 2.3.1 设计目标

1. **领域对齐**：种子对象与 `spec.md` 术语、`数据库设计.md` §11 种子规则一致，不复用数据库思维命名。
2. **幂等可重置**：以业务唯一键作为幂等锚点，重复执行结果确定，且可重置账号状态与授权范围。
3. **兼容存量**：完全复用既有 5 张表结构，**不新增表、不改 migrations**；与既有注册默认角色（`student`/`self`）保持一致。
4. **安全**：口令仅以 Argon2id 哈希持久化；演示标识（`DEMO`/`2024DEMO001`/`演示大学`）显式体现演示用途。
5. **可清零语法差异**：角色行以"先删后建"表达，规避 `NULL` 唯一约束不可命中的问题。

### 2.3.2 模型实现

```plantuml
@startuml
skinparam classAttributeIconSize 0

class "演示种子聚合\n(DemoSeed)" as SEED {
  +装载()
}

class "演示学校\nSchool(code=DEMO)" as SCHOOL {
  +名称: 演示大学
  +编码: DEMO
}

class "演示校区\nCampus" as CAMPUS {
  +名称: 主校区
}

class "演示账号\nAccount" as ACCOUNT {
  +用户名
  +口令(哈希后落库)
  +状态: active
}

class "角色授权范围\nRoleAssignment" as ROLE {
  +角色: student|service_admin|knowledge_admin
  +范围类型: self|global
  +范围标识: 可空
}

class "学生资料\nStudentProfile" as PROFILE {
  +学号: 2024DEMO001
}

SEED "1" *-- "1" SCHOOL : 装载
SCHOOL "1" o-- "0..*" CAMPUS : 归属
SEED "1" *-- "3" ACCOUNT : 装载
ACCOUNT "1" o-- "1..*" ROLE : 授予
ACCOUNT "1" o-- "0..1" PROFILE : 学生专属
SCHOOL "1" o-- "0..*" PROFILE : 学校隔离绑定
@enduml
```

- **对象关系**：`DemoSeed` 为装载聚合根；每所演示学校下可有多个校区；每个演示账号可有多条角色授权；学生资料依附学生账号并绑定学校（多重性见图中标注）。
- **创建/销毁策略**：对象由 `seed_demo` 一次性创建；重复执行以幂等键更新既有对象（学校/校区/账号/资料），角色行按用户重建（等价重置）。
- **持久化策略**：由装配层经 `sqlx` 运行时查询写入既有表；单事务提交；状态与口令以"重置为既定值"为生命周期终点，服务启动不参与装载。
- **技术字段（主键、时间戳）由数据库默认值生成，不在领域模型中表达**。