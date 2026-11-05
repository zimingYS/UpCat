//! 报修仓储实现（SQLx **运行时** API，不使用编译期 `query!` 宏）。
//!
//! 与 `auth_repo.rs` / `schedule_repo.rs` 同构：`db=None` 或连接层失败统一返回
//! `RepoError::Unavailable`（上层映射 503）；SQL 全部参数绑定，列名以字面量书写。
//!
//! 写入路径的**事务边界在仓储内**：`create` 与 `apply_transition` 都在一个事务里
//! "改数据 + 写事件"，任一步失败即回滚，**不允许出现"状态已改但无事件"**（审计要求）。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::{
    RepairCategoryRepo, RepairEventRepo, RepairTicketRepo, RepoError, RepoResult,
};
use crate::domain::repair::{
    AssignRequest, CreatedTicket, NewRepairTicket, Page, PageResult, RepairCategory, RepairStatus,
    RepairTicket, RepairTicketEvent, TicketFilter, TicketScope, TransitionOutcome,
    TransitionRequest,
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

/// 唯一约束冲突（SQLSTATE 23505），用于幂等键命中判定。
fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

/// 工单行映射（基础设施内部结构，**绝不**直接作为 API 响应）。
#[derive(sqlx::FromRow)]
struct TicketRow {
    id: Uuid,
    ticket_no: String,
    school_id: Uuid,
    campus_id: Option<Uuid>,
    creator_id: Uuid,
    category_id: Uuid,
    building: String,
    room: String,
    location_detail: Option<String>,
    description: String,
    status: String,
    assignee_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TicketRow {
    fn into_ticket(self) -> Option<RepairTicket> {
        RepairStatus::from_str(&self.status).map(|status| RepairTicket {
            id: self.id,
            ticket_no: self.ticket_no,
            school_id: self.school_id,
            campus_id: self.campus_id,
            creator_id: self.creator_id,
            category_id: self.category_id,
            building: self.building,
            room: self.room,
            location_detail: self.location_detail,
            description: self.description,
            status,
            assignee_id: self.assignee_id,
            created_at: self.created_at,
            updated_at: self.updated_at,
        })
    }
}

#[derive(Clone)]
pub struct SqlxRepairCategoryRepo {
    pool: Option<PgPool>,
}

impl SqlxRepairCategoryRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepairCategoryRepo for SqlxRepairCategoryRepo {
    async fn list_available(
        &self,
        school_id: Uuid,
        campus_id: Option<Uuid>,
    ) -> RepoResult<Vec<RepairCategory>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 分类以学校为主粒度：campus_id 为空的分类是学校通用分类；非空则须与请求校区一致（R7）。
        let rows =
            sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, String, Option<String>, bool, i32)>(
                "SELECT id, school_id, campus_id, name, code, enabled, sort_order \
             FROM repair_categories \
             WHERE school_id = $1 AND enabled = true AND (campus_id IS NULL OR campus_id = $2) \
             ORDER BY sort_order, name",
            )
            .bind(school_id)
            .bind(campus_id)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(
                |(id, school_id, campus_id, name, code, enabled, sort_order)| RepairCategory {
                    id,
                    school_id,
                    campus_id,
                    name,
                    code,
                    enabled,
                    sort_order,
                },
            )
            .collect())
    }

    async fn list_by_schools(
        &self,
        school_ids: Option<&[Uuid]>,
    ) -> RepoResult<Vec<RepairCategory>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let rows =
            sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, String, Option<String>, bool, i32)>(
                "SELECT id, school_id, campus_id, name, code, enabled, sort_order \
             FROM repair_categories \
             WHERE enabled = true AND ($1::uuid[] IS NULL OR school_id = ANY($1)) \
             ORDER BY sort_order, name",
            )
            .bind(school_ids)
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .map(
                |(id, school_id, campus_id, name, code, enabled, sort_order)| RepairCategory {
                    id,
                    school_id,
                    campus_id,
                    name,
                    code,
                    enabled,
                    sort_order,
                },
            )
            .collect())
    }

    async fn find_available(
        &self,
        category_id: Uuid,
        school_id: Uuid,
    ) -> RepoResult<Option<RepairCategory>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row =
            sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, String, Option<String>, bool, i32)>(
                "SELECT id, school_id, campus_id, name, code, enabled, sort_order \
             FROM repair_categories WHERE id = $1 AND school_id = $2 AND enabled = true",
            )
            .bind(category_id)
            .bind(school_id)
            .fetch_optional(pool)
            .await
            .map_err(map_db_error)?;
        Ok(row.map(
            |(id, school_id, campus_id, name, code, enabled, sort_order)| RepairCategory {
                id,
                school_id,
                campus_id,
                name,
                code,
                enabled,
                sort_order,
            },
        ))
    }
}

#[derive(Clone)]
pub struct SqlxRepairTicketRepo {
    pool: Option<PgPool>,
}

impl SqlxRepairTicketRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepairTicketRepo for SqlxRepairTicketRepo {
    async fn create(&self, cmd: &NewRepairTicket) -> RepoResult<CreatedTicket> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 编号由 SQL 侧日序列生成（REP-YYYYMMDD-XXXX），不涉及任何用户输入插值。
        let inserted = sqlx::query_as::<_, (Uuid, String)>(
            "INSERT INTO repair_tickets \
             (ticket_no, school_id, campus_id, creator_id, category_id, building, room, \
              location_detail, description, status, client_request_id) \
             VALUES ('REP-' || to_char(now(), 'YYYYMMDD') || '-' || \
                     lpad(nextval('repair_ticket_no_seq')::text, 4, '0'), \
                     $1, $2, $3, $4, $5, $6, $7, $8, 'submitted', $9) \
             ON CONFLICT (client_request_id) WHERE client_request_id IS NOT NULL DO NOTHING \
             RETURNING id, ticket_no",
        )
        .bind(cmd.school_id)
        .bind(cmd.campus_id)
        .bind(cmd.creator_id)
        .bind(cmd.category_id)
        .bind(&cmd.building)
        .bind(&cmd.room)
        .bind(cmd.location_detail.as_deref())
        .bind(&cmd.description)
        .bind(cmd.client_request_id.as_deref())
        .fetch_optional(&mut *tx)
        .await;

        let (ticket_id, ticket_no) = match inserted {
            Ok(Some(row)) => row,
            // 幂等键命中：同一请求此前已创建工单。
            Ok(None) => return Err(RepoError::Conflict),
            Err(err) if is_unique_violation(&err) => return Err(RepoError::Conflict),
            Err(err) => return Err(map_db_error(err)),
        };

        // 创建事件：old_status 为 NULL（工单由无到有）。
        sqlx::query(
            "INSERT INTO repair_ticket_events (ticket_id, operator_id, old_status, new_status, remark) \
             VALUES ($1, $2, NULL, 'submitted', $3)",
        )
        .bind(ticket_id)
        .bind(cmd.creator_id)
        .bind("学生提交报修")
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(CreatedTicket {
            id: ticket_id,
            ticket_no,
        })
    }

    async fn find_by_id(&self, ticket_id: Uuid) -> RepoResult<Option<RepairTicket>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let row = sqlx::query_as::<_, TicketRow>(
            "SELECT id, ticket_no, school_id, campus_id, creator_id, category_id, building, room, \
                    location_detail, description, status, assignee_id, created_at, updated_at \
             FROM repair_tickets WHERE id = $1",
        )
        .bind(ticket_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;
        Ok(row.and_then(TicketRow::into_ticket))
    }

    async fn list_by_creator(
        &self,
        creator_id: Uuid,
        status: Option<RepairStatus>,
        page: Page,
    ) -> RepoResult<PageResult<RepairTicket>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let status_text = status.map(|value| value.as_str().to_string());
        let rows = sqlx::query_as::<_, TicketRow>(
            "SELECT id, ticket_no, school_id, campus_id, creator_id, category_id, building, room, \
                    location_detail, description, status, assignee_id, created_at, updated_at \
             FROM repair_tickets \
             WHERE creator_id = $1 AND ($2::text IS NULL OR status = $2) \
             ORDER BY created_at DESC LIMIT $3 OFFSET $4",
        )
        .bind(creator_id)
        .bind(status_text.as_deref())
        .bind(i64::from(page.page_size))
        .bind(page.offset())
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM repair_tickets \
             WHERE creator_id = $1 AND ($2::text IS NULL OR status = $2)",
        )
        .bind(creator_id)
        .bind(status_text.as_deref())
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(PageResult {
            items: rows
                .into_iter()
                .filter_map(TicketRow::into_ticket)
                .collect(),
            total,
        })
    }

    async fn list_by_scope(
        &self,
        scope: &TicketScope,
        filter: &TicketFilter,
        page: Page,
    ) -> RepoResult<PageResult<RepairTicket>> {
        let pool = pool_or_unavailable(&self.pool)?;
        let status_text = filter.status.map(|value| value.as_str().to_string());
        // `scope.school_ids = None` 表示全局（不按学校过滤）；Some(空) 则任何学校都不匹配。
        let rows = sqlx::query_as::<_, TicketRow>(
            "SELECT id, ticket_no, school_id, campus_id, creator_id, category_id, building, room, \
                    location_detail, description, status, assignee_id, created_at, updated_at \
             FROM repair_tickets \
             WHERE ($1::uuid[] IS NULL OR school_id = ANY($1)) \
               AND ($2::uuid IS NULL OR campus_id = $2) \
               AND ($3::text IS NULL OR status = $3) \
               AND ($4::uuid IS NULL OR category_id = $4) \
               AND ($5::date IS NULL OR created_at >= $5::date) \
               AND ($6::date IS NULL OR created_at < ($6::date + 1)) \
             ORDER BY created_at DESC LIMIT $7 OFFSET $8",
        )
        .bind(scope.school_ids.as_deref())
        .bind(scope.campus_id)
        .bind(status_text.as_deref())
        .bind(filter.category_id)
        .bind(filter.created_from)
        .bind(filter.created_to)
        .bind(i64::from(page.page_size))
        .bind(page.offset())
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM repair_tickets \
             WHERE ($1::uuid[] IS NULL OR school_id = ANY($1)) \
               AND ($2::uuid IS NULL OR campus_id = $2) \
               AND ($3::text IS NULL OR status = $3) \
               AND ($4::uuid IS NULL OR category_id = $4) \
               AND ($5::date IS NULL OR created_at >= $5::date) \
               AND ($6::date IS NULL OR created_at < ($6::date + 1))",
        )
        .bind(scope.school_ids.as_deref())
        .bind(scope.campus_id)
        .bind(status_text.as_deref())
        .bind(filter.category_id)
        .bind(filter.created_from)
        .bind(filter.created_to)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(PageResult {
            items: rows
                .into_iter()
                .filter_map(TicketRow::into_ticket)
                .collect(),
            total,
        })
    }

    async fn apply_transition(&self, request: &TransitionRequest) -> RepoResult<TransitionOutcome> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 条件更新：仅当当前状态仍为期望值时才前进（乐观并发控制）。
        let updated = sqlx::query(
            "UPDATE repair_tickets SET status = $3, updated_at = now() \
             WHERE id = $1 AND status = $2",
        )
        .bind(request.ticket_id)
        .bind(request.expected_from.as_str())
        .bind(request.to_status.as_str())
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        if updated.rows_affected() == 0 {
            // 区分"工单不存在"与"并发下状态已被他人改变"。
            let exists: Option<(Uuid,)> =
                sqlx::query_as("SELECT id FROM repair_tickets WHERE id = $1")
                    .bind(request.ticket_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(map_db_error)?;
            return Ok(match exists {
                Some(_) => TransitionOutcome::Conflict,
                None => TransitionOutcome::NotFound,
            });
        }

        // 与状态更新同事务写入事件：二者必须原子成立。
        sqlx::query(
            "INSERT INTO repair_ticket_events (ticket_id, operator_id, old_status, new_status, remark) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(request.ticket_id)
        .bind(request.operator_id)
        .bind(request.expected_from.as_str())
        .bind(request.to_status.as_str())
        .bind(request.remark.as_deref())
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(TransitionOutcome::Applied)
    }

    async fn assign(&self, request: &AssignRequest) -> RepoResult<TransitionOutcome> {
        let pool = pool_or_unavailable(&self.pool)?;
        let mut tx = pool.begin().await.map_err(map_db_error)?;

        // 分派"改哪列写哪列"：只更新 assignee_id；`status = $2` 仅作为并发条件（不变更状态）。
        let updated = sqlx::query(
            "UPDATE repair_tickets SET assignee_id = $3, updated_at = now() \
             WHERE id = $1 AND status = $2",
        )
        .bind(request.ticket_id)
        .bind(request.expected_status.as_str())
        .bind(request.assignee_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        if updated.rows_affected() == 0 {
            // 区分"工单不存在"与"并发下状态已被他人改变"（与 apply_transition 同构）。
            let exists: Option<(Uuid,)> =
                sqlx::query_as("SELECT id FROM repair_tickets WHERE id = $1")
                    .bind(request.ticket_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(map_db_error)?;
            return Ok(match exists {
                Some(_) => TransitionOutcome::Conflict,
                None => TransitionOutcome::NotFound,
            });
        }

        // "状态不变的分派事件"：old_status = new_status = 当前状态（P1-R9 建议默认）。
        sqlx::query(
            "INSERT INTO repair_ticket_events (ticket_id, operator_id, old_status, new_status, remark) \
             VALUES ($1, $2, $3, $3, $4)",
        )
        .bind(request.ticket_id)
        .bind(request.operator_id)
        .bind(request.expected_status.as_str())
        .bind(request.remark.as_deref())
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(TransitionOutcome::Applied)
    }

    async fn assignee_manages_school(
        &self,
        assignee_id: Uuid,
        school_id: Uuid,
    ) -> RepoResult<bool> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 一次 EXISTS 查询（走既有 idx_user_roles_user_id）：只返回事实，不在此判定业务规则。
        let exists: (bool,) = sqlx::query_as(
            "SELECT EXISTS( \
                 SELECT 1 FROM user_roles \
                 WHERE user_id = $1 \
                   AND role IN ('service_admin', 'system_admin') \
                   AND (scope_type = 'global' OR (scope_type = 'school' AND scope_id = $2)) \
             )",
        )
        .bind(assignee_id)
        .bind(school_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
        Ok(exists.0)
    }
}

#[derive(Clone)]
pub struct SqlxRepairEventRepo {
    pool: Option<PgPool>,
}

impl SqlxRepairEventRepo {
    pub fn new(pool: Option<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepairEventRepo for SqlxRepairEventRepo {
    async fn list_by_ticket(&self, ticket_id: Uuid) -> RepoResult<Vec<RepairTicketEvent>> {
        let pool = pool_or_unavailable(&self.pool)?;
        // 只读、升序：事件集合随迁移单调增加，便于审计回放。
        let rows = sqlx::query_as::<
            _,
            (
                Uuid,
                Uuid,
                Uuid,
                Option<String>,
                String,
                Option<String>,
                DateTime<Utc>,
            ),
        >(
            "SELECT id, ticket_id, operator_id, old_status, new_status, remark, created_at \
             FROM repair_ticket_events WHERE ticket_id = $1 ORDER BY created_at ASC, id ASC",
        )
        .bind(ticket_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        Ok(rows
            .into_iter()
            .filter_map(
                |(id, ticket_id, operator_id, old_status, new_status, remark, created_at)| {
                    RepairStatus::from_str(&new_status).map(|new_status| RepairTicketEvent {
                        id,
                        ticket_id,
                        operator_id,
                        old_status: old_status.as_deref().and_then(RepairStatus::from_str),
                        new_status,
                        remark,
                        created_at,
                    })
                },
            )
            .collect())
    }
}
