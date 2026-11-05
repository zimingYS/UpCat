export type RepairStatus =
  | 'submitted' | 'accepted' | 'processing'
  | 'pending_confirmation' | 'completed' | 'rejected' | 'cancelled'

export const REPAIR_STATUS_DICT: Record<RepairStatus, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  submitted:             { label: '已提交', tagType: 'info' },
  accepted:              { label: '已受理', tagType: 'primary' },
  processing:            { label: '处理中', tagType: 'warning' },
  pending_confirmation:  { label: '待确认', tagType: 'warning' },
  completed:             { label: '已完成', tagType: 'success' },
  rejected:              { label: '已驳回', tagType: 'danger' },
  cancelled:             { label: '已取消', tagType: 'info' },
}

export const REPAIR_STATUS_KEY = {
  SUBMITTED: 'submitted',
  ACCEPTED: 'accepted',
  PROCESSING: 'processing',
  PENDING_CONFIRMATION: 'pending_confirmation',
  COMPLETED: 'completed',
  REJECTED: 'rejected',
  CANCELLED: 'cancelled',
} as const

export const REPAIR_STATUS_OPTIONS = (Object.keys(REPAIR_STATUS_DICT) as RepairStatus[]).map(
  (key) => ({ value: key, label: REPAIR_STATUS_DICT[key].label }),
)

export const REPAIR_TERMINAL_STATUSES: RepairStatus[] = ['completed', 'rejected', 'cancelled']