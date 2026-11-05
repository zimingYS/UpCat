//! 字典领域：全局数据字典实体与仓储端口。
//!
//! 设计定位：全局字典承载不按学校隔离的通用枚举（规章分类、优先级、通知类型等）；
//!           业务字典（如 repair_categories）按业务域单独建表，不在此处。
//! 权限：仅 system_admin 可写，其他角色只读。

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::ports::RepoResult;

/// 字典分类
#[derive(Debug, Clone)]
pub struct DictCategory {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub sort_order: i32,
}

/// 字典项
#[derive(Debug, Clone)]
pub struct DictItem {
    pub id: Uuid,
    pub category_code: String,
    pub value: String,
    pub label: String,
    pub sort_order: i32,
    pub is_enabled: bool,
    pub extra: Option<serde_json::Value>,
}

/// 创建字典分类命令
#[derive(Debug, Clone)]
pub struct CreateCategoryCmd {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub sort_order: i32,
}

/// 创建字典项命令
#[derive(Debug, Clone)]
pub struct CreateItemCmd {
    pub category_code: String,
    pub value: String,
    pub label: String,
    pub sort_order: i32,
    pub extra: Option<serde_json::Value>,
}

/// 更新字典项命令
#[derive(Debug, Clone)]
pub struct UpdateItemCmd {
    pub label: Option<String>,
    pub sort_order: Option<i32>,
    pub is_enabled: Option<bool>,
    pub extra: Option<serde_json::Value>,
}

/// 字典仓储端口
#[async_trait]
pub trait DictRepo: Send + Sync {
    /// 拉取全部启用字典（按分类分组）
    async fn list_all_enabled(&self) -> RepoResult<Vec<(DictCategory, Vec<DictItem>)>>;
    /// 拉取单个分类的启用项
    async fn list_items_by_category(&self, code: &str) -> RepoResult<Vec<DictItem>>;
    /// 管理端分页查询（含禁用项）
    async fn admin_list_categories(&self) -> RepoResult<Vec<DictCategory>>;
    async fn admin_list_items(&self, category_code: &str) -> RepoResult<Vec<DictItem>>;
    /// 写操作
    async fn create_category(&self, cmd: CreateCategoryCmd) -> RepoResult<DictCategory>;
    async fn create_item(&self, cmd: CreateItemCmd) -> RepoResult<DictItem>;
    async fn update_item(&self, id: Uuid, cmd: UpdateItemCmd) -> RepoResult<DictItem>;
    async fn delete_item(&self, id: Uuid) -> RepoResult<()>;
}