/** 文档处理状态（入库流程：上传 → 处理中 → 失败） */
export type DocumentIngestionStatus = 'uploaded' | 'processing' | 'failed'

export const DOCUMENT_INGESTION_STATUS_DICT: Record<DocumentIngestionStatus, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  uploaded:   { label: '已上传', tagType: 'info' },
  processing: { label: '处理中', tagType: 'warning' },
  failed:     { label: '处理失败', tagType: 'danger' },
}

export const DOCUMENT_INGESTION_STATUS_KEY = {
  UPLOADED: 'uploaded',
  PROCESSING: 'processing',
  FAILED: 'failed',
} as const

/** 文档发布状态（审核流程：草稿 → 待审核 → 已发布 / 已归档） */
export type DocumentStatus = 'draft' | 'pending_review' | 'published' | 'archived'

export const DOCUMENT_STATUS_DICT: Record<DocumentStatus, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  draft:          { label: '草稿',   tagType: 'info' },
  pending_review: { label: '待审核', tagType: 'warning' },
  published:      { label: '已发布', tagType: 'success' },
  archived:       { label: '已归档', tagType: 'info' },
}

export const DOCUMENT_STATUS_KEY = {
  DRAFT: 'draft',
  PENDING_REVIEW: 'pending_review',
  PUBLISHED: 'published',
  ARCHIVED: 'archived',
} as const

export const DOCUMENT_STATUS_OPTIONS = (Object.keys(DOCUMENT_STATUS_DICT) as DocumentStatus[]).map(
  (key) => ({ value: key, label: DOCUMENT_STATUS_DICT[key].label }),
)