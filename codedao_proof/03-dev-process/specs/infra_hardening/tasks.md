# CampusLife 基础设施加固实现任务清单

> **特性标识：** infra_hardening
> **上游文档：** `.codeartsdoer/specs/infra_hardening/spec.md`、`.codeartsdoer/specs/infra_hardening/design.md`
> **分支：** `feature/infra-hardening`（从 `main` 切出，禁止直接在 `main` 开发）
> **范围：** 三项互不依赖的加固——请求追踪标识规范化、演示账号种子脚本、本地编排容器自愈，及其契约文档同步
> **明确不做：** 后端优雅退出/信号处理、前端任何改动、模块重构、migrations 结构改动、`project/backend/database/compose.yaml` 与 `deploy/compose.prod.yaml` 改动、除既有 `argon2` 外的新增依赖

## 依赖关系与执行顺序

- 任务组 1（准备）为一切改动的前提。
- 任务组 2、3、4 三项加固互不依赖，可独立实现、独立验证，可并行推进。
- 任务组 5（质量门禁与合规核查）、任务组 6（提交与交付）依赖前置各组完成。
- 契约文档与代码必须同批提交，保持一致。

---

## 1. 开发准备与基线确认

### 1.1 建立功能分支
- [ ] 确认当前工作树干净，从 `main` 切出分支 `feature/infra-hardening`（禁止直接在 `main` 上开发）；记录起始 commit。

### 1.2 记录改造前基线
- [ ] 在 `project/backend` 执行 `cargo fmt --all --check`、`cargo check --locked`、`cargo test --locked`，记录三项结果作为改造前基线（用于对比改造后无回归）。

### 1.3 建立文档同步台账
- [ ] 建立本次改动文件清单台账，登记待改文件：`project/backend/src/error.rs`、`project/backend/src/api/middleware.rs`、`project/backend/Cargo.toml`、`project/backend/src/bin/seed_demo.rs`（新增）、`project/backend/test-data/README.md`（新增）、`deploy/compose.yaml`、`project/docs/api.md`、`project/docs/plans/API接口契约.md`、`project/docs/deployment.md`。

---

## 2. 请求追踪标识规范化（`req_` 前缀）

**目标：** 服务端自行生成的 `request_id` 带固定前缀 `req_`；客户端合法标识原样沿用；合法性判定规则不收紧；契约文档同步。

### 2.1 修改生成入口
- [ ] 修改 `project/backend/src/error.rs` 中 `RequestId::generate()`，将 `Uuid::new_v4().to_string()` 改为 `format!("req_{}", Uuid::new_v4())`；保持 `is_valid()`（非空、长度 ≤128、字符集 `[A-Za-z0-9_-]`）与 `parse_or_generate` 的合法沿用逻辑不变。

### 2.2 更新中间件注释
- [ ] 更新 `project/backend/src/api/middleware.rs` 顶部文档注释，改为"读取 `x-request-id`，合法则沿用、否则生成带 `req_` 前缀的 uuid v4"，使注释与行为一致。

### 2.3 补充单元测试
- [ ] 在 `project/backend/src/error.rs` 现有 `request_id` 测试旁新增断言：`RequestId::generate().as_str().starts_with("req_")`；并保留既有"合法值原样沿用""非法值回退"用例不变。

### 2.4 同步 `api.md`
- [ ] 修改 `project/docs/api.md` §1.2 字段说明：`request_id` 改为"请求追踪标识；服务端生成的 ID 带 `req_` 前缀，客户端可通过请求头 `x-request-id` 传入自有标识，合法时原样沿用并在响应头回显"。
- [ ] 将 `project/docs/api.md` 中全部示例值 `8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11`（共 8 处）统一改为 `req_8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11`；§1.3 错误响应字段说明同步体现前缀语义。

### 2.5 同步 `API接口契约.md`
- [ ] 修改 `project/docs/plans/API接口契约.md` §1 总则第 8 条，在"`request_id` 贯穿请求日志和错误响应"后补充同一句格式说明。
- [ ] 将 `project/docs/plans/API接口契约.md` 中全部示例值 `8f0f1e91-43c7-4d1b-9e89-2aa18d9a9b11`（共 8 处，含 L49、L65）统一改为 `req_` 前缀；§1.2/§1.3 字段说明同步。

### 2.6 验证
- [ ] 执行 `cargo test --locked` 确认新增断言与既有 request_id 用例通过，且无回归。
- [ ] 启动后端后执行 `curl -i http://localhost:8080/api/v1/health`，确认响应头与包络 `request_id` 均以 `req_` 开头。
- [ ] 执行 `curl -i -H "x-request-id: trace-001_XYZ" http://localhost:8080/api/v1/health`，确认 `request_id` 原样为 `trace-001_XYZ`（不加前缀、含下划线不移除）。

---

## 3. 演示账号种子能力（`seed_demo`）

**目标：** 以显式命令装载演示学校/校区/三类账号与授权范围/学生资料；可重复执行（幂等）、失败可读且非 0 退出；不随服务启动自动执行；不写入 migrations。

### 3.1 固定默认运行目标
- [ ] 在 `project/backend/Cargo.toml` 的 `[package]` 段新增 `default-run = "backend"`，保持既有 `cargo run` 行为不变（此为配置项，非新增 crate 依赖）。

### 3.2 建立种子 bin 骨架
- [ ] 新建 `project/backend/src/bin/seed_demo.rs`（`fn main() -> ExitCode`）：运行时经 `AppConfig::from_env()` 加载配置（与 `config.rs` 一致，支持 `.env` 兜底）；缺少 `DATABASE_URL` 或数据库不可达时打印可读错误并返回退出码 1，不静默成功。
- [ ] 使用运行时 `sqlx::query`（禁止编译期 `query!` 宏），建立真实连接池（校验连接可用），并开启单事务包裹全部装载。

### 3.3 幂等写入演示学校与校区
- [ ] 写入演示学校：名称"演示大学"、`code='DEMO'`，采用 `INSERT ... ON CONFLICT (code) DO UPDATE`（更新 `name`、`updated_at`），并 `RETURNING id` 供下游引用。
- [ ] 写入演示校区：名称"主校区"，归属演示学校，采用 `ON CONFLICT (school_id, code) DO UPDATE`（更新 `name`、`updated_at`）。
- [ ] 需先于账号与资料执行（外键顺序：学校 → 校区/账号 → 角色/资料）。

### 3.4 幂等写入三类演示账号
- [ ] 使用 `Argon2PasswordHasher::from_config(&config)` 对统一初始口令 `Demo@2026` 生成 Argon2id 哈希（不得明文落库）；三个账号共用同一口令但各自独立哈希。
- [ ] 写入 `demo_student`、`demo_service_admin`、`demo_knowledge_admin`：采用 `ON CONFLICT (username) DO UPDATE`，更新列为 `password_hash`、`status='active'`、`updated_at`（实现口令与状态重置），并 `RETURNING id`。

### 3.5 角色授权范围按用户重建（关键设计决策）
- [ ] 对每个演示账号执行"按 `user_id` 先删除既有角色行、再按既定清单重建"（**不使用** `ON CONFLICT`，因 `user_roles` 唯一约束含可空 `scope_id`，PostgreSQL 对 NULL 不去重、无法命中冲突）。
- [ ] 角色清单：`demo_student` → `role='student'`、`scope_type='self'`、`scope_id=NULL`；`demo_service_admin` → `role='service_admin'`、`scope_type='global'`、`scope_id=NULL`；`demo_knowledge_admin` → `role='knowledge_admin'`、`scope_type='global'`、`scope_id=NULL`。

### 3.6 幂等写入学生资料
- [ ] 写入 `student_profiles`：绑定 `demo_student` 与演示学校，`student_no='2024DEMO001'`；采用 `ON CONFLICT (user_id) DO UPDATE`（更新 `student_no`、`school_id`、`updated_at`）。

### 3.7 事务与结果输出
- [ ] 全部装载在单一事务内完成：任一步失败即整体回滚（不残留部分数据），打印可读错误并返回退出码 1；全部成功则提交并打印"演示数据装载完成"类摘要、返回退出码 0。
- [ ] 确认种子**仅**在显式运行该 bin 时执行，绝不由服务启动触发；确认未改动 `migrations/` 下任何文件。

### 3.8 编写种子目录说明
- [ ] 新建 `project/backend/test-data/README.md`：写明演示账号清单（`demo_student` / `demo_service_admin` / `demo_knowledge_admin`）、统一初始口令 `Demo@2026`、执行命令 `cd project/backend && cargo run --bin seed_demo`、幂等特性（可重复执行、可重置账号状态与授权范围）、演示学校/学号标识，以及与 `project/docs/plans/数据库设计.md` §11（数据种子与隐私）的对应关系。

### 3.9 同步部署文档
- [ ] 修改 `project/docs/deployment.md` 演示账号生成方式说明为："演示账号由 `cargo run --bin seed_demo` 一键生成（账号清单与初始密码见 `project/backend/test-data/README.md`，首次部署后应按部署说明修改）"。

### 3.10 验证（全部实测并留存输出）
- [ ] 连续执行两次 `cd project/backend && cargo run --bin seed_demo`，两次均成功退出（幂等），输出与退出码留存。
- [ ] 使用 `demo_student` + `Demo@2026` 调用 `POST /api/v1/auth/login` 成功；若验证码开启，先 `GET /api/v1/auth/captcha` 取 `code_key`/`security_code` 携带，或临时置 `CAPTCHA_ENABLED=false`；再 `GET /api/v1/me` 确认角色为 `student`。
- [ ] 使用 `demo_service_admin` 登录成功，确认角色/授权范围为 `service_admin` + `global`。
- [ ] 抽查演示账号 `password_hash` 为 Argon2id 格式（`$argon2id$...`），确认非明文。

---

## 4. 本地编排容器自愈

**目标：** `deploy/compose.yaml` 的 `backend` 与 `frontend` 具备容器自动恢复策略；不改动已有自愈策略的编排文件；文档同步。

### 4.1 补自愈策略
- [ ] 在 `deploy/compose.yaml` 的 `services.backend` 与 `services.frontend` 各新增 `restart: unless-stopped`（仅这两个 service，不新增其它字段）。

### 4.2 不改动既有文件
- [ ] 确认 `project/backend/database/compose.yaml`（db 已有自愈策略）与 `deploy/compose.prod.yaml`（生产覆盖层已有自愈策略）本轮无任何改动。

### 4.3 同步部署文档
- [ ] 修改 `project/docs/deployment.md` §8"完整本地运行顺序"第 3 步后补充说明："宿主机或 Docker Desktop 重启后容器会自动恢复（`restart: unless-stopped`）"。
- [ ] 修改 `project/docs/deployment.md` §10 排障表新增一行："宿主机重启后服务未恢复 → 确认 Docker Desktop 开机自启 + restart 策略"。

### 4.4 验证
- [ ] 执行 `cd deploy && docker compose config`，确认输出中 `backend` 与 `frontend` 均含 `restart: unless-stopped`，留存片段。

---

## 5. 集成验证与合规核查

### 5.1 质量门禁
- [ ] 在 `project/backend` 执行 `cargo fmt --all --check` 通过。
- [ ] 在 `project/backend` 执行 `cargo check --locked` 通过。
- [ ] 在 `project/backend` 执行 `cargo test --locked` 通过（无回归，含新增前缀断言）。

### 5.2 分层与依赖合规
- [ ] 核查 `project/backend/src/domain/**` 未引入 `sqlx`/`argon2` 依赖。
- [ ] 核查 `project/backend/Cargo.toml` 未新增除既有 `argon2` 外的 crate 依赖（`default-run` 为配置项、非依赖）。
- [ ] 核查种子 bin 位于装配层、未向上依赖 `api`/`application`，哈希复用 `Argon2PasswordHasher::from_config`。

### 5.3 禁止项核查
- [ ] 核查 `project/backend/migrations/*.sql` 未出现任何种子 INSERT 行。
- [ ] 核查仓库内未提交真实密钥、真实密码或个人信息；演示凭据均明确标记为演示用途。
- [ ] 核查种子未随服务启动自动执行（仅 `seed_demo` bin 显式触发）。

### 5.4 文档与代码一致性核查
- [ ] 逐项核对 `api.md`、`API接口契约.md` 的 `request_id` 说明与示例值与代码行为一致（前缀描述 + 全部示例带 `req_`）。
- [ ] 核对 `deployment.md` 的种子生成方式、自愈说明与排障行已同步。
- [ ] 核对 `project/backend/test-data/README.md` 与 `数据库设计.md` §11 一致。

---

## 6. 提交与交付

### 6.1 提交
- [ ] 按 Conventional Commits 拆分/提交改动（如 `fix(backend): request_id 增加 req_ 前缀`、`feat(backend): 新增演示账号种子脚本 seed_demo`、`chore(deploy): backend/frontend 增加 restart 策略`），保证代码与文档同批提交、保持一致。

### 6.2 交付物汇总
- [ ] 汇总并输出：改动文件逐项清单、任务 1 的测试与头回显输出、任务 2 的两次 seed 输出与登录/角色响应、任务 3 的 `docker compose config` 片段、三项质量门禁结果。
- [ ] 确认交付物均落在分支 `feature/infra-hardening` 的 commit 上。