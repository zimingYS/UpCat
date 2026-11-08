# test-data（可公开数据与测试数据）

本目录存放**可公开展示**的数据与测试产物，以及用于团队同步的数据库快照。

## 目录

| 路径 | 内容 |
|---|---|
| `snapshots/` | `pg_dump -Fc` 自定义格式快照，供团队成员同步演示数据库现状 |

## 演示数据（种子）

演示账号种子由后端模块 `src/seed.rs` 定义，**不写入 `migrations/*.sql`**：

| 方式 | 触发条件 | 适用场景 |
|---|---|---|
| 启动时自动装载 | `SEED_DEMO_ON_START=true`（默认 `APP_ENV != production` 即开启；开发编排已显式开启） | 全新成员开箱即用 |
| 手动执行 | `cargo run --bin seed_demo` | 补跑、重置 |

装载失败不阻断服务启动（日志 warn 告警）；全部写入幂等、单事务（失败整体回滚），可重复执行。

**演示账号**（0010/0011 迁移后的新表结构，`role` 为 `users` 单列）：

| 用户名 | 角色 | 授权范围 |
|---|---|---|
| `student` | `student` | `self` |
| `teacher` | `teacher` | 本人发布内容 |
| `admin` | `admin` | `global` |

- 三个账号初始口令相同：`abc123456`（与 `src/seed.rs` 的 `DEMO_PASSWORD` 一致）。
- 口令以 Argon2id 哈希落库，**不存明文**；首次部署后应按部署说明修改初始口令。
- 种子=代码权威的初始数据（随仓库走）；快照=调测现状的传递（见下）。

## 快照工作流（统一入口：仓库根 project/scripts/sync.ps1）

```powershell
# 导出当前数据库为快照
.\project\scripts\sync.ps1 -Action db-dump

# 用快照覆盖本地数据库（破坏性！现有数据全部丢失）
.\project\scripts\sync.ps1 -Action db-restore -File project\backend\test-data\snapshots\<文件名>.dump
```

- 导出产物自动带时间戳：`campuslife_yyyyMMdd_HHMMSS.dump`。
- 恢复 = `DROP DATABASE ... WITH (FORCE)` + `CREATE DATABASE` + `pg_restore`，
  保证 schema 与快照完全一致（比 `--clean` 更彻底）。
- 容器优先（`docker exec campuslife-db`）；本机直连 pg 工具的用法已被 sync.ps1 收敛，
  团队标准路径是 Docker（唯一经过实测的路径）。

## 入库纪律

- 本仓库为私有仓库：`test-data/snapshots/` 下的快照**允许入库**，供成员同步数据库现状；
  其他任何位置的 `.dump` 一律忽略（根 `.gitignore` 已配置），避免误提交本地临时导出。
- 快照含演示账号的口令哈希与令牌指纹，**仅限团队内部传递**；若日后仓库转公开，
  须先清理 git 历史中的快照，并更换演示口令。
- 不要把真实环境数据放进本目录。
