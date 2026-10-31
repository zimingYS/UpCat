//! Argon2id 密码哈希适配（argon2 0.6 / password-hash 0.6）。

use argon2::{Algorithm, Argon2, Params, PasswordHash, PasswordHasher, PasswordVerifier, Version};

use crate::config::AppConfig;
use crate::domain::ports::{PasswordHasher as PasswordHasherPort, PortError};

/// 基于 argon2（Argon2id）的密码哈希实现。
pub struct Argon2PasswordHasher {
    params: Params,
}

impl Argon2PasswordHasher {
    pub fn from_config(config: &AppConfig) -> Self {
        let params = Params::new(
            config.auth_argon2_memory_kib,
            config.auth_argon2_iterations,
            config.auth_argon2_parallelism,
            None,
        )
        .unwrap_or_default();
        Self { params }
    }

    fn argon2(&self) -> Argon2<'static> {
        Argon2::new(Algorithm::Argon2id, Version::V0x13, self.params.clone())
    }
}

impl PasswordHasherPort for Argon2PasswordHasher {
    fn hash(&self, password: &str) -> Result<String, PortError> {
        // argon2 0.6 的 `hash_password` 会自动生成随机盐。
        self.argon2()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|_| PortError::Failure("failed to hash password".to_string()))
    }

    fn verify(&self, password: &str, hash: &str) -> Result<bool, PortError> {
        let parsed = match PasswordHash::new(hash) {
            Ok(parsed) => parsed,
            // 哈希格式非法视为校验失败，不得导致 500。
            Err(_) => return Err(PortError::InvalidHash),
        };
        Ok(self
            .argon2()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hasher() -> Argon2PasswordHasher {
        let config = AppConfig::from_vars(|key| {
            (key == "DATABASE_URL").then(|| "postgres://demo:demo@localhost:5432/demo".to_string())
        })
        .unwrap();
        Argon2PasswordHasher::from_config(&config)
    }

    #[test]
    fn hash_is_argon2id_with_salt_and_verifiable() {
        let hasher = hasher();
        let hash = hasher.hash("correct horse").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(hasher.verify("correct horse", &hash).unwrap());
        assert!(!hasher.verify("wrong password", &hash).unwrap());
    }

    #[test]
    fn same_password_produces_different_hashes() {
        let hasher = hasher();
        let first = hasher.hash("same").unwrap();
        let second = hasher.hash("same").unwrap();
        assert_ne!(first, second);
    }

    #[test]
    fn invalid_hash_format_is_rejected() {
        let hasher = hasher();
        assert_eq!(
            hasher.verify("pw", "not-a-phc-hash"),
            Err(PortError::InvalidHash)
        );
    }
}
