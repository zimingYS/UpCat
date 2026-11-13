-- 0040: 补全院校专业数据 —— 学位类型、专业方向简介、录取人数、海外升学类型与备注。
-- 背景：seed 只写了 name/category/keywords 与 kaoyan 位次，degree_type / intro /
-- admitted_count / note 长期为空，海外院校的记录也被写成 kaoyan，导致管理端
-- 「没填写好」、学生端详情看不到管理端口径的复试线。

-- ---- 1. 学位类型：海外=海外硕士；职业本科=职业本科；其余按专业名映射 ----
UPDATE majors m
SET degree_type = '海外硕士', updated_at = now()
FROM institutions i
WHERE i.id = m.institution_id AND i.level = 'overseas'
  AND m.degree_type IS DISTINCT FROM '海外硕士';

UPDATE majors m
SET degree_type = '职业本科', updated_at = now()
FROM institutions i
WHERE i.id = m.institution_id AND i.level = 'vocational'
  AND m.degree_type IS DISTINCT FROM '职业本科';

UPDATE majors
SET degree_type = v.degree_type, updated_at = now()
FROM (
    VALUES
        ('计算机科学与技术', '学硕'),
        ('软件工程',         '学硕'),
        ('网络工程',         '学硕'),
        ('网络空间安全',     '学硕'),
        ('微电子科学与工程', '学硕'),
        ('控制科学与工程',   '学硕'),
        ('遥感科学与技术',   '学硕'),
        ('信息工程',         '学硕'),
        ('信息系统',         '学硕'),
        ('统计学',           '学硕'),
        ('人工智能',         '专硕'),
        ('电子信息工程',     '专硕'),
        ('数据科学',         '专硕')
) AS v(name, degree_type)
WHERE majors.name = v.name
  AND majors.degree_type IS DISTINCT FROM v.degree_type;

-- ---- 2. 专业方向简介（同名专业共用一份口径）----
UPDATE majors
SET intro = v.intro, updated_at = now()
FROM (
    VALUES
        ('计算机科学与技术', '面向计算机系统与算法理论，覆盖操作系统、编译原理、分布式系统等核心课程，就业面广、深造基础扎实。'),
        ('软件工程',         '聚焦软件开发全生命周期，强调工程化实践与团队协作，毕业生以进入互联网企业研发岗为主。'),
        ('软件工程技术',     '面向软件开发与测试岗位，强化企业真实项目实训，产教融合、就业对口率高。'),
        ('人工智能',         '以机器学习、深度学习与计算机视觉为核心，产学研结合紧密，适合继续读研或投身 AI 行业。'),
        ('人工智能技术应用', '面向 AI 应用落地岗位，重点训练模型部署、数据处理与行业解决方案能力。'),
        ('计算机科学',       '全英文授课，覆盖算法、系统与机器学习方向，可衔接海外博士深造或回国进入科技企业。'),
        ('数据科学',         '以统计学习与数据工程为核心，培养从数据到决策的完整能力，互联网与金融行业需求旺盛。'),
        ('数据科学与分析',   '结合统计建模、机器学习与大数据平台，面向商业分析与智能决策岗位。'),
        ('电子信息工程',     '覆盖信号处理、嵌入式与通信系统，软硬结合，硬件与芯片方向就业稳定。'),
        ('电子信息工程技术', '面向电子设备制造与智能硬件产业，注重实操训练与企业实习。'),
        ('信息工程',         '融合信息处理与网络技术的宽口径专业，通信与互联网行业均可就业。'),
        ('信息系统',         '聚焦企业级系统分析与信息管理，商科与技术交叉，咨询与数字化岗位对口。'),
        ('微电子科学与工程', '芯片设计、半导体器件与工艺方向，集成电路人才缺口大，深造价值高。'),
        ('情报理工学',       '东京大学信息理工学系，覆盖计算机科学、数理信息学与智能系统，研究导向。'),
        ('护理',             '面向临床护理与健康管理，实操课程占比高，医疗健康行业就业稳定。'),
        ('控制科学与工程',   '自动控制、机器人与智能系统方向，自动化与智能制造行业对口。'),
        ('机械设计制造及自动化', '机械设计与智能制造融合，注重产教融合实训，装备制造企业需求稳定。'),
        ('电子工程',         '电路与系统、通信与信号处理方向，全英文授课，衔接半导体与通信行业。'),
        ('电子情报学',       '东京大学电子信息学系，覆盖电子系统与信息通信，研究氛围浓厚。'),
        ('统计学',           '数理统计与数据分析并重，金融量化与互联网数据分析岗位需求大。'),
        ('网络工程',         '网络架构、运维与安全方向，面向互联网与运营商网络岗位。'),
        ('网络空间安全',     '密码学、系统安全与攻防技术，网安人才缺口大，政策红利明显。'),
        ('计算机网络技术',   '面向网络运维与系统集成岗位，注重组网实训与厂商认证。'),
        ('遥感科学与技术',   '遥感影像处理与地理信息系统方向，测绘、国土与遥感企业对口。')
) AS v(name, intro)
WHERE majors.name = v.name
  AND (majors.intro IS NULL OR btrim(majors.intro) = '');

-- ---- 3. 分数线记录：录取人数 = 招生计划（演示口径）----
UPDATE admission_records
SET admitted_count = plan_count
WHERE admitted_count IS NULL AND plan_count IS NOT NULL;

-- ---- 4. 海外院校记录：kaoyan → liuxue，补备注 ----
UPDATE admission_records a
SET exam_type = 'liuxue',
    note = '申请制：GPA 3.5+ 优先，雅思 6.5 / 托福 90 或同等成绩',
    updated_at = now()
FROM majors m
JOIN institutions i ON i.id = m.institution_id
WHERE a.major_id = m.id AND i.level = 'overseas'
  AND a.exam_type IS DISTINCT FROM 'liuxue';
