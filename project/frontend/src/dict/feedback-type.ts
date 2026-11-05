/** 反馈类型（AI 回答点赞/点踩） */
export type FeedbackType = 'positive' | 'negative'

export const FEEDBACK_TYPE_DICT: Record<FeedbackType, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  positive: { label: '有用', tagType: 'success' },
  negative: { label: '无用', tagType: 'danger' },
}

export const FEEDBACK_TYPE_KEY = {
  POSITIVE: 'positive',
  NEGATIVE: 'negative',
} as const

export const FEEDBACK_TYPE_OPTIONS = (Object.keys(FEEDBACK_TYPE_DICT) as FeedbackType[]).map(
  (key) => ({ value: key, label: FEEDBACK_TYPE_DICT[key].label }),
)