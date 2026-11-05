/** 单双周类型（课表周次配置） */
export type WeekType = 'every' | 'odd' | 'even'

export const WEEK_TYPE_DICT: Record<WeekType, { label: string }> = {
  every: { label: '每周' },
  odd:   { label: '单周' },
  even:  { label: '双周' },
}

export const WEEK_TYPE_KEY = {
  EVERY: 'every',
  ODD: 'odd',
  EVEN: 'even',
} as const

export const WEEK_TYPE_OPTIONS = (Object.keys(WEEK_TYPE_DICT) as WeekType[]).map(
  (key) => ({ value: key, label: WEEK_TYPE_DICT[key].label }),
)