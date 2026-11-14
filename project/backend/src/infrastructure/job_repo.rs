//! 招聘职位仓储实现（sqlx）。
//!
//! 数据表：`jobs`（职位主体）、`job_tags`（职位-标签关联）。

use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::job::{
    FacetItem, JobFacets, JobFilter, JobInput, JobRecord, JobRepo, JobStats, STATUS_DRAFT,
    STATUS_PUBLISHED,
};
use crate::domain::ports::{PageResult, RepoError, RepoResult, StateOutcome};
use crate::domain::tag::TagChip;

/// 职位仓储（sqlx 实现）。
#[derive(Clone)]
pub struct SqlxJobRepo {
    pool: Option<PgPool>,
}

impl SqlxJobRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

/// 列表行（含浏览与投递计数；超过 16 列，元组 FromRow 不支持，改用结构体）。
#[derive(sqlx::FromRow)]
pub struct JobRow {
    pub id: Uuid,
    pub title: String,
    pub company: String,
    pub company_logo: Option<String>,
    pub employment_type: Option<String>,
    pub location: Option<String>,
    pub salary_min: Option<i32>,
    pub salary_max: Option<i32>,
    pub degree_required: Option<String>,
    pub skills: Vec<String>,
    pub description: String,
    pub status: String,
    pub published_at: Option<DateTime<Utc>>,
    pub deadline: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub publisher_id: Uuid,
    pub publisher_name: Option<String>,
    pub view_count: i64,
    pub application_count: i64,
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

fn to_record(row: JobRow) -> JobRecord {
    let JobRow {
        id,
        title,
        company,
        company_logo,
        employment_type,
        location,
        salary_min,
        salary_max,
        degree_required,
        skills,
        description,
        status,
        published_at,
        deadline,
        created_at,
        publisher_id,
        publisher_name,
        view_count,
        application_count,
    } = row;
    JobRecord {
        id,
        title,
        company,
        company_logo,
        employment_type,
        location,
        salary_min,
        salary_max,
        degree_required,
        skills,
        description,
        status,
        published_at,
        deadline,
        created_at,
        publisher_id,
        publisher_name,
        tags: Vec::new(),
        view_count,
        application_count,
    }
}

/// 覆盖式重绑职位标签（仅接受 `job_category` 分类，非法 id 静默忽略）。
async fn replace_tags(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    job_id: Uuid,
    tag_ids: &[Uuid],
) -> RepoResult<()> {
    sqlx::query("DELETE FROM job_tags WHERE job_id = $1")
        .bind(job_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;

    sqlx::query(
        "INSERT INTO job_tags (job_id, tag_id) \
         SELECT $1, id FROM tags WHERE id = ANY($2::uuid[]) AND kind = 'job_category' \
         ON CONFLICT (job_id, tag_id) DO NOTHING",
    )
    .bind(job_id)
    .bind(tag_ids)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(())
}

#[async_trait::async_trait]
impl JobRepo for SqlxJobRepo {
    async fn list_jobs(&self, filter: &JobFilter) -> RepoResult<PageResult<JobRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let offset = i64::from(filter.page.saturating_sub(1)) * i64::from(filter.page_size);

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM jobs j \
             WHERE ($1::text IS NULL OR j.title ILIKE '%' || $1 || '%' OR j.company ILIKE '%' || $1 || '%') \
               AND ($2::text IS NULL OR EXISTS ( \
                    SELECT 1 FROM job_tags jt JOIN tags t ON t.id = jt.tag_id \
                    WHERE jt.job_id = j.id AND t.kind = 'job_category' AND t.slug = $2)) \
               AND ($3::text IS NULL OR (($3 = 'expired') AND j.status = 'published' AND j.deadline < CURRENT_DATE) OR (($3 <> 'expired') AND j.status = $3)) \
               AND ($4::uuid IS NULL OR j.publisher_id = $4) \
               AND ($5::uuid IS NULL OR j.publisher_id = $5 OR j.status = $6) \
               AND ($7::text IS NULL OR j.location = $7) \
               AND ($8::text IS NULL OR j.employment_type = $8) \
               AND ($9::int IS NULL OR COALESCE(j.salary_min, j.salary_max) >= $9) \
               AND ($10::int IS NULL OR COALESCE(j.salary_min, j.salary_max) < $10)",
        )
        .bind(filter.keyword.as_deref())
        .bind(filter.tag.as_deref())
        .bind(filter.status.as_deref())
        .bind(filter.publisher_id)
        .bind(filter.visible_to)
        .bind(STATUS_PUBLISHED)
        .bind(filter.city.as_deref())
        .bind(filter.employment_type.as_deref())
        .bind(filter.salary_floor)
        .bind(filter.salary_ceil)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

        if total == 0 {
            return Ok(PageResult {
                items: Vec::new(),
                total,
            });
        }

        let rows = sqlx::query_as::<_, JobRow>(
            "SELECT j.id, j.title, j.company, j.company_logo, j.employment_type, j.location, j.salary_min, \
                    j.salary_max, j.degree_required, j.skills, j.description, j.status, \
                    j.published_at, j.deadline, j.created_at, j.publisher_id, u.username AS publisher_name, \
                    j.view_count, COALESCE(ac.cnt, 0) AS application_count \
             FROM jobs j \
             LEFT JOIN users u ON u.id = j.publisher_id \
             LEFT JOIN ( \
                 SELECT job_id, COUNT(*)::bigint AS cnt FROM applications \
                 WHERE status <> 'withdrawn' GROUP BY job_id \
             ) ac ON ac.job_id = j.id \
             WHERE ($1::text IS NULL OR j.title ILIKE '%' || $1 || '%' OR j.company ILIKE '%' || $1 || '%') \
               AND ($2::text IS NULL OR EXISTS ( \
                    SELECT 1 FROM job_tags jt JOIN tags t ON t.id = jt.tag_id \
                    WHERE jt.job_id = j.id AND t.kind = 'job_category' AND t.slug = $2)) \
               AND ($3::text IS NULL OR (($3 = 'expired') AND j.status = 'published' AND j.deadline < CURRENT_DATE) OR (($3 <> 'expired') AND j.status = $3)) \
               AND ($7::uuid IS NULL OR j.publisher_id = $7) \
               AND ($8::uuid IS NULL OR j.publisher_id = $8 OR j.status = 'published') \
               AND ($9::text IS NULL OR j.location = $9) \
               AND ($10::text IS NULL OR j.employment_type = $10) \
               AND ($11::int IS NULL OR COALESCE(j.salary_min, j.salary_max) >= $11) \
               AND ($12::int IS NULL OR COALESCE(j.salary_min, j.salary_max) < $12) \
             ORDER BY (j.status = 'published') DESC, \
                      CASE WHEN $4 = 'salary' THEN j.salary_max END DESC NULLS LAST, \
                      CASE WHEN $4 = 'hot' THEN j.deadline END ASC NULLS LAST, \
                      COALESCE(j.published_at, j.created_at) DESC, j.created_at DESC \
             LIMIT $5 OFFSET $6",
        )
        .bind(filter.keyword.as_deref())
        .bind(filter.tag.as_deref())
        .bind(filter.status.as_deref())
        .bind(filter.sort.as_deref())
        .bind(i64::from(filter.page_size))
        .bind(offset)
        .bind(filter.publisher_id)
        .bind(filter.visible_to)
        .bind(filter.city.as_deref())
        .bind(filter.employment_type.as_deref())
        .bind(filter.salary_floor)
        .bind(filter.salary_ceil)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let mut items: Vec<JobRecord> = rows.into_iter().map(to_record).collect();
        let ids: Vec<Uuid> = items.iter().map(|j| j.id).collect();

        // 一次批量取标签，避免 N+1。
        let tag_rows = sqlx::query_as::<_, (Uuid, Uuid, String, String, String)>(
            "SELECT jt.job_id, t.id, t.name, t.slug, t.color \
             FROM job_tags jt JOIN tags t ON t.id = jt.tag_id \
             WHERE jt.job_id = ANY($1::uuid[]) \
             ORDER BY t.sort, t.name",
        )
        .bind(&ids)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let mut by_job: HashMap<Uuid, Vec<TagChip>> = HashMap::new();
        for (job_id, id, name, slug, color) in tag_rows {
            by_job.entry(job_id).or_default().push(TagChip {
                id,
                name,
                slug,
                color,
            });
        }
        for job in &mut items {
            if let Some(tags) = by_job.remove(&job.id) {
                job.tags = tags;
            }
        }

        Ok(PageResult { items, total })
    }

    async fn find_job(&self, id: Uuid) -> RepoResult<Option<JobRecord>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, JobRow>(
            "SELECT j.id, j.title, j.company, j.company_logo, j.employment_type, j.location, j.salary_min, \
                    j.salary_max, j.degree_required, j.skills, j.description, j.status, \
                    j.published_at, j.deadline, j.created_at, j.publisher_id, u.username AS publisher_name, \
                    j.view_count, COALESCE(ac.cnt, 0) AS application_count \
             FROM jobs j \
             LEFT JOIN users u ON u.id = j.publisher_id \
             LEFT JOIN ( \
                 SELECT job_id, COUNT(*)::bigint AS cnt FROM applications \
                 WHERE status <> 'withdrawn' GROUP BY job_id \
             ) ac ON ac.job_id = j.id \
             WHERE j.id = $1",
        )
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;

        let Some(row) = row else {
            return Ok(None);
        };
        let mut job = to_record(row);

        let tag_rows = sqlx::query_as::<_, (Uuid, String, String, String)>(
            "SELECT t.id, t.name, t.slug, t.color \
             FROM job_tags jt JOIN tags t ON t.id = jt.tag_id \
             WHERE jt.job_id = $1 ORDER BY t.sort, t.name",
        )
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        job.tags = tag_rows
            .into_iter()
            .map(|(id, name, slug, color)| TagChip {
                id,
                name,
                slug,
                color,
            })
            .collect();

        Ok(Some(job))
    }

    async fn create_job(
        &self,
        publisher_id: Uuid,
        input: &JobInput,
        status: &str,
    ) -> RepoResult<Uuid> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO jobs (publisher_id, title, company, company_logo, employment_type, location, \
                    salary_min, salary_max, degree_required, skills, description, status, \
                    published_at, deadline) \
             VALUES ($1, $2, $3, COALESCE($13, (SELECT MAX(company_logo) FROM jobs WHERE company = $3)), \
                    $4, $5, $6, $7, $8, $9, $10, $11, \
                    CASE WHEN $11 = 'published' THEN now() ELSE NULL END, $12) \
             RETURNING id",
        )
        .bind(publisher_id)
        .bind(&input.title)
        .bind(&input.company)
        .bind(input.employment_type.as_deref())
        .bind(input.location.as_deref())
        .bind(input.salary_min)
        .bind(input.salary_max)
        .bind(input.degree_required.as_deref())
        .bind(&input.skills)
        .bind(&input.description)
        .bind(status)
        .bind(input.deadline)
        .bind(input.company_logo.as_deref())
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

        replace_tags(&mut tx, id, &input.tag_ids).await?;
        tx.commit().await.map_err(map_db_error)?;
        Ok(id)
    }

    async fn update_job(&self, id: Uuid, input: &JobInput) -> RepoResult<StateOutcome> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        let affected = sqlx::query(
            "UPDATE jobs SET title = $2, company = $3, company_logo = $12, employment_type = $4, \
                    location = $5, salary_min = $6, salary_max = $7, degree_required = $8, \
                    skills = $9, description = $10, deadline = $11, updated_at = now() \
             WHERE id = $1",
        )
        .bind(id)
        .bind(&input.title)
        .bind(&input.company)
        .bind(input.employment_type.as_deref())
        .bind(input.location.as_deref())
        .bind(input.salary_min)
        .bind(input.salary_max)
        .bind(input.degree_required.as_deref())
        .bind(&input.skills)
        .bind(&input.description)
        .bind(input.deadline)
        .bind(input.company_logo.as_deref())
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();

        if affected == 0 {
            return Ok(StateOutcome::NotFound);
        }

        // 公司头像按公司名共享：同步到同公司的其他职位，任一职位改头像即全站一致
        sqlx::query("UPDATE jobs SET company_logo = $2, updated_at = now() WHERE company = $1 AND id <> $3")
            .bind(&input.company)
            .bind(input.company_logo.as_deref())
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

        replace_tags(&mut tx, id, &input.tag_ids).await?;
        tx.commit().await.map_err(map_db_error)?;
        Ok(StateOutcome::Applied)
    }

    async fn set_job_status(&self, id: Uuid, status: &str) -> RepoResult<StateOutcome> {
        let pool = pool_or_unavailable(&self.pool)?;
        let current: Option<String> = sqlx::query_scalar("SELECT status FROM jobs WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        let Some(current) = current else {
            return Ok(StateOutcome::NotFound);
        };
        if current == status {
            return Ok(StateOutcome::AlreadyInState);
        }

        sqlx::query(
            "UPDATE jobs SET status = $2, \
                    published_at = CASE WHEN $2 = $3 THEN COALESCE(published_at, now()) ELSE published_at END, \
                    updated_at = now() \
             WHERE id = $1",
        )
        .bind(id)
        .bind(status)
        .bind(STATUS_PUBLISHED)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(StateOutcome::Applied)
    }

    async fn delete_job(&self, id: Uuid) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        let affected = sqlx::query("DELETE FROM jobs WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_db_error)?
            .rows_affected();
        Ok(affected > 0)
    }

    async fn bump_view_count(&self, id: Uuid, published_only: bool) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query(
            "UPDATE jobs SET view_count = view_count + 1 \
             WHERE id = $1 AND ($2 OR status = 'published')",
        )
        .bind(id)
        .bind(!published_only)
        .execute(pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn job_stats(
        &self,
        publisher_id: Option<Uuid>,
        visible_to: Option<Uuid>,
    ) -> RepoResult<JobStats> {
        let pool = pool_or_unavailable(&self.pool)?;
        let (total, published, draft, closed, expired, total_views, total_applications): (
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
        ) = sqlx::query_as(
            "SELECT COUNT(*), \
                    COUNT(*) FILTER (WHERE status = $1), \
                    COUNT(*) FILTER (WHERE status = $2), \
                    COUNT(*) FILTER (WHERE status = 'closed'), \
                    COUNT(*) FILTER (WHERE status = 'published' AND deadline < CURRENT_DATE), \
                    COALESCE(SUM(view_count), 0)::bigint, \
                    (SELECT COUNT(*)::bigint FROM applications a \
                     JOIN jobs j2 ON j2.id = a.job_id \
                     WHERE a.status <> 'withdrawn' \
                       AND ($3::uuid IS NULL OR j2.publisher_id = $3) \
                       AND ($4::uuid IS NULL OR j2.publisher_id = $4 OR j2.status = 'published')) \
             FROM jobs \
             WHERE ($3::uuid IS NULL OR publisher_id = $3) \
               AND ($4::uuid IS NULL OR publisher_id = $4 OR status = 'published')",
        )
        .bind(STATUS_PUBLISHED)
        .bind(STATUS_DRAFT)
        .bind(publisher_id)
        .bind(visible_to)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(JobStats {
            total,
            published,
            draft,
            closed,
            expired,
            total_applications,
            total_views,
        })
    }

    async fn job_facets(&self) -> RepoResult<JobFacets> {
        let pool = pool_or_unavailable(&self.pool)?;

        // 1) 城市 / 职位类型 / 月薪档 / 总数：一条扫描全部已发布职位
        let rows = sqlx::query_as::<_, (Option<String>, Option<String>, Option<i32>, Option<i32>)>(
            "SELECT location, employment_type, salary_min, salary_max \
             FROM jobs WHERE status = $1",
        )
        .bind(STATUS_PUBLISHED)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        let mut facets = JobFacets {
            total: rows.len() as i64,
            ..JobFacets::default()
        };

        let mut cities: HashMap<String, i64> = HashMap::new();
        let mut types: HashMap<String, i64> = HashMap::new();
        let mut bands: HashMap<&'static str, i64> = HashMap::new();
        const BAND_LABELS: [(&str, (i32, i32), &str); 4] = [
            ("0-8", (0, 8), "8K以下"),
            ("8-15", (8, 15), "8-15K"),
            ("15-25", (15, 25), "15-25K"),
            ("25-", (25, i32::MAX), "25K以上"),
        ];
        for (location, employment_type, salary_min, salary_max) in rows {
            if let Some(city) = location.filter(|c| !c.trim().is_empty()) {
                *cities.entry(city).or_default() += 1;
            }
            if let Some(kind) = employment_type.filter(|t| !t.trim().is_empty()) {
                *types.entry(kind).or_default() += 1;
            }
            let pay = salary_min.or(salary_max);
            if let Some(k) = pay {
                for (key, (low, high), _label) in BAND_LABELS {
                    if k >= low && k < high {
                        *bands.entry(key).or_default() += 1;
                        break;
                    }
                }
            }
        }

        facets.cities = {
            let mut v: Vec<FacetItem> = cities
                .into_iter()
                .map(|(name, count)| FacetItem {
                    name: name.clone(),
                    key: name,
                    count,
                })
                .collect();
            v.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
            v
        };
        facets.employment_types = {
            let mut v: Vec<FacetItem> = types
                .into_iter()
                .map(|(name, count)| FacetItem {
                    name: name.clone(),
                    key: name,
                    count,
                })
                .collect();
            v.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
            v
        };
        facets.salary_bands = BAND_LABELS
            .iter()
            .filter_map(|(key, _, label)| {
                bands.get(key).map(|count| FacetItem {
                    name: (*label).to_string(),
                    key: (*key).to_string(),
                    count: *count,
                })
            })
            .collect();

        // 2) 岗位类目：按已发布职位计数（与标签字典同一份 slug）
        let cat_rows = sqlx::query_as::<_, (String, String, i64)>(
            "SELECT t.slug, t.name, COUNT(DISTINCT j.id) \
             FROM tags t JOIN job_tags jt ON jt.tag_id = t.id \
             JOIN jobs j ON j.id = jt.job_id AND j.status = $1 \
             WHERE t.kind = 'job_category' \
             GROUP BY t.slug, t.name",
        )
        .bind(STATUS_PUBLISHED)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

        facets.categories = {
            let mut v: Vec<FacetItem> = cat_rows
                .into_iter()
                .map(|(key, name, count)| FacetItem { name, key, count })
                .collect();
            v.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
            v
        };
        Ok(facets)
    }
}
