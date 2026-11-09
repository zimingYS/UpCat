//! WebSocket 一次性连接票据（避免把 Bearer 令牌放进 URL）。
//!
//! 浏览器的 `WebSocket` 构造函数无法设置 `Authorization` 头，令牌只能走 URL；
//! 而 URL 会进入浏览器历史、Nginx access log 与 Referer。折中做法：
//!
//! 1. 已登录用户 `POST /api/v1/ws/ticket` 用 Bearer 令牌换一张**一次性**票据；
//! 2. 前端用 `?ticket=` 建连，服务端兑换后立即作废；
//! 3. 票据 60 秒过期、单进程内有效（单实例部署；多实例需换 Redis）。
//!
//! 票据本身不含用户信息，只是进程内 HashMap 的键，泄漏后也无法反推身份。

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use uuid::Uuid;

use crate::domain::user::CurrentUser;

/// 同时存活的票据上限：防止有人狂刷换取接口把内存撑爆。
const MAX_TICKETS: usize = 4096;

struct TicketEntry {
    user: CurrentUser,
    expires_at: Instant,
}

/// 进程内一次性票据仓库。
pub struct WsTicketStore {
    ttl: Duration,
    inner: Mutex<HashMap<String, TicketEntry>>,
}

impl WsTicketStore {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            inner: Mutex::new(HashMap::new()),
        }
    }

    /// 签发一张票据，返回 `(ticket, 有效秒数)`。
    pub fn issue(&self, user: CurrentUser) -> (String, u64) {
        let ticket = Uuid::new_v4().simple().to_string();
        let mut map = self.inner.lock().expect("ws ticket lock poisoned");
        let now = Instant::now();
        // 顺手清理过期票据；顺带把容量压回上限内（先丢最早插入的）。
        map.retain(|_, entry| entry.expires_at > now);
        if map.len() >= MAX_TICKETS {
            let overflow = map.len() + 1 - MAX_TICKETS;
            let stale: Vec<String> = map.keys().take(overflow).cloned().collect();
            for key in stale {
                map.remove(&key);
            }
        }
        map.insert(
            ticket.clone(),
            TicketEntry {
                user,
                expires_at: now + self.ttl,
            },
        );
        (ticket, self.ttl.as_secs())
    }

    /// 兑换票据：成功即删除（一次性），过期或不存在返回 `None`。
    pub fn redeem(&self, ticket: &str) -> Option<CurrentUser> {
        let mut map = self.inner.lock().expect("ws ticket lock poisoned");
        let entry = map.remove(ticket)?;
        (entry.expires_at > Instant::now()).then_some(entry.user)
    }

    /// 当前未过期票据数（监控/测试用）。
    pub fn len(&self) -> usize {
        let now = Instant::now();
        self.inner
            .lock()
            .expect("ws ticket lock poisoned")
            .values()
            .filter(|entry| entry.expires_at > now)
            .count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::user::{Role, RoleAssignment, Scope};

    fn user(name: &str) -> CurrentUser {
        CurrentUser {
            user_id: Uuid::new_v4(),
            username: name.to_string(),
            roles: vec![RoleAssignment {
                role: Role::Student,
                scope: Scope {
                    scope_type: "global".to_string(),
                    scope_id: None,
                },
            }],
            school_id: None,
            campus_id: None,
        }
    }

    #[test]
    fn ticket_is_single_use() {
        let store = WsTicketStore::new(Duration::from_secs(60));
        let owner = user("student");
        let (ticket, ttl) = store.issue(owner.clone());

        assert_eq!(ttl, 60);
        let redeemed = store.redeem(&ticket).expect("首次兑换应成功");
        assert_eq!(redeemed.user_id, owner.user_id);
        assert!(store.redeem(&ticket).is_none(), "票据只能用一次");
        assert!(store.is_empty());
    }

    #[test]
    fn expired_ticket_is_rejected() {
        let store = WsTicketStore::new(Duration::from_millis(1));
        let (ticket, _) = store.issue(user("student"));
        std::thread::sleep(Duration::from_millis(10));

        assert!(store.redeem(&ticket).is_none());
        assert_eq!(store.len(), 0);
    }

    #[test]
    fn unknown_ticket_is_rejected() {
        let store = WsTicketStore::new(Duration::from_secs(60));
        assert!(store.redeem("not-a-ticket").is_none());
    }
}
