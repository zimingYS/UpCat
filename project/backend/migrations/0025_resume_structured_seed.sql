-- 0025_resume_structured_seed.sql
-- 替换演示学生的简历为结构化真实数据（与前端 mapResume 渲染约定一致）。
-- 幂等：先清理该学生的旧简历（级联清理审核记录），再插入 4 份结构化简历。

-- 1. 清理旧简历及其审核记录（resume_reviews ON DELETE CASCADE 自动清理）
DELETE FROM resumes
WHERE student_id = (SELECT id FROM users WHERE username = 'student');

-- 2. 插入 4 份结构化简历（content 与前端 mapResume 约定一致）
INSERT INTO resumes (student_id, title, is_primary, status, template, source, content, version)
SELECT u.id, v.title, v.is_primary, v.status, 'zh-default', 'online', v.content::jsonb, 1
FROM (VALUES
    ('student', '后端开发求职简历', true, 'pending',
     '{"sections":[{"title":"基本信息","items":["许星河","13800138000","xuxinghe@kwxy.edu.cn","后端开发工程师"]},{"title":"教育经历","items":[{"school":"科文学院","major":"计算机科学与技术","degree":"本科","range":"2021.09-2025.06","gpa":"3.6/4.0"}]},{"title":"实践经历","items":[{"org":"杭州云栖科技","role":"后端开发实习生","range":"2024.07-2024.09","desc":"负责订单服务接口重构，将平均响应时间从 320ms 降至 90ms；补充 12 个集成测试用例，覆盖退款与幂等场景。"}]},{"title":"项目经历","items":[{"name":"校园职位平台","role":"全栈开发","range":"2024.03-2024.06","desc":"Rust + Vue3 单体应用，支持职位发布、筛选分面与在线投递；实现分面统计与 Redis 热点缓存，列表首屏 P95 从 480ms 降到 120ms。","stack":["Rust","Vue3","PostgreSQL","Redis"]}]},{"title":"技能","items":["Java","Go","Rust","MySQL 索引优化","Redis","CET-6"]}]}'),
    ('student', '数据分析方向简历', false, 'needs_revision',
     '{"sections":[{"title":"基本信息","items":["许星河","13800138000","xuxinghe@kwxy.edu.cn","数据分析师"]},{"title":"教育经历","items":[{"school":"科文学院","major":"数据科学与大数据技术","degree":"本科","range":"2021.09-2025.06","gpa":"3.4/4.0"}]},{"title":"项目经历","items":[{"name":"电商用户行为分析","role":"数据分析","range":"2024.05-2024.08","desc":"基于 200 万条埋点数据完成漏斗与留存分析，使用 SQL 窗口函数计算同期群留存，输出 3 条可执行运营建议，落地后次留提升 6%。","stack":["Python","SQL","Tableau"]}]},{"title":"技能","items":["Python","SQL","Tableau","假设检验","回归分析"]}]}'),
    ('student', '产品运营方向简历', false, 'approved',
     '{"sections":[{"title":"基本信息","items":["许星河","13800138000","xuxinghe@kwxy.edu.cn","产品运营"]},{"title":"教育经历","items":[{"school":"科文学院","major":"信息管理与信息系统","degree":"本科","range":"2021.09-2025.06","gpa":"3.7/4.0"}]},{"title":"实践经历","items":[{"org":"杭州某互联网公司","role":"产品运营实习生","range":"2024.03-2024.06","desc":"负责校园活动拉新，单场活动新增注册 1200+，次留 41%；策划 3 场线上活动，累计曝光 50 万+。"}]},{"title":"项目经历","items":[{"name":"校园二手交易小程序","role":"产品负责人","range":"2023.09-2024.01","desc":"从需求调研到上线全流程负责，累计注册 800+，日均交易 30 单；使用 Axure 输出原型 6 版，协调 3 人开发团队。","stack":["微信小程序","Axure"]}]},{"title":"技能","items":["Axure","Figma","SQL 基础查询","活动策划","数据复盘"]}]}'),
    ('student', '前端开发方向简历', false, 'draft',
     '{"sections":[{"title":"基本信息","items":["许星河","13800138000","xuxinghe@kwxy.edu.cn","前端开发工程师"]},{"title":"教育经历","items":[{"school":"科文学院","major":"软件工程","degree":"本科","range":"2021.09-2025.06","gpa":"3.5/4.0"}]},{"title":"项目经历","items":[{"name":"在线协作文档","role":"前端开发","range":"2024.02-2024.05","desc":"Vue3 + TypeScript 实现实时协同编辑与冲突合并；基于 CRDT 算法保证多人并发编辑最终一致性，支持 10 人同时在线。","stack":["Vue3","TypeScript","Vite","WebSocket"]},{"name":"组件库建设","role":"主要维护者","range":"2023.10-2024.01","desc":"沉淀 18 个业务组件，覆盖后台 6 个模块；搭建 Storybook 文档站，组件复用率提升 40%。","stack":["Vue3","Storybook"]}]},{"title":"技能","items":["Vue3","TypeScript","Vite","UnoCSS","Web 性能优化","可访问性"]}]}')
) AS v(owner, title, is_primary, status, content)
JOIN users u ON u.username = v.owner;

-- 3. 为已通过的简历补一条审核记录（round=1）
INSERT INTO resume_reviews (resume_id, reviewer_id, round, verdict, comment)
SELECT r.id, u.id, 1, 'approved', '项目经历与岗位匹配度较高，建议补充量化结果后投递。'
FROM resumes r
JOIN users u ON u.username = 'admin'
WHERE r.title = '产品运营方向简历'
  AND r.student_id = (SELECT id FROM users WHERE username = 'student')
  AND NOT EXISTS (SELECT 1 FROM resume_reviews rr WHERE rr.resume_id = r.id);

-- 4. 为需修改的简历补一条审核记录（round=1）
INSERT INTO resume_reviews (resume_id, reviewer_id, round, verdict, comment)
SELECT r.id, u.id, 1, 'needs_revision', '教育经历缺少具体课程描述，项目经历建议补充数据口径与时间跨度。'
FROM resumes r
JOIN users u ON u.username = 'admin'
WHERE r.title = '数据分析方向简历'
  AND r.student_id = (SELECT id FROM users WHERE username = 'student')
  AND NOT EXISTS (SELECT 1 FROM resume_reviews rr WHERE rr.resume_id = r.id);