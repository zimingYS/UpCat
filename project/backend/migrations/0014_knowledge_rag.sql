-- 0014_knowledge_rag.sql
-- 知识库 RAG 落地所需的最小增量：
--   1) documents.category —— 语料分类（简历指南/就业政策/考研政策/面试题库/留学指南…）
--   2) document_chunks.content 的 trigram 索引 —— 未配置 Embedding 时的关键词检索兜底
--   3) tasks(type, status) 索引 —— 入库队列按类型领取
-- 说明：不重建 ingestion_jobs（0011 已删除），入库任务统一落在 tasks(type='knowledge_ingest')。

ALTER TABLE documents
    ADD COLUMN IF NOT EXISTS category text NOT NULL DEFAULT 'general';

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'documents_category_len'
    ) THEN
        ALTER TABLE documents ADD CONSTRAINT documents_category_len
            CHECK (char_length(category) BETWEEN 1 AND 32);
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS idx_documents_category
    ON documents (category, publish_status, created_at DESC);

-- 关键词检索兜底：中文无分词器时，pg_trgm 的 ILIKE + similarity 比 tsvector 更实用。
CREATE EXTENSION IF NOT EXISTS pg_trgm;
CREATE INDEX IF NOT EXISTS idx_document_chunks_content_trgm
    ON document_chunks USING gin (content gin_trgm_ops);

-- 入库队列领取：按 type + status 过滤，再按创建时间取最早一条。
CREATE INDEX IF NOT EXISTS idx_tasks_type_status
    ON tasks (type, status, created_at)
    WHERE status IN ('pending', 'running');
