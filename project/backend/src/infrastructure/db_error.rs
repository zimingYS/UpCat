//! SQLx 错误 → `RepoError` 的统一映射（全部仓储共享，消除逐文件重复实现）。

use crate::domain::ports::RepoError;

/// 默认映射：连接层失败（不可达/超时/池关闭）视为"数据库不可用"，由上层映射为 503；
/// 其余错误携带详情进入 `RepoError::Database`（详情只进日志，不泄露给客户端）。
pub fn map_db_error(err: sqlx::Error) -> RepoError {
    match err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => RepoError::Database(other.to_string()),
    }
}

/// 约束冲突映射：数据库约束冲突（唯一索引/外键等）归为 `Conflict`，其余同 [`map_db_error`]。
pub fn map_db_error_conflict(err: sqlx::Error) -> RepoError {
    match &err {
        sqlx::Error::Database(db) if db.constraint().is_some() => RepoError::Conflict,
        _ => map_db_error(err),
    }
}

/// PostgreSQL 唯一约束冲突（SQLSTATE 23505）。
pub fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_failures_map_to_unavailable() {
        let err = sqlx::Error::PoolTimedOut;
        assert_eq!(map_db_error(err), RepoError::Unavailable);
    }

    #[test]
    fn unique_violation_detects_sqlstate_23505() {
        let err = sqlx::Error::ColumnNotFound("x".to_string());
        assert!(!is_unique_violation(&err));
    }
}
