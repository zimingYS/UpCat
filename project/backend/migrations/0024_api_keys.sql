-- API Key 管理：AI 模型供应商密钥与余额变动日志。
-- 管理端在「运行监控」页面维护，余额变动追加日志便于追踪消耗与充值。

CREATE TABLE IF NOT EXISTS api_keys (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    provider    TEXT NOT NULL,
    -- 脱敏密钥（sk-****...a3f2），列表展示用；完整密钥存 full_key。
    masked_key  TEXT NOT NULL,
    full_key    TEXT NOT NULL,
    -- active / error / exhausted
    status      TEXT NOT NULL DEFAULT 'active',
    -- 当前余额（元）
    balance     DOUBLE PRECISION NOT NULL DEFAULT 0,
    remark      TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS api_key_balance_logs (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    api_key_id    UUID NOT NULL REFERENCES api_keys(id) ON DELETE CASCADE,
    -- consume / recharge / alert
    change_type   TEXT NOT NULL,
    -- 变动金额（消耗为负、充值为正、告警为 0）
    delta         DOUBLE PRECISION NOT NULL DEFAULT 0,
    -- 变动后余额
    balance_after DOUBLE PRECISION NOT NULL DEFAULT 0,
    remark        TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_api_key_balance_logs_key_id
    ON api_key_balance_logs(api_key_id, created_at DESC);