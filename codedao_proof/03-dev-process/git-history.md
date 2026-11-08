# Git 变更轨迹与特性对应关系

> 数据来源：仓库 `git log --format='%h|%ad|%s' --date=short` 与 `git show --stat` 实测输出（2026-11-08）。
> 复现方式见 `README.md` §4。

## 一、特性落地时间线（2026-11-04 ~ 2026-11-08）

```text
2026-11-04  底座与业务第一批        ─┬─ a034c6d  文档体系整理（plans 为唯一权威基准）
                                    ├─ 7247bfe  修复部分 bug（22 文件）
                                    ├─ 8607c45  数据定义扩充 + 快照同步数据库
                                    └─ af4f548  后端新增接口（29 文件，+5675 行）
2026-11-05  测试证据与数据修正      ─┬─ 7769ba8  提交演示数据库快照
                                    ├─ a570e42  新增后端接口测试报告与证据
                                    ├─ d880fb9/c228f23  登记 D-01 独立缺陷单
                                    └─ d5fcd16  修复前后端 API，删除所有 mock 数据（除 /Ai 外）
2026-11-06  容器化与数据收尾        ─┬─ ba38e0b  修正构建问题（Dockerfile.frontend / compose）
                                    └─ d5264af  修改数据库内容（0008 种子精简 263→精简）
2026-11-08  重构冲刺（主线）        ─┬─ c3883f2  重构项目-升学猫（371 文件，+99678/-25575）
                                    ├─ 27549fb  重新修改数据表（迁移 0010/0011）
                                    ├─ 9c4f1e7  院校专业库功能实现（37 文件，+4043）
                                    ├─ 9e3a548  完善功能（68 文件，+10472，RAG/容器/工单）
                                    ├─ 2d78eb4  规范化项目（清理快照脚本）
                                    └─ 80315c7  规范化项目（sync.ps1 + CI，74 文件）
```

## 二、关键提交明细

| 提交 | 日期 | 说明 | 规模 | 主要变更文件 | 对应规格特性 |
|---|---|---|---|---|---|
| `af4f548` | 11-04 | 后端：新增接口 | 29 文件 / +5675 行 | `migrations/0005_knowledge_base.sql`、`api/knowledge.rs`、`application/ingestion.rs`、`tests/knowledge_api.rs`（457 行）、`bin/seed_demo.rs`、`.env.example` | `knowledge_ingestion`（B6 早期批次） |
| `d5fcd16` | 11-05 | 修复前后端 API，删除所有 mock 数据（除 /Ai 外） | — | 前端 API 层 | 全特性（联调纪律） |
| `a570e42` | 11-05 | 新增后端接口测试报告与证据 | — | 测试报告文档 | 全特性（验收证据） |
| `ba38e0b` | 11-06 | 修正构建问题 | 3 文件 | `deploy/Dockerfile.frontend`、`deploy/compose.yaml`、`deploy/README.md` | `docker_configuration` |
| `d5264af` | 11-06 | 修改数据库内容 | 3 文件 | `migrations/0008_seed_demo_data.sql`（-242 行精简）、`src/main.rs` | `infra_hardening`（演示账号种子） |
| `c3883f2` | 11-08 | 重构项目-升学猫 | **371 文件 / +99678 -25575** | 架构重整（目录、视图、服务分层） | 全特性（最大单次提交） |
| `27549fb` | 11-08 | 重新修改数据表 | 5 文件 | `migrations/0010_rebuild_upgrade.sql`、`0011_rebuild_cleanup.sql`、`docs/rebuild/02-数据库设计.md`、`rebuild/sql/0005_content_ai.sql` | `knowledge_ingestion` |
| `9c4f1e7` | 11-08 | 院校专业库功能实现 | 37 文件 / +4043 行 | `migrations/0012_add_favorite_kind.sql`、`0013_tags.sql`、`api/dictionary.rs`、`api/institution.rs`、`api/tag.rs`、`application/tag.rs` 等 | 业务特性（tags/dictionary/institution） |
| `9e3a548` | 11-08 | 完善功能 | 68 文件 / +10472 行 | `deploy/Dockerfile.backend`、`deploy/compose.yaml`、`migrations/0014_knowledge_rag.sql`、`0015_tag_kind.sql`、`0016_jobs_tags.sql`、`0017_teacher_job_owner.sql`、`api/job.rs`、`api/knowledge.rs`、`api/notice.rs`、`api/regulation.rs`、`api/router.rs`、`application/ingestion.rs` | `knowledge_ingestion` + `docker_configuration` |
| `2d78eb4` | 11-08 | 规范化项目 | 5 文件 / -71 行 | 删除 `export_snapshot.sh` / `import_snapshot.sh`、更新 `AGENTS.md`/`CONTRIBUTING.md`/`README.md` | `infra_hardening` |
| `80315c7` | 11-08 | 规范化项目 | 74 文件 / +1887 行 | **`scripts/sync.ps1`（161 行，"先同步数据库再构建"工作流）**、`.github/workflows/ci.yml`、`vite.config.ts`、`deploy/README.md` | `docker_configuration` + `infra_hardening` |

## 三、与规格特性的对应关系

| 规格特性 | 任务编号 | 主要落地提交 |
|---|---|---|
| `backend_foundation` | B0/B1 | `7247bfe`、`af4f548`（早期批次） |
| `auth_and_permission` | B3（BE13–BE16） | `af4f548`（argon2 + Compose 沙箱批次） |
| `schedule_query` | B4-S1 | `7247bfe`、`af4f548` |
| `repair_ticket` | B5-S1 | `af4f548` |
| `repair_workflow_p1` | B5-S2 | `af4f548` |
| `dashboard_summary` | B4-S2 | `80315c7`（dashboard.rs 规范化批次） |
| `infra_hardening` | 冲刺阶段 0 收尾 | `d5264af`、`2d78eb4`、`80315c7` |
| `docker_configuration` | BE52 | `ba38e0b`、`9e3a548`、`80315c7` |
| `knowledge_ingestion` | B6（BE27–BE34） | `af4f548`、`27549fb`、`9e3a548` |

> 注：Git 提交粒度大于特性粒度（一次提交常含多个特性的收尾改动），上表按主要变更文件归并，精确到文件的对应关系可用 `git show --stat <hash>` 复核。

## 四、代码规模参考（答辩可用）

- 最大重构提交 `c3883f2`：371 文件变更、+99678/-25575 行（2026-11-08 架构重整）
- RAG/容器化冲刺 `9e3a548`：68 文件变更、+10472 行
- 院校专业库 `9c4f1e7`：37 文件变更、+4043 行
- 当前仓库迁移文件：14 个（`project/backend/migrations/`，2026-11-08 实测）
