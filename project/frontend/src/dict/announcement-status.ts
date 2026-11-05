export type AnnouncementStatus = 'draft' | 'published' | 'withdrawn' | 'expired'

export const ANNOUNCEMENT_STATUS_DICT: Record<AnnouncementStatus, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  draft:     { label: '草稿',   tagType: 'info' },
  published: { label: '已发布', tagType: 'success' },
  withdrawn: { label: '已撤回', tagType: 'warning' },
  expired:   { label: '已失效', tagType: 'danger' },
}

export const ANNOUNCEMENT_STATUS_KEY = {
  DRAFT: 'draft',
  PUBLISHED: 'published',
  WITHDRAWN: 'withdrawn',
  EXPIRED: 'expired',
} as const

export const ANNOUNCEMENT_STATUS_OPTIONS = (Object.keys(ANNOUNCEMENT_STATUS_DICT) as AnnouncementStatus[]).map(
  (key) => ({ value: key, label: ANNOUNCEMENT_STATUS_DICT[key].label }),
)