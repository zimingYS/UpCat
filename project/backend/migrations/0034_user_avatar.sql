-- 0034: 用户头像。
-- avatar_url 存相对 API 路径：
--   内置头像库：/api/v1/avatars/presets/av-01.jpg .. av-09.jpg
--   自上传头像：/api/v1/avatars/uploads/{user_id}.jpg（storage 卷 avatars/ 下）
-- NULL = 未设置，前端回退首字母占位头像。

ALTER TABLE users ADD COLUMN IF NOT EXISTS avatar_url TEXT;

-- 存量账号随机分配内置头像（9 张轮转，按创建顺序打散）。
-- PostgreSQL 的 UPDATE 不允许窗口函数，改由子查询先行编号。
UPDATE users u
SET avatar_url = '/api/v1/avatars/presets/av-0' || (((ord.rn - 1) % 9 + 1)::text) || '.jpg',
    updated_at = now()
FROM (
    SELECT id, ROW_NUMBER() OVER (ORDER BY created_at, id) AS rn
    FROM users
    WHERE avatar_url IS NULL
) ord
WHERE u.id = ord.id
  AND u.avatar_url IS NULL;
