-- 0018_content_reports.sql
-- 内容与管理域补全：文章分类关联、AI 分析报告表、文章署名。
--
-- 设计说明：
-- 1. `articles` 已有表结构与状态机（draft/published/offline），本迁移只补两处缺口：
--    - `author_name`：文章署名（编辑笔名），与 `author_id`（真实账号，审计用）分离；
--    - `article_tags`：文章与标签多对多，分类一律走 `tags(kind='article_category')`，
--      与 jobs/`job_tags` 保持同一套标签体系，不再在 articles 上冗余分类列。
-- 2. `reports` 为 AI 分析报告（对应 docs/rebuild/06 §6.6）：内容由聚合统计 + 模型生成，
--    本表只存结果与生成时的指标快照，不存任何学生个人信息原文。
-- 3. 全部语句幂等，可重复执行。

-- ========== 1. 文章署名 ==========
ALTER TABLE articles ADD COLUMN IF NOT EXISTS author_name text NOT NULL DEFAULT '';

-- ========== 2. 文章-标签关联 ==========
CREATE TABLE IF NOT EXISTS article_tags (
    article_id uuid NOT NULL REFERENCES articles (id) ON DELETE CASCADE,
    tag_id uuid NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (article_id, tag_id)
);

CREATE INDEX IF NOT EXISTS idx_article_tags_tag ON article_tags (tag_id);

-- 列表页按分类过滤的高频查询
CREATE INDEX IF NOT EXISTS idx_articles_status_created ON articles (status, created_at DESC);

-- ========== 3. AI 分析报告 ==========
CREATE TABLE IF NOT EXISTS reports (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    title text NOT NULL,
    -- 报告类型：就业质量 / 能力画像 / 市场需求
    kind text NOT NULL DEFAULT 'employment',
    -- 统计范围：全平台 / 年级 / 班级 / 专业
    scope text NOT NULL DEFAULT 'platform',
    scope_value text,
    -- 与 tasks.status 对齐，前端直接映射标签
    status text NOT NULL DEFAULT 'pending',
    -- 生成引擎：rule（聚合模板）/ llm（大模型）；接入模型后历史报告仍可区分
    engine text NOT NULL DEFAULT 'rule',
    summary text NOT NULL DEFAULT '',
    content text NOT NULL DEFAULT '',
    -- 生成时刻的聚合指标快照（数字来源唯一，便于复算）
    metrics jsonb NOT NULL DEFAULT '{}'::jsonb,
    error text,
    task_id uuid REFERENCES tasks (id) ON DELETE SET NULL,
    generated_by uuid REFERENCES users (id) ON DELETE SET NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    finished_at timestamptz
);

ALTER TABLE reports DROP CONSTRAINT IF EXISTS reports_status_check;
ALTER TABLE reports ADD CONSTRAINT reports_status_check CHECK (
    status IN ('pending', 'running', 'done', 'failed')
);

ALTER TABLE reports DROP CONSTRAINT IF EXISTS reports_kind_check;
ALTER TABLE reports ADD CONSTRAINT reports_kind_check CHECK (
    kind IN ('employment', 'ability', 'market')
);

ALTER TABLE reports DROP CONSTRAINT IF EXISTS reports_scope_check;
ALTER TABLE reports ADD CONSTRAINT reports_scope_check CHECK (
    scope IN ('platform', 'grade', 'class', 'major')
);

ALTER TABLE reports DROP CONSTRAINT IF EXISTS reports_engine_check;
ALTER TABLE reports ADD CONSTRAINT reports_engine_check CHECK (
    engine IN ('rule', 'llm')
);

CREATE INDEX IF NOT EXISTS idx_reports_created ON reports (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_reports_status ON reports (status, created_at DESC);

-- ========== 4. 内容种子：10 篇资讯文章 ==========
-- 仅当 articles 为空时写入，避免覆盖运营后来编辑的内容。
INSERT INTO articles (author_id, author_name, title, summary, content, status, published_at)
SELECT u.id, v.author_name, v.title, v.summary, v.content, v.status,
       CASE WHEN v.status = 'published' THEN now() - (v.days_ago || ' days')::interval END
FROM (VALUES
    ('admin', '李文静', 'Java 校招面试：从线程池参数到订单幂等',
     '线程池核心参数与幂等设计实战',
     E'## 为什么面试官爱问线程池\n\n线程池是校招后端岗位出现频率最高的话题之一，因为它同时考察三件事：你有没有读过 JDK 源码、你知不知道线上故障长什么样、你能不能说清取舍。\n\n## 七个参数要能串起来讲\n\n`corePoolSize` 与 `maximumPoolSize` 不是越大越好：核心线程数决定常驻并发能力，队列容量决定削峰能力。队列用无界 `LinkedBlockingQueue` 时 `maximumPoolSize` 永远不生效——这是最常见的踩坑点。\n\n## 幂等的三种落法\n\n1. 唯一索引：`INSERT ... ON CONFLICT DO NOTHING`，最简单也最可靠；\n2. 状态机：只允许 `pending -> paid` 这类单向流转，用 `WHERE status = ''pending''` 做条件更新；\n3. 令牌表：请求带一次性 token，消费即失效。\n\n## 回答框架\n\n先说业务场景（下单重复提交），再说失败表现（重复扣款/重复建单），最后给方案与代价。面试官要的是判断力，不是背参数。',
     'published', 18),
    ('admin', '李文静', '秋季咨询答疑：英港新硕士申请',
     '项目清单、材料版本与条件录取',
     E'## 三条常见路线的差异\n\n英国看重院校背景与均分，香港看重专业匹配与语言成绩，新加坡更看重科研与实习的连续性。同一份材料投三个地区，必须做三版侧重。\n\n## 材料版本管理\n\n建议按「学校-专业-轮次」命名文件，例如 `NUS-DS-R1-PS.pdf`。每年 10 月到次年 2 月是投递高峰，版本混乱是错过截止日期的主要原因。\n\n## 条件录取不等于录取\n\n拿到 conditional offer 后，语言成绩与最终均分是硬门槛，务必在 offer 上写明的截止日期前补齐，延期需要单独申请。',
     'published', 17),
    ('admin', '王志远', '前端面试与作品集：列表性能、异步请求和可访问性',
     '前端校招面试高频考点',
     E'## 列表性能\n\n万级数据不要一次渲染。虚拟滚动（`vue-virtual-scroller` 或自研固定行高方案）能把 DOM 节点压到可视区数量级，滚动帧率从 20fps 回到 60fps。\n\n## 异步请求的三个坑\n\n- 竞态：快速切换筛选条件时旧请求后到，用 `AbortController` 取消；\n- 重复提交：按钮 loading 只是表象，接口侧仍要幂等；\n- 错误吞掉：`catch` 里只 `console.log` 等于没有错误处理。\n\n## 可访问性\n\n图片 `alt`、表单 `label`、键盘可达的焦点顺序，这三项是面试官最容易现场验证的细节。',
     'published', 16),
    ('admin', '陈瑞梅', '数据分析校招：指标口径、SQL 与业务复盘',
     '数据分析岗位面试准备',
     E'## 口径先于结论\n\n面试给一个「留存率下降」的题目，正确顺序是先问清楚：留存的定义是按天还是按周、分母是新用户还是活跃用户、统计窗口多长。口径没对齐，后面所有 SQL 都是白写。\n\n## SQL 常考三件事\n\n1. 窗口函数：求每个用户首次下单时间、次日留存；\n2. 分组内 TopN：`ROW_NUMBER()` 配合子查询；\n3. 同比环比：`LAG()` 与日期截断函数。\n\n## 复盘要给出行动\n\n结论必须落到「谁在什么时候做什么」。只说「转化率低了 3%」不算分析。',
     'published', 15),
    ('admin', '赵建国', '行为面试 STAR 训练：团队冲突与失败复盘',
     'STAR 法行为面试技巧',
     E'## STAR 的作用是让回答可验证\n\n情境（Situation）、任务（Task）、行动（Action）、结果（Result）四段里，面试官真正在意的是 Action：你具体做了什么，别人替代不了的部分是什么。\n\n## 团队冲突怎么讲\n\n不要讲「我妥协了」。讲清楚分歧的技术实质、你用什么数据说服对方、最后方案如何兼顾两边约束。冲突本身不是减分项，回避冲突才是。\n\n## 失败复盘\n\n选一个真的失败的项目，讲清楚你当时的错误判断、发现问题的信号、修正动作。把失败讲成成功是最容易被追问穿的地方。',
     'published', 14),
    ('admin', '李文静', '测试开发准备：从需求分析到接口自动化',
     '测试开发岗位全流程准备',
     E'## 测试开发不是「点点点」\n\n岗位核心是工程质量：测试框架、用例设计、持续集成、质量度量。面试会问你怎么保证一次发布不回归。\n\n## 接口自动化的最小闭环\n\n用例数据与代码分离 → 断言覆盖状态码与业务字段 → 失败自动重试与截图 → 报告归档。这四步做完，才算能交付的自动化。\n\n## 用例设计方法\n\n等价类、边界值、场景法三者要能对着一个具体接口举例，比如登录接口的锁定策略与验证码过期。',
     'published', 13),
    ('admin', '王志远', '考研报名与网上确认：材料清单',
     '报名流程与材料准备指南',
     E'## 时间节点\n\n预报名与正式报名都在 10 月，网上确认在 11 月上旬，各省截止时间不同，以报考点公告为准。\n\n## 材料清单\n\n身份证正反面、学生证或学历证书、学信网学籍在线验证报告、报考点要求的居住或社保证明。所有材料提前按 JPG 格式压缩到规定尺寸。\n\n## 常见失败原因\n\n照片背景与尺寸不符、学籍验证报告过期、报考点选择与户籍/就读地不一致。确认阶段被退回后补交时间通常只有 24 小时。',
     'published', 12),
    ('admin', '陈瑞梅', '校园招聘核验：识别收费陷阱',
     '防骗指南与招聘信息核验',
     E'## 三条硬规则\n\n1. 任何以「培训费、押金、服装费、体检费」名义先收费的招聘，一律拒绝；\n2. 不向未核实身份的「HR」提供身份证原件与银行卡信息；\n3. 面试地点在居民楼、酒店房间的，先核实企业工商信息再决定是否前往。\n\n## 核验方法\n\n用国家企业信用信息公示系统查企业全称、成立时间、参保人数；岗位描述里只写「高薪」「不限经验」而不写具体职责的，多半是销售或培训贷。\n\n## 已经交钱了怎么办\n\n保留聊天记录与转账凭证，向学校就业中心与当地人社部门投诉，涉及金额较大直接报警。',
     'published', 11),
    ('admin', '赵建国', '留学申请文书：个人陈述开篇三法',
     'PS 开篇技巧与范例',
     E'## 开篇决定读者是否继续\n\n招生官每天读几十份 PS，前三行决定你的材料会不会被认真读完。三种可靠的开篇：具体场景、问题意识、转折经历。\n\n## 具体场景\n\n从一个真实的研究或实习片段切入，直接给出你观察到的现象与疑问，避免「从小我就对……充满兴趣」。\n\n## 问题意识\n\n用一句可讨论的判断开头，例如「现有推荐系统在冷启动场景下的评估指标并不能反映真实满意度」，随后说明你想如何研究。\n\n## 转折经历\n\n讲一次改变你方向选择的具体事件，重点在你之后的行动，而不是情绪。',
     'draft', NULL),
    ('admin', '李文静', '秋招行动指南：会前筛选、现场投递',
     '秋招全流程行动指南',
     E'## 会前一周\n\n列出目标企业清单，按「岗位匹配度 × 投递成功率」排序，每场双选会锁定 8-10 家，不要贪多。\n\n## 现场两小时\n\n先投最想去的三家，趁 HR 精力充沛；简历只写与岗位直接相关的项目；每投一家在手机备忘录记下对方邮箱与后续流程。\n\n## 会后 48 小时\n\n当天晚上补发感谢邮件并附上作品集链接，第二天跟进一次。超过一周没有回音就转向下一批。',
     'offline', 9)
) AS v(owner, author_name, title, summary, content, status, days_ago)
JOIN users u ON u.username = v.owner
WHERE NOT EXISTS (SELECT 1 FROM articles);

-- 文章分类关联：按标题匹配，分类取 tags(kind='article_category')
INSERT INTO article_tags (article_id, tag_id)
SELECT a.id, t.id
FROM (VALUES
    ('Java 校招面试：从线程池参数到订单幂等', 'guide'),
    ('秋季咨询答疑：英港新硕士申请', 'abroad'),
    ('前端面试与作品集：列表性能、异步请求和可访问性', 'guide'),
    ('数据分析校招：指标口径、SQL 与业务复盘', 'guide'),
    ('行为面试 STAR 训练：团队冲突与失败复盘', 'guide'),
    ('测试开发准备：从需求分析到接口自动化', 'guide'),
    ('考研报名与网上确认：材料清单', 'postgrad'),
    ('校园招聘核验：识别收费陷阱', 'employ'),
    ('留学申请文书：个人陈述开篇三法', 'abroad'),
    ('秋招行动指南：会前筛选、现场投递', 'employ')
) AS v(title, slug)
JOIN articles a ON a.title = v.title
JOIN tags t ON t.kind = 'article_category' AND t.slug = v.slug
ON CONFLICT (article_id, tag_id) DO NOTHING;

-- ========== 5. 简历种子：三份覆盖全部审核状态 ==========
-- 挂到演示学生账号；content 结构与前端渲染约定一致（sections[].title / items[]）。
INSERT INTO resumes (student_id, title, is_primary, status, template, source, content, version)
SELECT u.id, v.title, v.is_primary, v.status, 'zh-default', 'online', v.content::jsonb, 1
FROM (VALUES
    ('student', '2025 届后端开发求职简历', true, 'pending',
     '{"sections":[{"title":"教育经历","items":["科文学院 计算机科学与技术 2025 届 · GPA 3.6/4.0","主修：数据结构、操作系统、数据库系统、计算机网络"]},{"title":"实习经历","items":["杭州某科技公司 后端开发实习生 2025.07-2025.09","负责订单服务接口重构，接口平均响应从 320ms 降到 90ms","补充 12 个集成测试用例，覆盖退款与幂等场景"]},{"title":"项目经历","items":["校园职位平台：Rust + Vue3，支持职位发布、筛选分面与投递","实现分面统计与 Redis 热点缓存，列表首屏 P95 从 480ms 降到 120ms"]},{"title":"技能","items":["Java / Go / Rust，熟悉 MySQL 索引优化与 Redis 常用结构","英语 CET-6，可读写英文技术文档"]}]}'),
    ('student', '数据分析方向简历（第二版）', false, 'needs_revision',
     '{"sections":[{"title":"教育经历","items":["科文学院 数据科学与大数据技术 2025 届 · GPA 3.4/4.0"]},{"title":"项目经历","items":["电商用户行为分析：基于 200 万条埋点数据做漏斗与留存分析","使用 SQL 窗口函数完成同期群留存，输出 3 条可执行运营建议"]},{"title":"技能","items":["Python / SQL / Tableau","统计基础：假设检验、回归分析"]}]}'),
    ('student', '产品运营方向简历', false, 'approved',
     '{"sections":[{"title":"教育经历","items":["科文学院 信息管理与信息系统 2025 届 · GPA 3.7/4.0"]},{"title":"实习经历","items":["杭州某互联网公司 产品运营实习生 2025.03-2025.06","负责校园活动拉新，单场活动新增注册 1200+，次留 41%"]},{"title":"项目经历","items":["校园二手交易小程序：从需求调研到上线，累计注册 800+"]},{"title":"技能","items":["Axure / Figma，SQL 基础查询","活动策划与数据复盘"]}]}'),
    ('student', '前端开发方向简历', false, 'pending',
     '{"sections":[{"title":"教育经历","items":["科文学院 软件工程 2025 届 · GPA 3.5/4.0"]},{"title":"项目经历","items":["在线协作文档：Vue3 + TypeScript，实现实时协同与冲突合并","组件库建设：沉淀 18 个业务组件，覆盖后台 6 个模块"]},{"title":"技能","items":["Vue3 / TypeScript / Vite / UnoCSS","熟悉 Web 性能优化与可访问性规范"]}]}')
) AS v(owner, title, is_primary, status, content)
JOIN users u ON u.username = v.owner
WHERE NOT EXISTS (SELECT 1 FROM resumes);

-- 已通过的那份补一条历史批注（round=1），让「审核记录」有真实来源
INSERT INTO resume_reviews (resume_id, reviewer_id, round, verdict, comment)
SELECT r.id, u.id, 1, 'approved', '项目经历与岗位匹配度较高，建议补充量化结果后投递。'
FROM resumes r
JOIN users u ON u.username = 'admin'
WHERE r.title = '产品运营方向简历'
  AND NOT EXISTS (SELECT 1 FROM resume_reviews rr WHERE rr.resume_id = r.id);

-- ========== 6. 报告种子：一条基于真实聚合的概览 ==========
-- 数字全部来自业务表当前值；管理员可在页面上重新生成任意范围/类型的报告。
-- 注：PostgreSQL 不支持相邻 E'' 字符串隐式拼接，正文必须写成单个 E'' 常量。
WITH s AS (
    SELECT
        (SELECT COUNT(*) FROM users)::bigint AS users,
        (SELECT COUNT(*) FROM jobs WHERE status = 'published')::bigint AS jobs,
        (SELECT COUNT(*) FROM resumes)::bigint AS resumes,
        (SELECT COUNT(*) FROM resumes WHERE status = 'pending')::bigint AS pending
)
INSERT INTO reports (title, kind, scope, status, engine, summary, content, metrics, generated_by, finished_at)
SELECT
    '平台就业数据概览',
    'employment',
    'platform',
    'done',
    'rule',
    format('全平台账号 %s 个、在招职位 %s 个、简历 %s 份，数据取自业务表实时聚合。', s.users, s.jobs, s.resumes),
    format(
        E'# 平台就业数据概览\n\n> 生成时间：%s ｜ 统计范围：全平台 ｜ 引擎：聚合模板（rule，未接入大模型）\n\n> 本报告所有数字均来自业务表实时聚合，不含任何学生个人信息。\n\n## 一、总体规模\n\n| 指标 | 数值 |\n| --- | --- |\n| 注册账号 | %s |\n| 在招职位 | %s |\n| 简历总量 | %s |\n| 待审简历 | %s |\n\n## 二、结论与建议\n\n- 投递链路尚未开放，当前转化数据为空，瓶颈在投递入口而非岗位数量。\n- 待审简历 %s 份，建议在 3 个工作日内出结论，避免学生错过投递窗口。\n- 职位供给已具备，下一步应优先打通「简历 → 投递 → 状态流转」闭环。\n',
        to_char(now(), 'YYYY-MM-DD HH24:MI'), s.users, s.jobs, s.resumes, s.pending, s.pending
    ),
    jsonb_build_object(
        'overview', jsonb_build_object(
            'users', jsonb_build_object('total', s.users),
            'jobs', jsonb_build_object('published', s.jobs)
        ),
        'resumes', jsonb_build_object('total', s.resumes, 'pending', s.pending)
    ),
    u.id,
    now()
FROM s
JOIN users u ON u.username = 'admin'
WHERE NOT EXISTS (SELECT 1 FROM reports);
