//! 认证相关领域模型与规则。

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// 账号（含密码哈希，禁止在日志/响应中输出哈希）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub status: String,
}

impl Account {
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
}

/// 会话（服务端可撤销）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

impl Session {
    /// 会话在给定时刻是否有效：未撤销且未过期。
    pub fn is_valid_at(&self, now: DateTime<Utc>) -> bool {
        self.revoked_at.is_none() && self.expires_at > now
    }
}

/// 待创建的会话（仅存指纹，不存明文令牌）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSession {
    pub user_id: Uuid,
    pub token_fingerprint: String,
    pub expires_at: DateTime<Utc>,
}

/// 待创建账号（注册用；`password_hash` 为 Argon2 哈希，禁止存明文）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAccount {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub display_name: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn session(expires_in_seconds: i64, revoked: bool) -> Session {
        let now = Utc::now();
        Session {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            expires_at: now + Duration::seconds(expires_in_seconds),
            revoked_at: if revoked { Some(now) } else { None },
        }
    }

    #[test]
    fn active_session_is_valid() {
        let session = session(3600, false);
        assert!(session.is_valid_at(Utc::now()));
    }

    #[test]
    fn expired_session_is_invalid() {
        let session = session(-3600, false);
        assert!(!session.is_valid_at(Utc::now()));
    }

    #[test]
    fn revoked_session_is_invalid() {
        let session = session(3600, true);
        assert!(!session.is_valid_at(Utc::now()));
    }

    #[test]
    fn inactive_account_detected() {
        let account = Account {
            id: Uuid::new_v4(),
            username: "u".to_string(),
            password_hash: "$argon2id$...".to_string(),
            status: "disabled".to_string(),
        };
        assert!(!account.is_active());
    }
}
