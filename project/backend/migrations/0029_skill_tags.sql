-- 0029_skill_tags.sql
-- 学籍档案抽屉（学生个人中心「查看 / 修改档案」）：
-- 1. 技能标签下拉框的字典入 tags 表（kind='skill'），管理员可在「标签管理」统一维护；
-- 2. 学生选择的技能以 slug 存入 student_profiles.skill_tags（text[]，0010 已建列）；
-- 3. 目标方向存 student_profiles.goal_direction（0010 已建列），取值对齐抽屉按钮组。
--
-- 说明：student_profiles.class_name / gpa / goal_direction / skill_tags 列均已存在
--（0001 建表 + 0010 扩列），本迁移只扩标签字典与约束。

-- kind 检查约束加入 'skill'
ALTER TABLE tags DROP CONSTRAINT IF EXISTS tags_kind_check;
ALTER TABLE tags ADD CONSTRAINT tags_kind_check CHECK (
    kind IN ('institution_tag', 'level', 'article_category', 'job_category', 'skill')
);

-- 技能标签字典（slug 为存储值；name 为下拉展示名）
INSERT INTO tags (name, slug, color, sort, kind, remark) VALUES
    ('Java',          'java',            '#E6A23C', 10,  'skill', '编程语言'),
    ('Python',        'python',          '#E6A23C', 20,  'skill', '编程语言'),
    ('C/C++',         'cpp',             '#E6A23C', 30,  'skill', '编程语言'),
    ('Go',            'go',              '#E6A23C', 40,  'skill', '编程语言'),
    ('JavaScript',    'javascript',      '#E6A23C', 50,  'skill', '编程语言'),
    ('TypeScript',    'typescript',      '#E6A23C', 60,  'skill', '编程语言'),
    ('SQL',           'sql',             '#E6A23C', 70,  'skill', '数据库语言'),
    ('Spring Boot',   'spring-boot',     '#409EFF', 110, 'skill', '后端框架'),
    ('Spring Cloud',  'spring-cloud',    '#409EFF', 120, 'skill', '微服务框架'),
    ('MyBatis',       'mybatis',         '#409EFF', 130, 'skill', 'ORM 框架'),
    ('Vue',           'vue',             '#409EFF', 140, 'skill', '前端框架'),
    ('React',         'react',           '#409EFF', 150, 'skill', '前端框架'),
    ('Node.js',       'nodejs',          '#409EFF', 160, 'skill', '前端/服务端运行时'),
    ('HTML/CSS',      'html-css',        '#409EFF', 170, 'skill', '前端基础'),
    ('MySQL',         'mysql',           '#67C23A', 210, 'skill', '关系数据库'),
    ('PostgreSQL',    'postgresql',      '#67C23A', 220, 'skill', '关系数据库'),
    ('Redis',         'redis',           '#67C23A', 230, 'skill', '缓存'),
    ('RabbitMQ',      'rabbitmq',        '#67C23A', 240, 'skill', '消息队列'),
    ('Kafka',         'kafka',           '#67C23A', 250, 'skill', '消息队列'),
    ('Elasticsearch', 'elasticsearch',   '#67C23A', 260, 'skill', '搜索引擎'),
    ('pgvector',      'pgvector',        '#67C23A', 270, 'skill', '向量检索'),
    ('Docker',        'docker',          '#909399', 310, 'skill', '容器与部署'),
    ('Kubernetes',    'kubernetes',      '#909399', 320, 'skill', '容器编排'),
    ('Git',           'git',             '#909399', 330, 'skill', '版本控制'),
    ('Linux',         'linux',           '#909399', 340, 'skill', '操作系统'),
    ('JUnit',         'junit',           '#909399', 350, 'skill', '单元测试'),
    ('数据结构',      'data-structure',  '#F56C6C', 410, 'skill', '计算机基础'),
    ('计算机网络',    'computer-network','#F56C6C', 420, 'skill', '计算机基础'),
    ('操作系统',      'operation-system','#F56C6C', 430, 'skill', '计算机基础'),
    ('机器学习',      'machine-learning','#F56C6C', 440, 'skill', 'AI / 数据'),
    ('数据分析',      'data-analysis',   '#F56C6C', 450, 'skill', 'AI / 数据'),
    ('Office',        'office',          '#909399', 460, 'skill', '办公技能')
ON CONFLICT (kind, slug) DO UPDATE SET
    name = EXCLUDED.name,
    color = EXCLUDED.color,
    sort = EXCLUDED.sort,
    remark = EXCLUDED.remark,
    updated_at = now();
