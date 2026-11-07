-- 0003_study.sql
-- 升学域：招录数据、目标、规划版本、打卡、测评。共 5 张表。

-- ============================================================
-- 历年招录数据（行数最多的表，注意索引）
-- ============================================================
CREATE TABLE admission_records (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    major_id    BIGINT      NOT NULL REFERENCES majors (id) ON DELETE CASCADE,
    year        SMALLINT    NOT NULL,
    exam_type   TEXT        NOT NULL CHECK (exam_type IN ('高考', '考研', '保研')),
    batch       TEXT,                                   -- 一批 / 二批 / 提前批
    min_score   NUMERIC(6, 2),
    avg_score   NUMERIC(6, 2),
    min_rank    INTEGER,                                -- 最低位次，比分数更稳定
    plan_count  INTEGER,                                -- 计划招生
    apply_count INTEGER,                                -- 报考人数
    admit_count INTEGER,                                -- 录取人数
    remark      TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ux_admission UNIQUE (major_id, year, exam_type)
);
CREATE INDEX ix_admission_major_year ON admission_records (major_id, year DESC);

COMMENT ON COLUMN admission_records.min_rank IS '冲稳保按位次算，不要按分数算，每年分数不可比';
COMMENT ON COLUMN admission_records.apply_count IS '报录比统一用 admit_count / apply_count 在查询时算，不冗余存';

-- ============================================================
-- 升学目标（收藏是目标的一个子状态，不单独建表）
-- ============================================================
CREATE TABLE study_targets (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    student_id  BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    school_id   BIGINT      NOT NULL REFERENCES schools (id) ON DELETE CASCADE,
    major_id    BIGINT      REFERENCES majors (id) ON DELETE SET NULL,
    target_type TEXT        NOT NULL CHECK (target_type IN ('考研', '保研', '留学', '高考')),
    tier        TEXT CHECK (tier IN ('冲', '稳', '保')),
    is_favorite BOOLEAN     NOT NULL DEFAULT FALSE,
    match_score NUMERIC(5, 2),
    deadline    DATE,
    status      TEXT        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'archived')),
    note        TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ux_study_targets UNIQUE NULLS NOT DISTINCT (student_id, school_id, major_id, target_type)
);
CREATE INDEX ix_study_targets_student ON study_targets (student_id, status, tier);
CREATE INDEX ix_study_targets_fav ON study_targets (student_id) WHERE is_favorite;

COMMENT ON COLUMN study_targets.match_score IS '由推荐接口写入并缓存，避免每次列表都重算向量';

-- ============================================================
-- 升学规划（版本管理用自引用 + 部分唯一索引）
-- ============================================================
CREATE TABLE study_plans (
    id           BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    student_id   BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    target_id    BIGINT      REFERENCES study_targets (id) ON DELETE SET NULL,
    title        TEXT        NOT NULL,
    version      INTEGER     NOT NULL DEFAULT 1,
    parent_id    BIGINT      REFERENCES study_plans (id) ON DELETE SET NULL,
    is_current   BOOLEAN     NOT NULL DEFAULT TRUE,
    generated_by TEXT        NOT NULL DEFAULT 'ai' CHECK (generated_by IN ('ai', 'manual')),
    trace_id     TEXT,                                  -- 关联 agent_runs，可回看生成过程
    content      JSONB       NOT NULL DEFAULT '{}',     -- { phases: [{ name, start, end, tasks: [] }] }
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_study_plans_student ON study_plans (student_id, created_at DESC);
CREATE UNIQUE INDEX ux_study_plans_current ON study_plans (student_id, title) WHERE is_current;

COMMENT ON INDEX ux_study_plans_current IS '同一份规划只允许一个当前版本，回滚时先置 false 再置新版本 true，必须在同一事务内';

-- ============================================================
-- 备考打卡（打卡 + 学习时长 + 模考共用一张表）
-- ============================================================
CREATE TABLE plan_checkins (
    id               BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    plan_id          BIGINT      NOT NULL REFERENCES study_plans (id) ON DELETE CASCADE,
    student_id       BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    checkin_date     DATE        NOT NULL,
    duration_minutes INTEGER     NOT NULL DEFAULT 0 CHECK (duration_minutes BETWEEN 0 AND 1440),
    task_key         TEXT        NOT NULL DEFAULT 'default',  -- content.phases[].tasks[].key
    content          TEXT,
    mood             SMALLINT CHECK (mood BETWEEN 1 AND 5),
    is_mock_exam     BOOLEAN     NOT NULL DEFAULT FALSE,
    mock_score       NUMERIC(6, 2),
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT ux_checkin UNIQUE (plan_id, checkin_date, task_key)
);
CREATE INDEX ix_checkin_student_date ON plan_checkins (student_id, checkin_date DESC);
CREATE INDEX ix_checkin_mock ON plan_checkins (student_id, checkin_date DESC) WHERE is_mock_exam;

COMMENT ON COLUMN plan_checkins.task_key IS '对应 content JSONB 里的任务标识，保证同一任务一天只能打一次卡';

-- ============================================================
-- 霍兰德测评
-- ============================================================
CREATE TABLE holland_results (
    id                  BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    student_id          BIGINT      NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    scores              JSONB       NOT NULL,           -- { "R": 12, "I": 30, "A": 8, ... }
    top_code            TEXT        NOT NULL,           -- 三位码，如 "IRC"
    recommend_industries TEXT[]     NOT NULL DEFAULT '{}',
    answers             JSONB,                          -- 原始作答，便于复算与申诉
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ix_holland_student ON holland_results (student_id, created_at DESC);

COMMENT ON TABLE holland_results IS '保留多次测评历史，学生档案里只展示最新一条';
