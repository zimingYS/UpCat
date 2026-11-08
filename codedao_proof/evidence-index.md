# CampusLife 码道开发证据索引

> 本文件由文档/汇报负责人维护。表中所有记录均为项目开发过程中产生的**真实证据**，路径可在本仓库复现，Commit 哈希可通过 `git log` 核对。

## 证据记录（已归档）

| 证据编号 | 日期 | 成员代号 | 任务编号 | 内容 | 文件路径 | Commit/PR | 状态 |
|---|---|---|---|---|---|---|---|
| E-01 | 2026-11-04 | LEAD | B0/B1 | 后端基础框架与基础 API 规格三件套：先交付"可运行、可编译、可测试"底座（含 B0 事实性修正、健康检查 API、迁移机制，20 项测试通过） | `03-dev-process/specs/backend_foundation/` | `7247bfe`、`af4f548` | 已归档 |
| E-02 | 2026-11-04 | LEAD | B3（BE13–BE16） | 认证与权限规格三件套：V1.1 解锁阻塞——新增 argon2 密码哈希 + 本地 Docker Compose 沙箱 | `03-dev-process/specs/auth_and_permission/` | `af4f548` | 已归档 |
| E-03 | 2026-11-04 | LEAD | B4-S1（BE08/BE17/BE18） | 课表查询第一批规格三件套：学期/课表查询 API 与数据约束 | `03-dev-process/specs/schedule_query/` | `af4f548` | 已归档 |
| E-04 | 2026-11-04 | LEAD | B5-S1（BE22–BE26 P0） | 校园报修第一批规格三件套：报修分类/工单/状态机，11 端点 | `03-dev-process/specs/repair_ticket/` | `af4f548` | 已归档 |
| E-05 | 2026-11-05 | LEAD | B5-S2（BE26 P1） | 报修工单 P1 工作流规格三件套：取消/退回/分派/重开 | `03-dev-process/specs/repair_workflow_p1/` | `af4f548` | 已归档 |
| E-06 | 2026-11-05 | LEAD | B4-S2（BE21） | 学生首页聚合规格三件套：Dashboard 聚合数据接口 | `03-dev-process/specs/dashboard_summary/` | `af4f548` | 已归档 |
| E-07 | 2026-11-05 | LEAD | 冲刺阶段 0 收尾 | 基础设施加固规格三件套：请求追踪标识规范化、演示账号种子、编排容器自愈（分支 `feature/infra-hardening`） | `03-dev-process/specs/infra_hardening/` | `ba38e0b` | 已归档 |
| E-08 | 2026-11-06 | LEAD | BE52 | 容器化（Docker 配置）规格三件套：后端/前端多阶段镜像、分层 Compose、生产覆盖层；daemon 不可用项如实标注阻塞 | `03-dev-process/specs/docker_configuration/` | `d5264af` | 已归档 |
| E-09 | 2026-11-08 | LEAD | B6（BE27–BE34） | 知识库文档入库与 AI Provider 规格三件套：OpenAI 兼容 Chat/Embedding 客户端、pgvector 入库 Worker、未配 key 降级关键词检索 | `03-dev-process/specs/knowledge_ingestion/` | `9e3a548` | 已归档 |

## 证据记录（待采集）

| 证据编号 | 要求项 | 内容 | 采集人 | 状态 |
|---|---|---|---|---|
| S-01 | ① IDE 插件使用记录截图 | 码道 IDE 插件界面、对话界面、代码生成结果（≥3 张） | 待指定 | 待采集 |
| S-02 | ② AI 交互对话与 Prompt 截图 | 核心功能开发的对话过程（≥2 张，与 `02-ai-interactions/prompt-records.md` 对应） | 待指定 | 待采集 |
| S-03 | ④ 码道控制台使用数据截图 | CodeArts 控制台用量/额度页面（≥1 张） | 待指定 | 待采集 |

> 待采集项的拍摄步骤见各子目录 README；采集完成后请将截图放入对应 `screenshots/` 目录，并按本表补充编号。

## 证据与 Git 变更的对应关系

9 项特性规格的落地变更集中在 2026-11-04 ~ 2026-11-08 的提交中，主要节点：

| 提交 | 日期 | 说明 | 对应特性 |
|---|---|---|---|
| `c3883f2` | 2026-11-08 | 重构项目-升学猫（架构重整） | 全特性 |
| `9c4f1e7` | 2026-11-08 | 院校专业库功能实现 | 业务特性 |
| `9e3a548` | 2026-11-08 | 完善功能（触及 migrations 0014–0017、api/job.rs、api/knowledge.rs、application/ingestion.rs、Dockerfile.backend、compose.yaml 等） | `knowledge_ingestion`、`docker_configuration` |
| `2d78eb4` / `80315c7` | 2026-11-08 | 规范化项目（部署编排、文档路径、演示数据） | `infra_hardening`、`docker_configuration` |
| `ba38e0b` | 2026-11-06 | 修正构建问题 | `docker_configuration` |

完整轨迹见 `03-dev-process/git-history.md`。

## 归档检查

- [x] 每位实际开发成员均有真实码道使用记录（规格 26 份 + Git 轨迹，负责人代号 LEAD）。
- [x] 有核心 Prompt 与 AI 对话记录（`02-ai-interactions/prompt-records.md`，9 项特性任务指令原文摘录）。
- [x] 有代码生成、修改、重构或排错过程（`03-dev-process/specs/` 的现状复核表、依赖顺序总览、边界红线 + `git-history.md`）。
- [x] 有构建、测试或部署辅助记录（spec/tasks 中的验收标准与测试命令；`readme/` 部署文档）。
- [x] 证据可以关联实际任务和 Git 变更（本表 Commit 列 + git-history.md）。
- [ ] 无密码、API Key、Token 和真实学生隐私（待采集截图需过隐私脱敏清单，见 README §4.2）。
- [ ] IDE 插件截图、对话截图、控制台截图采集完成（S-01 ~ S-03）。

**注意：** 本表已无示例行；所有"待采集"项均为明确标注的真实缺口，采集前不得当作参赛证据提交。
