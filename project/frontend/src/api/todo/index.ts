/**
 * 待办日程 API —— 待办管理与统计
 * 对接 Rust 后端 /api/v1/todos/*（dev 环境由 mock 拦截，生产走同源代理）
 */
import { request } from "@/utils/request.ts";

/** 待办状态 */
export type TodoStatus = "pending" | "done";

/** 待办来源 */
export type TodoSource = "checklist" | "manual";

/** 待办项 */
export interface TodoItem {
  id: string;
  title: string;
  source: TodoSource;
  deadline: string;
  status: TodoStatus;
}

/** 待办统计 */
export interface TodoStats {
  today: number;
  week: number;
  done: number;
}

/** 获取待办统计 */
export const getTodoStatsApi = (): Promise<TodoStats> => {
  return request<TodoStats>({ url: "/todos/stats", method: "get" });
};

/** 获取待办列表 */
export const getTodoListApi = (): Promise<TodoItem[]> => {
  return request<TodoItem[]>({ url: "/todos", method: "get" });
};

/** 新增待办（手动添加） */
export const addTodoApi = (data: { title: string; deadline: string }): Promise<TodoItem> => {
  return request<TodoItem>({ url: "/todos", method: "post", data });
};

/** 完成待办 */
export const completeTodoApi = (id: string): Promise<void> => {
  return request<void>({ url: `/todos/${id}/complete`, method: "put" });
};

/** 删除待办 */
export const deleteTodoApi = (id: string): Promise<void> => {
  return request<void>({ url: `/todos/${id}`, method: "delete" });
};