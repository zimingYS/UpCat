export type WorkflowStatus = 'draft' | 'published' | 'withdrawn'

export const WORKFLOW_STATUS_DICT: Record<WorkflowStatus, {
  label: string
  tagType: 'primary' | 'success' | 'warning' | 'danger' | 'info'
}> = {
  draft:     { label: '草稿',   tagType: 'info' },
  published: { label: '已发布', tagType: 'success' },
  withdrawn: { label: '已撤回', tagType: 'warning' },
}

export const WORKFLOW_STATUS_KEY = {
  DRAFT: 'draft',
  PUBLISHED: 'published',
  WITHDRAWN: 'withdrawn',
} as const

export const WORKFLOW_STATUS_OPTIONS = (Object.keys(WORKFLOW_STATUS_DICT) as WorkflowStatus[]).map(
  (key) => ({ value: key, label: WORKFLOW_STATUS_DICT[key].label }),
)