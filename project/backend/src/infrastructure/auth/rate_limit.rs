//! 登录安全限流（D-04）：用户名失败锁定 + 验证码 IP 限频。
//!
//! 进程内存实现，重启清零——对演示/单机部署足够；多副本部署需换共享存储。
//! 惰性清理过期窗口，避免 Map 无界增长。

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// 连续失败锁定策略。
struct FailState {
    /// 当前窗口起点与失败次数。
    window_start: Instant,
    count: u32,
    /// 锁定截止时刻（Some = 账号锁定中）。
    locked_until: Option<Instant>,
}

/// 验证码限频窗口。
struct HitWindow {
    start: Instant,
    count: u32,
}

/// 登录/验证码限流器。
pub struct AuthRateLimiter {
    fail_window: Duration,
    max_fails: u32,
    lockout: Duration,
    captcha_window: Duration,
    max_captcha: u32,
    failures: Mutex<HashMap<String, FailState>>,
    captcha_hits: Mutex<HashMap<String, HitWindow>>,
}

impl Default for AuthRateLimiter {
    fn default() -> Self {
        // 15 分钟内 5 次失败 → 锁定 15 分钟；同一 IP 每分钟最多 10 张验证码。
        Self::new(
            Duration::from_secs(15 * 60),
            5,
            Duration::from_secs(15 * 60),
            Duration::from_secs(60),
            10,
        )
    }
}

impl AuthRateLimiter {
    pub fn new(
        fail_window: Duration,
        max_fails: u32,
        lockout: Duration,
        captcha_window: Duration,
        max_captcha: u32,
    ) -> Self {
        Self {
            fail_window,
            max_fails,
            lockout,
            captcha_window,
            max_captcha,
            failures: Mutex::new(HashMap::new()),
            captcha_hits: Mutex::new(HashMap::new()),
        }
    }

    /// 登录前置检查：账号锁定中返回 `Err(锁定剩余秒数)`。
    pub fn check_login(&self, username: &str) -> Result<(), u64> {
        let now = Instant::now();
        let mut map = self.failures.lock().expect("poisoned");
        let key = username.to_lowercase();
        if let Some(state) = map.get_mut(&key) {
            if let Some(until) = state.locked_until {
                if now < until {
                    let remain = (until - now).as_secs().max(1);
                    return Err(remain);
                }
                // 锁定已过期：重置，允许重新尝试
                state.locked_until = None;
                state.count = 0;
                state.window_start = now;
            }
        } else {
            // 惰性清理：顺手清掉超窗的旧项，防 Map 无界增长
            map.retain(|_, s| {
                s.locked_until
                    .map(|u| u > now)
                    .unwrap_or_else(|| now.duration_since(s.window_start) < self.fail_window * 4)
            });
        }
        Ok(())
    }

    /// 记录一次登录失败；达到阈值则锁定账号。
    pub fn record_login_failure(&self, username: &str) {
        let now = Instant::now();
        let mut map = self.failures.lock().expect("poisoned");
        let key = username.to_lowercase();
        let state = map.entry(key).or_insert(FailState {
            window_start: now,
            count: 0,
            locked_until: None,
        });
        if now.duration_since(state.window_start) > self.fail_window {
            state.window_start = now;
            state.count = 0;
        }
        state.count += 1;
        if state.count >= self.max_fails {
            state.locked_until = Some(now + self.lockout);
        }
    }

    /// 登录成功：清空失败计数。
    pub fn record_login_success(&self, username: &str) {
        let mut map = self.failures.lock().expect("poisoned");
        map.remove(&username.to_lowercase());
    }

    /// 验证码限频：同一 IP 超过窗口上限返回 `Err(剩余秒数)`。
    pub fn check_captcha(&self, ip: &str) -> Result<(), u64> {
        let now = Instant::now();
        let mut map = self.captcha_hits.lock().expect("poisoned");
        map.retain(|_, w| now.duration_since(w.start) < self.captcha_window * 4);
        let win = map.entry(ip.to_string()).or_insert(HitWindow {
            start: now,
            count: 0,
        });
        if now.duration_since(win.start) > self.captcha_window {
            win.start = now;
            win.count = 0;
        }
        win.count += 1;
        if win.count > self.max_captcha {
            let remain = (self.captcha_window - now.duration_since(win.start))
                .as_secs()
                .max(1);
            return Err(remain);
        }
        Ok(())
    }
}

/// 从请求头提取客户端 IP（代理场景取 X-Forwarded-For / X-Real-IP，兜底 unknown）。
/// 限流键精度有限，但对防脚本刷验证码足够。
pub fn client_ip(headers: &axum::http::HeaderMap) -> String {
    if let Some(v) = headers.get("x-forwarded-for")
        && let Ok(s) = v.to_str()
        && let Some(first) = s.split(',').next()
        && !first.trim().is_empty()
    {
        return first.trim().to_string();
    }
    if let Some(v) = headers.get("x-real-ip")
        && let Ok(s) = v.to_str()
        && !s.trim().is_empty()
    {
        return s.trim().to_string();
    }
    "unknown".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limiter() -> AuthRateLimiter {
        AuthRateLimiter::new(
            Duration::from_millis(200),
            3,
            Duration::from_millis(300),
            Duration::from_millis(200),
            2,
        )
    }

    #[test]
    fn login_locks_after_max_failures() {
        let l = limiter();
        assert!(l.check_login("alice").is_ok());
        l.record_login_failure("alice");
        l.record_login_failure("alice");
        assert!(l.check_login("alice").is_ok(), "2 fails < 3, still ok");
        l.record_login_failure("alice");
        assert!(l.check_login("alice").is_err(), "3rd fail must lock");
        // 大小写不敏感：同一账号
        assert!(l.check_login("ALICE").is_err());
    }

    #[test]
    fn login_success_resets_counter() {
        let l = limiter();
        l.record_login_failure("bob");
        l.record_login_failure("bob");
        l.record_login_success("bob");
        assert!(l.check_login("bob").is_ok());
    }

    #[test]
    fn lockout_expires() {
        let l = limiter();
        for _ in 0..3 {
            l.record_login_failure("carol");
        }
        assert!(l.check_login("carol").is_err());
        std::thread::sleep(Duration::from_millis(350));
        assert!(l.check_login("carol").is_ok(), "lockout must expire");
    }

    #[test]
    fn captcha_rate_limited_per_ip() {
        let l = limiter();
        assert!(l.check_captcha("1.1.1.1").is_ok());
        assert!(l.check_captcha("1.1.1.1").is_ok());
        assert!(
            l.check_captcha("1.1.1.1").is_err(),
            "3rd within window rejected"
        );
        assert!(l.check_captcha("2.2.2.2").is_ok(), "other ip unaffected");
    }
}
