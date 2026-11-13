-- 学生班级重整 + 班主任制绑定
--
-- 目标：让「学生—老师—管理员」三方对归属关系有同一套认知：
--   1. 班级命名统一为 `<专业简称><年级后两位><两位班号>班`，按 (年级, 专业) 每 2 人编一个班；
--   2. 同一专业的学生归同一位指导老师（班主任制），教师端「我的学生」= 我带的班；
--   3. 学生端个人档案直接显示指导老师，管理端可按班级批量改派。
--
-- 说明：仅规范班级命名与指导老师归属，不改动学号、专业、学院等既有档案事实。

-- 1) 统一班级名（专业简称映射 + 每 2 人一班）
WITH renamed AS (
    SELECT
        sp.user_id,
        CASE sp.major
            WHEN '软件工程' THEN '软工'
            WHEN '计算机科学与技术' THEN '计科'
            WHEN '数据科学与大数据技术' THEN '大数据'
            WHEN '网络工程' THEN '网工'
            WHEN '物联网工程' THEN '物联网'
            WHEN '信息管理与信息系统' THEN '信管'
            WHEN '电子商务' THEN '电商'
            WHEN '英语' THEN '英语'
            WHEN '网络与新媒体' THEN '新媒体'
            ELSE COALESCE(split_part(sp.major, ' ', 1), '综合')
        END AS short_name,
        right(regexp_replace(COALESCE(sp.grade, ''), '[^0-9]', '', 'g'), 2) AS yy,
        row_number() OVER (
            PARTITION BY sp.grade, sp.major
            ORDER BY sp.student_no, sp.user_id
        ) AS seq
    FROM student_profiles sp
    WHERE sp.major IS NOT NULL AND btrim(sp.major) <> ''
      AND sp.grade IS NOT NULL AND btrim(sp.grade) <> ''
)
UPDATE student_profiles sp
SET class_name = r.short_name || r.yy || lpad((((r.seq - 1) / 2) + 1)::text, 2, '0') || '班',
    updated_at = now()
FROM renamed r
WHERE sp.user_id = r.user_id
  AND sp.class_name IS DISTINCT FROM (
      r.short_name || r.yy || lpad((((r.seq - 1) / 2) + 1)::text, 2, '0') || '班'
  );

-- 2) 班主任制：按专业把学生整体绑到一位老师（同一专业的学生归属一致）
WITH mapping AS (
    SELECT * FROM (VALUES
        ('软件工程', 'chenxiaomei'),
        ('计算机科学与技术', 'chenxiaomei'),
        ('数据科学与大数据技术', 'teacher'),
        ('网络工程', 'teacher'),
        ('物联网工程', 'teacher'),
        ('信息管理与信息系统', 'wangzhiyuan'),
        ('电子商务', 'wangzhiyuan'),
        ('英语', 'zhaojianguo'),
        ('网络与新媒体', 'zhaojianguo')
    ) AS m(major, teacher_username)
)
UPDATE users u
SET advisor_id = t.id,
    updated_at = now()
FROM student_profiles sp
JOIN mapping m ON m.major = sp.major
JOIN users t ON t.username = m.teacher_username AND t.role = 'teacher'
WHERE sp.user_id = u.id
  AND u.role = 'student'
  AND u.advisor_id IS DISTINCT FROM t.id;

-- 3) 班级也进标签字典（与档案写入逻辑保持同一份口径，班级重排后同步刷新）
INSERT INTO tags (name, slug, kind, color, sort, enabled)
SELECT DISTINCT btrim(sp.class_name), btrim(sp.class_name), 'class', '#67C23A', 100, true
FROM student_profiles sp
WHERE sp.class_name IS NOT NULL AND btrim(sp.class_name) <> ''
ON CONFLICT (kind, slug) DO NOTHING;
