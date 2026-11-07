-- 0001_bootstrap.sql
-- 扩展与公共函数。必须最先执行。
-- 依赖：PostgreSQL 16+（用到 NULLS NOT DISTINCT）、pgvector 0.7+

CREATE EXTENSION IF NOT EXISTS vector;
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- 所有带 updated_at 的表统一由触发器维护，业务代码不要手写 SET updated_at
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END;
$$;

COMMENT ON FUNCTION set_updated_at() IS '由 0099_triggers.sql 统一挂载到所有含 updated_at 列的表';
