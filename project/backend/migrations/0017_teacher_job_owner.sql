-- 0017_teacher_job_owner.sql
-- 演示数据归属调整：把部分职位改由 teacher 账号发布。
--
-- 背景：0016 的演示职位全部挂在 admin 名下，教师登录 `/teacher/jobs`
-- 按 `publisher_id = 本人` 隔离后为空，看不出「只能管自己的」这条权限边界。
-- 因此把 3 条职位划给 teacher，让两端各有数据：
--   - teacher：能编辑/上下架/删除这 3 条，另有 5 条只读（他人已发布）；
--   - admin：全站 8 条均可管理。
--
-- 幂等：第二次执行时 publisher_id 已不是 admin，条件不再命中。

UPDATE jobs j
SET publisher_id = t.id,
    updated_at = now()
FROM users t
WHERE t.username = 'teacher'
  AND t.role = 'teacher'
  AND j.publisher_id = (SELECT id FROM users WHERE username = 'admin' AND role = 'admin')
  AND j.title IN ('前端开发工程师', '数据分析师', '产品经理')
  AND NOT EXISTS (SELECT 1 FROM jobs own WHERE own.publisher_id = t.id);
