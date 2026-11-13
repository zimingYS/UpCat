//! 用户管理用例编排：仅 system_admin 可操作。

use std::sync::Arc;
use uuid::Uuid;

use crate::domain::ports::PasswordHasher;
use crate::domain::user::{CurrentUser, Role};
use crate::domain::user_manage::{
    CreateUserCmd, StudentDetailRecord, StudentFilter, StudentRecord, StudentSummary,
    TeacherRecord, UpdateUserCmd, UserListFilter, UserManageRepo, UserRecord, map_repo_error,
};
use crate::error::AppError;

pub struct UserManageService {
    repo: Arc<dyn UserManageRepo>,
    hasher: Arc<dyn PasswordHasher>,
}

impl UserManageService {
    pub fn new(repo: Arc<dyn UserManageRepo>, hasher: Arc<dyn PasswordHasher>) -> Self {
        Self { repo, hasher }
    }

    pub async fn list(
        &self,
        actor: &CurrentUser,
        filter: UserListFilter,
    ) -> Result<Vec<UserRecord>, AppError> {
        require_system_admin(actor)?;
        self.repo.list(&filter).await.map_err(map_repo_error)
    }

    pub async fn count(
        &self,
        actor: &CurrentUser,
        filter: &UserListFilter,
    ) -> Result<i64, AppError> {
        require_system_admin(actor)?;
        self.repo.count(filter).await.map_err(map_repo_error)
    }

    pub async fn create(
        &self,
        actor: &CurrentUser,
        mut cmd: CreateUserCmd,
    ) -> Result<UserRecord, AppError> {
        require_system_admin(actor)?;
        cmd.password_hash = self
            .hasher
            .hash(&cmd.password_hash)
            .map_err(|_| AppError::internal("密码哈希失败"))?;
        self.repo.create(&cmd).await.map_err(map_repo_error)
    }

    pub async fn update(
        &self,
        actor: &CurrentUser,
        id: Uuid,
        mut cmd: UpdateUserCmd,
    ) -> Result<UserRecord, AppError> {
        require_system_admin(actor)?;
        if let Some(ref pw) = cmd.password_hash {
            cmd.password_hash = Some(
                self.hasher
                    .hash(pw)
                    .map_err(|_| AppError::internal("密码哈希失败"))?,
            );
        }
        self.repo.update(id, &cmd).await.map_err(map_repo_error)
    }

    pub async fn toggle_status(
        &self,
        actor: &CurrentUser,
        id: Uuid,
    ) -> Result<UserRecord, AppError> {
        require_system_admin(actor)?;
        if actor.user_id == id {
            return Err(AppError::forbidden("不能禁用/启用自己"));
        }
        self.repo.toggle_status(id).await.map_err(map_repo_error)
    }

    pub async fn delete(&self, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
        require_system_admin(actor)?;
        if actor.user_id == id {
            return Err(AppError::forbidden("不能删除自己"));
        }
        self.repo.delete(id).await.map_err(map_repo_error)
    }

    /// 学生名单（只读，管理端学生页）。
    pub async fn list_students(
        &self,
        actor: &CurrentUser,
        filter: StudentFilter,
    ) -> Result<Vec<StudentRecord>, AppError> {
        require_system_admin(actor)?;
        self.repo
            .list_students(&filter)
            .await
            .map_err(map_repo_error)
    }

    pub async fn count_students(
        &self,
        actor: &CurrentUser,
        filter: &StudentFilter,
    ) -> Result<i64, AppError> {
        require_system_admin(actor)?;
        self.repo
            .count_students(filter)
            .await
            .map_err(map_repo_error)
    }

    /// 年级筛选项 + 顶部汇总卡片（口径固定全站学生，不受筛选影响）。
    pub async fn student_overview(
        &self,
        actor: &CurrentUser,
    ) -> Result<(Vec<String>, StudentSummary), AppError> {
        require_system_admin(actor)?;
        let grades = self
            .repo
            .student_grades(None)
            .await
            .map_err(map_repo_error)?;
        let summary = self
            .repo
            .student_summary(None)
            .await
            .map_err(map_repo_error)?;
        Ok((grades, summary))
    }

    /// 班级筛选项（档案里已填班级去重）。
    pub async fn student_classes(&self, actor: &CurrentUser) -> Result<Vec<String>, AppError> {
        require_system_admin(actor)?;
        self.repo
            .student_classes(None)
            .await
            .map_err(map_repo_error)
    }

    // ---- 师生绑定 ----

    /// 教师账号列表（含名下学生数），供管理端分配指导老师。
    pub async fn list_teachers(
        &self,
        actor: &CurrentUser,
    ) -> Result<Vec<TeacherRecord>, AppError> {
        require_system_admin(actor)?;
        self.repo.list_teachers().await.map_err(map_repo_error)
    }

    /// 给某位学生分配 / 改派 / 解除指导老师（仅管理员）。
    pub async fn assign_advisor(
        &self,
        actor: &CurrentUser,
        student_id: Uuid,
        advisor_id: Option<Uuid>,
    ) -> Result<(), AppError> {
        require_system_admin(actor)?;
        self.repo
            .set_advisor(student_id, advisor_id)
            .await
            .map_err(|err| match err {
                crate::domain::ports::RepoError::NotFound => {
                    AppError::not_found("学生不存在，或指定的老师不是教师账号")
                }
                other => map_repo_error(other),
            })
    }

    /// 按班级批量分配指导老师（班主任制，仅管理员）。
    ///
    /// 学生名单页「按班级分配」用：一个班的全部学生一次绑定同一位老师，
    /// 这样教师端「我的学生」与班级一一对应，学生端也能看到自己的老师。
    pub async fn assign_class_advisor(
        &self,
        actor: &CurrentUser,
        grade: &str,
        class_name: &str,
        advisor_id: Option<Uuid>,
    ) -> Result<u64, AppError> {
        require_system_admin(actor)?;
        let grade = grade.trim();
        let class_name = class_name.trim();
        if grade.is_empty() || class_name.is_empty() {
            return Err(AppError::validation("年级与班级不能为空"));
        }
        if let Some(id) = advisor_id {
            let teachers = self.repo.list_teachers().await.map_err(map_repo_error)?;
            if !teachers.iter().any(|t| t.id == id) {
                return Err(AppError::not_found("指定的老师不存在或不是教师账号"));
            }
        }
        self.repo
            .assign_advisor_by_class(grade, class_name, advisor_id)
            .await
            .map_err(map_repo_error)
    }

    // ---- 教师端（只看本人名下学生）----
    pub async fn teacher_students(
        &self,
        actor: &CurrentUser,
        mut filter: StudentFilter,
    ) -> Result<Vec<StudentRecord>, AppError> {
        require_teacher(actor)?;
        filter.advisor_id = Some(actor.user_id);
        self.repo
            .list_students(&filter)
            .await
            .map_err(map_repo_error)
    }

    pub async fn teacher_count_students(
        &self,
        actor: &CurrentUser,
        filter: &StudentFilter,
    ) -> Result<i64, AppError> {
        require_teacher(actor)?;
        let mut filter = filter.clone();
        filter.advisor_id = Some(actor.user_id);
        self.repo
            .count_students(&filter)
            .await
            .map_err(map_repo_error)
    }

    /// 教师端筛选项 + 汇总：口径限定本人名下学生。
    pub async fn teacher_overview(
        &self,
        actor: &CurrentUser,
    ) -> Result<(Vec<String>, Vec<String>, StudentSummary), AppError> {
        require_teacher(actor)?;
        let advisor = Some(actor.user_id);
        let grades = self
            .repo
            .student_grades(advisor)
            .await
            .map_err(map_repo_error)?;
        let classes = self
            .repo
            .student_classes(advisor)
            .await
            .map_err(map_repo_error)?;
        let summary = self
            .repo
            .student_summary(advisor)
            .await
            .map_err(map_repo_error)?;
        Ok((grades, classes, summary))
    }

    /// 教师端学生详情：只能看自己名下的学生。
    pub async fn teacher_student_detail(
        &self,
        actor: &CurrentUser,
        user_id: Uuid,
    ) -> Result<StudentDetailRecord, AppError> {
        require_teacher(actor)?;
        let detail = self
            .repo
            .student_detail(user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("学生不存在"))?;
        if detail.advisor_id != Some(actor.user_id) {
            return Err(AppError::forbidden("该学生不在您的名下"));
        }
        Ok(detail)
    }

    /// 学生详情聚合（学籍 + 测评 + 升学目标 + 去向）。
    pub async fn student_detail(
        &self,
        actor: &CurrentUser,
        user_id: Uuid,
    ) -> Result<StudentDetailRecord, AppError> {
        require_system_admin(actor)?;
        self.repo
            .student_detail(user_id)
            .await
            .map_err(map_repo_error)?
            .ok_or_else(|| AppError::not_found("学生不存在"))
    }
}

fn require_system_admin(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.roles.iter().any(|r| r.role == Role::Admin) {
        Ok(())
    } else {
        Err(AppError::forbidden("仅管理员可管理用户"))
    }
}

fn require_teacher(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.roles.iter().any(|r| r.role == Role::Teacher) {
        Ok(())
    } else {
        Err(AppError::forbidden("仅教师可查看名下学生"))
    }
}
