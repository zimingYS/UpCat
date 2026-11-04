-- 0005_knowledge_base.sql
-- B6 知识库文档入库：文档 / 文档片段（pgvector）/ 入库任务 / 审计日志。
-- 说明：仅建立结构，不写入任何种子数据（对齐 database.md §10）。
--      processing_status 与 publish_status 为内部双字段，对外单一 status 六值由 domain 映射。
--      向量列固定 vector(1024)（D-05 暂定 BAAI/bge-m3）；不建 HNSW/IVFFlat（KI-D15）。
--      片段采用 superseded_at 软失效，不物理删除历史。

CREATE EXTENSION IF NOT EXISTS vector;

CREATE TABLE IF NOT EXISTS documents (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id uuid NOT NULL REFERENCES schools (id) ON DELETE RESTRICT,
    campus_id uuid REFERENCES campuses (id) ON DELETE RESTRICT,
    title text NOT NULL,
    document_no text,
    issuing_authority text NOT NULL,
    version_label text,
    original_file_name text NOT NULL,
    storage_key text NOT NULL,
    file_hash text NOT NULL,
    mime_type text NOT NULL,
    file_ext text NOT NULL,
    size_bytes bigint NOT NULL,
    processing_status text NOT NULL DEFAULT 'uploaded',
    publish_status text NOT NULL DEFAULT 'pending_review',
    effective_from date,
    effective_to date,
    uploaded_by uuid NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    published_by uuid REFERENCES users (id) ON DELETE SET NULL,
    published_at timestamptz,
    archived_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT documents_processing_status_check CHECK (
        processing_status IN ('uploaded', 'processing', 'succeeded', 'failed')
    ),
    CONSTRAINT documents_publish_status_check CHECK (
        publish_status IN ('pending_review', 'published', 'archived')
    ),
    CONSTRAINT documents_title_len CHECK (char_length(title) BETWEEN 1 AND 200),
    CONSTRAINT documents_document_no_len CHECK (document_no IS NULL OR char_length(document_no) <= 100),
    CONSTRAINT documents_issuing_authority_len CHECK (char_length(issuing_authority) BETWEEN 1 AND 200),
    CONSTRAINT documents_version_label_len CHECK (version_label IS NULL OR char_length(version_label) <= 50),
    CONSTRAINT documents_original_file_name_len CHECK (char_length(original_file_name) <= 255),
    CONSTRAINT documents_file_ext_check CHECK (file_ext IN ('txt', 'md', 'pdf')),
    CONSTRAINT documents_size_positive CHECK (size_bytes > 0),
    CONSTRAINT documents_file_hash_len CHECK (char_length(file_hash) = 64),
    CONSTRAINT documents_effective_range CHECK (
        effective_from IS NULL OR effective_to IS NULL OR effective_from <= effective_to
    )
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_documents_storage_key
    ON documents (storage_key);
CREATE UNIQUE INDEX IF NOT EXISTS uq_documents_school_hash_version
    ON documents (school_id, file_hash, coalesce(version_label, ''));
CREATE INDEX IF NOT EXISTS idx_documents_scope_publish_created
    ON documents (school_id, publish_status, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_documents_effective
    ON documents (school_id, campus_id, effective_from, effective_to);

CREATE TABLE IF NOT EXISTS document_chunks (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id uuid NOT NULL REFERENCES documents (id) ON DELETE RESTRICT,
    document_version text,
    chunk_index integer NOT NULL,
    content text NOT NULL,
    heading_path text,
    article_no text,
    page_no integer,
    embedding vector(1024),
    embedding_model text,
    embedding_dimensions integer,
    superseded_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT document_chunks_index_non_negative CHECK (chunk_index >= 0),
    CONSTRAINT document_chunks_page_positive CHECK (page_no IS NULL OR page_no >= 1),
    CONSTRAINT document_chunks_content_non_empty CHECK (char_length(content) > 0),
    CONSTRAINT document_chunks_embedding_triplet CHECK (
        (embedding IS NULL AND embedding_model IS NULL AND embedding_dimensions IS NULL)
        OR (embedding IS NOT NULL AND embedding_model IS NOT NULL AND embedding_dimensions IS NOT NULL)
    )
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_document_chunks_active_index
    ON document_chunks (document_id, chunk_index) WHERE superseded_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_document_chunks_document_active
    ON document_chunks (document_id, superseded_at, chunk_index);

CREATE TABLE IF NOT EXISTS ingestion_jobs (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id uuid NOT NULL REFERENCES documents (id) ON DELETE RESTRICT,
    status text NOT NULL DEFAULT 'queued',
    stage text,
    attempts integer NOT NULL DEFAULT 0,
    max_attempts integer NOT NULL DEFAULT 3,
    error_code text,
    error_message text,
    next_attempt_at timestamptz,
    heartbeat_at timestamptz,
    started_at timestamptz,
    finished_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT ingestion_jobs_status_check CHECK (
        status IN ('queued', 'processing', 'succeeded', 'failed')
    ),
    CONSTRAINT ingestion_jobs_stage_check CHECK (
        stage IS NULL OR stage IN ('parsing', 'chunking', 'embedding', 'finalizing')
    ),
    CONSTRAINT ingestion_jobs_attempts_check CHECK (attempts >= 0),
    CONSTRAINT ingestion_jobs_max_attempts_check CHECK (max_attempts BETWEEN 1 AND 10)
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_ingestion_jobs_active
    ON ingestion_jobs (document_id) WHERE status IN ('queued', 'processing');
CREATE INDEX IF NOT EXISTS idx_ingestion_jobs_claim
    ON ingestion_jobs (status, next_attempt_at, created_at);

CREATE TABLE IF NOT EXISTS audit_logs (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    actor_id uuid NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    action text NOT NULL,
    resource_type text NOT NULL,
    resource_id uuid NOT NULL,
    metadata jsonb,
    request_id text,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_audit_logs_resource_created
    ON audit_logs (resource_type, resource_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_logs_actor_created
    ON audit_logs (actor_id, created_at DESC);