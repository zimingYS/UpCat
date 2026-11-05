export type UserRole = 'student' | 'service_admin' | 'knowledge_admin' | 'system_admin'

export const USER_ROLE_DICT: Record<UserRole, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
  description: string
}> = {
  student:         { label: '学生',         tagType: 'info',    description: '在校学生' },
  service_admin:   { label: '服务管理员',   tagType: 'warning', description: '后勤/教务/学生处管理员' },
  knowledge_admin: { label: '知识库管理员', tagType: 'success', description: '信息中心/知识运营' },
  system_admin:    { label: '系统管理员',   tagType: 'danger',  description: 'IT 系统管理员' },
}

export const USER_ROLE_KEY = {
  STUDENT: 'student',
  SERVICE_ADMIN: 'service_admin',
  KNOWLEDGE_ADMIN: 'knowledge_admin',
  SYSTEM_ADMIN: 'system_admin',
} as const

export const USER_ROLE_OPTIONS = (Object.keys(USER_ROLE_DICT) as UserRole[]).map(
  (key) => ({ value: key, label: USER_ROLE_DICT[key].label }),
)

export const ADMIN_ROLE_KEYS: UserRole[] = ['service_admin', 'knowledge_admin', 'system_admin']