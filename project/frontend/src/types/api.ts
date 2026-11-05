/** 统一响应包络（对齐 API 接口契约 §1.2/§1.3） */
export interface ApiResponse<T = unknown> {
  code: number
  message: string
  data: T
  request_id: string
}

/** 错误响应包络 */
export interface ApiErrorResponse {
  code: number
  error_code: string
  message: string
  data: null
  request_id: string
  details?: { field: string; reason: string }[]
}

/** 列表分页数据（对齐后端 PageDto） */
export interface PageData<T> {
  items: T[]
  page: number
  page_size: number
  total: number
}