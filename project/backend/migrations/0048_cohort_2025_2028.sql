-- 学籍年级 / 班级切换为 2025–2028 届
--
-- 背景：学校的招生口径整体平移到 2025–2028（年级 = 入学年「2025级」…
-- 「2028级」，班级 = 专业前缀 + 两位年份 + 两位班号，如「软工2601班」）。
-- 本迁移把标签字典与存量学生档案一起平移到新的口径，避免出现
-- 「字典里只有新年级、学生档案还挂着 2022级」的悬空值。
--
-- 幂等：所有更新都以旧值为条件，重跑不会二次平移；插入用 ON CONFLICT DO NOTHING。

-- ---------- 1. 存量学生档案：年级 +3 年 ----------
UPDATE student_profiles
SET grade = CASE grade
        WHEN '2022级' THEN '2025级'
        WHEN '2023级' THEN '2026级'
        WHEN '2024级' THEN '2027级'
    END
WHERE grade IN ('2022级', '2023级', '2024级');

-- ---------- 2. 存量学生档案：班级年份前缀 +3 年 ----------
UPDATE student_profiles sp
SET class_name = m.new_name
FROM (
    VALUES
        ('软工2201班', '软工2501班'),
        ('软工2301班', '软工2601班'),
        ('软工2302班', '软工2602班'),
        ('计科2201班', '计科2501班'),
        ('计科2401班', '计科2701班'),
        ('网工2201班', '网工2501班'),
        ('网工2301班', '网工2601班'),
        ('物联网2201班', '物联网2501班'),
        ('物联网2401班', '物联网2701班'),
        ('大数据2301班', '大数据2601班'),
        ('大数据2401班', '大数据2701班'),
        ('信管2201班', '信管2501班'),
        ('信管2301班', '信管2601班'),
        ('电商2301班', '电商2601班'),
        ('新媒体2301班', '新媒体2601班'),
        ('新媒体2401班', '新媒体2701班'),
        ('英语2201班', '英语2501班'),
        ('英语2301班', '英语2601班')
) AS m(old_name, new_name)
WHERE sp.class_name = m.old_name;

-- ---------- 3. 标签字典：移除旧年级 / 旧班级 ----------
DELETE FROM tags
WHERE (kind = 'grade' AND slug IN ('2022级', '2023级', '2024级'))
   OR (kind = 'class' AND slug ~ '^(计科|软工|网工|物联网|大数据|信管|电商|新媒体|英语)[0-9]{4}班$');

-- ---------- 4. 年级字典：2025–2028 ----------
INSERT INTO tags (name, slug, kind, color, sort, enabled)
SELECT name, name, 'grade', '#409EFF', sort, true
FROM (
    VALUES
        ('2025级', 10),
        ('2026级', 20),
        ('2027级', 30),
        ('2028级', 40)
) AS g(name, sort)
ON CONFLICT (kind, slug) DO NOTHING;

-- ---------- 5. 班级字典：9 个专业 × 4 届，另加软工 2602 班（存量学生所在班） ----------
INSERT INTO tags (name, slug, kind, color, sort, enabled)
SELECT name, name, 'class', '#67C23A', sort, true
FROM (
    SELECT m.major || y.yy || '01班' AS name, y.ord * 10 + m.ord AS sort
    FROM (
        VALUES
            ('计科', 1), ('软工', 2), ('网工', 3), ('物联网', 4), ('大数据', 5),
            ('信管', 6), ('电商', 7), ('新媒体', 8), ('英语', 9)
    ) AS m(major, ord)
    CROSS JOIN (VALUES ('25', 1), ('26', 2), ('27', 3), ('28', 4)) AS y(yy, ord)
    UNION ALL
    SELECT '软工2602班', 25
) AS c(name, sort)
ON CONFLICT (kind, slug) DO NOTHING;
