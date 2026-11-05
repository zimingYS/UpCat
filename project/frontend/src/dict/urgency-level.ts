/** 紧急程度（AI 报修提取，非用户自选） */
export type UrgencyLevel = 'urgent' | 'normal' | 'low'

export const URGENCY_LEVEL_DICT: Record<UrgencyLevel, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  urgent: { label: '紧急', tagType: 'danger' },
  normal: { label: '普通', tagType: 'primary' },
  low:    { label: '低',   tagType: 'info' },
}

export const URGENCY_LEVEL_KEY = {
  URGENT: 'urgent',
  NORMAL: 'normal',
  LOW: 'low',
} as const

export const URGENCY_LEVEL_OPTIONS = (Object.keys(URGENCY_LEVEL_DICT) as UrgencyLevel[]).map(
  (key) => ({ value: key, label: URGENCY_LEVEL_DICT[key].label }),
)