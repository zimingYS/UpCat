# CampusLife 数据库设计与迁移规范

> 版本：V1.0｜数据库：PostgreSQL + pgvector｜访问层：SQLx

## 1. 设计原则

- PostgreSQL 是初赛唯一主要业务数据库；pgvector 作为 PostgreSQL 扩展使用。
- 所有时间点存储为带时区时间（建议 `timestamptz`），API 使用 RFC 3339。
- 所有学校/校区相关数据必须有明确归属或适用范围。
- 用户身份从服务端认证上下文取得，不信任请求体提供的 user_id/role。
- 数据库模型与外部 API DTO 分离。
- DDL 只通过 SQLx migrations 维护。
- 删除操作需考虑历史引用、审计和恢复；不随意级联删除历史消息与工单事件。

## 2. 核心实体

| 实体/表 | 关键属性 | 关系与说明 |
|---|---|---|
| `schools` | id、name、code、timezone | 学校主体；科文学院与江苏师范大学应按业务授权和真实组织关系建模，不预设数据可互通 |
| `campuses` | id、school_id、name、code | 一个学校可有多个校区 |
| `users` | id、username、password_hash、status | 登录账号；密码只保存安全哈希 |
| `user_roles` | user_id、role、scope_type、scope_id | 用户角色与授权范围；避免仅靠单一字符串角色表达所有授权 |
| `student_profiles` | user_id、student_no、school_id、college、major、grade、class_name | 学生资料；仅保存演示和业务必需字段 |
| `semesters` | id、school_id、name、start_date、end_date、teaching_week_config | 学期和教学周设置 |
| `courses` | id、school_id、course_code、name、teacher | 课程基本资料 |
| `course_schedules` | id、student_id、course_id、semester_id、weekday、start_section、end_section、start_week、end_week、week_type、classroom | 具体学生课表安排；支持同课多个时间段 |
| `documents` | id、school_id、campus_id、title、publisher、version、status、effective dates | 规章文档元数据和版本 |
| `document_chunks` | id、document_id、content、heading_path、article_no、page_no、embedding、embedding_model | 文档知识片段和向量；维度与模型一致 |
| `ingestion_jobs` | id、document_id、status、attempts、error_message、timestamps | 文档处理任务 |
| `conversations` | id、user_id、title、created_at | 会话归属当前用户 |
| `messages` | id、conversation_id、role、content、status | 用户和助手消息 |
| `message_sources` | message_id、chunk_id、rank、score | 助手回答实际引用的片段 |
| `repair_categories` | id、school_id、name、enabled | 报修分类 |
| `repair_tickets` | id、school_id、campus_id、creator_id、category_id、location、description、status、assignee_id | 报修工单 |
| `repair_ticket_events` | id、ticket_id、operator_id、old_status、new_status、remark | 状态历史和操作轨迹 |
| `announcements` | id、school_id、title、content、status、publish_at、expires_at | 校园公告 |
| `announcement_reads` | announcement_id、user_id、read_at | 用户已读记录 |
| `checklists` | id、user_id、title、source_document_ids、status | 个人办事清单 |
| `checklist_items` | id、checklist_id、title、description、status、source_chunk_id | 清单事项及证据来源 |
| `feedback` | id、user_id、message_id、rating、comment | 回答反馈 |
| `agent_configs` | id、scope、prompt_version、model_name、retrieval_config、tool_allowlist | Agent 非敏感配置；不得存明文 API Key |
| `evaluation_cases` | id、question、expected_source_ids、expected_behavior | 固定评测问题和参考依据 |
| `evaluation_runs` | id、case_id、actual_answer、actual_source_ids、metrics、status | 每轮评测结果 |
| `audit_logs` | id、actor_id、action、resource_type、resource_id、metadata、created_at | 管理员敏感操作审计 |

以上是逻辑模型。实际初赛可以按优先级逐步落表，但任何省略都应在任务看板中标记，不要创建大量未使用的空表。

## 3. 主要关系

```text
schools 1---N campuses
schools 1---N users / documents / courses / announcements
users 1---1 student_profiles
users 1---N course_schedules
courses 1---N course_schedules
semesters 1---N course_schedules

documents 1---N document_chunks
documents 1---N ingestion_jobs
users 1---N conversations
conversations 1---N messages
messages 1---N message_sources
document_chunks 1---N message_sources

users 1---N repair_tickets
repair_categories 1---N repair_tickets
repair_tickets 1---N repair_ticket_events
users 1---N checklists
checklists 1---N checklist_items
announcements N---N users (through announcement_reads)
```

## 4. 课表数据约束

`course_schedules` 至少表达：

- `student_id`：课程安排归属学生。
- `course_id`：课程基本信息。
- `semester_id`：所属学期。
- `weekday`：星期几（约定取值 1–7）。
- `start_section`、`end_section`：节次范围。
- `start_week`、`end_week`：教学周范围。
- `week_type`：`every`、`odd` 或 `even`。
- `classroom`、`teacher`：上课地点和教师快照/引用信息。

学校或校区每节课的起止时间不能硬编码在前端，应通过学校/校区课时配置提供。课程冲突判断必须同时考虑 weekday、节次、周次范围和单双周。

## 5. 报修状态机

建议状态：

```text
submitted -> accepted -> processing -> pending_confirmation -> completed
     |            |           |                 |
     +------------+-----------+-----------------+-> cancelled (按规则限制)
                 accepted/processing -> rejected/returned（管理员退回，若启用）
```

实际转换以 `project/docs/设计方案.md` 和 `project/docs/api.md` 的状态约定为准。每次状态变化：

1. 在事务中检查当前状态和允许的目标状态。
2. 更新 `repair_tickets.status`。
3. 插入 `repair_ticket_events`。
4. 记录操作者和时间。
5. 同一请求重复提交需通过幂等键或状态冲突检查处理。

学生只能确认本人且处于 `pending_confirmation` 的工单；管理员只能操作授权范围内工单。

## 6. 文档版本与知识片段

- 同一文件更新应生成新的版本记录，不应静默覆盖被历史回答引用的旧片段。
- 建议区分处理状态与发布状态：处理状态为 `uploaded`、`processing`、`failed`（对应入库流程）；发布状态为 `pending_review`、`published`、`archived`（对应审核/发布）。具体状态以 `project/docs/api.md` 的文档状态约定为准；两类状态应分开字段表达，避免把解析状态和发布状态混在一个枚举中。
- 文档需保存学校、校区/适用范围、发布单位、文号（如有）、发布日期、生效日期、失效日期和版本。
- `document_chunks` 至少记录原文、标题路径、条款编号、页码、排序序号和来源文档版本。
- 向量必须关联 embedding 模型标识和维度；模型更换时要重新生成，不得混合比较不同向量空间。
- 检索需过滤未发布、已失效、不适用范围的文件。

## 7. 索引与约束建议

具体索引在真实查询模式确定后创建，初步考虑：

- `users.username` 唯一。
- `student_profiles.student_no` 在适用学校范围内唯一（若使用学号）。
- `course_schedules(student_id, semester_id, weekday)`。
- `repair_tickets(creator_id, status, created_at)`。
- `repair_tickets(school_id, campus_id, status, created_at)`。
- `repair_ticket_events(ticket_id, created_at)`。
- `documents(school_id, status, effective_from, effective_to)`。
- `document_chunks(document_id, chunk_index)` 唯一。
- `messages(conversation_id, created_at)`。
- `message_sources(message_id)`。
- 向量索引方式（HNSW/IVFFlat）根据 pgvector 版本、数据量和检索测试决定，不要未经验证照搬参数。

## 8. Migration 规范

> 说明：当前 `project/backend/migrations/` 仅有一个 0 字节、名为「此部分是数据库迁移」的非法占位文件，尚无有效 migration；`sqlx migrate` 需要合法的文件名（例如 `0001_*.sql`）。

- 文件名使用递增编号和简短描述，例如 `0001_create_users.sql`。
- migration 编号由后端负责人统一分配，避免多人分配相同编号。
- 已在共享环境执行的 migration 不修改；修正通过新的 migration 完成。
- migration 必须能在干净数据库上按顺序执行。
- 执行破坏性迁移前备份并审查影响。
- 不在 migration 中写入真实用户、密钥或未经授权的学校数据。
- 测试应验证表结构约束和必要索引。

## 9. 数据种子与隐私

- 演示账号和示例数据必须明确标记为 demo。
- 不提交真实学生个人信息、账号密码、课程隐私和真实报修位置。
- 真实校园规章文件应确认公开状态、使用授权和适用范围。
- 种子数据使用独立脚本或 fixture，不混入生产 migration。
- 测试数据可重复装载，且不得污染正式数据库。

## 10. 变更流程

新增或调整表结构前：

1. 在任务卡中描述业务原因和字段需求。
2. 更新本文件逻辑模型。
3. 后端负责人确认字段、关系和迁移编号。
4. 编写 migration 和 Repository。
5. 在干净测试库执行迁移与测试。
6. 同步 API DTO、前端类型和相关测试。
