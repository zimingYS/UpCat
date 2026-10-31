//! 不透明会话令牌：高熵签发 + 确定性不可逆指纹。
//!
//! 受限于"除 argon2 外不得新增 crate"，指纹使用 argon2（Argon2id）配合固定盐计算，
//! 保证同一令牌得到相同指纹（可用于查表），且不可逆。

use argon2::{Algorithm, Argon2, Params, Version};
use uuid::Uuid;

use crate::domain::ports::{PortError, TokenService};

/// 指纹专用参数（轻量：固定盐 + 低代价，避免每次请求过重）。
const FINGERPRINT_MEMORY_KIB: u32 = 4_096;
const FINGERPRINT_ITERATIONS: u32 = 1;
const FINGERPRINT_PARALLELISM: u32 = 1;
const FINGERPRINT_SALT: &[u8] = b"campuslife-session-fingerprint-v1";
const TOKEN_HEX_LEN: usize = 64;

/// uuid v4 生成的不透明令牌实现。
pub struct OpaqueTokenService;

impl OpaqueTokenService {
    pub fn new() -> Self {
        Self
    }
}

impl Default for OpaqueTokenService {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenService for OpaqueTokenService {
    fn issue(&self) -> String {
        // 两个 uuid v4（simple）拼接：128 hex 字符，约 244 位熵。
        format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
    }

    fn fingerprint(&self, token: &str) -> Result<String, PortError> {
        let params = Params::new(
            FINGERPRINT_MEMORY_KIB,
            FINGERPRINT_ITERATIONS,
            FINGERPRINT_PARALLELISM,
            None,
        )
        .map_err(|err| PortError::Failure(err.to_string()))?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut out = [0u8; 32];
        argon2
            .hash_password_into(token.as_bytes(), FINGERPRINT_SALT, &mut out)
            .map_err(|err| PortError::Failure(err.to_string()))?;
        Ok(to_hex(&out))
    }

    fn is_well_formed(&self, token: &str) -> bool {
        token.len() == TOKEN_HEX_LEN && token.bytes().all(|byte| byte.is_ascii_hexdigit())
    }
}

fn to_hex(bytes: &[u8]) -> String {
    let mut rendered = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        rendered.push_str(&format!("{byte:02x}"));
    }
    rendered
}

#[cfg(test)]
mod tests {
    use super::*;

    fn service() -> OpaqueTokenService {
        OpaqueTokenService::new()
    }

    #[test]
    fn issued_token_is_well_formed_and_unique() {
        let service = service();
        let first = service.issue();
        let second = service.issue();
        assert!(service.is_well_formed(&first));
        assert_ne!(first, second);
    }

    #[test]
    fn fingerprint_is_deterministic_and_not_raw_token() {
        let service = service();
        let token = service.issue();
        let a = service.fingerprint(&token).unwrap();
        let b = service.fingerprint(&token).unwrap();
        assert_eq!(a, b);
        assert_ne!(a, token);
    }

    #[test]
    fn different_tokens_have_different_fingerprints() {
        let service = service();
        let a = service.fingerprint(&service.issue()).unwrap();
        let b = service.fingerprint(&service.issue()).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn malformed_tokens_are_rejected() {
        let service = service();
        assert!(!service.is_well_formed("not-a-token"));
        assert!(!service.is_well_formed(""));
    }
}
