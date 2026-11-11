-- 职位浏览计数：学生端打开职位详情时 +1，用于管理端「累计浏览」统计。
ALTER TABLE jobs ADD COLUMN IF NOT EXISTS view_count bigint NOT NULL DEFAULT 0;
