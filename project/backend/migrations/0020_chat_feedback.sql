-- AI 对话反馈（点赞 / 点踩）。
--
-- 背景：0007 建过的 feedbacks 在 0011「废弃功能清理」里被删除；
-- 本轮 AI 对话重新需要反馈能力，另建一张语义明确、粒度到消息的表，
-- 不复用旧表名（避免与已删除的旧结构混淆）。
--
-- 约束：同一用户对同一条消息只有一条反馈（重复提交即更新），
-- 这样前端连点不会刷出一堆重复行。

CREATE TABLE IF NOT EXISTS chat_feedbacks (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    message_id uuid NOT NULL REFERENCES chat_messages (id) ON DELETE CASCADE,
    rating text NOT NULL CHECK (rating IN ('like', 'dislike')),
    remark text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (message_id, user_id)
);

CREATE INDEX IF NOT EXISTS idx_chat_feedbacks_user ON chat_feedbacks (user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_chat_feedbacks_rating ON chat_feedbacks (rating);
