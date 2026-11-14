-- 0042_article_covers.sql
-- 给既有 10 篇资讯文章补封面（SVG 封面位于 frontend/public/article-covers/，按分类配色）。
-- 新增的 40 篇由 seed.rs 写入（含封面），本迁移只覆盖迁移 0018 的存量文章。
-- 幂等：仅当 cover_url 为空时填充，不覆盖运营后续手动更换的封面。
-- 封面编号规则：cover-01~20 指导文章(guide) / 21~30 就业政策(employ) / 31~40 考研政策(postgrad) / 41~50 留学资讯(abroad)。

UPDATE articles SET cover_url = v.cover
FROM (VALUES
    ('Java 校招面试：从线程池参数到订单幂等',           '/article-covers/cover-01.svg'),
    ('秋季咨询答疑：英港新硕士申请',                     '/article-covers/cover-41.svg'),
    ('前端面试与作品集：列表性能、异步请求和可访问性',   '/article-covers/cover-02.svg'),
    ('数据分析校招：指标口径、SQL 与业务复盘',           '/article-covers/cover-03.svg'),
    ('行为面试 STAR 训练：团队冲突与失败复盘',           '/article-covers/cover-04.svg'),
    ('测试开发准备：从需求分析到接口自动化',             '/article-covers/cover-05.svg'),
    ('考研报名与网上确认：材料清单',                     '/article-covers/cover-31.svg'),
    ('校园招聘核验：识别收费陷阱',                       '/article-covers/cover-21.svg'),
    ('留学申请文书：个人陈述开篇三法',                   '/article-covers/cover-42.svg'),
    ('秋招行动指南：会前筛选、现场投递',                 '/article-covers/cover-22.svg')
) AS v(title, cover)
WHERE articles.title = v.title
  AND (articles.cover_url IS NULL OR articles.cover_url = '');
