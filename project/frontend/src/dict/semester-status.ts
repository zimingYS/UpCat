export type SemesterStatus = 'active' | 'archived'

export const SEMESTER_STATUS_DICT: Record<SemesterStatus, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  active:   { label: '启用',   tagType: 'success' },
  archived: { label: '已归档', tagType: 'info' },
}

export const SEMESTER_STATUS_KEY = {
  ACTIVE: 'active',
  ARCHIVED: 'archived',
} as const

export const SEMESTER_STATUS_OPTIONS = (Object.keys(SEMESTER_STATUS_DICT) as SemesterStatus[]).map(
  (key) => ({ value: key, label: SEMESTER_STATUS_DICT[key].label }),
)