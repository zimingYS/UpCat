//! 资讯文章仓储实现（sqlx）。
//!
//! 数据表：`articles`（正文与状态）、`article_tags` + `tags`（分类，kind='article_category'）。

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::article::{
    ArticleFilter, ArticleInput, ArticleRecord, ArticleRepo, ArticleStats,
};
use crate::domain::ports::{RepoError, RepoResult};

/// 文章仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxArticleRepo {
    pool: Option<PgPool>,
}

impl SqlxArticleRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

fn pool_or_unavailable(pool: &Option<PgPool>) -> RepoResult<&PgPool> {
    pool.as_ref().ok_or(RepoError::Unavailable)
}

fn map_db_error(err: sqlx::Error) -> RepoError {
    match &err {
        sqlx::Error::Database(db) if db.constraint().is_some() => RepoError::Conflict,
        _ => RepoError::Database(err.to_string()),
    }
}

/// 列表 SQL（静态字符串：sqlx 不接受运行时拼接的 SQL，避免注入面）。
/// 署名优先级：笔名 > 账号显示名 > 账号名（发布老师展示口径三端一致）。
const LIST_SQL: &str = "SELECT a.id, a.title, a.summary, a.content, a.cover_url, a.status, \
        cat.slug, cat.name, a.author_id, \
        COALESCE(NULLIF(a.author_name, ''), NULLIF(u.display_name, ''), u.username) AS author_name, \
        a.views_count, \
        a.published_at, a.created_at, a.updated_at \
 FROM articles a \
 JOIN users u ON u.id = a.author_id \
 LEFT JOIN LATERAL ( \
     SELECT t.slug, t.name FROM article_tags at \
     JOIN tags t ON t.id = at.tag_id \
     WHERE at.article_id = a.id AND t.kind = 'article_category' \
     ORDER BY t.sort, t.name LIMIT 1 \
 ) cat ON true \
 WHERE ($1::text IS NULL OR a.title ILIKE '%' || $1 || '%' \
        OR a.summary ILIKE '%' || $1 || '%') \
   AND ($2::text IS NULL OR a.status = $2) \
   AND ($3::text IS NULL OR EXISTS ( \
        SELECT 1 FROM article_tags at2 \
        JOIN tags t2 ON t2.id = at2.tag_id \
        WHERE at2.article_id = a.id AND t2.kind = 'article_category' AND t2.slug = $3)) \
 ORDER BY a.created_at DESC LIMIT $4 OFFSET $5";

/// 计数 SQL（与 `LIST_SQL` 的 WHERE 完全一致，改条件时两处同步）。
const COUNT_SQL: &str = "SELECT COUNT(*)::bigint FROM articles a \
 WHERE ($1::text IS NULL OR a.title ILIKE '%' || $1 || '%' \
        OR a.summary ILIKE '%' || $1 || '%') \
   AND ($2::text IS NULL OR a.status = $2) \
   AND ($3::text IS NULL OR EXISTS ( \
        SELECT 1 FROM article_tags at2 \
        JOIN tags t2 ON t2.id = at2.tag_id \
        WHERE at2.article_id = a.id AND t2.kind = 'article_category' AND t2.slug = $3))";

/// 详情 SQL。
const FIND_SQL: &str = "SELECT a.id, a.title, a.summary, a.content, a.cover_url, a.status, \
        cat.slug, cat.name, a.author_id, \
        COALESCE(NULLIF(a.author_name, ''), NULLIF(u.display_name, ''), u.username) AS author_name, \
        a.views_count, \
        a.published_at, a.created_at, a.updated_at \
 FROM articles a \
 JOIN users u ON u.id = a.author_id \
 LEFT JOIN LATERAL ( \
     SELECT t.slug, t.name FROM article_tags at \
     JOIN tags t ON t.id = at.tag_id \
     WHERE at.article_id = a.id AND t.kind = 'article_category' \
     ORDER BY t.sort, t.name LIMIT 1 \
 ) cat ON true \
 WHERE a.id = $1";

type ArticleRow = (
    Uuid,
    String,
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    Uuid,
    String,
    i64,
    Option<chrono::DateTime<chrono::Utc>>,
    chrono::DateTime<chrono::Utc>,
    chrono::DateTime<chrono::Utc>,
);

fn to_record(row: ArticleRow) -> ArticleRecord {
    let (
        id,
        title,
        summary,
        content,
        cover_url,
        status,
        category,
        category_name,
        author_id,
        author_name,
        views_count,
        published_at,
        created_at,
        updated_at,
    ) = row;
    ArticleRecord {
        id,
        title,
        summary,
        content,
        cover_url,
        status,
        category,
        category_name,
        author_id,
        author_name,
        views_count,
        published_at,
        created_at,
        updated_at,
    }
}

#[async_trait::async_trait]
impl ArticleRepo for SqlxArticleRepo {
    async fn list(&self, filter: &ArticleFilter) -> RepoResult<Vec<ArticleRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, ArticleRow>(LIST_SQL)
            .bind(filter.keyword.as_deref())
            .bind(filter.status.as_deref())
            .bind(filter.category.as_deref())
            .bind(i64::from(filter.page_size))
            .bind(i64::from(filter.page.saturating_sub(1)) * i64::from(filter.page_size))
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows.into_iter().map(to_record).collect())
    }

    async fn count(&self, filter: &ArticleFilter) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let total = sqlx::query_scalar::<_, i64>(COUNT_SQL)
            .bind(filter.keyword.as_deref())
            .bind(filter.status.as_deref())
            .bind(filter.category.as_deref())
            .fetch_one(pool)
            .await
            .map_err(map_db_error)?;
        Ok(total)
    }

    async fn find(&self, id: Uuid) -> RepoResult<Option<ArticleRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, ArticleRow>(FIND_SQL)
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(to_record))
    }

    async fn create(
        &self,
        author_id: Uuid,
        author_name: &str,
        input: &ArticleInput,
        status: &str,
    ) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO articles (author_id, author_name, title, summary, content, cover_url, status, published_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, \
                     CASE WHEN $7 = 'published' THEN now() END) \
             RETURNING id",
        )
        .bind(author_id)
        .bind(author_name)
        .bind(&input.title)
        .bind(&input.summary)
        .bind(&input.content)
        .bind(input.cover_url.as_deref())
        .bind(status)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        // 分类写入失败（slug 不存在）时事务回滚，不留下「文章已建但分类丢失」的脏数据。
        write_category(&mut tx, id, input.category.as_deref()).await?;
        tx.commit().await.map_err(map_db_error)?;
        Ok(id)
    }

    async fn update(&self, id: Uuid, input: &ArticleInput) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let result = sqlx::query(
            "UPDATE articles SET title = $2, summary = $3, content = $4, \
                    cover_url = $5, updated_at = now() \
             WHERE id = $1",
        )
        .bind(id)
        .bind(&input.title)
        .bind(&input.summary)
        .bind(&input.content)
        .bind(input.cover_url.as_deref())
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }

        write_category(&mut tx, id, input.category.as_deref()).await?;
        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn change_status(&self, id: Uuid, status: &str) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 首次发布才写 published_at；下架 / 重回草稿保留首次发布时间，便于统计口径稳定。
        let result = sqlx::query(
            "UPDATE articles SET status = $2, updated_at = now(), \
                    published_at = CASE WHEN $2 = 'published' THEN COALESCE(published_at, now()) \
                                        ELSE published_at END \
             WHERE id = $1",
        )
        .bind(id)
        .bind(status)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM articles WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn stats(&self) -> RepoResult<ArticleStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (i64, i64, i64, i64, i64)>(
            "SELECT COUNT(*)::bigint, \
                    COUNT(*) FILTER (WHERE status = 'published')::bigint, \
                    COUNT(*) FILTER (WHERE status = 'draft')::bigint, \
                    COUNT(*) FILTER (WHERE status = 'offline')::bigint, \
                    COALESCE(SUM(views_count), 0)::bigint \
             FROM articles",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(ArticleStats {
            total: row.0,
            published: row.1,
            draft: row.2,
            offline: row.3,
            total_views: row.4,
        })
    }

    async fn increment_views(&self, id: Uuid) -> RepoResult<i64> {
        let pool = pool_or_unavailable(&self.pool)?;
        let views: i64 = sqlx::query_scalar(
            "UPDATE articles SET views_count = views_count + 1 \
             WHERE id = $1 RETURNING views_count",
        )
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?
        .ok_or(RepoError::NotFound)?;
        Ok(views)
    }

    async fn set_category(&self, id: Uuid, slug: Option<&str>) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;
        // 文章必须存在，避免给不存在的 id 写悬挂关联。
        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM articles WHERE id = $1)")
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .map_err(map_db_error)?;
        if !exists {
            return Err(RepoError::NotFound);
        }
        write_category(&mut tx, id, slug).await?;
        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }
}

/// 在给定事务内覆盖式写入文章分类（`None` 表示清空）。
///
/// 分类 slug 必须存在于 `tags(kind='article_category')`，否则返回 `NotFound` 让调用方回滚。
async fn write_category(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    article_id: Uuid,
    slug: Option<&str>,
) -> RepoResult<()> {
    sqlx::query("DELETE FROM article_tags WHERE article_id = $1")
        .bind(article_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;

    let Some(slug) = slug else {
        return Ok(());
    };

    let tag_id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM tags WHERE kind = 'article_category' AND slug = $1")
            .bind(slug)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;
    let Some(tag_id) = tag_id else {
        return Err(RepoError::NotFound);
    };

    sqlx::query(
        "INSERT INTO article_tags (article_id, tag_id) VALUES ($1, $2) \
         ON CONFLICT (article_id, tag_id) DO NOTHING",
    )
    .bind(article_id)
    .bind(tag_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(())
}
