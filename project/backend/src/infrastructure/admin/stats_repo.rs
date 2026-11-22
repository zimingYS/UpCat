//! 管理端大盘聚合仓储（SQLx 运行时 API）。
//!
//! 只读、无事务；`db=None` 或连接失败统一 `RepoError::Unavailable`（上层 503）。
//! 所有聚合固定口径，不加任何"演示兜底数字"，避免大盘出现假数据。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::stats::{
    AdminOverview, ApplicationStats, CategoryCount, JobStats, KnowledgeStats, OutcomeStats,
    RecentDocument, StatsRepo, UserStats,
};

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepoError::Unavailable
        }
        other => RepoError::Database(other.to_string()),
    }
}

#[derive(Clone)]
pub struct SqlxStatsRepo {
    pool: Option<PgPool>,
}

impl SqlxStatsRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl StatsRepo for SqlxStatsRepo {
    async fn overview(&self) -> RepoResult<AdminOverview> {
        let pool = pool_or_unavailable(&self.pool)?;

        let (u_total, u_students, u_teachers, u_admins, u_active): (i64, i64, i64, i64, i64) =
            sqlx::query_as(
                "SELECT COUNT(*),
                        COUNT(*) FILTER (WHERE role = 'student'),
                        COUNT(*) FILTER (WHERE role = 'teacher'),
                        COUNT(*) FILTER (WHERE role = 'admin'),
                        COUNT(*) FILTER (WHERE status = 'active')
                 FROM users",
            )
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;

        let (j_total, j_published, j_draft, j_closed): (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT COUNT(*),
                    COUNT(*) FILTER (WHERE status = 'published'),
                    COUNT(*) FILTER (WHERE status = 'draft'),
                    COUNT(*) FILTER (WHERE status = 'closed')
             FROM jobs",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let (k_docs, k_chunks, k_pending, k_embedded): (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM documents),
                    (SELECT COUNT(*) FROM document_chunks WHERE superseded_at IS NULL),
                    (SELECT COUNT(*) FROM documents WHERE publish_status = 'pending_review'),
                    (SELECT COUNT(*) FROM document_chunks
                     WHERE superseded_at IS NULL AND embedding IS NOT NULL)",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let (a_total, a_submitted, a_screening, a_interview, a_offer, a_accepted, a_rejected): (
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
        ) = sqlx::query_as(
            "SELECT COUNT(*),
                    COUNT(*) FILTER (WHERE status = 'submitted'),
                    COUNT(*) FILTER (WHERE status = 'screening'),
                    COUNT(*) FILTER (WHERE status = 'interview'),
                    COUNT(*) FILTER (WHERE status = 'offer'),
                    COUNT(*) FILTER (WHERE status = 'accepted'),
                    COUNT(*) FILTER (WHERE status IN ('rejected', 'withdrawn'))
             FROM applications",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        // 去向构成：career_outcomes 每个学生最多一条（student_id 唯一）
        let (o_total, o_employment, o_study, o_hunting, o_pending): (i64, i64, i64, i64, i64) =
            sqlx::query_as(
                "SELECT COUNT(*),
                        COUNT(*) FILTER (WHERE kind = 'employment'),
                        COUNT(*) FILTER (WHERE kind = 'further_study'),
                        COUNT(*) FILTER (WHERE kind = 'job_hunting'),
                        COUNT(*) FILTER (WHERE status = 'pending')
                 FROM career_outcomes",
            )
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;

        let categories: Vec<(String, i64)> = sqlx::query_as(
            "SELECT t.name, COUNT(DISTINCT j.id) AS job_count
             FROM tags t
             JOIN job_tags jt ON jt.tag_id = t.id
             JOIN jobs j ON j.id = jt.job_id
             WHERE t.kind = 'job_category'
             GROUP BY t.name
             ORDER BY job_count DESC, t.name
             LIMIT 10",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let recent: Vec<(Uuid, String, String, DateTime<Utc>)> = sqlx::query_as(
            "SELECT id, title, publish_status, created_at
             FROM documents
             ORDER BY created_at DESC
             LIMIT 5",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(AdminOverview {
            users: UserStats {
                total: u_total,
                students: u_students,
                teachers: u_teachers,
                admins: u_admins,
                active: u_active,
            },
            jobs: JobStats {
                total: j_total,
                published: j_published,
                draft: j_draft,
                closed: j_closed,
            },
            knowledge: KnowledgeStats {
                documents: k_docs,
                chunks: k_chunks,
                pending_review: k_pending,
                embedded_chunks: k_embedded,
            },
            applications: ApplicationStats {
                total: a_total,
                submitted: a_submitted,
                screening: a_screening,
                interview: a_interview,
                offer: a_offer,
                accepted: a_accepted,
                rejected: a_rejected,
            },
            outcomes: OutcomeStats {
                total: o_total,
                employment: o_employment,
                further_study: o_study,
                job_hunting: o_hunting,
                pending_review: o_pending,
            },
            job_categories: categories
                .into_iter()
                .map(|(name, count)| CategoryCount { name, count })
                .collect(),
            recent_documents: recent
                .into_iter()
                .map(|(id, title, publish_status, created_at)| RecentDocument {
                    id,
                    title,
                    publish_status,
                    created_at,
                })
                .collect(),
        })
    }
}
