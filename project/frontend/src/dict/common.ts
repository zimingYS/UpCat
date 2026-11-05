export const WEEKDAY_LABELS = ['', '一', '二', '三', '四', '五', '六', '日'] as const

export const CAMPUS_LIST = [
  { label: '主校区', value: 'c001' },
  { label: '分校区', value: 'c002' },
] as const

export const HTTP_ERROR_MSG = {
  GENERIC: '请求失败',
  NETWORK: '网络异常，请稍后重试',
  SERVER_DOWN: '后端服务未启动或不可达，请确认 Rust 后端已运行',
  TOKEN_EXPIRED: '登录已过期，请重新登录',
  NETWORK_UNREACHABLE: '无法连接后端服务，请确认 Rust 后端已运行 (默认 http://127.0.0.1:8080)',
} as const

export const SERVER_ERROR_STATUSES = [0, 502, 503, 504]