-- 0002_auth_sessions.sql
-- 服务端会话：仅存令牌指纹（不可逆），不存明文令牌，支持撤销与有效期。
-- 说明：不创建向量列/索引；不写入种子数据；应用层判定过期与撤销，不用触发器。

CREATE TABLE IF NOT EXISTS auth_sessions (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_fingerprint text NOT NULL UNIQUE,
    issued_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz,
    last_used_at timestamptz,
    client_info text
);

CREATE INDEX IF NOT EXISTS idx_auth_sessions_user_id ON auth_sessions (user_id);