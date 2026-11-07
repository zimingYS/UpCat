-- 0010_rebuild_upgrade.sql
-- 重构升级第一步：在既有 campuslife 库上追加全部新表，并为旧表补兼容列。
-- 原则：
--   1. 只增不改：不编辑 0001~0009 已有迁移；本迁移可重复执行（IF NOT EXISTS / IF EXISTS）。
--   2. 主键沿用 uuid：与 users/schools 外键自然衔接，避免数据迁移。
--   3. schools = 本校（科文学院），保持旧语义；全国院校库用新表 institutions。
--   4. users / auth_sessions 不动结构（3 个内置账号因此保留可登录），只给 users 补 role 列并回填。
--   5. 不写入业务种子数据（演示数据仍由 backend SEED_DEMO_ON_START 幂等装载）。

-- ========== 扩展 ==========
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- ========== updated_at 触发器函数（幂等） ==========
CREATE OR REPLACE FUNCTION set_updated_at() RETURNS trigger AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- ========== 基础域新增表 ==========

-- 全国院校库（区别于 schools=本校）
CREATE TABLE IF NOT EXISTS institutions (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL UNIQUE,
    code text,
    province text,
    city text,
    level text NOT NULL DEFAULT 'undergraduate'
        CHECK (level IN ('985','211','double_first_class','undergraduate','vocational','overseas')),
    website text,
    logo_url text,
    intro text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_institutions_province ON institutions (province, level);
CREATE INDEX IF NOT EXISTS idx_institutions_name_trgm ON institutions USING gin (name gin_trgm_ops);

-- 专业，挂院校
CREATE TABLE IF NOT EXISTS majors (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    institution_id uuid NOT NULL REFERENCES institutions (id) ON DELETE CASCADE,
    name text NOT NULL,
    category text,
    degree_type text,
    keywords text[] NOT NULL DEFAULT '{}',
    intro text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (institution_id, name)
);
CREATE INDEX IF NOT EXISTS idx_majors_institution ON majors (institution_id);
CREATE INDEX IF NOT EXISTS idx_majors_keywords ON majors USING gin (keywords);

-- 上传文件：内容寻址去重
CREATE TABLE IF NOT EXISTS files (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    sha256 text NOT NULL,
    purpose text NOT NULL DEFAULT 'resume',
    original_name text NOT NULL,
    mime_type text NOT NULL,
    size_bytes bigint NOT NULL CHECK (size_bytes > 0),
    storage_key text NOT NULL UNIQUE,
    uploaded_by uuid NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (sha256, purpose)
);
CREATE INDEX IF NOT EXISTS idx_files_uploader ON files (uploaded_by, created_at DESC);

-- ========== 升学域 ==========

-- 历年录取数据：冲稳保按位次计算
CREATE TABLE IF NOT EXISTS admission_records (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    major_id uuid NOT NULL REFERENCES majors (id) ON DELETE CASCADE,
    year integer NOT NULL,
    exam_type text NOT NULL CHECK (exam_type IN ('kaoyan','baoyan','liuxue')),
    min_score integer,
    max_score integer,
    min_rank integer,
    max_rank integer,
    plan_count integer,
    applied_count integer,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (major_id, year, exam_type),
    CONSTRAINT admission_rank_range CHECK (
        min_rank IS NULL OR max_rank IS NULL OR min_rank <= max_rank
    )
);
CREATE INDEX IF NOT EXISTS idx_admission_major_year ON admission_records (major_id, year DESC);

-- 升学目标与院校收藏
CREATE TABLE IF NOT EXISTS study_targets (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kind text NOT NULL CHECK (kind IN ('kaoyan','baoyan','liuxue','job')),
    institution_id uuid REFERENCES institutions (id) ON DELETE SET NULL,
    major_id uuid REFERENCES majors (id) ON DELETE SET NULL,
    status text NOT NULL DEFAULT 'considering'
        CHECK (status IN ('considering','preparing','submitted','abandoned')),
    note text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE NULLS NOT DISTINCT (student_id, kind, institution_id, major_id)
);
CREATE INDEX IF NOT EXISTS idx_study_targets_student ON study_targets (student_id, kind);

-- AI 升学规划：版本树，部分唯一索引保证单激活版本
CREATE TABLE IF NOT EXISTS study_plans (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    target_id uuid REFERENCES study_targets (id) ON DELETE SET NULL,
    version integer NOT NULL DEFAULT 1,
    is_current boolean NOT NULL DEFAULT false,
    title text NOT NULL,
    content jsonb NOT NULL DEFAULT '{}',
    generated_by text NOT NULL DEFAULT 'ai' CHECK (generated_by IN ('ai','manual')),
    status text NOT NULL DEFAULT 'partial' CHECK (status IN ('partial','complete')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_study_plans_current ON study_plans (student_id) WHERE is_current;
CREATE INDEX IF NOT EXISTS idx_study_plans_student ON study_plans (student_id, version DESC);

-- 备考打卡 / 学习时长 / 模考
CREATE TABLE IF NOT EXISTS plan_checkins (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    plan_id uuid NOT NULL REFERENCES study_plans (id) ON DELETE CASCADE,
    student_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    log_date date NOT NULL,
    task_key text NOT NULL,
    minutes integer NOT NULL DEFAULT 0 CHECK (minutes >= 0),
    mock_score numeric(5,2),
    note text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (plan_id, log_date, task_key)
);
CREATE INDEX IF NOT EXISTS idx_plan_checkins_student_date ON plan_checkins (student_id, log_date DESC);

-- 霍兰德测评历史：只追加
CREATE TABLE IF NOT EXISTS holland_results (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    answers jsonb NOT NULL,
    scores jsonb NOT NULL,
    code text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_holland_student ON holland_results (student_id, created_at DESC);

-- ========== 求职域（投递主表在 0011 重建，这里先建其余表） ==========

-- 多版本简历：部分唯一索引保证一份主简历
CREATE TABLE IF NOT EXISTS resumes (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title text NOT NULL,
    is_primary boolean NOT NULL DEFAULT false,
    status text NOT NULL DEFAULT 'draft'
        CHECK (status IN ('draft','pending','approved','needs_revision')),
    template text NOT NULL DEFAULT 'zh-default',
    source text NOT NULL DEFAULT 'online' CHECK (source IN ('online','upload')),
    file_id uuid REFERENCES files (id) ON DELETE SET NULL,
    content jsonb NOT NULL DEFAULT '{"sections":[]}',
    version integer NOT NULL DEFAULT 1,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_resumes_primary ON resumes (student_id) WHERE is_primary;
CREATE INDEX IF NOT EXISTS idx_resumes_student ON resumes (student_id, updated_at DESC);

-- 教师简历批注：锚定 JSONB 分区条目
CREATE TABLE IF NOT EXISTS resume_reviews (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    resume_id uuid NOT NULL REFERENCES resumes (id) ON DELETE CASCADE,
    reviewer_id uuid NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    round integer NOT NULL DEFAULT 1,
    verdict text NOT NULL CHECK (verdict IN ('approved','needs_revision')),
    comment text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (resume_id, round)
);
CREATE INDEX IF NOT EXISTS idx_resume_reviews_reviewer ON resume_reviews (reviewer_id, created_at DESC);

-- 职位
CREATE TABLE IF NOT EXISTS jobs (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    teacher_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title text NOT NULL,
    company text NOT NULL,
    category text,
    employment_type text,
    location text,
    salary_min integer,
    salary_max integer,
    degree_required text,
    skills text[] NOT NULL DEFAULT '{}',
    description text NOT NULL DEFAULT '',
    status text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','published','closed')),
    published_at timestamptz,
    deadline date,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_jobs_published ON jobs (status, published_at DESC) WHERE status = 'published';
CREATE INDEX IF NOT EXISTS idx_jobs_teacher ON jobs (teacher_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_jobs_skills ON jobs USING gin (skills);

-- 面试
CREATE TABLE IF NOT EXISTS interviews (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id uuid NOT NULL,
    round integer NOT NULL DEFAULT 1,
    interviewer_id uuid REFERENCES users (id) ON DELETE SET NULL,
    scheduled_at timestamptz NOT NULL,
    mode text NOT NULL DEFAULT 'onsite' CHECK (mode IN ('onsite','online')),
    location text,
    meeting_url text,
    status text NOT NULL DEFAULT 'scheduled'
        CHECK (status IN ('scheduled','confirmed','reschedule_requested','completed','cancelled','no_show')),
    proposed_time timestamptz,
    reschedule_reason text,
    reschedule_count integer NOT NULL DEFAULT 0,
    feedback jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (application_id, round)
);
CREATE INDEX IF NOT EXISTS idx_interviews_scheduled ON interviews (scheduled_at) WHERE status IN ('scheduled','confirmed');

-- Offer：同一投递只有一个
CREATE TABLE IF NOT EXISTS offers (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id uuid NOT NULL UNIQUE,
    position text NOT NULL,
    salary text,
    expires_at timestamptz NOT NULL,
    status text NOT NULL DEFAULT 'issued'
        CHECK (status IN ('issued','accepted','rejected','expired')),
    responded_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_offers_expires ON offers (expires_at) WHERE status = 'issued';

-- 毕业去向：一学生一条，confirmed 才计入统计
CREATE TABLE IF NOT EXISTS career_outcomes (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id uuid NOT NULL UNIQUE REFERENCES users (id) ON DELETE CASCADE,
    kind text NOT NULL CHECK (kind IN ('further_study','employment','job_hunting')),
    institution_id uuid REFERENCES institutions (id) ON DELETE SET NULL,
    major_id uuid REFERENCES majors (id) ON DELETE SET NULL,
    company text,
    position text,
    evidence_file_id uuid REFERENCES files (id) ON DELETE SET NULL,
    status text NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending','confirmed','rejected')),
    reject_reason text,
    confirmed_by uuid REFERENCES users (id) ON DELETE SET NULL,
    confirmed_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_career_outcomes_status ON career_outcomes (status, kind);

-- ========== 内容与 AI 支撑 ==========

-- 资讯文章（含同步为知识语料的入口）
CREATE TABLE IF NOT EXISTS articles (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    author_id uuid NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    title text NOT NULL,
    summary text NOT NULL DEFAULT '',
    content text NOT NULL,
    cover_url text,
    status text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','published','offline')),
    published_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_articles_published ON articles (status, published_at DESC) WHERE status = 'published';
CREATE INDEX IF NOT EXISTS idx_articles_title_trgm ON articles USING gin (title gin_trgm_ops);

-- 对话消息：挂既有 chat_sessions
CREATE TABLE IF NOT EXISTS chat_messages (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id uuid NOT NULL REFERENCES chat_sessions (id) ON DELETE CASCADE,
    role text NOT NULL CHECK (role IN ('user','assistant','tool')),
    content text NOT NULL DEFAULT '',
    citations jsonb,
    tokens integer,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_chat_messages_session ON chat_messages (session_id, created_at);

-- 智能体运行记录
CREATE TABLE IF NOT EXISTS agent_runs (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id uuid REFERENCES chat_sessions (id) ON DELETE SET NULL,
    thread_id uuid,
    user_id uuid REFERENCES users (id) ON DELETE SET NULL,
    intent text,
    graph_version text,
    node_stats jsonb,
    total_tokens integer NOT NULL DEFAULT 0,
    total_cost_ms integer NOT NULL DEFAULT 0,
    status text NOT NULL DEFAULT 'running' CHECK (status IN ('running','success','failed')),
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_agent_runs_created ON agent_runs (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_agent_runs_session ON agent_runs (session_id);

-- 后台任务：简历解析 / AI 报告 / 向量重建共用
CREATE TABLE IF NOT EXISTS tasks (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    type text NOT NULL,
    payload jsonb NOT NULL DEFAULT '{}',
    status text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','running','success','failed')),
    result jsonb,
    error text,
    attempts integer NOT NULL DEFAULT 0,
    idempotency_key text,
    started_at timestamptz,
    finished_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_tasks_idempotency ON tasks (idempotency_key) WHERE idempotency_key IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_tasks_claim ON tasks (status, created_at) WHERE status IN ('pending','running');

-- ========== 旧表兼容列 ==========

-- users.role：新代码直接读 users.role，避免逐表 JOIN user_roles
ALTER TABLE users ADD COLUMN IF NOT EXISTS role text;
UPDATE users u
SET role = CASE COALESCE((
        SELECT r.role FROM user_roles r WHERE r.user_id = u.id
        ORDER BY r.created_at LIMIT 1
    ), 'student')
    WHEN 'system_admin' THEN 'admin'
    WHEN 'admin' THEN 'admin'
    WHEN 'teacher' THEN 'teacher'
    ELSE 'student'
END
WHERE u.role IS NULL;
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'users_role_check') THEN
        ALTER TABLE users ADD CONSTRAINT users_role_check
            CHECK (role IN ('student','teacher','admin'));
    END IF;
END $$;

-- student_profiles 补升学/求职画像列
ALTER TABLE student_profiles ADD COLUMN IF NOT EXISTS gpa numeric(4,2);
ALTER TABLE student_profiles ADD COLUMN IF NOT EXISTS skill_tags text[] NOT NULL DEFAULT '{}';
ALTER TABLE student_profiles ADD COLUMN IF NOT EXISTS goal_direction text;
ALTER TABLE student_profiles ADD COLUMN IF NOT EXISTS bio text;
ALTER TABLE student_profiles ADD COLUMN IF NOT EXISTS major_lib_id uuid REFERENCES majors (id) ON DELETE SET NULL;
CREATE INDEX IF NOT EXISTS idx_student_profiles_major_lib ON student_profiles (major_lib_id);
CREATE INDEX IF NOT EXISTS idx_student_profiles_grade ON student_profiles (grade, class_name);

-- notifications：放宽旧 type CHECK，允许新业务事件类型（interview.scheduled 等）
ALTER TABLE notifications DROP CONSTRAINT IF EXISTS notifications_type_check;

-- chat_sessions：关联 LangGraph 线程
ALTER TABLE chat_sessions ADD COLUMN IF NOT EXISTS langgraph_thread_id uuid;

-- documents：脱离校区概念（campuses 将在 0011 删除），补语料状态列
ALTER TABLE documents DROP COLUMN IF EXISTS campus_id;
ALTER TABLE documents ADD COLUMN IF NOT EXISTS source_type text NOT NULL DEFAULT 'upload';
ALTER TABLE documents ADD COLUMN IF NOT EXISTS source_id uuid;

-- document_chunks：补向量索引（旧迁移刻意未建，这里补 HNSW）
CREATE INDEX IF NOT EXISTS idx_document_chunks_hnsw
    ON document_chunks USING hnsw (embedding vector_cosine_ops);

-- ========== 触发器统一挂载（幂等） ==========
DO $$
DECLARE t text;
BEGIN
    FOREACH t IN ARRAY ARRAY[
        'institutions','majors','files','admission_records','study_targets','study_plans',
        'plan_checkins','resumes','jobs','interviews','offers','career_outcomes',
        'articles','tasks','users','student_profiles','schools','chat_sessions','documents'
    ]
    LOOP
        EXECUTE format('DROP TRIGGER IF EXISTS trg_%s_updated_at ON %I', t, t);
        EXECUTE format(
            'CREATE TRIGGER trg_%s_updated_at BEFORE UPDATE ON %I
             FOR EACH ROW EXECUTE FUNCTION set_updated_at()', t, t);
    END LOOP;
END $$;
