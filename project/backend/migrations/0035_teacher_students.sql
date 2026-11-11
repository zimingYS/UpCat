-- 师生绑定：一名学生归属一名指导老师；一名老师可带多名学生。
-- 教师端「我的学生」按 users.advisor_id 过滤，管理端可在学生详情里分配/改派。
ALTER TABLE users ADD COLUMN IF NOT EXISTS advisor_id uuid REFERENCES users (id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_users_advisor ON users (advisor_id);

-- 存量学生按创建顺序轮转分配给教师账号（无教师账号时跳过，避免除零）。
WITH teachers AS (
    SELECT id, (ROW_NUMBER() OVER (ORDER BY created_at, id) - 1) AS idx
    FROM users
    WHERE role = 'teacher'
),
teacher_count AS (
    SELECT COUNT(*) AS n FROM teachers
),
students AS (
    SELECT id, (ROW_NUMBER() OVER (ORDER BY created_at, id) - 1) AS idx
    FROM users
    WHERE role = 'student' AND advisor_id IS NULL
)
UPDATE users u
SET advisor_id = teachers.id,
    updated_at = now()
FROM students
JOIN teacher_count ON teacher_count.n > 0
JOIN teachers ON teachers.idx = students.idx % teacher_count.n
WHERE u.id = students.id;
