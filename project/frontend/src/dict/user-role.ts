export type UserRole = 'student' | 'teacher' | 'admin'

export const USER_ROLE_DICT: Record<UserRole, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
  description: string
}> = {
  student: { label: '学生',   tagType: 'info',    description: '在校学生' },
  teacher: { label: '教师',   tagType: 'warning', description: '就业指导老师' },
  admin:   { label: '管理员', tagType: 'danger',  description: '系统管理员' },
}

export const USER_ROLE_KEY = {
  STUDENT: 'student',
  TEACHER: 'teacher',
  ADMIN: 'admin',
} as const

export const USER_ROLE_OPTIONS = (Object.keys(USER_ROLE_DICT) as UserRole[]).map(
  (key) => ({ value: key, label: USER_ROLE_DICT[key].label }),
)

export const ADMIN_ROLE_KEYS: UserRole[] = ['admin']