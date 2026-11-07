-- 0004_career.sql
-- 求职域：简历、职位、投递、面试、Offer、去向。共 8 张表。
-- 核心原则：当前状态存在主表，每次状态变更写一条 events，两边同一个事务提交。

-- ============================================================
-- 简历（多版本、多语言、结构化内容）
-- ============================================================
CREATE TABLE resumes (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    student_id    BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title         TEXT        NOT NULL DEFAULT '我的简历',
    language      TEXT        NOT NULL DEFAULT 'zh' CHECK (language IN ('zh', 'en')),
    source        TEXT        NOT NULL DEFAULT 'online' CHECK (source IN ('online', 'upload')),
    status        TEXT        NOT NULL DEFAULT 'draft'
                  CHECK (status IN ('draft', 'pending', 'approved', 'needs_revision')),
    is_primary    BOOLEAN     NOT NULL DEFAULT FALSE,
    file_id       BIGINT      REFERENCES files (id) ON DELETE SET NULL,
    parsed_text   TEXT,                                 -- 上传件的 PDF/Word 抽取结果
    section_order TEXT[]      NOT NULL DEFAULT '{education,internship,project,research,skill}',
    content       JSONB       NOT NULL DEFAULT '{}',
    review_round  INTEGER     NOT NULL DEFAULT 0,       -- 每提交一次 +1，绑定批注版本
    submitted_at  TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_resumes_student ON resumes (student_id, updated_at DESC);
CREATE INDEX ix_resumes_pending ON resumes (submitted_at) WHERE status = 'pending';
CREATE UNIQUE INDEX ux_resumes_primary ON resumes (student_id) WHERE is_primary;

COMMENT ON COLUMN resumes.content IS '结构化简历：{ basics, education[], internship[], project[], research[], skill[] }';
COMMENT ON COLUMN resumes.section_order IS '分区排序直接驱动前端渲染顺序与 PDF 导出顺序，不要在代码里写死';

-- ============================================================
-- 简历批注（一次审核 = 一条记录，批注存在 JSONB）
-- ============================================================
CREATE TABLE resume_reviews (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    resume_id  BIGINT      NOT NULL REFERENCES resumes (id) ON DELETE CASCADE,
    teacher_id BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    round      INTEGER     NOT NULL,                    -- 与 resumes.review_round 对应
    result     TEXT        NOT NULL CHECK (result IN ('approved', 'needs_revision')),
    summary    TEXT,
    comments   JSONB       NOT NULL DEFAULT '[]',       -- [{ section, itemId, text }]
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ux_review_round UNIQUE (resume_id, round)
);
CREATE INDEX ix_reviews_resume ON resume_reviews (resume_id, created_at DESC);

-- ============================================================
-- 职位
-- ============================================================
CREATE TABLE jobs (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    teacher_id    BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title         TEXT        NOT NULL,
    company       TEXT        NOT NULL,
    industry      TEXT,
    city          TEXT,
    job_type      TEXT        NOT NULL DEFAULT '校招' CHECK (job_type IN ('校招', '实习', '社招')),
    education     TEXT,                                 -- 学历要求
    majors        TEXT[]      NOT NULL DEFAULT '{}',
    skills        TEXT[]      NOT NULL DEFAULT '{}',
    salary_min    INTEGER,
    salary_max    INTEGER,
    headcount     INTEGER     NOT NULL DEFAULT 1,
    description   TEXT,
    requirement   TEXT,
    status        TEXT        NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'open', 'closed')),
    deadline      DATE,
    published_at  TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ck_jobs_salary CHECK (salary_min IS NULL OR salary_max IS NULL OR salary_max >= salary_min)
);
CREATE INDEX ix_jobs_open ON jobs (published_at DESC) WHERE status = 'open';
CREATE INDEX ix_jobs_skills ON jobs USING GIN (skills);
CREATE INDEX ix_jobs_publisher ON jobs (teacher_id, status);

-- ============================================================
-- 投递（主状态机）
-- ============================================================
CREATE TABLE applications (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    job_id          BIGINT      NOT NULL REFERENCES jobs (id) ON DELETE CASCADE,
    student_id      BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    resume_id       BIGINT      NOT NULL REFERENCES resumes (id) ON DELETE RESTRICT,
    status          TEXT        NOT NULL DEFAULT 'submitted'
                    CHECK (status IN ('submitted', 'screening', 'interview', 'offer', 'accepted', 'rejected', 'withdrawn')),
    match_score     NUMERIC(5, 2),
    match_detail    JSONB,                              -- { hitSkills: [], missingSkills: [], reason: '' }
    cover_letter    TEXT,
    idempotency_key TEXT,                               -- 前端生成的 UUID，防重复提交
    submitted_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    closed_at       TIMESTAMPTZ,                        -- 进入终态的时间
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX ux_app_active ON applications (job_id, student_id) WHERE status <> 'withdrawn';
CREATE UNIQUE INDEX ux_app_idempotent ON applications (idempotency_key) WHERE idempotency_key IS NOT NULL;
CREATE INDEX ix_app_student ON applications (student_id, status, updated_at DESC);
CREATE INDEX ix_app_job ON applications (job_id, status);

COMMENT ON INDEX ux_app_active IS '撤回后允许重新投递，所以唯一约束必须带 WHERE，不能用普通 UNIQUE';

-- ============================================================
-- 投递时间线（每次状态流转一条，用于回放与通知）
-- ============================================================
CREATE TABLE application_events (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    application_id BIGINT      NOT NULL REFERENCES applications (id) ON DELETE CASCADE,
    actor_id       BIGINT      REFERENCES users (id) ON DELETE SET NULL,
    event_type     TEXT        NOT NULL,                -- status_changed / interview_scheduled / offer_issued ...
    from_status    TEXT,
    to_status      TEXT,
    payload        JSONB       NOT NULL DEFAULT '{}',
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_app_events ON application_events (application_id, created_at);

COMMENT ON TABLE application_events IS '只追加不修改。前端时间线与 WS 通知都读这张表，不读主表状态';

-- ============================================================
-- 面试
-- ============================================================
CREATE TABLE interviews (
    id                  BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    application_id      BIGINT      NOT NULL REFERENCES applications (id) ON DELETE CASCADE,
    round               SMALLINT    NOT NULL DEFAULT 1,
    scheduled_at        TIMESTAMPTZ NOT NULL,
    duration_minutes    INTEGER     NOT NULL DEFAULT 30,
    mode                TEXT        NOT NULL DEFAULT 'online' CHECK (mode IN ('online', 'offline')),
    location            TEXT,
    interviewer         TEXT,
    status              TEXT        NOT NULL DEFAULT 'scheduled'
                        CHECK (status IN ('scheduled', 'confirmed', 'reschedule_requested', 'completed', 'cancelled', 'no_show')),
    reschedule_reason   TEXT,
    reschedule_count    SMALLINT    NOT NULL DEFAULT 0,
    student_confirmed_at TIMESTAMPTZ,
    feedback            TEXT,
    rating              SMALLINT CHECK (rating BETWEEN 1 AND 5),
    result              TEXT CHECK (result IN ('pass', 'fail', 'pending')),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ux_interview_round UNIQUE (application_id, round)
);
CREATE INDEX ix_interviews_app ON interviews (application_id, scheduled_at);
CREATE INDEX ix_interviews_upcoming ON interviews (scheduled_at) WHERE status IN ('scheduled', 'confirmed');

-- ============================================================
-- Offer
-- ============================================================
CREATE TABLE offers (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    application_id BIGINT      NOT NULL REFERENCES applications (id) ON DELETE CASCADE,
    position       TEXT        NOT NULL,
    salary         NUMERIC(12, 2),
    salary_months  SMALLINT,
    work_city      TEXT,
    entry_date     DATE,
    expires_at     TIMESTAMPTZ NOT NULL,                -- 学生响应截止时间
    status         TEXT        NOT NULL DEFAULT 'issued'
                   CHECK (status IN ('issued', 'accepted', 'rejected', 'expired')),
    responded_at   TIMESTAMPTZ,
    file_id        BIGINT      REFERENCES files (id) ON DELETE SET NULL,
    remark         TEXT,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ux_offer_application UNIQUE (application_id)
);
CREATE INDEX ix_offers_pending ON offers (expires_at) WHERE status = 'issued';

COMMENT ON TABLE offers IS '一个投递最多一个 Offer，所以 application_id 直接做唯一约束';

-- ============================================================
-- 毕业去向
-- ============================================================
CREATE TABLE career_outcomes (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    student_id    BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    outcome_type  TEXT        NOT NULL CHECK (outcome_type IN ('升学', '就业', '创业', '灵活就业', '待定')),
    school_id     BIGINT      REFERENCES schools (id) ON DELETE SET NULL,
    major_name    TEXT,
    company       TEXT,
    position      TEXT,
    city          TEXT,
    salary        NUMERIC(12, 2),
    report_date   DATE        NOT NULL DEFAULT CURRENT_DATE,
    status        TEXT        NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'confirmed', 'rejected')),
    verified_by   BIGINT      REFERENCES users (id) ON DELETE SET NULL,
    verified_at   TIMESTAMPTZ,
    remark        TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ux_outcome_student UNIQUE (student_id)
);
CREATE INDEX ix_outcomes_status ON career_outcomes (status, report_date DESC);

COMMENT ON TABLE career_outcomes IS '一个学生一条记录，教师确认后用于统计大盘；不存历史版本';
