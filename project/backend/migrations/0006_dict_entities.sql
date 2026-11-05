-- 0006_dict_entities.sql
-- 全局数据字典：承载不按学校隔离的通用枚举（规章分类、优先级、通知类型等）。
-- 设计理由：业务字典（如 repair_categories）按业务域单独建表并按学校隔离；
--           全局字典供全系统共享，仅 system_admin 可维护，其他角色只读。
-- 约束：本迁移仅建立结构，不写入种子数据（种子由 seed.rs 幂等装载）。

CREATE TABLE IF NOT EXISTS dict_categories (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    code text NOT NULL,
    name text NOT NULL,
    description text,
    is_system boolean NOT NULL DEFAULT false,
    sort_order integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (code)
);

CREATE TABLE IF NOT EXISTS dict_items (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    category_code text NOT NULL REFERENCES dict_categories (code) ON DELETE CASCADE,
    value text NOT NULL,
    label text NOT NULL,
    sort_order integer NOT NULL DEFAULT 0,
    is_enabled boolean NOT NULL DEFAULT true,
    extra jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (category_code, value)
);

CREATE INDEX IF NOT EXISTS idx_dict_items_category_enabled
    ON dict_items (category_code, is_enabled, sort_order);

-- users.status 补 CHECK 约束（与 repair_tickets.status 对齐，防止脏值）
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'users_status_check'
    ) THEN
        ALTER TABLE users ADD CONSTRAINT users_status_check
            CHECK (status = ANY (ARRAY['active'::text, 'disabled'::text]));
    END IF;
END $$;