//! 站点配置仓储：`site_settings` 单表 JSONB 键值（壁纸分配 / 菜单 / 页面开关）。
//!
//! 约束：字面量 SQL + 参数绑定；无复杂事务（整份 upsert 即可）。
//! JSONB 经 `::text` / `$::jsonb` 与字符串互转，避免依赖 sqlx 的 json feature 类型映射。

use serde_json::Value;

/// 读取一个配置键；不存在返回 `None`。
pub async fn get(pool: &sqlx::PgPool, key: &str) -> Result<Option<Value>, String> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT value::text FROM site_settings WHERE key = $1")
            .bind(key)
            .fetch_optional(pool)
            .await
            .map_err(|e| e.to_string())?;
    match row {
        Some((text,)) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| format!("站点配置 {key} 解析失败: {e}")),
        None => Ok(None),
    }
}

/// 读取全部配置（key -> value），一次带回，避免多次往返。
pub async fn get_all(pool: &sqlx::PgPool) -> Result<serde_json::Map<String, Value>, String> {
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT key, value::text FROM site_settings")
            .fetch_all(pool)
            .await
            .map_err(|e| e.to_string())?;
    let mut map = serde_json::Map::new();
    for (k, text) in rows {
        let v: Value = serde_json::from_str(&text)
            .map_err(|e| format!("站点配置 {k} 解析失败: {e}"))?;
        map.insert(k, v);
    }
    Ok(map)
}

/// 整份 upsert 一个配置键。
pub async fn put(
    pool: &sqlx::PgPool,
    key: &str,
    value: &Value,
    updated_by: Option<uuid::Uuid>,
) -> Result<(), String> {
    sqlx::query(
        "INSERT INTO site_settings (key, value, updated_by)
         VALUES ($1, $2::jsonb, $3)
         ON CONFLICT (key) DO UPDATE
            SET value = EXCLUDED.value,
                updated_at = NOW(),
                updated_by = EXCLUDED.updated_by",
    )
    .bind(key)
    .bind(value.to_string())
    .bind(updated_by)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}
