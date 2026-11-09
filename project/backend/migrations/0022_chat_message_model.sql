-- 助手消息的模型来源（聊天尾巴）。
--
-- 背景：回答可能由不同供应商生成（DeepSeek / 硅基流动 等，只改 LLM_BASE_URL 即可切换），
-- 而检索向量也可能来自另一家供应商。前端需要在每条回答下方标明「这次是谁答的」，
-- 刷新会话后仍要能看到，所以随消息落库而不是只放在实时事件流里。
--
-- 形状（jsonb，字段缺失视为未知）：
--   {"provider":"DeepSeek","name":"deepseek-chat",
--    "embedding":{"provider":"硅基流动","name":"BAAI/bge-m3"}}
--
-- 可空：历史消息与用户消息没有这一列，前端不显示尾巴。

ALTER TABLE chat_messages
    ADD COLUMN IF NOT EXISTS model jsonb;
