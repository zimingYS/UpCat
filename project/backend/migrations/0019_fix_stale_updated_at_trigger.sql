-- 修复：早期迁移给没有 updated_at 列的表挂上了 set_updated_at 触发器。
--
-- 0010 的「触发器统一挂载」把 chat_sessions / files 一并纳入循环，
-- 而这两张表的时间列分别是 last_time / 无，触发器执行时 PostgreSQL 报
--   record "new" has no field "updated_at"
-- 结果是：只要 UPDATE chat_sessions（例如发消息后刷新 last_time）就 500。
--
-- 这里按「有触发器但无 updated_at 列」自愈式清理，不写死表名：
-- 以后新增表再被误挂也不会静默坏掉。

DO $$
DECLARE
    victim record;
BEGIN
    FOR victim IN
        SELECT c.relname
        FROM pg_trigger t
        JOIN pg_class c ON c.oid = t.tgrelid
        JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname = 'public'
          AND NOT t.tgisinternal
          AND t.tgname LIKE 'trg\_%\_updated_at'
          AND NOT EXISTS (
              SELECT 1
              FROM information_schema.columns col
              WHERE col.table_schema = 'public'
                AND col.table_name = c.relname
                AND col.column_name = 'updated_at'
          )
    LOOP
        EXECUTE format('DROP TRIGGER IF EXISTS trg_%s_updated_at ON %I', victim.relname, victim.relname);
        RAISE NOTICE 'dropped stale updated_at trigger on %', victim.relname;
    END LOOP;
END $$;
