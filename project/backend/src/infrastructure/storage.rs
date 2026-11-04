//! 受控本地文件存储与 SHA-256 哈希实现。
//!
//! 安全边界：key 只允许服务端生成的相对路径；读写前校验字符集与 `..`，拒绝绝对路径；
//! 落盘采用"临时文件 → rename"，失败即删；不对外暴露绝对路径。

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::domain::ports::{DocumentHasher, DocumentStorage, StorageError};

/// 本地目录存储（`STORAGE_ROOT` 之下）。
#[derive(Debug, Clone)]
pub struct LocalDocumentStorage {
    root: PathBuf,
}

impl LocalDocumentStorage {
    /// 创建存储目录（失败仅告警，上传时会再次返回可读错误）。
    pub fn new(root: impl Into<String>) -> Self {
        let root = PathBuf::from(root.into());
        for sub in ["documents", "tmp"] {
            if let Err(err) = std::fs::create_dir_all(root.join(sub)) {
                tracing::warn!(error = %err, sub = sub, "无法创建存储目录");
            }
        }
        // 规范化根目录，避免 Windows `\\?\` 前缀导致的包含判断误判。
        let root = std::fs::canonicalize(&root).unwrap_or(root);
        harden_dir(&root);
        Self { root }
    }

    fn resolve(&self, key: &str) -> Result<PathBuf, StorageError> {
        if key.is_empty()
            || key.starts_with('/')
            || key.contains("..")
            || key.contains('\\')
            || !key
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '_' | '.' | '-'))
        {
            return Err(StorageError::InvalidKey);
        }

        let path = self.root.join(key);
        let root = self
            .root
            .canonicalize()
            .unwrap_or_else(|_| self.root.clone());
        if let Ok(canonical) = path.canonicalize() {
            if !canonical.starts_with(&root) {
                return Err(StorageError::InvalidKey);
            }
        } else if !path.starts_with(&root) {
            return Err(StorageError::InvalidKey);
        }
        Ok(path)
    }
}

#[async_trait]
impl DocumentStorage for LocalDocumentStorage {
    async fn put(&self, key: &str, bytes: &[u8]) -> Result<(), StorageError> {
        let path = self.resolve(key)?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|_| StorageError::Io)?;
        }
        let tmp = path.with_file_name(format!("{}.part", Uuid::new_v4()));
        tokio::fs::write(&tmp, bytes)
            .await
            .map_err(|_| StorageError::Io)?;
        if tokio::fs::rename(&tmp, &path).await.is_err() {
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err(StorageError::Io);
        }
        harden_file(&path);
        Ok(())
    }

    async fn read(&self, key: &str) -> Result<Vec<u8>, StorageError> {
        let path = self.resolve(key)?;
        tokio::fs::read(path).await.map_err(|_| StorageError::Io)
    }

    async fn delete(&self, key: &str) -> Result<(), StorageError> {
        let path = self.resolve(key)?;
        match tokio::fs::remove_file(path).await {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(StorageError::Io),
        }
    }
}

/// 基于 `sha2` 的 SHA-256 十六进制摘要。
#[derive(Debug, Clone, Copy, Default)]
pub struct Sha256Hasher;

impl DocumentHasher for Sha256Hasher {
    fn sha256_hex(&self, bytes: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        format!("{:x}", hasher.finalize())
    }
}

fn harden_dir(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = std::fs::metadata(path) {
            let mut perms = metadata.permissions();
            perms.set_mode(0o700);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

fn harden_file(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = std::fs::metadata(path) {
            let mut perms = metadata.permissions();
            perms.set_mode(0o600);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("campuslife_{tag}_{}", Uuid::new_v4()))
    }

    #[tokio::test]
    async fn put_read_delete_round_trip() {
        let root = temp_root("storage");
        let storage = LocalDocumentStorage::new(root.to_string_lossy().to_string());
        storage
            .put("documents/2026/11/a.md", b"# hello")
            .await
            .expect("put");
        let bytes = storage.read("documents/2026/11/a.md").await.expect("read");
        assert_eq!(bytes, b"# hello");
        storage
            .delete("documents/2026/11/a.md")
            .await
            .expect("delete");
        assert!(storage.read("documents/2026/11/a.md").await.is_err());
        let _ = tokio::fs::remove_dir_all(root).await;
    }

    #[tokio::test]
    async fn traversal_and_absolute_keys_are_rejected() {
        let root = temp_root("storage_bad");
        let storage = LocalDocumentStorage::new(root.to_string_lossy().to_string());
        for key in [
            "../escape.md",
            "/etc/passwd",
            "documents/../../x",
            "bad key.md",
        ] {
            assert_eq!(storage.put(key, b"x").await, Err(StorageError::InvalidKey));
        }
        let _ = tokio::fs::remove_dir_all(root).await;
    }

    #[test]
    fn sha256_matches_known_vector() {
        let digest = Sha256Hasher.sha256_hex(b"abc");
        assert_eq!(
            digest,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
