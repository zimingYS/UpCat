/**
 * 待办日程 API —— 待办管理与统计
 * 暂用 mock 数据，后续对接 Rust 后端 /api/v1/todos/*
 * 真实调用示例：return request<T>({ url: "/todos", method: "get" });
 */
const mock = <T>(data: T, delay = 300): Promise<T> =>
  new Promise((resolve) => setTimeout(() => resolve(data), delay));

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
  // TODO: 对接后端 return request<TodoStats>({ url: "/todos/stats", method: "get" });
  return mock<TodoStats>({ today: 3, week: 7, done: 12 });
};

/** 获取待办列表 */
export const getTodoListApi = (): Promise<TodoItem[]> => {
  // TODO: 对接后端 return request<TodoItem[]>({ url: "/todos", method: "get" });
  return mock<TodoItem[]>([
    { id: "t1", title: "提交国家奖学金申请表", source: "checklist", deadline: "2026-11-05", status: "pending" },
    { id: "t2", title: "英语六级报名缴费", source: "checklist", deadline: "2026-11-03", status: "pending" },
    { id: "t3", title: "确认宿舍空调维修结果", source: "checklist", deadline: "2026-11-02", status: "pending" },
    { id: "t4", title: "归还图书馆借阅书籍", source: "manual", deadline: "2026-11-04", status: "pending" },
    { id: "t5", title: "预约下周心理咨询", source: "manual", deadline: "2026-11-06", status: "pending" },
    { id: "t6", title: "提交在读证明申请", source: "checklist", deadline: "2026-10-28", status: "done" },
    { id: "t7", title: "完成期中教学评价", source: "checklist", deadline: "2026-10-30", status: "done" }
  ]);
};

/** 新增待办（手动添加） */
export const addTodoApi = (data: { title: string; deadline: string }): Promise<TodoItem> => {
  // TODO: 对接后端 return request<TodoItem>({ url: "/todos", method: "post", data });
  return mock<TodoItem>({
    id: `t${Date.now()}`,
    title: data.title,
    source: "manual",
    deadline: data.deadline,
    status: "pending"
  });
};

/** 完成待办 */
export const completeTodoApi = (id: string): Promise<void> => {
  // TODO: 对接后端 return request<void>({ url: `/todos/${id}/complete`, method: "put" });
  return new Promise((resolve) => setTimeout(() => resolve(), 300));
};

/** 删除待办 */
export const deleteTodoApi = (id: string): Promise<void> => {
  // TODO: 对接后端 return request<void>({ url: `/todos/${id}`, method: "delete" });
  return new Promise((resolve) => setTimeout(() => resolve(), 300));
};