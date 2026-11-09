-- 0021_consultations.sql
-- 师生站内咨询：会话（consultations）+ 消息（consultation_messages）。
--
-- 设计要点
--   1. 会对「学生 ↔ 教师」唯一：同一对师生只保留一个 `status='open'` 的会话，
--      用**部分唯一索引**约束；关闭后可再开新会话，历史会话仍是只读记录。
--   2. 未读用**双向已读水位**（`student_read_at` / `teacher_read_at`）而不是计数器：
--      「对方发来且晚于我的水位」的消息数就是未读数，由查询时聚合得出。
--      计数器在多端并发、重试、消息重放时都会漂移，水位不会。
--   3. 会话冗余 `last_message_at` / `last_message_preview`：列表页按时间倒序直接读，
--      不必对消息表做 N 次聚合。
--
-- 与 AI 助手会话（`chat_sessions` / `chat_messages`）**完全独立**：
-- 那是「用户 ↔ 模型」，本表是「学生 ↔ 教师」，两者不共享任何列与语义。

CREATE TABLE IF NOT EXISTS consultations (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    teacher_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    subject text NOT NULL DEFAULT '',
    status text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
    -- 已读水位：某方向「读到最后一条」的时间点
    student_read_at timestamptz NOT NULL DEFAULT now(),
    teacher_read_at timestamptz NOT NULL DEFAULT now(),
    last_message_at timestamptz NOT NULL DEFAULT now(),
    last_message_preview text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT consultations_distinct_parties CHECK (student_id <> teacher_id)
);

-- 同一对师生仅一个进行中会话（并发创建由数据库兜底，不靠应用层先查后插）
CREATE UNIQUE INDEX IF NOT EXISTS uq_consultations_open
    ON consultations (student_id, teacher_id) WHERE status = 'open';
CREATE INDEX IF NOT EXISTS idx_consultations_student
    ON consultations (student_id, last_message_at DESC);
CREATE INDEX IF NOT EXISTS idx_consultations_teacher
    ON consultations (teacher_id, last_message_at DESC);

CREATE TABLE IF NOT EXISTS consultation_messages (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    consultation_id uuid NOT NULL REFERENCES consultations (id) ON DELETE CASCADE,
    sender_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    body text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT consultation_messages_body_len CHECK (char_length(btrim(body)) BETWEEN 1 AND 2000)
);

CREATE INDEX IF NOT EXISTS idx_consultation_messages_session
    ON consultation_messages (consultation_id, created_at DESC);

-- updated_at 触发器：0010 的统一挂载循环只覆盖当时已存在的表，新表需自行补挂（幂等）
DROP TRIGGER IF EXISTS trg_consultations_updated_at ON consultations;
CREATE TRIGGER trg_consultations_updated_at BEFORE UPDATE ON consultations
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- 通知分类放开：consultations 的消息提醒用 type='chat'
ALTER TABLE notifications DROP CONSTRAINT IF EXISTS notifications_type_check;

COMMENT ON TABLE consultations IS '师生咨询会话（学生 ↔ 教师，与 AI 会话 chat_sessions 无关）';
COMMENT ON COLUMN consultations.student_read_at IS '学生已读水位：晚于该时间的教师消息计为未读';
COMMENT ON COLUMN consultations.teacher_read_at IS '教师已读水位：晚于该时间的学生消息计为未读';
COMMENT ON TABLE consultation_messages IS '师生咨询消息（纯文本，发送后不可编辑）';
