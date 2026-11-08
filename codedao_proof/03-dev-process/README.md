# 开发过程证据说明（代码生成 / 重构 / 排错）

本目录对应比赛要求第 ③ 项：**代码生成、重构、排错的过程记录**。

## 一、材料构成

| 材料 | 位置 | 状态 |
|---|---|---|
| 规格驱动开发（SDD）三件套原件 | `specs/`（9 特性 × spec/design/tasks，共 26 份，约 1.4MB） | **已归档** |
| Git 提交轨迹与特性对应 | `git-history.md` | **已归档** |
| 提交哈希复现方式 | 本文件 §3 | 可复现 |

## 二、为什么规格文档就是"过程记录"

传统项目的开发过程记录依赖口头描述或事后补文档，而本项目把过程**固化在规格里**。以 `specs/docker_configuration/tasks.md` 为例，其中三类内容是码道参与开发过程的最直接证据：

1. **现状复核表**（任务范围依据）——编码前先实测仓库现状，例如：

   | 项 | 实测现状 | 任务影响 |
   |---|---|---|
   | `Dockerfile` / `.dockerignore` / `deploy/` | **仓库内完全没有** | S1–S5 为**新增**交付物 |
   | 后端启动 | `src/main.rs` 绑定 `APP_HOST:APP_PORT`（默认 `127.0.0.1:8080`） | 容器内**必须覆盖 `APP_HOST=0.0.0.0`** |
   | 后端迁移 | `sqlx::migrate!("./migrations")` **编译期嵌入**，启动时执行，失败仅告警继续启动 | 构建上下文**必须含 `migrations/`** |

2. **依赖顺序总览**——把特性拆成有向无环的任务图（S1→S4→S5→S7/S8/S9），明确哪些可并行、哪些被环境阻塞。

3. **边界与安全红线**——8 条禁止项，含"禁止把因 daemon 不可用而未执行的构建/运行项报告为通过"。

## 三、规格文档清单（26 份）

| 特性 | spec.md | design.md | tasks.md | 任务编号 |
|---|---|---|---|---|
| `backend_foundation` | ✅ 38KB | — | ✅ 33KB | B0/B1（BE01–BE05） |
| `auth_and_permission` | ✅ 70KB | ✅ 52KB | ✅ 27KB | B3（BE13–BE16） |
| `schedule_query` | ✅ 61KB | ✅ 72KB | ✅ 38KB | B4-S1（BE08/BE17/BE18） |
| `repair_ticket` | ✅ 111KB | ✅ 84KB | ✅ 58KB | B5-S1（BE22–BE26 P0） |
| `repair_workflow_p1` | ✅ 81KB | ✅ 83KB | ✅ 59KB | B5-S2（BE26 P1） |
| `dashboard_summary` | ✅ 66KB | ✅ 74KB | ✅ 55KB | B4-S2（BE21） |
| `infra_hardening` | ✅ 24KB | ✅ 26KB | ✅ 12KB | 冲刺阶段 0 收尾 |
| `docker_configuration` | ✅ 63KB | ✅ 50KB | ✅ 34KB | BE52 |
| `knowledge_ingestion` | ✅ 85KB | ✅ 83KB | ✅ 46KB | B6（BE27–BE34） |

> `backend_foundation` 为最早批次，当时流程尚未固化为三件套，故只有 spec + tasks 两份——这是真实的过程演进，未补造 design.md。

## 四、Commit 哈希复现方式

```bash
# 在仓库根执行，核对下表任意一行
git log --oneline --format='%h %ad %s' --date=short
git show --stat <hash>        # 查看某次提交改了哪些文件
```

## 五、诚实性备注

1. `specs/` 内所有"阻塞/未执行"标注均为当时的真实环境结论（如 Docker daemon 不可达导致容器实测阻塞），未在归档时美化。
2. `knowledge_ingestion` 规格明确声明"不实现 B7 的检索接口、`/assistant/chat`、引用校验、Agent 与对话持久化"——该缺口与 `readme/` 和 PPT 中的路线图表述一致。
3. Git 提交信息为团队成员原始书写（含中文提交信息），未为了展示而重写历史。
