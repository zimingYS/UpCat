-- 学籍档案字段入库为标签字典：年级 / 班级 / 专业
--
-- 背景：学生的年级、班级、专业原先只存在于 student_profiles 的自由文本列，
-- 教师与管理员生成 AI 分析报告时需要手工输入范围值（如「2023级」「软工2303班」），
-- 容易拼错、口径不一致。把它们纳入 tags 字典后：
--   1. 个人档案抽屉改为从字典里选，避免各写各的；
--   2. 报告范围选择器直接复用同一份字典 + 学生数；
--   3. 管理端「标签管理」可以统一改名、排序、停用。

ALTER TABLE tags DROP CONSTRAINT IF EXISTS tags_kind_check;
ALTER TABLE tags
    ADD CONSTRAINT tags_kind_check CHECK (
        kind = ANY (
            ARRAY[
                'institution_tag'::text,
                'level'::text,
                'article_category'::text,
                'job_category'::text,
                'skill'::text,
                'grade'::text,
                'class'::text,
                'major'::text
            ]
        )
    );

-- 存量回填：把已有学生档案里的年级 / 班级 / 专业写成标签（slug 与名称一致，便于直接比对）
INSERT INTO tags (name, slug, kind, color, sort, enabled)
SELECT DISTINCT btrim(p.grade), btrim(p.grade), 'grade', '#409EFF', 100, true
FROM student_profiles p
WHERE p.grade IS NOT NULL AND btrim(p.grade) <> ''
ON CONFLICT (kind, slug) DO NOTHING;

INSERT INTO tags (name, slug, kind, color, sort, enabled)
SELECT DISTINCT btrim(p.class_name), btrim(p.class_name), 'class', '#67C23A', 100, true
FROM student_profiles p
WHERE p.class_name IS NOT NULL AND btrim(p.class_name) <> ''
ON CONFLICT (kind, slug) DO NOTHING;

INSERT INTO tags (name, slug, kind, color, sort, enabled)
SELECT DISTINCT btrim(p.major), btrim(p.major), 'major', '#E6A23C', 100, true
FROM student_profiles p
WHERE p.major IS NOT NULL AND btrim(p.major) <> ''
ON CONFLICT (kind, slug) DO NOTHING;
