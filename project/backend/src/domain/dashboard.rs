//! 首页聚合的领域值对象与投影纯函数。
//!
//! "为什么"：
//! - 首页报修汇总**只呈现契约约定的三键**（`submitted` / `processing` / `pending_confirmation`）；
//!   其余状态（`accepted` 由管理员处理中、`completed`/`rejected`/`cancelled` 已终结）
//!   不属于契约字段，一律不计入，避免前端类型漂移。
//! - 投影为**纯函数**（不触库、不依赖 axum/sqlx），可独立单测；重复状态行按求和处理以防御脏数据。
//! - `DashboardView` 因组合 `application::schedule::ScheduleCourse` 而置于 `application` 层，
//!   本模块只放与 `application` 无关的值对象。

use crate::domain::repair::RepairStatus;

/// 单个状态的计数行（来自仓储只读查询）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairStatusCount {
    pub status: RepairStatus,
    pub count: i64,
}

/// 本人报修三键汇总（对齐 `api.md` §3.3 `repair_summary`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RepairSummary {
    pub submitted: i64,
    pub processing: i64,
    pub pending_confirmation: i64,
}

/// 首页个人信息（承载空值语义）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DashboardProfile {
    pub display_name: Option<String>,
    pub school_name: Option<String>,
}

/// 将"按状态计数"投影为契约三键；缺失键计 0，重复状态按求和。
pub fn project_repair_summary(counts: &[RepairStatusCount]) -> RepairSummary {
    let mut summary = RepairSummary::default();
    for item in counts {
        match item.status {
            RepairStatus::Submitted => summary.submitted += item.count,
            RepairStatus::Processing => summary.processing += item.count,
            RepairStatus::PendingConfirmation => summary.pending_confirmation += item.count,
            // 契约外的状态不计入（见模块注释）。
            RepairStatus::Accepted
            | RepairStatus::Completed
            | RepairStatus::Rejected
            | RepairStatus::Cancelled => {}
        }
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(items: &[(RepairStatus, i64)]) -> Vec<RepairStatusCount> {
        items
            .iter()
            .map(|(status, count)| RepairStatusCount {
                status: *status,
                count: *count,
            })
            .collect()
    }

    #[test]
    fn projects_only_contract_three_keys() {
        let summary = project_repair_summary(&counts(&[
            (RepairStatus::Submitted, 2),
            (RepairStatus::Processing, 1),
            (RepairStatus::Completed, 3),
        ]));
        assert_eq!(
            summary,
            RepairSummary {
                submitted: 2,
                processing: 1,
                pending_confirmation: 0
            }
        );
    }

    #[test]
    fn empty_counts_yield_zero() {
        assert_eq!(
            project_repair_summary(&[]),
            RepairSummary {
                submitted: 0,
                processing: 0,
                pending_confirmation: 0
            }
        );
    }

    #[test]
    fn non_contract_statuses_are_ignored() {
        let summary = project_repair_summary(&counts(&[
            (RepairStatus::Accepted, 5),
            (RepairStatus::Rejected, 4),
            (RepairStatus::Cancelled, 3),
            (RepairStatus::PendingConfirmation, 1),
        ]));
        assert_eq!(
            summary,
            RepairSummary {
                submitted: 0,
                processing: 0,
                pending_confirmation: 1
            }
        );
    }

    #[test]
    fn duplicate_status_rows_are_summed() {
        let summary = project_repair_summary(&counts(&[
            (RepairStatus::Submitted, 1),
            (RepairStatus::Submitted, 1),
        ]));
        assert_eq!(summary.submitted, 2);
    }

    #[test]
    fn status_values_remain_controlled() {
        assert!(RepairStatus::from_str("submitted").is_some());
        assert!(RepairStatus::from_str("pending_confirmation").is_some());
        assert!(RepairStatus::from_str("unknown").is_none());
    }
}
