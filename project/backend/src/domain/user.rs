//! 身份与授权相关领域模型与规则。

use uuid::Uuid;

/// 受控角色枚举；非受控取值一律忽略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Student,
    Teacher,
    Admin,
}

impl Role {
    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "student" => Some(Role::Student),
            "teacher" => Some(Role::Teacher),
            "admin" => Some(Role::Admin),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Role::Student => "student",
            Role::Teacher => "teacher",
            Role::Admin => "admin",
        }
    }

    pub fn is_admin(self) -> bool {
        matches!(self, Role::Admin)
    }
}

/// 授权范围：`scope_type` 为 `global`/`school`/`campus`，`scope_id` 对应学校或校区。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    pub scope_type: String,
    pub scope_id: Option<Uuid>,
}

impl Scope {
    pub fn covers(&self, school_id: Option<Uuid>, campus_id: Option<Uuid>) -> bool {
        match self.scope_type.as_str() {
            "global" => true,
            "school" => self.scope_id.is_some() && self.scope_id == school_id,
            "campus" => self.scope_id.is_some() && self.scope_id == campus_id,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleAssignment {
    pub role: Role,
    pub scope: Scope,
}

/// 请求内当前用户身份（由服务端认证上下文注入，只读）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentUser {
    pub user_id: Uuid,
    pub username: String,
    pub roles: Vec<RoleAssignment>,
    pub school_id: Option<Uuid>,
    pub campus_id: Option<Uuid>,
}

impl CurrentUser {
    pub fn role_names(&self) -> Vec<&'static str> {
        self.roles.iter().map(|a| a.role.as_str()).collect()
    }

    /// 是否为管理员（服务/知识库/系统）。
    pub fn is_admin(&self) -> bool {
        self.roles.iter().any(|a| a.role.is_admin())
    }

    /// 是否为学生（收藏、投递等学生专属动作的准入判断）。
    pub fn is_student(&self) -> bool {
        self.roles.iter().any(|a| matches!(a.role, Role::Student))
    }

    /// 是否为教师（就业指导老师：发布职位、处理投递等教学侧动作）。
    pub fn is_teacher(&self) -> bool {
        self.roles.iter().any(|a| matches!(a.role, Role::Teacher))
    }

    /// 学生本人隔离：仅允许访问自身资源。
    pub fn can_access_self(&self, target_user_id: Uuid) -> bool {
        self.user_id == target_user_id
    }

    /// 管理员是否可管理目标学校/校区范围。
    pub fn can_manage_scope(&self, _school_id: Option<Uuid>, _campus_id: Option<Uuid>) -> bool {
        self.roles.iter().any(|assignment| match assignment.role {
            Role::Admin => true,
            Role::Teacher | Role::Student => false,
        })
    }
}

/// 学生资料（可选项，用于个人信息展示）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Profile {
    pub student_no: Option<String>,
    pub display_name: Option<String>,
    pub school_id: Option<Uuid>,
    pub campus_id: Option<Uuid>,
    pub college: Option<String>,
    pub major: Option<String>,
    pub grade: Option<String>,
    /// 班级（学籍档案抽屉）。
    pub class_name: Option<String>,
    /// GPA（4 分制），文本形式承载 numeric(4,2)。
    pub gpa: Option<String>,
    /// 目标方向：employ / kaoyan / baoyan / abroad / undecided。
    pub goal_direction: Option<String>,
    /// 已选技能标签 slug 列表（对应 tags(kind='skill') 字典）。
    pub skill_tags: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn user(
        roles: Vec<RoleAssignment>,
        school_id: Option<Uuid>,
        campus_id: Option<Uuid>,
    ) -> CurrentUser {
        CurrentUser {
            user_id: Uuid::new_v4(),
            username: "tester".to_string(),
            roles,
            school_id,
            campus_id,
        }
    }

    fn assignment(role: Role, scope_type: &str, scope_id: Option<Uuid>) -> RoleAssignment {
        RoleAssignment {
            role,
            scope: Scope {
                scope_type: scope_type.to_string(),
                scope_id,
            },
        }
    }

    #[test]
    fn unknown_role_is_ignored() {
        assert!(Role::from_str("superuser").is_none());
        assert_eq!(Role::from_str("student"), Some(Role::Student));
    }

    #[test]
    fn student_can_only_access_self() {
        let student = user(vec![assignment(Role::Student, "self", None)], None, None);
        let other = Uuid::new_v4();
        assert!(student.can_access_self(student.user_id));
        assert!(!student.can_access_self(other));
        assert!(!student.can_manage_scope(None, None));
    }

    #[test]
    fn admin_covers_all_scopes() {
        let admin = user(vec![assignment(Role::Admin, "global", None)], None, None);
        assert!(admin.can_manage_scope(Some(Uuid::new_v4()), Some(Uuid::new_v4())));
    }

    #[test]
    fn teacher_cannot_manage_scope() {
        let teacher = user(vec![assignment(Role::Teacher, "global", None)], None, None);
        assert!(!teacher.can_manage_scope(Some(Uuid::new_v4()), None));
    }

    #[test]
    fn only_student_role_passes_student_gate() {
        let student = user(vec![assignment(Role::Student, "self", None)], None, None);
        let teacher = user(vec![assignment(Role::Teacher, "global", None)], None, None);
        let admin = user(vec![assignment(Role::Admin, "global", None)], None, None);
        assert!(student.is_student());
        assert!(!teacher.is_student());
        assert!(!admin.is_student());
    }

    #[test]
    fn only_teacher_role_passes_teacher_gate() {
        let student = user(vec![assignment(Role::Student, "self", None)], None, None);
        let teacher = user(vec![assignment(Role::Teacher, "global", None)], None, None);
        assert!(teacher.is_teacher());
        assert!(!student.is_teacher());
        assert!(!teacher.is_admin());
    }
}
