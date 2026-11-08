# 07 · 知识库与 RAG 实现方案

> 对应代码：`backend/src/{domain,application,infrastructure,api}/knowledge*.rs`、`backend/src/{application,infrastructure}/ingestion*.rs`、`backend/src/worker/ingestion.rs`、`frontend/src/views/admin/KnowledgePage.vue`
> 对应迁移：`0005_knowledge_base.sql`（建表）、`0010_rebuild_upgrade.sql`（去校区/加 source_type/HNSW）、`0011_rebuild_cleanup.sql`（删 ingestion_jobs）、`0014_knowledge_rag.sql`（分类 + trigram 索引）

---

## 1. 一句话架构

**文档 → 切分片段 → 向量 → 检索**四段式，队列用 `tasks`，向量用 pgvector，检索有"向量 / 关键词"两条腿，缺 Embedding 服务时自动降级而不是报错。

```
管理员上传          后台 Worker（进程内）                    检索
┌─────────┐   ┌──────────────────────────────┐   ┌────────────────────┐
│ POST    │   │ tasks(type=knowledge_ingest) │   │ embed(query) → 向量 │
│ /admin/ │──▶│ parsing → chunking → embedding│──▶│   ↓ 有向量：余弦 top-k│
│ documents│  │      → finalizing            │   │   ↓ 无向量：关键词   │
└─────────┘   └──────────────────────────────┘   └────────────────────┘
      │                    │                              │
      ▼                    ▼                              ▼
 documents          document_chunks              RetrievalHit[]（带 document_title）
 (元数据/状态)       (content + vector)           → 交给 LLM 拼上下文 + citation
```

---

## 2. 数据模型

### 2.1 documents（文档 = 一份语料）

| 字段 | 语义 |
|---|---|
| `title` / `document_no` / `issuing_authority` / `version_label` | 人工元数据，供引用与检索结果展示 |
| `category` | **语料分类 slug**（`postgrad`/`resume`/`employ`/`interview`/`abroad`/`general`），0014 新增，管理端页签与分布图按它分组 |
| `source_type` / `source_id` | 语料来源：`upload`（上传）/ `article`（政策文章同步，预留） |
| `processing_status` | `uploaded / processing / succeeded / failed`，与 Worker 强相关 |
| `publish_status` | `pending_review / published / archived`，**只有 published 才进学生端检索池** |
| `file_hash` + `storage_key` | 文件去重与本地存储定位（唯一索引 `(school_id, file_hash, version_label)`） |

> 双状态对外的六值是**映射**出来的（`domain::knowledge::display_status`），前端不该自己拼状态。

### 2.2 document_chunks（片段 = 检索最小单位）

- `content`：切分后的正文，`heading_path / article_no / page_no` 保留结构，用于引用定位。
- `embedding vector(1024)` + `embedding_model` + `embedding_dimensions`：**三元组同时为空或同时非空**（数据库 CHECK 约束），所以"只切分不向量化"是合法状态。
- `superseded_at`：软失效。重新入库不物理删旧片段，只标记失效，便于回溯与灰度。
- 索引：`hnsw (embedding vector_cosine_ops)`（0010 补）、`gin (content gin_trgm_ops)`（0014 补，关键词兜底用）。

### 2.3 tasks（队列，不再是 ingestion_jobs）

`0011` 明确删除了 `ingestion_jobs`，入库任务统一落 `tasks`：

| tasks 字段 | 入库语义 |
|---|---|
| `type` | 固定 `knowledge_ingest` |
| `payload.document_id` | 目标文档 |
| `payload.stage` | `parsing / chunking / embedding / finalizing`（前端显示"处理中：向量化中"） |
| `payload.max_attempts` / `payload.next_attempt_at` | 重试上限与退避时间点 |
| `status` | `pending / running / success / failed`（映射为 queued/processing/succeeded/failed） |
| `attempts` / `error` / `started_at` / `finished_at` | 重试计数、`CODE: message` 错误串、耗时 |
| `idempotency_key` | `ingest:<document_id>`，**唯一索引保证同一文档同时只有一个进行中任务**；任务结束清空，历史任务保留 |
| `updated_at` | 兼作心跳，超时任务按它回收 |

> 为什么不用一张表到处塞：`tasks` 是通用任务表（简历解析、AI 报告），入库需要 stage/心跳/退避这三样它没有，所以**放进 payload + updated_at**，而不是改表加列。

---

## 3. 入库链路

### 3.1 时序

1. `POST /api/v1/admin/documents`（multipart）：字段校验 → 三重文件校验（扩展名 / 声明 MIME / 首字节）→ 落本地存储 → 事务内写 `documents` + `tasks` → 返 202。
2. Worker 轮询 `claim_next()`：`FOR UPDATE SKIP LOCKED` 取一条 `pending` 且到期的任务，置 `running`、`attempts+1`、文档 `processing`。
3. 解析（`txt/md`；PDF 解析器未接入，上传 PDF 会在解析阶段失败并明确报错）→ 切分（标题/条款边界优先，超长按 `chunk_max_chars` 切并保留 `overlap`）→ 向量化（batch）→ 事务内：旧片段软失效 + 插入新片段 + 文档 `succeeded` + 任务 `success`。
4. 管理员在 `pending_review` 状态点「发布」→ `published`，才开始被检索。

### 3.2 状态机

```
uploaded ──(claim)──▶ processing ──(成功)──▶ succeeded ──(publish)──▶ published
   ▲                     │                                 ▲            │
   │                     └──(失败且可重试)──▶ pending ──────┘            │
   └──────────────(重新入库)────────────── failed ◀──(失败且达上限)       │
                                                     archived ◀──(归档)──┘
```

- 可重试错误：数据库不可用、上游超时、限流；不可重试：文件类型不支持、解析失败、维度不一致。
- 退避：5s → 10s → 20s…（写 `payload.next_attempt_at`，领取时判断）。
- 进程崩溃：`running` 超 `INGESTION_STALE_SECONDS` 未更新 `updated_at` → 回收为 `pending`。

### 3.3 无 Embedding 时的降级（关键设计）

```
if embedding.model_id 为空:
    只切分、不向量化，写入 embedding=NULL，任务仍 success
    检索自动走关键词模式
else:
    正常向量化；维度必须 = 1024（与 vector(1024) 对齐，不对齐直接失败而不是脏数据）
```

理由：**"能检索"比"能语义检索"优先级更高**。演示/断网/没配 key 时页面不应该全是失败态；配置好 key 后点一次「重新入库」即可补向量（旧片段软失效，新片段带向量）。

---

## 4. 检索链路

### 4.1 向量检索

```sql
SELECT dc.id, dc.document_id, d.title, d.category, dc.heading_path,
       left(dc.content, 240) AS excerpt,
       (1 - (dc.embedding <=> $1))::real AS score
FROM document_chunks dc
JOIN documents d ON d.id = dc.document_id
WHERE dc.superseded_at IS NULL
  AND dc.embedding IS NOT NULL
  AND ($2 OR d.publish_status = 'published')       -- 学生端必须 true 之外的分支不可见
  AND (cardinality($3::text[]) = 0 OR d.category = ANY($3))
ORDER BY dc.embedding <=> $1
LIMIT $4;
```

要点：
- `score = 1 - 余弦距离`，越大越相关，直接给前端显示。
- **查询侧必须加 BGE 的检索指令前缀**：`为这个句子生成表示以用于检索相关文章：{question}`。漏掉前缀精度会明显下降（文档 5.4 已强调）。
- `include_unpublished` 只允许管理端检索测试开；学生问答必须只走 `published`。

### 4.2 关键词兜底

```sql
SELECT dc.id, dc.document_id, d.title, d.category, d.source_type, dc.heading_path,
       left(dc.content, 240) AS excerpt,
       GREATEST(
         COALESCE((SELECT MAX(word_similarity(w, dc.content)) FROM unnest($5::text[]) AS w), 0),
         COALESCE((SELECT MAX(word_similarity(w, d.title))   FROM unnest($5::text[]) AS w), 0) * 0.9,
         similarity($1, d.title)
       )::real AS score
FROM document_chunks dc
JOIN documents d ON d.id = dc.document_id
WHERE dc.superseded_at IS NULL
  AND ($2 OR d.publish_status = 'published')                      -- include_unpublished
  AND (cardinality($3::text[]) = 0 OR d.category = ANY($3))
  AND ( EXISTS (SELECT 1 FROM unnest($5::text[]) AS w WHERE word_similarity(w, dc.content) > 0.5)
     OR EXISTS (SELECT 1 FROM unnest($5::text[]) AS w WHERE word_similarity(w, d.title)   > 0.5)
     OR dc.content ILIKE '%' || $1 || '%'
     OR d.title    ILIKE '%' || $1 || '%'
     OR d.title % $1 )                                            -- pg_trgm 整句相似（阈值 0.3）
ORDER BY score DESC, dc.chunk_index
LIMIT $4
```

- `$1` 是整句 query，`$5` 是它切出的 **4 字滑窗数组**（`application::keyword_windows`，上限 24 个）。
  中文没有分词器时 `tsvector` 基本失效（整段当一个 token），所以兜底选 trigram 而不是全文检索。
- 召回主力是 4 字滑窗的 `word_similarity`：整句 `similarity` 被长标题稀释得很厉害
  （实测"实习报告成绩评定比例"对目标标题只有 0.039），而滑窗能到 1.0。
- 标题侧另给了两条补充通道（窗口命中标题、整句 `%`），解决"正文没复述标题"导致的漏召回
  ——例如问"考研报名怎么确认"，正文里并没有"考研报名"四个字连写。
- **已知天花板**：换个说法就可能 0 召回，比如"推免需要准备哪些材料"对
  《推免（保研）材料准备清单》（整句相似度 0.09，4 字窗口也切不中）。这不是 bug，
  是关键词模式的固有局限；**正解是配好 `AI_*` 让检索走向量模式**（见 6.1）。

### 4.3 检索结果如何给 LLM

```jsonc
// 每个 chunk 都要带来源，否则回答无法引用（没有引用的 RAG 是黑箱）
{ "chunk_id": "...", "document_id": "...", "document_title": "考研报名与网上确认操作指南",
  "category": "postgrad", "heading_path": "二、网上确认材料", "excerpt": "...", "score": 0.83 }
```

约定：
- 上下文按 `score` 降序拼接，**每条前缀来源标题**，让模型能写出"据《XX指南》第二条"。
- SSE 侧发 `citation` 事件（标题 + 片段 + document_id），前端渲染引用卡片；`source_type` 区分 `kb` / `web`（联网结果），两者样式必须不同。
- 检索为空时**不要编**：直接走"未收录"话术，或降级到联网搜索。

---

## 5. API 一览

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/v1/admin/documents` | 列表：`status` / `category` / `keyword` / 分页；返回 `chunk_count` `char_count` `embedded_count` 与最新 job |
| GET | `/api/v1/admin/documents/stats` | 看板：总量、各状态、片段数、已向量化数、分类分布、`embedding_configured` |
| GET | `/api/v1/admin/documents/{id}` | 详情（文档 + job + 片段统计） |
| GET | `/api/v1/admin/documents/{id}/chunks` | 片段列表（校验切分质量，240 字摘要） |
| GET | `/api/v1/schools` | 上传表单取 `school_id`（当前单校） |
| POST | `/api/v1/admin/documents` | 上传（multipart：`file` + `school_id` + `title` + `category` + `issuing_authority` + 可选文号/版本/有效期） |
| PUT | `/api/v1/admin/documents/{id}` | 只改描述字段（标题/分类/发文单位/文号/版本/有效期），不触发重新入库 |
| DELETE | `/api/v1/admin/documents/{id}` | 删除（已发布需先归档，处理中拒绝） |
| POST | `/api/v1/admin/documents/{id}/reprocess` | 重新入库（换切分参数 / 补向量） |
| POST | `/api/v1/admin/documents/{id}/publish` | 发布（要求 `succeeded` 且片段数 > 0） |
| POST | `/api/v1/admin/documents/{id}/archive` | 归档（从学生端池子撤下） |
| POST | `/api/v1/admin/documents/search` | 检索测试：`{query, limit, categories[], include_unpublished}` → `{mode, took_ms, hits[]}` |

权限：全部仅 `admin`（`require_admin` + `document_scope` 双层），范围校验在 application 层，不在 handler 里拼。

---

## 6. 运维手册

### 6.1 配置

```yaml
# project/deploy/compose.yaml → backend.environment
INGESTION_WORKER_ENABLED: "true"     # 关掉就永远卡在「待处理」
AI_BASE_URL: "https://api.siliconflow.cn/v1"
AI_API_KEY: "sk-xxx"
AI_EMBEDDING_MODEL: "BAAI/bge-m3"    # 必须输出 1024 维，否则任务直接失败
AI_EMBEDDING_DIMENSIONS: "1024"
```

切分参数：`CHUNK_MAX_CHARS`（默认 500）/ `CHUNK_OVERLAP_CHARS`（100）/ `CHUNK_MIN_CHARS`。改完只影响**之后**的入库，老语料要手动「重新入库」。

### 6.2 常见错误码

| error_code | 含义 | 处理 |
|---|---|---|
| `MODEL_NOT_CONFIGURED` | 配了 `AI_EMBEDDING_MODEL` 但缺 base_url/key | 补齐 env 后重新入库 |
| `EMBEDDING_DIMENSION_MISMATCH` | 模型维度 ≠ 1024 | 换模型或改迁移里的 `vector(n)`（两者必须一致） |
| `UNSUPPORTED_FILE_TYPE` | 非 txt/md，或首字节与扩展名不符 | 转格式再传；**PDF 解析器尚未接入**（KI-D4），PDF 上传会在解析阶段失败 |
| `DOCUMENT_PARSE_FAILED` | 解析后无可切分内容 | 检查文件是否扫描版 PDF（无文本层） |
| `INGESTION_TIMEOUT` | 心跳超时被回收 | 已自动重新排队，持续出现说明 Worker 卡死 |

### 6.3 验证清单（每次改完跑一遍）

1. 上传一个 txt → 状态 `待处理` → 3s 内变 `待发布`，片段数 > 0。
2. 「片段」抽屉能看到按标题切的 2-3 段，向量标记与配置一致。
3. 「发布」→ `已发布`，统计里 `已发布 +1`。
4. 检索测试问一个文档里的原句 → 命中该文档，`mode` 与配置一致。
5. 归档 → 检索测试（不勾"含未发布"）不再命中。

---

## 7. 当前边界与下一步

**已实现**：上传/列表/详情/片段/编辑/删除/重入库/发布/归档、看板统计、检索测试、无向量降级、失败重试与超时回收、演示语料种子。

**未实现（按优先级）**：

1. **文章 → 语料同步**：`documents.source_type='article'` + `source_id` 已留好，缺一个"发布文章时入队、下架时同步归档"的钩子。
2. **学生端问答接入**：`search()` 目前只对 admin 开放；接 LangGraph 时需要新增 `POST /internal/tools/rag`（服务令牌鉴权）复用同一份检索逻辑。
3. **重排（rerank）**：现在按余弦/trigram 排序，接 bge-reranker 后精度可再上一档，接口不变，只换排序函数。
4. **评测集**：固定 20 条"问题 → 期望命中 chunk"的回归集，改切分参数或换模型时跑一遍，避免凭感觉调参。
5. **表格类语料整块不切**：分数线/对照表被切开会破坏语义，需要在切分器里加"表格块不切"的规则。
