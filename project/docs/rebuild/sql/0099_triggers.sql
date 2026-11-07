-- 0099_triggers.sql
-- 统一挂载 updated_at 触发器。必须在所有业务表建完之后执行。
-- 新增表只要带 updated_at 列，重跑本文件即可自动纳入。

DO $$
DECLARE
    t TEXT;
    n INT := 0;
BEGIN
    FOR t IN
        SELECT c.table_name
        FROM information_schema.columns c
        JOIN information_schema.tables tb
          ON tb.table_schema = c.table_schema AND tb.table_name = c.table_name
        WHERE c.table_schema = 'public'
          AND c.column_name = 'updated_at'
          AND tb.table_type = 'BASE TABLE'
        ORDER BY c.table_name
    LOOP
        EXECUTE format('DROP TRIGGER IF EXISTS trg_%I_updated ON %I', t, t);
        EXECUTE format(
            'CREATE TRIGGER trg_%I_updated BEFORE UPDATE ON %I
             FOR EACH ROW EXECUTE FUNCTION set_updated_at()', t, t);
        n := n + 1;
    END LOOP;
    RAISE NOTICE 'updated_at triggers installed on % tables', n;
END $$;
