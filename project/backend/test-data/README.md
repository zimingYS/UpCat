# 演示数据与演示账号（test-data）

本目录用于存放可公开展示的数据与测试产物。演示账号种子由后端独立 bin `seed_demo` 装载，
**仅在显式执行时运行，不随服务启动自动执行**；种子不写入 `migrations/*.sql`（符合数据库设计规则）。

## 演示账号清单

| 用户名 | 角色 | 授权范围 | 说明 |
|---|---|---|---|
| `demo_student` | `student` | `self` | 演示学生，绑定演示大学，学号 `2024DEMO001` |
| `demo_service_admin` | `service_admin` | `global` | 演示校园服务管理员 |
| `demo_knowledge_admin` | `knowledge_admin` | `global` | 演示知识库管理员 |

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
- 种子不通过 migrations 落库，仅经独立脚本装载。
- 首次部署后应按部署说明修改初始口令（见 `project/docs/plans/环境配置与部署指南.md`）。