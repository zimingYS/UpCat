-- 0005_content_ai.sql
-- 内容与 AI 支撑域：资讯、通知、知识库、向量、会话、运行记录、审计、后台任务。共 9 张表。
-- 这组表的特点：都能在业务主流程跑通后再补，前期可用 mock 数据顶上。

-- ============================================================
-- 资讯文章
-- ============================================================
CREATE TABLE articles (
    id           BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    author_id    BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title        TEXT        NOT NULL,
    category     TEXT        NOT NULL DEFAULT 'guide' CHECK (category IN ('policy', 'guide', 'news')),
    summary      TEXT,
    content      TEXT        NOT NULL DEFAULT '',       -- Markdown 原文
    cover_url    TEXT,
    status       TEXT        NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published', 'archived')),
    view_count   INTEGER     NOT NULL DEFAULT 0,
    published_at TIMESTAMPTZ,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_articles_published ON articles (published_at DESC) WHERE status = 'published';
CREATE INDEX ix_articles_author ON articles (author_id, status);

-- ============================================================
-- 站内通知
-- ============================================================
CREATE TABLE notifications (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id    BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    type       TEXT        NOT NULL,                    -- resume.reviewed / interview.scheduled / offer.issued
    title      TEXT        NOT NULL,
    content    TEXT,
    biz_type   TEXT,                                    -- 关联业务对象类型
    biz_id     BIGINT,                                  -- 关联业务对象 id，不做外键（跨域）
    payload    JSONB       NOT NULL DEFAULT '{}',
    is_read    BOOLEAN     NOT NULL DEFAULT FALSE,
    read_at    TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_notifications_unread ON notifications (user_id, created_at DESC) WHERE is_read = FALSE;
CREATE INDEX ix_notifications_all ON notifications (user_id, created_at DESC);

COMMENT ON COLUMN notifications.biz_id IS '故意不建外键：通知会被历史清退，而业务对象可能被删除；类型由 biz_type 表达';

-- ============================================================
-- 知识库文档
-- ============================================================
CREATE TABLE documents (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title       TEXT        NOT NULL,
    source_type TEXT        NOT NULL DEFAULT 'upload' CHECK (source_type IN ('article', 'upload', 'faq')),
    source_id   BIGINT,                                 -- source_type=article 时指向 articles.id
    file_id     BIGINT      REFERENCES files (id) ON DELETE SET NULL,
    status      TEXT        NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'indexed', 'failed')),
    chunk_count INTEGER     NOT NULL DEFAULT 0,
    error_msg   TEXT,
    indexed_at  TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
-- 文章与知识文档一一对应；上传件 source_id 为空，不能参与唯一约束
CREATE UNIQUE INDEX ux_documents_article ON documents (source_type, source_id) WHERE source_id IS NOT NULL;
CREATE INDEX ix_documents_status ON documents (status, created_at DESC);

COMMENT ON COLUMN documents.status IS 'pending 表示已入库待切分；切分与向量化由 Python 侧异步任务完成并回写';

-- ============================================================
-- 知识库分块 + 向量
-- ============================================================
CREATE TABLE document_chunks (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    document_id BIGINT      NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    chunk_index INTEGER     NOT NULL,
    content     TEXT        NOT NULL,
    token_count INTEGER,
    embedding   vector(1024),                           -- BGE 中文嵌入，1024 维
    metadata    JSONB       NOT NULL DEFAULT '{}',      -- { headingPath, page, articleId }
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ux_chunk UNIQUE (document_id, chunk_index)
);
CREATE INDEX ix_chunks_doc ON document_chunks (document_id, chunk_index);
CREATE INDEX ix_chunks_vec ON document_chunks USING hnsw (embedding vector_cosine_ops);
CREATE INDEX ix_chunks_content_trgm ON document_chunks USING GIN (content gin_trgm_ops);

COMMENT ON INDEX ix_chunks_vec IS 'HNSW + cosine。不建索引的话几百条就开始全表扫，演示都会卡';
COMMENT ON COLUMN document_chunks.metadata IS '引用卡片要展示"出自第几章第几页"，所以元数据必须随块存';

-- ============================================================
-- 对话会话
-- ============================================================
CREATE TABLE chat_sessions (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id         BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title           TEXT        NOT NULL DEFAULT '新对话',
    agent_type      TEXT        NOT NULL DEFAULT 'auto' CHECK (agent_type IN ('auto', 'study', 'career', 'general')),
    thread_id       TEXT        NOT NULL,               -- 对应 LangGraph checkpoints.thread_id
    last_message_at TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX ux_chat_thread ON chat_sessions (thread_id);
CREATE INDEX ix_chat_sessions_user ON chat_sessions (user_id, last_message_at DESC);

COMMENT ON COLUMN chat_sessions.thread_id IS 'Rust 生成并传给 Python，是两侧唯一的会话锚点';
COMMENT ON COLUMN chat_sessions.title IS '首条消息落库后由 Rust 截断生成，不让 Python 改会话元数据';

-- ============================================================
-- 对话消息
-- ============================================================
CREATE TABLE chat_messages (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    session_id BIGINT      NOT NULL REFERENCES chat_sessions (id) ON DELETE CASCADE,
    role       TEXT        NOT NULL CHECK (role IN ('user', 'assistant', 'tool')),
    content    TEXT        NOT NULL DEFAULT '',
    citations  JSONB       NOT NULL DEFAULT '[]',       -- [{ chunkId, title, snippet, score }]
    attrs      JSONB       NOT NULL DEFAULT '{}',       -- { intent, toolCalls, usage }
    trace_id   TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_chat_messages_session ON chat_messages (session_id, id);

-- ============================================================
-- 智能体运行记录（执行轨迹回放）
-- ============================================================
CREATE TABLE agent_runs (
    id                BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    trace_id          TEXT        NOT NULL,
    session_id        BIGINT      REFERENCES chat_sessions (id) ON DELETE CASCADE,
    user_id           BIGINT      REFERENCES users (id) ON DELETE SET NULL,
    intent            TEXT,                             -- study / career / general
    status            TEXT        NOT NULL DEFAULT 'running' CHECK (status IN ('running', 'success', 'failed')),
    total_ms          INTEGER,
    prompt_tokens     INTEGER,
    completion_tokens INTEGER,
    tool_call_count   SMALLINT    NOT NULL DEFAULT 0,
    error_msg         TEXT,
    events            JSONB       NOT NULL DEFAULT '[]', -- SSE 事件快照，按 seq 排序
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at       TIMESTAMPTZ,
    CONSTRAINT ux_agent_runs_trace UNIQUE (trace_id)
);
CREATE INDEX ix_agent_runs_session ON agent_runs (session_id, created_at DESC);
CREATE INDEX ix_agent_runs_failed ON agent_runs (created_at DESC) WHERE status = 'failed';

COMMENT ON COLUMN agent_runs.events IS '落库的是已推送的 SSE 事件全集，回放时前端不重新计算，直接重放';

-- ============================================================
-- 审计日志
-- ============================================================
CREATE TABLE audit_logs (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id     BIGINT      REFERENCES users (id) ON DELETE SET NULL,
    action      TEXT        NOT NULL,                   -- resume.approve / user.disable / kb.reindex
    resource    TEXT        NOT NULL,
    resource_id BIGINT,
    detail      JSONB       NOT NULL DEFAULT '{}',
    ip          INET,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_audit_user ON audit_logs (user_id, created_at DESC);
CREATE INDEX ix_audit_resource ON audit_logs (resource, resource_id, created_at DESC);

-- ============================================================
-- 后台任务（简历解析 / AI 分析报告 / 向量重建共用）
-- ============================================================
-- 状态只有 worker 能推进；业务接口只能创建 pending 和把 failed 重置回 pending。
CREATE TABLE tasks (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    type        TEXT        NOT NULL,                    -- resume_parse / analysis_report / reindex
    payload     JSONB       NOT NULL DEFAULT '{}',       -- { file_sha256, resume_id, report_scope, ... }
    status      TEXT        NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'running', 'success', 'failed')),
    result      JSONB,                                   -- 成功产物（如解析后的结构化简历）
    error       TEXT,
    attempts    SMALLINT    NOT NULL DEFAULT 0,          -- 重试次数，上限 3
    started_at  TIMESTAMPTZ,
    finished_at TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_tasks_pending ON tasks (created_at) WHERE status = 'pending';
CREATE INDEX ix_tasks_running ON tasks (started_at) WHERE status = 'running';  -- 供超时回收任务扫描
CREATE INDEX ix_tasks_type_status ON tasks (type, status, created_at DESC);

COMMENT ON TABLE  tasks IS '异步任务状态机：幂等靠 payload->>file_sha256 去重；running 超 10 分钟由定时任务回收回 pending';
COMMENT ON COLUMN tasks.status IS '四个状态只有 worker 能改 running/success/failed；retry 接口只把 failed 改回 pending';

