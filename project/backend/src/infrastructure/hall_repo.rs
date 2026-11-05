//! 办事大厅只读仓储（SQLx 运行时 API）。
//!
//! 约束：字面量 SQL + 参数绑定（禁用 `query!`/`query_as!` 宏，禁止 `format!` 拼 SQL）；
//! 纯只读、无事务、无写路径；`db=None` 或连接层失败统一返回 `RepoError::Unavailable`（上层映射 503）。
//! 行结构仅在本文件内部使用，**绝不出 infrastructure 边界**。

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::hall::{HallCategory, HallItem, HallRepo};
use crate::domain::ports::{RepoError, RepoResult};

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
pub struct SqlxHallRepo {
    pool: Option<PgPool>,
}

impl SqlxHallRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct CategoryRow {
    key: String,
    label: String,
}

impl From<CategoryRow> for HallCategory {
    fn from(r: CategoryRow) -> Self {
        Self {
            key: r.key,
            label: r.label,
        }
    }
}

#[derive(sqlx::FromRow)]
struct ItemRow {
    id: Uuid,
    title: String,
    description: String,
    category: String,
    icon: String,
    handler_count: i32,
}

impl From<ItemRow> for HallItem {
    fn from(r: ItemRow) -> Self {
        Self {
            id: r.id,
            title: r.title,
            description: r.description,
            category: r.category,
            icon: r.icon,
            handler_count: r.handler_count,
        }
    }
}

#[async_trait]
impl HallRepo for SqlxHallRepo {
    async fn list_categories(&self, school_id: Uuid) -> RepoResult<Vec<HallCategory>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows = sqlx::query_as::<_, CategoryRow>(
            "SELECT hc.key, hc.label FROM hall_categories hc \
             WHERE hc.school_id = $1 ORDER BY hc.sort_order",
        )
        .bind(school_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn list_items(
        &self,
        school_id: Uuid,
        category: Option<&str>,
        keyword: Option<&str>,
    ) -> RepoResult<Vec<HallItem>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // `category` 匹配 `hall_categories.key`；`keyword` 对 `title` 模糊匹配。
        // 两个过滤均以 `IS NULL OR ...` 形式实现"参数缺省即不过滤"。
        let rows = sqlx::query_as::<_, ItemRow>(
            "SELECT hi.id, hi.title, hi.description, hc.key AS category, hi.icon, hi.handler_count \
             FROM hall_items hi \
             JOIN hall_categories hc ON hc.id = hi.category_id \
             WHERE hi.school_id = $1 \
               AND hi.is_enabled = true \
               AND ($2::text IS NULL OR hc.key = $2) \
               AND ($3::text IS NULL OR hi.title ILIKE '%' || $3 || '%') \
             ORDER BY hi.sort_order",
        )
        .bind(school_id)
        .bind(category)
        .bind(keyword)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }
}