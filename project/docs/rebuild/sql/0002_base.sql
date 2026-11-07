-- 0002_base.sql
-- 基础域：院校专业 + 账号身份。共 6 张表。
-- 建表顺序即依赖顺序：schools -> majors -> users -> student_profiles -> teacher_profiles

-- ============================================================
-- 院校
-- ============================================================
CREATE TABLE schools (
    id           BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name         TEXT        NOT NULL,
    name_en      TEXT,
    country      TEXT        NOT NULL DEFAULT 'CN',
    province     TEXT,
    city         TEXT,
    level        TEXT CHECK (level IN ('985', '211', '双一流', '普通本科', '专科', '海外')),
    school_type  TEXT,                                  -- 综合 / 理工 / 师范 / 财经 ...
    website      TEXT,
    logo_url     TEXT,
    intro        TEXT,
    is_overseas  BOOLEAN     NOT NULL DEFAULT FALSE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX ux_schools_name ON schools (name);
CREATE INDEX ix_schools_region ON schools (province, city);
CREATE INDEX ix_schools_name_trgm ON schools USING GIN (name gin_trgm_ops);

COMMENT ON TABLE schools IS '院校主表，国内外统一存放，用 is_overseas 区分，避免两套表';

-- ============================================================
-- 专业（挂在院校下）
-- ============================================================
CREATE TABLE majors (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    school_id      BIGINT      NOT NULL REFERENCES schools (id) ON DELETE CASCADE,
    code           TEXT,                                -- 教育部专业代码
    name           TEXT        NOT NULL,
    discipline     TEXT,                                -- 学科门类：工学 / 理学 / 管理学
    degree         TEXT,                                -- 学术型硕士 / 专业型硕士 / 本科
    duration_years NUMERIC(3, 1),
    tuition        NUMERIC(10, 2),
    keywords       TEXT[]      NOT NULL DEFAULT '{}',
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ux_majors_school_name UNIQUE (school_id, name)
);
CREATE INDEX ix_majors_discipline ON majors (discipline);
CREATE INDEX ix_majors_keywords ON majors USING GIN (keywords);

COMMENT ON COLUMN majors.keywords IS '用于匹配与搜索，GIN 索引支持 @> 与 && 查询';

-- ============================================================
-- 账号
-- ============================================================
CREATE TABLE users (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username      TEXT        NOT NULL,
    password_hash TEXT        NOT NULL,                 -- Argon2id 完整 PHC 字符串
    real_name     TEXT        NOT NULL,
    role          TEXT        NOT NULL CHECK (role IN ('student', 'teacher', 'admin')),
    email         TEXT,
    phone         TEXT,
    avatar_url    TEXT,
    department    TEXT,                                 -- 教师所属院系 / 学生学院
    status        TEXT        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'disabled')),
    last_login_at TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX ux_users_username ON users (username);
CREATE INDEX ix_users_role_status ON users (role, status);

COMMENT ON COLUMN users.role IS '单角色模型。若后续出现一人多角色，再加 user_roles 关联表，不要改这一列';

-- ============================================================
-- 会话（不透明令牌）
-- ============================================================
CREATE TABLE auth_sessions (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id    BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash TEXT        NOT NULL,                    -- 只存 SHA-256，明文令牌仅下发一次
    user_agent TEXT,
    ip         INET,
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,                             -- 主动登出 / 强制下线
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX ux_auth_sessions_token ON auth_sessions (token_hash);
CREATE INDEX ix_auth_sessions_user ON auth_sessions (user_id, expires_at DESC);

COMMENT ON TABLE auth_sessions IS '服务端会话表。校验链路：取令牌 -> SHA-256 -> 查本表 -> 判过期与撤销 -> 取 users.role';

-- ============================================================
-- 学生档案
-- ============================================================
CREATE TABLE student_profiles (
    user_id          BIGINT PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    school_id        BIGINT REFERENCES schools (id) ON DELETE SET NULL,
    major_id         BIGINT REFERENCES majors (id) ON DELETE SET NULL,
    major_name       TEXT,                              -- 冗余：本校专业不一定在 majors 里
    grade            SMALLINT,                          -- 入学年份，如 2023
    class_name       TEXT,
    gpa              NUMERIC(3, 2) CHECK (gpa >= 0 AND gpa <= 5),
    gpa_scale        NUMERIC(3, 1) NOT NULL DEFAULT 4.0,
    skills           TEXT[]      NOT NULL DEFAULT '{}',
    target_direction TEXT,                              -- 升学 / 就业 / 考公 / 未定
    target_industries TEXT[]     NOT NULL DEFAULT '{}',
    target_cities    TEXT[]      NOT NULL DEFAULT '{}',
    graduation_year  SMALLINT,
    bio              TEXT,
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_student_profiles_grade ON student_profiles (grade, major_name);
CREATE INDEX ix_student_profiles_skills ON student_profiles USING GIN (skills);

COMMENT ON COLUMN student_profiles.gpa_scale IS 'GPA 满分制，避免 4.0/5.0 混算导致推荐失真';

-- ============================================================
-- 教师档案
-- ============================================================
CREATE TABLE teacher_profiles (
    user_id     BIGINT PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    school_id   BIGINT REFERENCES schools (id) ON DELETE SET NULL,
    title       TEXT,                                   -- 辅导员 / 就业指导师 / 教授
    office      TEXT,
    can_review  BOOLEAN     NOT NULL DEFAULT TRUE,      -- 是否具备简历审核权限
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

COMMENT ON COLUMN teacher_profiles.can_review IS '权限下沉到数据，避免在 Rust 里硬编码角色判断';

-- ============================================================
-- 文件（简历上传、知识库语料、Offer 附件共用）
-- ============================================================
CREATE TABLE files (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    uploader_id   BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    original_name TEXT        NOT NULL,
    storage_path  TEXT        NOT NULL,                 -- 相对路径，物理名不等于原名
    mime_type     TEXT        NOT NULL,
    size_bytes    BIGINT      NOT NULL CHECK (size_bytes > 0),
    sha256        TEXT        NOT NULL,                 -- 内容寻址，天然去重
    purpose       TEXT        NOT NULL CHECK (purpose IN ('resume', 'knowledge', 'offer', 'avatar')),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX ux_files_sha256_purpose ON files (sha256, purpose);
CREATE INDEX ix_files_uploader ON files (uploader_id, created_at DESC);

COMMENT ON TABLE files IS '同一份文件重复上传时复用已有记录，只新建业务关联，不再落一遍磁盘';
