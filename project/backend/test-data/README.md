# 演示数据与演示账号（test-data）

本目录用于存放可公开展示的数据与测试产物。演示账号种子由后端模块 `src/seed.rs` 定义，
**不写入 `migrations/*.sql`**（符合数据库设计规则），两种触发方式共用同一份逻辑：

| 方式 | 触发条件 | 适用场景 |
|---|---|---|
| 启动时自动装载 | `SEED_DEMO_ON_START=true`（默认 `APP_ENV != production` 即开启；开发编排已显式开启） | 全新成员 `docker compose up` 开箱即用 |
| 手动执行 | `cargo run --bin seed_demo` | 补跑、重置、对接共享库时按需执行 |

装载失败不阻断服务启动（日志 warn 告警），可随时手动重跑；全部写入幂等、单事务（失败整体回滚）。

## 演示账号清单

| 用户名 | 角色 | 授权范围 | 说明 |
|---|---|---|---|
| `demostudent` | `student` | `self` | 演示学生，绑定演示大学，学号 `2024DEMO001` |
| `demoserviceadmin` | `service_admin` | `global` | 演示校园服务管理员 |
| `demoknowledgeadmin` | `knowledge_admin` | `global` | 演示知识库管理员 |

- **初始密码（三个账号相同）**：`Demo@2026`
- 口令以 Argon2id 哈希落库（复用 `Argon2PasswordHasher::from_config`，参数与注册/登录完全一致），**不存明文**。
- 演示学校：`演示大学`（`code=DEMO`）；演示校区：`主校区`（`code=MAIN`）。

## 执行命令

```bash
cd project/backend
cargo run --bin seed_demo
```

- 依赖环境变量 `DATABASE_URL`（与后端一致，支持 `.env` 兜底）；数据库须已完成迁移。
- 成功打印"演示数据装载完成"摘要并退出码 0；配置缺失、数据库不可达或任一 SQL 失败时打印可读错误、退出码 1（事务整体回滚，不残留部分数据）。

## 幂等特性

- 全部对象采用幂等写入：学校按 `code`、校区按 `(school_id, code)`、账号按 `username`、学生资料按 `user_id` 冲突时更新；角色行按 `user_id` 先删后建（因 `user_roles` 唯一约束含可空 `scope_id`，无法用 `ON CONFLICT` 命中）。
- **可重复执行**：连续多次执行结果一致、均成功退出，并**重置账号状态（`status='active'`）与口令、以及角色授权范围**。

## 与数据库设计文档的对应关系

本方案对应 `project/docs/plans/数据库设计.md` §11「数据种子与隐私」：

- 种子数据仅用于开发/演示，明确标识演示用途；生产环境不得使用演示账号。
- 种子不通过 migrations 落库，仅经独立脚本或启动开关装载。
- 首次部署后应按部署说明修改初始口令（见 `project/docs/plans/环境配置与部署指南.md`）。

## 数据库快照同步（成员间传递数据库现状）

种子只提供代码定义的初始数据；当需要传递"某一时刻的完整库现状"（含自行灌入的文档、问答记录、调测数据）时，用本目录的快照脚本：

```bash
./export_snapshot.sh                # 导出 pg_dump 自定义格式快照（默认落 snapshots/）
./import_snapshot.sh <快照文件>     # 整库覆盖导入（导入前先 docker compose stop backend）
```

- 容器优先（`docker exec campuslife-db`），无容器时回退本机 `pg_dump`/`pg_restore`。
- 快照含口令哈希与令牌指纹，**仅限团队内部传递**。本仓库为私有仓库，`test-data/snapshots/*.dump` 已放行、可提交供成员同步（其它位置的 `.dump` 仍被忽略）；若日后仓库转公开，须先清理 git 历史中的快照。
- 与种子的分工：种子=代码权威的初始数据（随仓库走）；快照=调测现状的传递（私有仓库内亦可随仓库走）。