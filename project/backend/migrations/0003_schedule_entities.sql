-- 0003_schedule_entities.sql
-- 课表业务第一批：学期、节次时间配置、课程安排三张表。
-- 说明：本迁移仅建立结构，不写入任何种子数据（对齐 database.md §9）。
--      课程归属用户（student_id），不归属班级；节次时间必须来自配置表（D06，禁止代码写死）。
--      建表顺序：semesters → section_times → course_schedules（后表外键引用前表）。

CREATE TABLE IF NOT EXISTS semesters (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id uuid NOT NULL REFERENCES schools (id) ON DELETE CASCADE,
    name text NOT NULL,
    start_date date NOT NULL,
    end_date date NOT NULL,
    -- 教学周配置：本轮仅识别可选 total_weeks 覆盖，其余字段保留供后续扩展（如节次日程）。
    teaching_week_config jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT semesters_range_check CHECK (end_date >= start_date)
);

CREATE INDEX IF NOT EXISTS idx_semesters_school_id ON semesters (school_id);

CREATE TABLE IF NOT EXISTS section_times (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    -- 节次配置按学期归属（待确认项 S1 的默认；若改为按学校/校区需同步唯一约束与查询）。
    semester_id uuid NOT NULL REFERENCES semesters (id) ON DELETE CASCADE,
    section_no integer NOT NULL CHECK (section_no >= 1),
    start_time time NOT NULL,
    end_time time NOT NULL CHECK (end_time > start_time),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT section_times_semester_section_key UNIQUE (semester_id, section_no)
);

CREATE INDEX IF NOT EXISTS idx_section_times_semester_id ON section_times (semester_id);

CREATE TABLE IF NOT EXISTS course_schedules (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    -- 数据隔离：课程归属到用户（学生），不归属班级。
    student_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    semester_id uuid NOT NULL REFERENCES semesters (id) ON DELETE CASCADE,
    course_name text NOT NULL,
    course_code text,
    teacher text,
    -- ISO 星期：1=周一 … 7=周日。
    weekday smallint NOT NULL CHECK (weekday BETWEEN 1 AND 7),
    start_section integer NOT NULL CHECK (start_section >= 1),
    end_section integer NOT NULL CHECK (end_section >= start_section),
    start_week integer NOT NULL CHECK (start_week >= 1),
    end_week integer NOT NULL CHECK (end_week >= start_week),
    -- 单双周：every 每周、odd 单周、even 双周。
    week_type text NOT NULL CHECK (week_type IN ('every', 'odd', 'even')),
    classroom text,
    note text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

-- 支撑"今日/某周课表"查询路径：先按 (学生, 学期) 收敛，再按 weekday 过滤。
CREATE INDEX IF NOT EXISTS idx_course_schedules_student_semester_weekday
    ON course_schedules (student_id, semester_id, weekday);