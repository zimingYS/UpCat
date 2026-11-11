-- 余额查询时间戳：NULL 表示该 Key 从未成功查询过余额。
--
-- 之前 `balance` 默认 0 且没有任何"是否查过"的标记，管理端只能显示 ¥0.00，
-- 无法区分"余额真的是 0"和"根本没查过"。补一列用于区分这两种状态。

ALTER TABLE api_keys
    ADD COLUMN IF NOT EXISTS balance_checked_at TIMESTAMPTZ;
