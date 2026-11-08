-- 0013_tags.sql
-- 标签体系：让「考研 / 保研 / 留学」等业务标签由管理员维护，而非前端硬编码。
--
-- 设计说明：
-- 1. tags 为全局标签字典（slug 稳定唯一，供前端筛选与接口传参；name 为展示名，可改）；
-- 2. institution_tags 为院校与标签的多对多关联（一所院校可同时具备多个标签，
--    例如北京大学同时属于「考研」与「保研」）；
-- 3. 停用（enabled = false）的标签不参与三端筛选，但历史关联保留。

CREATE TABLE IF NOT EXISTS tags (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL,
    slug text NOT NULL UNIQUE,
    color text NOT NULL DEFAULT '#409EFF',
    sort integer NOT NULL DEFAULT 0,
    enabled boolean NOT NULL DEFAULT true,
    remark text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_tags_sort ON tags (sort, name);

DROP TRIGGER IF EXISTS trg_tags_updated_at ON tags;
CREATE TRIGGER trg_tags_updated_at BEFORE UPDATE ON tags
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE IF NOT EXISTS institution_tags (
    institution_id uuid NOT NULL REFERENCES institutions (id) ON DELETE CASCADE,
    tag_id uuid NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (institution_id, tag_id)
);

CREATE INDEX IF NOT EXISTS idx_institution_tags_tag ON institution_tags (tag_id);
