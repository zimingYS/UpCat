//! 字典仓储 sqlx 实现。

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::dictionary::{
    CreateCategoryCmd, CreateItemCmd, DictCategory, DictItem, DictRepo, UpdateItemCmd,
};
use crate::domain::ports::{RepoError, RepoResult};

#[derive(Clone)]
pub struct SqlxDictRepo {
    pool: Option<PgPool>,
}

impl SqlxDictRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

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

fn is_unique_violation(err: &sqlx::Error) -> bool {
    err.as_database_error()
        .and_then(|e| e.code())
        .map(|c| c == "23505")
        .unwrap_or(false)
}

async fn fetch_items_for_category(
    pool: &PgPool,
    category_code: &str,
    enabled_only: bool,
) -> RepoResult<Vec<DictItem>> {
    let rows = if enabled_only {
        sqlx::query_as::<_, ItemRow>(
            "SELECT id, category_code, value, label, sort_order, is_enabled, extra
             FROM dict_items
             WHERE category_code = $1 AND is_enabled = true
             ORDER BY sort_order, value",
        )
        .bind(category_code)
        .fetch_all(pool)
        .await
    } else {
        sqlx::query_as::<_, ItemRow>(
            "SELECT id, category_code, value, label, sort_order, is_enabled, extra
             FROM dict_items
             WHERE category_code = $1
             ORDER BY sort_order, value",
        )
        .bind(category_code)
        .fetch_all(pool)
        .await
    };
    rows.map(|r| r.into_iter().map(Into::into).collect())
        .map_err(map_db_error)
}

#[derive(sqlx::FromRow)]
struct CategoryRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    is_system: bool,
    sort_order: i32,
}

impl From<CategoryRow> for DictCategory {
    fn from(r: CategoryRow) -> Self {
        Self {
            id: r.id,
            code: r.code,
            name: r.name,
            description: r.description,
            is_system: r.is_system,
            sort_order: r.sort_order,
        }
    }
}

#[derive(sqlx::FromRow)]
struct ItemRow {
    id: Uuid,
    category_code: String,
    value: String,
    label: String,
    sort_order: i32,
    is_enabled: bool,
    extra: Option<serde_json::Value>,
}

impl From<ItemRow> for DictItem {
    fn from(r: ItemRow) -> Self {
        Self {
            id: r.id,
            category_code: r.category_code,
            value: r.value,
            label: r.label,
            sort_order: r.sort_order,
            is_enabled: r.is_enabled,
            extra: r.extra,
        }
    }
}

#[async_trait]
impl DictRepo for SqlxDictRepo {
    async fn list_all_enabled(&self) -> RepoResult<Vec<(DictCategory, Vec<DictItem>)>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let cats = sqlx::query_as::<_, CategoryRow>(
            "SELECT id, code, name, description, is_system, sort_order
             FROM dict_categories ORDER BY sort_order, code",
        )
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        let mut result = Vec::with_capacity(cats.len());
        for c in cats {
            let items = fetch_items_for_category(pool, &c.code, true).await?;
            result.push((c.into(), items));
        }
        Ok(result)
    }

    async fn list_items_by_category(&self, code: &str) -> RepoResult<Vec<DictItem>> {
        let pool = pool_or_unavailable(&self.pool)?;
        fetch_items_for_category(pool, code, true).await
    }

    async fn admin_list_categories(&self) -> RepoResult<Vec<DictCategory>> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query_as::<_, CategoryRow>(
            "SELECT id, code, name, description, is_system, sort_order
             FROM dict_categories ORDER BY sort_order, code",
        )
        .fetch_all(pool)
        .await
        .map(|r| r.into_iter().map(Into::into).collect())
        .map_err(map_db_error)
    }

    async fn admin_list_items(&self, category_code: &str) -> RepoResult<Vec<DictItem>> {
        let pool = pool_or_unavailable(&self.pool)?;
        fetch_items_for_category(pool, category_code, false).await
    }

    async fn create_category(&self, cmd: CreateCategoryCmd) -> RepoResult<DictCategory> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query_as::<_, CategoryRow>(
            "INSERT INTO dict_categories (code, name, description, sort_order)
             VALUES ($1, $2, $3, $4)
             RETURNING id, code, name, description, is_system, sort_order",
        )
        .bind(&cmd.code)
        .bind(&cmd.name)
        .bind(cmd.description.as_deref())
        .bind(cmd.sort_order)
        .fetch_one(pool)
        .await
        .map(Into::into)
        .map_err(|e| {
            if is_unique_violation(&e) {
                RepoError::Conflict
            } else {
                map_db_error(e)
            }
        })
    }

    async fn create_item(&self, cmd: CreateItemCmd) -> RepoResult<DictItem> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query_as::<_, ItemRow>(
            "INSERT INTO dict_items (category_code, value, label, sort_order, extra)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING id, category_code, value, label, sort_order, is_enabled, extra",
        )
        .bind(&cmd.category_code)
        .bind(&cmd.value)
        .bind(&cmd.label)
        .bind(cmd.sort_order)
        .bind(cmd.extra.as_ref())
        .fetch_one(pool)
        .await
        .map(Into::into)
        .map_err(|e| {
            if is_unique_violation(&e) {
                RepoError::Conflict
            } else {
                map_db_error(e)
            }
        })
    }

    async fn update_item(&self, id: Uuid, cmd: UpdateItemCmd) -> RepoResult<DictItem> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query_as::<_, ItemRow>(
            "UPDATE dict_items SET
                label = COALESCE($2, label),
                sort_order = COALESCE($3, sort_order),
                is_enabled = COALESCE($4, is_enabled),
                extra = COALESCE($5, extra),
                updated_at = now()
             WHERE id = $1
             RETURNING id, category_code, value, label, sort_order, is_enabled, extra",
        )
        .bind(id)
        .bind(cmd.label.as_deref())
        .bind(cmd.sort_order)
        .bind(cmd.is_enabled)
        .bind(cmd.extra.as_ref())
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?
        .map(Into::into)
        .ok_or(RepoError::Unavailable)
    }

    async fn delete_item(&self, id: Uuid) -> RepoResult<()> {
        let pool = pool_or_unavailable(&self.pool)?;
        sqlx::query("DELETE FROM dict_items WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await
            .map(|_| ())
            .map_err(map_db_error)
    }
}