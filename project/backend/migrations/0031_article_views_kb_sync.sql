-- 0031_article_views_kb_sync.sql
-- 政策文章闭环补全：
--   1. `articles.views_count`：阅读量（学生端资讯中心打开详情时 +1）；
--   2. `documents.article_id`：文章发布时同步生成的知识库语料文档反向指针，
--      文章更新 / 下架 / 删除时据此联动知识库（语料随文章状态自动增删改）。
-- 全部语句幂等，可重复执行。

-- ========== 1. 阅读量 ==========
ALTER TABLE articles ADD COLUMN IF NOT EXISTS views_count bigint NOT NULL DEFAULT 0;

-- ========== 2. 文章 ↔ 知识库语料关联 ==========
ALTER TABLE documents ADD COLUMN IF NOT EXISTS article_id uuid REFERENCES articles (id) ON DELETE CASCADE;

-- 一篇文章至多对应一份语料文档（重复发布走「归档 + 重入库」而非新建）
CREATE UNIQUE INDEX IF NOT EXISTS idx_documents_article ON documents (article_id) WHERE article_id IS NOT NULL;
