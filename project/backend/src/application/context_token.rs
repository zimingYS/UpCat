//! 用户上下文令牌（`docs/AI泛化能力设计.md` §10.7）。
//!
//! 问题：内网工具只有服务级 `INTERNAL_TOKEN`（全局共享），Python 若在 body 里
//! 传任意 `user_id` 就能读任意学生数据——AI 服务被攻破或提示词注入诱导工具调用时，
//! 就是横向越权。
//!
//! 方案：Rust 在处理 `chat/stream` 时签发**短时**令牌，Python 原样透传到
//! `X-Context-Token`；内网工具验签后只认令牌里的 `uid`，body 里的用户标识一律忽略。
//!
//! 格式：`base64url(payload_json) + "." + base64url(HMAC-SHA256(secret, payload_json))`
//! - `payload = {uid, roles, exp, jti}`，`exp` 默认 60s，只够一次会话内多次工具调用；
//! - 签名密钥取 `INTERNAL_TOKEN`（双侧同源），未配置时令牌功能整体不可用（内网工具也会 503）。

use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// 令牌载荷：只放鉴权必需字段，不放任何业务数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextClaims {
    /// 用户 id（唯一可信的用户身份来源）。
    pub uid: String,
    /// 角色列表（student / teacher / admin）。
    pub roles: Vec<String>,
    /// 过期时间（unix 秒）。
    pub exp: u64,
    /// 一次性标识，便于在审计日志里把多次工具调用串起来。
    pub jti: String,
}

/// 验签失败原因（内部诊断用，不回显给模型）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextTokenError {
    Malformed,
    BadSignature,
    Expired,
}

impl ContextTokenError {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Malformed => "malformed",
            Self::BadSignature => "bad_signature",
            Self::Expired => "expired",
        }
    }
}

/// 签发用户上下文令牌。
pub fn sign(secret: &str, uid: &str, roles: &[String], ttl_seconds: u64, jti: &str) -> String {
    let exp = now_seconds() + ttl_seconds.max(1);
    let claims = ContextClaims {
        uid: uid.to_string(),
        roles: roles.to_vec(),
        exp,
        jti: jti.to_string(),
    };
    let payload = serde_json::to_vec(&claims).unwrap_or_default();
    let signature = hmac_sha256(secret.as_bytes(), &payload);
    format!("{}.{}", B64.encode(&payload), B64.encode(signature))
}

/// 验签并解出载荷；`exp` 过期、签名不符、结构损坏都返回错误。
pub fn verify(secret: &str, token: &str) -> Result<ContextClaims, ContextTokenError> {
    let (payload_b64, signature_b64) = token.split_once('.').ok_or(ContextTokenError::Malformed)?;
    let payload = B64
        .decode(payload_b64)
        .map_err(|_| ContextTokenError::Malformed)?;
    let signature = B64
        .decode(signature_b64)
        .map_err(|_| ContextTokenError::Malformed)?;
    let expected = hmac_sha256(secret.as_bytes(), &payload);
    if !constant_time_eq(&signature, &expected) {
        return Err(ContextTokenError::BadSignature);
    }
    let claims: ContextClaims =
        serde_json::from_slice(&payload).map_err(|_| ContextTokenError::Malformed)?;
    if claims.exp <= now_seconds() {
        return Err(ContextTokenError::Expired);
    }
    Ok(claims)
}

/// 等长异或比较：不因首个不同字节提前返回。
fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right)
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

/// HMAC-SHA256（RFC 2104）。直接用 sha2 实现，避免为一次签名引入新依赖。
fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut block_key = [0u8; BLOCK];
    if key.len() > BLOCK {
        block_key[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block_key[..key.len()].copy_from_slice(key);
    }
    let mut inner_pad = [0x36u8; BLOCK];
    let mut outer_pad = [0x5cu8; BLOCK];
    for index in 0..BLOCK {
        inner_pad[index] ^= block_key[index];
        outer_pad[index] ^= block_key[index];
    }
    let mut inner = Sha256::new();
    inner.update(inner_pad);
    inner.update(message);
    let inner_digest = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(outer_pad);
    outer.update(inner_digest);
    let mut out = [0u8; 32];
    out.copy_from_slice(&outer.finalize());
    out
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_then_verify_roundtrips() {
        let token = sign("secret", "u-1", &["student".into()], 60, "jti-1");
        let claims = verify("secret", &token).expect("应验签通过");
        assert_eq!(claims.uid, "u-1");
        assert_eq!(claims.roles, vec!["student".to_string()]);
        assert_eq!(claims.jti, "jti-1");
    }

    #[test]
    fn tampered_payload_is_rejected() {
        let token = sign("secret", "u-1", &["student".into()], 60, "jti-1");
        let (_, signature) = token.split_once('.').unwrap();
        let forged = format!(
            "{}.{}",
            B64.encode(r#"{"uid":"u-2","roles":["admin"],"exp":9999999999,"jti":"x"}"#),
            signature
        );
        assert_eq!(
            verify("secret", &forged),
            Err(ContextTokenError::BadSignature)
        );
    }

    #[test]
    fn wrong_secret_is_rejected() {
        let token = sign("secret", "u-1", &["student".into()], 60, "jti-1");
        assert_eq!(
            verify("other", &token),
            Err(ContextTokenError::BadSignature)
        );
    }

    #[test]
    fn expired_token_is_rejected() {
        let claims = ContextClaims {
            uid: "u-1".into(),
            roles: vec!["student".into()],
            exp: 1,
            jti: "jti-1".into(),
        };
        let payload = serde_json::to_vec(&claims).unwrap();
        let signature = hmac_sha256(b"secret", &payload);
        let token = format!("{}.{}", B64.encode(&payload), B64.encode(signature));
        assert_eq!(verify("secret", &token), Err(ContextTokenError::Expired));
    }

    #[test]
    fn hmac_matches_rfc4231_vector() {
        // RFC 4231 Test Case 1：key=0x0b*20, data="Hi There"
        let key = [0x0bu8; 20];
        let digest = hmac_sha256(&key, b"Hi There");
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            hex,
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }
}
