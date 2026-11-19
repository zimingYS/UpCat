//! 院校专业库仓储实现（sqlx）。
//!
//! 数据表：`institutions` / `majors` / `admission_records` / `study_targets`（kind='favorite'）。
//! 收藏状态仅对学生请求有意义：`viewer_id = None` 时恒为 false。

use sqlx::PgPool;
use uuid::Uuid;

use chrono::{DateTime, Utc};

use crate::domain::institution::{
    AdmissionRecord, InstitutionAdminStats, InstitutionDetail, InstitutionFilter, InstitutionRepo,
    InstitutionSummary, MajorSummary, NewAdmission, SchoolHit, UpsertInstitution, UpsertMajor,
};
use crate::domain::ports::{RepoError, RepoResult};
use crate::domain::tag::TagChip;

/// 院校库仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxInstitutionRepo {
    pool: Option<PgPool>,
}

impl SqlxInstitutionRepo {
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

/// 批量加载院校标签（列表页一次查完，避免 N+1）。
///
/// 仅返回启用中的标签：停用标签保留历史关联但不参与展示与筛选。
async fn load_tags_for(
    pool: &PgPool,
    institution_ids: &[Uuid],
) -> RepoResult<std::collections::HashMap<Uuid, Vec<TagChip>>> {
    if institution_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let rows = sqlx::query_as::<_, (Uuid, Uuid, String, String, String)>(
        "SELECT it.institution_id, t.id, t.name, t.slug, t.color \
         FROM institution_tags it \
         JOIN tags t ON t.id = it.tag_id \
         WHERE it.institution_id = ANY($1) AND t.enabled = true \
         ORDER BY t.sort, t.name",
    )
    .bind(institution_ids.to_vec())
    .fetch_all(pool)
    .await
    .map_err(map_db_error)?;

    let mut map: std::collections::HashMap<Uuid, Vec<TagChip>> = std::collections::HashMap::new();
    for (institution_id, id, name, slug, color) in rows {
        map.entry(institution_id).or_default().push(TagChip {
            id,
            name,
            slug,
            color,
        });
    }
    Ok(map)
}

// 说明：sqlx 0.9 要求 SQL 为 &'static str（防注入审计），故"最近一年最好位次"
// 的 lateral 子查询直接内联在两条查询的字面量里，而非运行时拼接。

#[async_trait::async_trait]
impl InstitutionRepo for SqlxInstitutionRepo {
    async fn list_institutions(
        &self,
        filter: &InstitutionFilter,
        viewer_id: Option<Uuid>,
    ) -> RepoResult<(Vec<InstitutionSummary>, i64)> {
        let pool = pool_or_unavailable(&self.pool)?;
        let offset = (filter.page.max(1) - 1) * filter.page_size;
        let level = filter
            .level
            .as_deref()
            .filter(|l| !l.is_empty() && *l != "all");

        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                Option<String>,
                Option<String>,
                Option<String>,
                String,
                Option<String>,
                Option<String>,
                bool,
                Option<i32>,
                Option<i32>,
                i64,
                i64,
            ),
        >(
            "SELECT i.id, i.name, i.logo_url, i.province, i.city, i.level, i.intro, i.website, \
                    COALESCE(EXISTS( \
                        SELECT 1 FROM study_targets st \
                        WHERE st.institution_id = i.id AND st.kind = 'favorite' \
                          AND st.student_id = $4 \
                    ), false) AS favorited, \
                    best.min_rank, best.year, \
                    COALESCE(mstats.major_count, 0), COALESCE(mstats.line_groups, 0) \
             FROM institutions i \
             LEFT JOIN LATERAL ( \
                 SELECT a.min_rank, a.year \
                 FROM admission_records a \
                 JOIN majors m2 ON m2.id = a.major_id \
                 WHERE m2.institution_id = i.id AND a.min_rank IS NOT NULL \
                 ORDER BY a.year DESC, a.min_rank ASC \
                 LIMIT 1 \
             ) best ON TRUE \
             LEFT JOIN LATERAL ( \
                 SELECT COUNT(DISTINCT m.id)::bigint AS major_count, \
                        COUNT(DISTINCT (a.year, a.exam_type))::bigint AS line_groups \
                 FROM majors m \
                 LEFT JOIN admission_records a ON a.major_id = m.id \
                 WHERE m.institution_id = i.id \
             ) mstats ON TRUE \
             WHERE ($1::text IS NULL OR i.name ILIKE '%' || $1 || '%' \
                    OR i.intro ILIKE '%' || $1 || '%') \
               AND ($2::text IS NULL OR i.province = $2) \
               AND ($3::text IS NULL OR i.level = ANY(string_to_array($3, ','))) \
               AND ($7 = false OR EXISTS ( \
                   SELECT 1 FROM study_targets st2 \
                   WHERE st2.institution_id = i.id AND st2.kind = 'favorite' \
                     AND st2.student_id = $4 \
               )) \
               AND ($8::text IS NULL OR EXISTS ( \
                   SELECT 1 FROM institution_tags it2 \
                   JOIN tags tg2 ON tg2.id = it2.tag_id \
                   WHERE it2.institution_id = i.id AND tg2.slug = $8 AND tg2.enabled \
               )) \
             ORDER BY favorited DESC, i.name \
             LIMIT $5 OFFSET $6",
        )
        .bind(filter.keyword.as_deref().filter(|k| !k.trim().is_empty()))
        .bind(filter.province.as_deref().filter(|p| !p.trim().is_empty()))
        .bind(level)
        .bind(viewer_id)
        .bind(filter.page_size)
        .bind(offset)
        .bind(filter.favorite_only)
        .bind(
            filter
                .tag
                .as_deref()
                .filter(|t| !t.trim().is_empty() && *t != "all"),
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM institutions i \
             WHERE ($1::text IS NULL OR i.name ILIKE '%' || $1 || '%' \
                    OR i.intro ILIKE '%' || $1 || '%') \
               AND ($2::text IS NULL OR i.province = $2) \
               AND ($3::text IS NULL OR i.level = ANY(string_to_array($3, ','))) \
               AND ($4 = false OR EXISTS ( \
                   SELECT 1 FROM study_targets st2 \
                   WHERE st2.institution_id = i.id AND st2.kind = 'favorite' \
                     AND st2.student_id = $5 \
               )) \
               AND ($6::text IS NULL OR EXISTS ( \
                   SELECT 1 FROM institution_tags it2 \
                   JOIN tags tg2 ON tg2.id = it2.tag_id \
                   WHERE it2.institution_id = i.id AND tg2.slug = $6 AND tg2.enabled \
               ))",
        )
        .bind(filter.keyword.as_deref().filter(|k| !k.trim().is_empty()))
        .bind(filter.province.as_deref().filter(|p| !p.trim().is_empty()))
        .bind(level)
        .bind(filter.favorite_only)
        .bind(viewer_id)
        .bind(
            filter
                .tag
                .as_deref()
                .filter(|t| !t.trim().is_empty() && *t != "all"),
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        let mut items: Vec<InstitutionSummary> = rows
            .into_iter()
            .map(
                |(
                    id,
                    name,
                    logo_url,
                    province,
                    city,
                    level,
                    intro,
                    website,
                    favorited,
                    min_rank,
                    min_rank_year,
                    major_count,
                    line_groups,
                )| {
                    InstitutionSummary {
                        id,
                        name,
                        logo_url,
                        province,
                        city,
                        level,
                        intro,
                        website,
                        favorited,
                        min_rank,
                        min_rank_year,
                        tags: Vec::new(),
                        major_count,
                        line_groups,
                    }
                },
            )
            .collect();

        // 批量补齐标签，避免 N+1。
        let ids: Vec<Uuid> = items.iter().map(|i| i.id).collect();
        let mut tag_map = load_tags_for(pool, &ids).await?;
        for item in &mut items {
            if let Some(chips) = tag_map.remove(&item.id) {
                item.tags = chips;
            }
        }

        Ok((items, total))
    }

    async fn get_institution(
        &self,
        id: Uuid,
        viewer_id: Option<Uuid>,
    ) -> RepoResult<Option<InstitutionDetail>> {
        let pool = pool_or_unavailable(&self.pool)?;

        let head = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                Option<String>,
                Option<String>,
                Option<String>,
                String,
                Option<String>,
                Option<String>,
                bool,
            ),
        >(
            "SELECT i.id, i.name, i.logo_url, i.province, i.city, i.level, i.website, i.intro, \
                    COALESCE(EXISTS( \
                        SELECT 1 FROM study_targets st \
                        WHERE st.institution_id = i.id AND st.kind = 'favorite' \
                          AND st.student_id = $2 \
                    ), false) AS favorited \
             FROM institutions i WHERE i.id = $1",
        )
        .bind(id)
        .bind(viewer_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;

        let Some((id, name, logo_url, province, city, level, website, intro, favorited)) = head
        else {
            return Ok(None);
        };

        let major_rows = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                Option<String>,
                Option<String>,
                Option<String>,
                Vec<String>,
                Option<i32>,
                Option<i32>,
                i64,
                Option<DateTime<Utc>>,
            ),
        >(
            "SELECT m.id, m.name, m.category, m.degree_type, m.intro, m.keywords, \
                    best.min_rank, best.year, \
                    COALESCE(acnt.cnt, 0), m.updated_at \
             FROM majors m \
             LEFT JOIN LATERAL ( \
                 SELECT a.min_rank, a.year FROM admission_records a \
                 WHERE a.major_id = m.id AND a.min_rank IS NOT NULL \
                 ORDER BY a.year DESC, a.min_rank ASC LIMIT 1 \
             ) best ON TRUE \
             LEFT JOIN LATERAL ( \
                 SELECT COUNT(*)::bigint AS cnt FROM admission_records a \
                 WHERE a.major_id = m.id \
             ) acnt ON TRUE \
             WHERE m.institution_id = $1 \
             ORDER BY m.name",
        )
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let majors = major_rows
            .into_iter()
            .map(
                |(
                    mid,
                    name,
                    category,
                    degree_type,
                    intro,
                    keywords,
                    latest_min_rank,
                    latest_year,
                    admission_count,
                    updated_at,
                )| {
                    MajorSummary {
                        id: mid,
                        name,
                        category,
                        degree_type,
                        intro,
                        keywords,
                        latest_min_rank,
                        latest_year,
                        admission_count,
                        updated_at,
                    }
                },
            )
            .collect();

        Ok(Some(InstitutionDetail {
            tags: load_tags_for(pool, &[id])
                .await?
                .remove(&id)
                .unwrap_or_default(),
            id,
            name,
            logo_url,
            province,
            city,
            level,
            website,
            intro,
            favorited,
            majors,
        }))
    }

    async fn list_admissions(&self, major_id: Uuid) -> RepoResult<Vec<AdmissionRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                Uuid,
                i32,
                String,
                Option<i32>,
                Option<i32>,
                Option<i32>,
                Option<i32>,
                Option<i32>,
                Option<i32>,
                Option<i32>,
                Option<String>,
            ),
        >(
            "SELECT id, major_id, year, exam_type, min_score, max_score, min_rank, max_rank, \
                    plan_count, applied_count, admitted_count, note \
             FROM admission_records WHERE major_id = $1 \
             ORDER BY year DESC, exam_type",
        )
        .bind(major_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(
                |(
                    id,
                    major_id,
                    year,
                    exam_type,
                    min_score,
                    max_score,
                    min_rank,
                    max_rank,
                    plan_count,
                    applied_count,
                    admitted_count,
                    note,
                )| {
                    AdmissionRecord {
                        id,
                        major_id,
                        year,
                        exam_type,
                        min_score,
                        max_score,
                        min_rank,
                        max_rank,
                        plan_count,
                        applied_count,
                        admitted_count,
                        note,
                    }
                },
            )
            .collect())
    }

    async fn create_institution(&self, cmd: &UpsertInstitution) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let id: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO institutions (name, logo_url, province, city, level, website, intro) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (name) DO NOTHING RETURNING id",
        )
        .bind(&cmd.name)
        .bind(cmd.logo_url.as_deref())
        .bind(cmd.province.as_deref())
        .bind(cmd.city.as_deref())
        .bind(&cmd.level)
        .bind(cmd.website.as_deref())
        .bind(cmd.intro.as_deref())
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        id.ok_or(RepoError::Conflict)
    }

    async fn update_institution(&self, id: Uuid, cmd: &UpsertInstitution) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE institutions SET name = $2, logo_url = $3, province = $4, city = $5, level = $6, \
                    website = $7, intro = $8, updated_at = now() \
             WHERE id = $1",
        )
        .bind(id)
        .bind(&cmd.name)
        .bind(cmd.logo_url.as_deref())
        .bind(cmd.province.as_deref())
        .bind(cmd.city.as_deref())
        .bind(&cmd.level)
        .bind(cmd.website.as_deref())
        .bind(cmd.intro.as_deref())
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn delete_institution(&self, id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM institutions WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn create_major(&self, cmd: &UpsertMajor) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let id: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO majors (institution_id, name, category, degree_type, keywords, intro) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (institution_id, name) DO NOTHING RETURNING id",
        )
        .bind(cmd.institution_id)
        .bind(&cmd.name)
        .bind(cmd.category.as_deref())
        .bind(cmd.degree_type.as_deref())
        .bind(&cmd.keywords)
        .bind(cmd.intro.as_deref())
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        id.ok_or(RepoError::Conflict)
    }

    async fn update_major(&self, id: Uuid, cmd: &UpsertMajor) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query(
            "UPDATE majors SET name = $2, category = $3, degree_type = $4, keywords = $5, \
                    intro = $6, updated_at = now() \
             WHERE id = $1",
        )
        .bind(id)
        .bind(&cmd.name)
        .bind(cmd.category.as_deref())
        .bind(cmd.degree_type.as_deref())
        .bind(&cmd.keywords)
        .bind(cmd.intro.as_deref())
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn replace_admissions(&self, major_id: Uuid, rows: &[NewAdmission]) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;
        sqlx::query("DELETE FROM admission_records WHERE major_id = $1")
            .bind(major_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        for r in rows {
            sqlx::query(
                "INSERT INTO admission_records \
                     (major_id, year, exam_type, min_score, applied_count, admitted_count, note) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(major_id)
            .bind(r.year)
            .bind(&r.exam_type)
            .bind(r.min_score)
            .bind(r.applied_count)
            .bind(r.admitted_count)
            .bind(r.note.as_deref().filter(|n| !n.trim().is_empty()))
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }
        tx.commit().await.map_err(map_db_error)
    }

    async fn admin_stats(&self) -> RepoResult<InstitutionAdminStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, (i64, i64, i64, i64, i64, i64)>(
            "SELECT COUNT(*)::bigint, \
                    COUNT(*) FILTER (WHERE level = '985')::bigint, \
                    COUNT(*) FILTER (WHERE level = '211')::bigint, \
                    COUNT(*) FILTER (WHERE level = 'double_first_class')::bigint, \
                    COUNT(*) FILTER (WHERE level IN ('undergraduate', 'vocational'))::bigint, \
                    COUNT(*) FILTER (WHERE level = 'overseas')::bigint \
             FROM institutions",
        )
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        let provinces: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT province FROM institutions \
             WHERE province IS NOT NULL AND province <> '' ORDER BY province",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(InstitutionAdminStats {
            total: row.0,
            l985: row.1,
            l211: row.2,
            double_first_class: row.3,
            double_non: row.4,
            overseas: row.5,
            provinces,
        })
    }

    async fn delete_major(&self, id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        let result = sqlx::query("DELETE FROM majors WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?;
        if result.rows_affected() == 0 {
            return Err(RepoError::NotFound);
        }
        Ok(())
    }

    async fn toggle_favorite(&self, student_id: Uuid, institution_id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM study_targets \
                           WHERE student_id = $1 AND kind = 'favorite' AND institution_id = $2)",
        )
        .bind(student_id)
        .bind(institution_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let favorited = !exists;
        if exists {
            sqlx::query(
                "DELETE FROM study_targets \
                 WHERE student_id = $1 AND kind = 'favorite' AND institution_id = $2",
            )
            .bind(student_id)
            .bind(institution_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        } else {
            sqlx::query(
                "INSERT INTO study_targets (student_id, kind, institution_id, status) \
                 VALUES ($1, 'favorite', $2, 'considering')",
            )
            .bind(student_id)
            .bind(institution_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        tx.commit().await.map_err(map_db_error)?;
        Ok(favorited)
    }

    async fn list_favorites(&self, student_id: Uuid) -> RepoResult<Vec<InstitutionSummary>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                Option<String>,
                Option<String>,
                Option<String>,
                String,
                Option<String>,
                Option<String>,
                Option<i32>,
                Option<i32>,
            ),
        >(
            "SELECT i.id, i.name, i.logo_url, i.province, i.city, i.level, i.intro, i.website, \
                    best.min_rank, best.year \
             FROM study_targets st \
             JOIN institutions i ON i.id = st.institution_id \
             LEFT JOIN LATERAL ( \
                 SELECT a.min_rank, a.year \
                 FROM admission_records a \
                 JOIN majors m2 ON m2.id = a.major_id \
                 WHERE m2.institution_id = i.id AND a.min_rank IS NOT NULL \
                 ORDER BY a.year DESC, a.min_rank ASC \
                 LIMIT 1 \
             ) best ON TRUE \
             WHERE st.student_id = $1 AND st.kind = 'favorite' \
             ORDER BY st.created_at DESC",
        )
        .bind(student_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        let mut items: Vec<InstitutionSummary> = rows
            .into_iter()
            .map(
                |(
                    id,
                    name,
                    logo_url,
                    province,
                    city,
                    level,
                    intro,
                    website,
                    min_rank,
                    min_rank_year,
                )| {
                    InstitutionSummary {
                        id,
                        name,
                        logo_url,
                        province,
                        city,
                        level,
                        intro,
                        website,
                        favorited: true,
                        min_rank,
                        min_rank_year,
                        tags: Vec::new(),
                        // 收藏列表不展示专业数/组数，填 0 即可
                        major_count: 0,
                        line_groups: 0,
                    }
                },
            )
            .collect();

        let ids: Vec<Uuid> = items.iter().map(|i| i.id).collect();
        let mut tag_map = load_tags_for(pool, &ids).await?;
        for item in &mut items {
            if let Some(chips) = tag_map.remove(&item.id) {
                item.tags = chips;
            }
        }
        Ok(items)
    }

    async fn search_for_ai(&self, query: &str, limit: i64) -> RepoResult<Vec<SchoolHit>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // `word_similarity(院校名, 问题)`：院校名作为较短一侧在问题里找最佳匹配段——
        // 问句包含「清华大学 / 华科」这类简称时仍能命中，整句 ILIKE 则永远匹配不上。
        // 阈值 0.3：完全无关的问题所有院校都在 0.2 以下，不会误召回。
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                String,
                Option<String>,
                Option<String>,
                f32,
                Option<i32>,
                Option<i32>,
                Option<String>,
                Option<String>,
                Option<i32>,
                Option<i32>,
            ),
        >(
            "SELECT i.id, i.name, i.level, i.province, i.city, \
                    word_similarity(i.name, $1)::real AS score, \
                    best.min_rank, best.year AS min_rank_year, \
                    adm.major_name, adm.exam_type, adm.year AS adm_year, adm.min_score \
             FROM institutions i \
             LEFT JOIN LATERAL ( \
                 SELECT a.min_rank, a.year \
                 FROM admission_records a \
                 JOIN majors m2 ON m2.id = a.major_id \
                 WHERE m2.institution_id = i.id AND a.min_rank IS NOT NULL \
                 ORDER BY a.year DESC, a.min_rank ASC \
                 LIMIT 1 \
             ) best ON TRUE \
             LEFT JOIN LATERAL ( \
                 SELECT m.name AS major_name, a.exam_type, a.year, a.min_score \
                 FROM admission_records a \
                 JOIN majors m ON m.id = a.major_id \
                 WHERE m.institution_id = i.id AND a.min_score IS NOT NULL \
                 ORDER BY a.year DESC, a.min_score DESC NULLS LAST \
                 LIMIT 1 \
             ) adm ON TRUE \
             WHERE word_similarity(i.name, $1) > 0.3 \
             ORDER BY score DESC, i.name \
             LIMIT $2",
        )
        .bind(query)
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        Ok(rows
            .into_iter()
            .map(
                |(
                    institution_id,
                    name,
                    level,
                    province,
                    city,
                    score,
                    min_rank,
                    min_rank_year,
                    latest_major,
                    latest_exam_type,
                    latest_year,
                    latest_min_score,
                )| {
                    SchoolHit {
                        institution_id,
                        name,
                        level,
                        province,
                        city,
                        score,
                        min_rank,
                        min_rank_year,
                        latest_major,
                        latest_exam_type,
                        latest_year,
                        latest_min_score,
                    }
                },
            )
            .collect())
    }
}
