-- 0016_jobs_tags.sql
-- 招聘闭环：让「标签管理 → 招聘信息 → 学生职位广场」共用同一套标签字典。
--
-- 设计说明：
-- 1. tags.kind 增加 job_category：职位分类由管理员在标签管理页维护，
--    学生端职位广场的筛选 tab 直接读这份字典，不再前端硬编码；
-- 2. job_tags 承载职位与标签多对多（一条职位可同时是「后端开发」+「日常实习」）；
-- 3. jobs.category 冗余列删除，分类一律走 job_tags，避免两处真值；
-- 4. jobs.teacher_id 改名 publisher_id：发布人可以是管理员或教师，语义不再限定教师。

-- ========== 1. 标签分类扩展 ==========
ALTER TABLE tags DROP CONSTRAINT IF EXISTS tags_kind_check;
ALTER TABLE tags ADD CONSTRAINT tags_kind_check CHECK (
    kind IN ('institution_tag', 'level', 'article_category', 'job_category')
);

-- 职位分类标签字典（slug 与前端筛选传参一致）
INSERT INTO tags (name, slug, color, sort, kind, remark) VALUES
    ('后端开发', 'backend',  '#409EFF', 10, 'job_category', '服务端、分布式与中间件'),
    ('前端开发', 'frontend', '#67C23A', 20, 'job_category', 'Web、小程序与跨端界面'),
    ('算法与AI', 'algo',     '#F56C6C', 30, 'job_category', '机器学习、NLP 与大模型'),
    ('数据分析', 'data',     '#E6A23C', 40, 'job_category', '数据分析、BI 与数据科学'),
    ('测试开发', 'test',     '#909399', 50, 'job_category', '质量保障与自动化测试'),
    ('运维开发', 'devops',   '#13C2C2', 60, 'job_category', '基础设施、SRE 与平台工程'),
    ('产品运营', 'pm',       '#8E44AD', 70, 'job_category', '产品设计与用户运营')
ON CONFLICT (kind, slug) DO UPDATE SET
    name = EXCLUDED.name,
    color = EXCLUDED.color,
    sort = EXCLUDED.sort,
    remark = EXCLUDED.remark,
    updated_at = now();

-- ========== 2. jobs 结构调整（幂等） ==========
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'jobs' AND column_name = 'teacher_id'
    ) THEN
        ALTER TABLE jobs RENAME COLUMN teacher_id TO publisher_id;
    END IF;
END $$;

ALTER INDEX IF EXISTS idx_jobs_teacher RENAME TO idx_jobs_publisher;

-- 分类只保留在 job_tags 一处真值
ALTER TABLE jobs DROP COLUMN IF EXISTS category;

DROP TRIGGER IF EXISTS trg_jobs_updated_at ON jobs;
CREATE TRIGGER trg_jobs_updated_at BEFORE UPDATE ON jobs
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ========== 3. 职位-标签关联 ==========
CREATE TABLE IF NOT EXISTS job_tags (
    job_id uuid NOT NULL REFERENCES jobs (id) ON DELETE CASCADE,
    tag_id uuid NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (job_id, tag_id)
);

CREATE INDEX IF NOT EXISTS idx_job_tags_tag ON job_tags (tag_id);

-- ========== 4. 演示职位（仅当 jobs 为空、且存在 admin 账号时写入） ==========
INSERT INTO jobs (
    publisher_id, title, company, employment_type, location,
    salary_min, salary_max, degree_required, skills, description,
    status, published_at, deadline
)
SELECT
    u.id, v.title, v.company, v.employment_type, v.location,
    v.salary_min, v.salary_max, v.degree_required, v.skills, v.description,
    'published', now() - (v.age_days || ' days')::interval, (now() + interval '30 days')::date
FROM users u
CROSS JOIN (VALUES
    ('测试开发工程师', '网易', '日常实习', '武汉', 3, 8, '本科',
     ARRAY['Python', 'Java', 'Linux', 'MySQL', 'Git'],
     '负责需求风险分析、自动化回归用例设计与维护测试数据，参与导师评审与版本质量把关。', 1),
    ('Java后端开发工程师', '字节跳动', '校招', '北京', 20, 40, '本科',
     ARRAY['Java', 'Spring', 'MySQL', 'Redis', 'Kafka'],
     '负责核心业务服务的设计与开发，支撑高并发场景下的稳定性与性能优化。', 2),
    ('算法研究工程师', '腾讯', '校招', '深圳', 25, 50, '硕士',
     ARRAY['Python', 'PyTorch', 'NLP', 'LLM', 'CUDA'],
     '探索大模型前沿算法，落地检索增强与推理优化，参与论文与专利产出。', 3),
    ('数据分析师', '美团', '日常实习', '上海', 15, 25, '本科',
     ARRAY['SQL', 'Python', 'Pandas', 'Tableau'],
     '基于海量交易数据建模分析，输出业务增长策略并推动落地验证。', 4),
    ('前端开发工程师', '蚂蚁集团', '校招', '杭州', 18, 35, '本科',
     ARRAY['Vue', 'React', 'TypeScript', 'Webpack'],
     '构建企业级中后台前端架构，沉淀通用组件库与工程化工具链。', 5),
    ('大模型应用工程师', '百度', '校招', '北京', 22, 45, '本科',
     ARRAY['Python', 'LangChain', 'RAG', 'FastAPI', 'pgvector'],
     '设计 RAG 与 Agent 编排方案，对接业务知识库并优化召回与生成质量。', 6),
    ('运维开发工程师', '小米', '校招', '武汉', 12, 22, '本科',
     ARRAY['Linux', 'Docker', 'K8s', 'Python', 'Ansible'],
     '维护生产集群稳定性，建设自动化运维平台与可观测体系。', 7),
    ('产品经理', '京东', '日常实习', '北京', 15, 30, '本科',
     ARRAY['需求分析', 'Axure', '数据驱动'],
     '负责电商履约链路产品规划，协同研发推进迭代并跟踪指标。', 8)
) AS v(title, company, employment_type, location, salary_min, salary_max, degree_required, skills, description, age_days)
WHERE u.username = 'admin'
  AND NOT EXISTS (SELECT 1 FROM jobs);

-- 职位 → 分类标签绑定（按标题匹配，slug 对应上面的标签字典）
INSERT INTO job_tags (job_id, tag_id)
SELECT j.id, t.id
FROM jobs j
JOIN (VALUES
    ('测试开发工程师', 'test'),
    ('Java后端开发工程师', 'backend'),
    ('算法研究工程师', 'algo'),
    ('数据分析师', 'data'),
    ('前端开发工程师', 'frontend'),
    ('大模型应用工程师', 'algo'),
    ('运维开发工程师', 'devops'),
    ('产品经理', 'pm')
) AS m(title, slug) ON m.title = j.title
JOIN tags t ON t.kind = 'job_category' AND t.slug = m.slug
ON CONFLICT (job_id, tag_id) DO NOTHING;
