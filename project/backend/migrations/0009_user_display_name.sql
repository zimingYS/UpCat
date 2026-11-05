-- 0009: users 表增加 display_name 列（用户管理功能）。
-- display_name 为可空，NULL 时前端回退显示 username。

ALTER TABLE users ADD COLUMN IF NOT EXISTS display_name TEXT;