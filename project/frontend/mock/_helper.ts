/** 统一成功响应包络（对齐 request.ts 响应拦截器期望的 { code, message, data } 结构） */
export const ok = <T>(data: T) => ({ code: 200, message: "ok", data });
export const created = <T>(data: T) => ({ code: 201, message: "created", data });
export const noContent = () => ({ code: 204, message: "no content", data: null });

/** 模拟延迟（ms），可在 defineMock 项中用 delay 字段替代 */
export const delay = (ms: number) => new Promise((r) => setTimeout(r, ms));