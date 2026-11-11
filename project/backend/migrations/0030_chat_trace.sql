-- 0030_chat_trace.sql
-- 执行轨迹快照：历史消息刷新后仍能还原「执行过程卡片」。
--
-- 只存与展示强相关的部分 `{intent, nodes}`；引用明细仍在 citations 列，
-- 读取时由 API 合并进 trace.citations，避免同一份数据双写。
ALTER TABLE chat_messages ADD COLUMN IF NOT EXISTS trace jsonb;

COMMENT ON COLUMN chat_messages.trace IS '执行轨迹快照 {intent, nodes[...]}，历史消息回显执行过程卡用';
