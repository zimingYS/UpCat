export type ApplicationStatus = 'pending' | 'processing' | 'wait_confirm' | 'done' | 'cancelled'

export const APPLICATION_STATUS_DICT: Record<ApplicationStatus, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  pending:      { label: '待受理', tagType: 'info' },
  processing:   { label: '处理中', tagType: 'warning' },
  wait_confirm: { label: '待确认', tagType: 'primary' },
  done:         { label: '已完成', tagType: 'success' },
  cancelled:    { label: '已取消', tagType: 'danger' },
}

export const APPLICATION_STATUS_KEY = {
  PENDING: 'pending',
  PROCESSING: 'processing',
  WAIT_CONFIRM: 'wait_confirm',
  DONE: 'done',
  CANCELLED: 'cancelled',
} as const

export const APPLICATION_STATUS_OPTIONS = (Object.keys(APPLICATION_STATUS_DICT) as ApplicationStatus[]).map(
  (key) => ({ value: key, label: APPLICATION_STATUS_DICT[key].label }),
)