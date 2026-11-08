-- 0015_tag_kind.sql
-- 标签分类维度：让 tags 表统一承载院校标签、院校层级、文章分类等多类标签，
-- 通过 kind 字段区分。前端按 kind 拉取对应标签字典，不再硬编码。
--
-- 设计说明：
-- 1. kind 区分标签用途：
--    - institution_tag：院校升学路径标签（考研/保研/留学），走 institution_tags 关联表；
--    - level：院校层级（985/211/double_first_class/undergraduate/overseas），slug 对应 institutions.level；
--    - article_category：文章分类（employ/postgrad/abroad/guide），供文章管理页分类 tabs。
-- 2. institutions.level 与 admission_records.exam_type 字段保留（业务字段），tags(kind=level) 仅作字典；
-- 3. 现有 tags（kaoyan/baoyan/liuxue）默认 kind='institution_tag'，无需迁移数据。

ALTER TABLE tags ADD COLUMN IF NOT EXISTS kind text NOT NULL DEFAULT 'institution_tag';

-- slug 唯一性改为 (kind, slug) 联合唯一，允许不同 kind 下同名 slug（如 level.985 与 institution_tag.985）
ALTER TABLE tags DROP CONSTRAINT IF EXISTS tags_slug_key;
ALTER TABLE tags ADD CONSTRAINT tags_kind_slug_key UNIQUE (kind, slug);

ALTER TABLE tags DROP CONSTRAINT IF EXISTS tags_kind_check;
ALTER TABLE tags ADD CONSTRAINT tags_kind_check CHECK (
    kind IN ('institution_tag', 'level', 'article_category')
);

CREATE INDEX IF NOT EXISTS idx_tags_kind ON tags (kind, sort, name);

-- 院校层级标签字典（slug 对齐 institutions.level 取值）
INSERT INTO tags (name, slug, color, sort, kind, remark) VALUES
    ('985',        '985',                 '#F56C6C', 10, 'level', '顶尖研究型大学'),
    ('211',        '211',                 '#E6A23C', 20, 'level', '重点建设高校'),
    ('双一流',     'double_first_class',  '#409EFF', 30, 'level', '世界一流学科建设高校'),
    ('双非',       'undergraduate',       '#909399', 40, 'level', '普通本科院校'),
    ('海外',       'overseas',            '#67C23A', 50, 'level', '海外及港澳院校')
ON CONFLICT (kind, slug) DO UPDATE SET
    name = EXCLUDED.name,
    color = EXCLUDED.color,
    remark = EXCLUDED.remark,
    updated_at = now();

-- 文章分类标签字典（slug 对齐前端 catKey）
INSERT INTO tags (name, slug, color, sort, kind, remark) VALUES
    ('就业政策', 'employ',   '#409EFF', 10, 'article_category', '就业政策与招聘资讯'),
    ('考研政策', 'postgrad', '#67C23A', 20, 'article_category', '考研报名与备考政策'),
    ('留学资讯', 'abroad',   '#E6A23C', 30, 'article_category', '留学申请与海外资讯'),
    ('指导文章', 'guide',    '#909399', 40, 'article_category', '面试与求职指导文章')
ON CONFLICT (kind, slug) DO UPDATE SET
    name = EXCLUDED.name,
    color = EXCLUDED.color,
    remark = EXCLUDED.remark,
    updated_at = now();