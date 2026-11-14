-- 面试改期申请：学生无法参加时提交原因，教师端面试列表可看到待处理申请。
-- 只存最近一次申请（重复提交覆盖），教师线下改期后由教师端清空。
ALTER TABLE interviews ADD COLUMN IF NOT EXISTS reschedule_note text;
ALTER TABLE interviews ADD COLUMN IF NOT EXISTS reschedule_requested_at timestamptz;

COMMENT ON COLUMN interviews.reschedule_note IS '学生提交的改期/无法参加原因；NULL = 无待处理申请';
COMMENT ON COLUMN interviews.reschedule_requested_at IS '改期申请提交时间';
