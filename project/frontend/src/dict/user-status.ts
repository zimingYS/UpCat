export type UserStatus = 'active' | 'disabled'

export const USER_STATUS_DICT: Record<UserStatus, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  active:   { label: '正常', tagType: 'success' },
  disabled: { label: '禁用', tagType: 'danger' },
}

export const USER_STATUS_KEY = {
  ACTIVE: 'active',
  DISABLED: 'disabled',
} as const

export const USER_STATUS_OPTIONS = (Object.keys(USER_STATUS_DICT) as UserStatus[]).map(
  (key) => ({ value: key, label: USER_STATUS_DICT[key].label }),
)