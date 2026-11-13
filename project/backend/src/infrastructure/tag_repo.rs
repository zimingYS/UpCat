//! 标签仓储实现（sqlx）。
//!
//! 数据表：`tags`（标签字典）、`institution_tags`（院校-标签关联）。

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::tag::{Tag, TagChip, TagRepo, UpsertTag};

/// 标签仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxTagRepo {
    pool: Option<PgPool>,
}

impl SqlxTagRepo {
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

#[async_trait::async_trait]
impl TagRepo for SqlxTagRepo {
    /// 标签列表（含引用计数）。
    ///
    /// 引用统计口径：
    /// - `institution_tag`：institution_tags 关联表
    /// - `job_category`：job_tags 关联表
    /// - `article_category`：article_tags 关联表
    /// - `level`：institutions.level 存的是对应标签 slug
    /// - `grade` / `class` / `major`：student_profiles 文本列按标签 name 匹配
    /// - `skill`：student_profiles.skill_tags（slug 数组）包含标签 slug
    async fn list_tags(&self, include_disabled: bool, kind: Option<&str>) -> RepoResult<Vec<Tag>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                String,
                String,
                String,
                i32,
                bool,
                Option<String>,
                i64,
            ),
        >(
            "SELECT t.id, t.name, t.slug, t.kind, t.color, t.sort, t.enabled, t.remark, \
                    COALESCE(cnt.n, 0)::bigint AS usage \
             FROM tags t \
             LEFT JOIN ( \
                 SELECT tag_id, COUNT(*) AS n FROM ( \
                     SELECT tag_id FROM institution_tags \
                     UNION ALL \
                     SELECT tag_id FROM job_tags \
                     UNION ALL \
                     SELECT tag_id FROM article_tags \
                     UNION ALL \
                     SELECT tg.id FROM tags tg \
                     JOIN institutions i ON i.level = tg.slug \
                     WHERE tg.kind = 'level' \
                     UNION ALL \
                     SELECT tg.id FROM tags tg \
                     JOIN student_profiles sp ON btrim(sp.grade) = tg.name \
                     WHERE tg.kind = 'grade' AND btrim(sp.grade) <> '' \
                     UNION ALL \
                     SELECT tg.id FROM tags tg \
                     JOIN student_profiles sp ON btrim(sp.class_name) = tg.name \
                     WHERE tg.kind = 'class' AND btrim(sp.class_name) <> '' \
                     UNION ALL \
                     SELECT tg.id FROM tags tg \
                     JOIN student_profiles sp ON btrim(sp.major) = tg.name \
                     WHERE tg.kind = 'major' AND btrim(sp.major) <> '' \
                     UNION ALL \
                     SELECT tg.id FROM tags tg \
                     JOIN student_profiles sp ON tg.slug = ANY (sp.skill_tags) \
                     WHERE tg.kind = 'skill' \
                 ) refs GROUP BY tag_id \
             ) cnt ON cnt.tag_id = t.id \
             WHERE ($1 = true OR t.enabled = true) \
               AND ($2::text IS NULL OR t.kind = $2) \
             ORDER BY t.sort, t.name",
        )
        .bind(include_disabled)
        .bind(kind)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(
                |(id, name, slug, kind, color, sort, enabled, remark, usage)| Tag {
                    id,
                    name,
                    slug,
                    kind,
                    color,
                    sort,
                    enabled,
                    remark,
                    usage,
                },
            )
            .collect())
    }

    async fn create_tag(&self, cmd: &UpsertTag) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let id: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO tags (name, slug, kind, color, sort, enabled, remark) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (kind, slug) DO NOTHING RETURNING id",
        )
        .bind(&cmd.name)
        .bind(&cmd.slug)
        .bind(&cmd.kind)
        .bind(&cmd.color)
        .bind(cmd.sort)
        .bind(cmd.enabled)
        .bind(cmd.remark.as_deref())
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        id.ok_or(RepoError::Conflict)
    }

    async fn update_tag(&self, id: Uuid, cmd: &UpsertTag) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE tags SET name = $2, slug = $3, kind = $4, color = $5, sort = $6, \
                    enabled = $7, remark = $8, updated_at = now() \
             WHERE id = $1",
        )
        .bind(id)
        .bind(&cmd.name)
        .bind(&cmd.slug)
        .bind(&cmd.kind)
        .bind(&cmd.color)
        .bind(cmd.sort)
        .bind(cmd.enabled)
        .bind(cmd.remark.as_deref())
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn delete_tag(&self, id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM tags WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn set_institution_tags(&self, institution_id: Uuid, tag_ids: &[Uuid]) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 院校必须存在，避免给已删除院校写脏关联。
        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM institutions WHERE id = $1)")
                .bind(institution_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(map_db_error)?;
        if !exists {
            return Err(RepoError::NotFound);
        }

        sqlx::query("DELETE FROM institution_tags WHERE institution_id = $1")
            .bind(institution_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        for tag_id in tag_ids {
            sqlx::query(
                "INSERT INTO institution_tags (institution_id, tag_id) VALUES ($1, $2) \
                 ON CONFLICT (institution_id, tag_id) DO NOTHING",
            )
            .bind(institution_id)
            .bind(tag_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn tags_of_institution(&self, institution_id: Uuid) -> RepoResult<Vec<TagChip>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, (Uuid, String, String, String)>(
            "SELECT t.id, t.name, t.slug, t.color \
             FROM institution_tags it \
             JOIN tags t ON t.id = it.tag_id \
             WHERE it.institution_id = $1 \
             ORDER BY t.sort, t.name",
        )
        .bind(institution_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(|(id, name, slug, color)| TagChip {
                id,
                name,
                slug,
                color,
            })
            .collect())
    }
}
