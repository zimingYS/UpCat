/**
 * 工作台首页 API —— 学生 C 端聚合数据
 * 暂用 mock 数据，后续对接 Rust 后端 /api/v1/home/*
 * 真实调用示例：return request<T>({ url: "/home/xxx", method: "get" });
 */
/** mock 辅助：模拟异步返回，后续替换为真实 request 调用 */
const mock = <T>(data: T, delay = 300): Promise<T> =>
  new Promise((resolve) => setTimeout(() => resolve(data), delay));

/** 今日课表课程项 */
export interface ScheduleCourse {
  id: string;
  name: string;
  teacher: string;
  classroom: string;
  start_time: string;
  end_time: string;
  periods: string;
}

/** 待办数量统计 */
export interface TodoCount {
  checklist_pending: number;
  ticket_pending_confirm: number;
}

/** 报修概览统计 */
export interface RepairOverview {
  pending: number;
  processing: number;
  wait_confirm: number;
}

/** 校园通知 */
export interface NoticeItem {
  id: string;
  title: string;
  published_at: string;
}

/** 欢迎信息 */
export interface WelcomeInfo {
  date: string;
  semester: string;
  week: string;
}

/** 获取欢迎信息（日期/学期/周次） */
export const getWelcomeInfoApi = (): Promise<WelcomeInfo> => {
  // TODO: 对接后端 return request<WelcomeInfo>({ url: "/home/welcome", method: "get" });
  return mock<WelcomeInfo>({
    date: "2026年11月1日 星期日",
    semester: "2026-2027学年第一学期",
    week: "第9周"
  });
};

/** 获取今日课表 */
export const getTodayScheduleApi = (): Promise<ScheduleCourse[]> => {
  // TODO: 对接后端 return request<ScheduleCourse[]>({ url: "/home/today-schedule", method: "get" });
  return mock<ScheduleCourse[]>([
    { id: "1", name: "高等数学(上)", teacher: "张明远", classroom: "教A-301", start_time: "08:00", end_time: "09:40", periods: "1-2节" },
    { id: "2", name: "大学英语(精读)", teacher: "李文静", classroom: "外语楼-205", start_time: "10:00", end_time: "11:40", periods: "3-4节" },
    { id: "3", name: "数据结构", teacher: "王建国", classroom: "信息楼-412", start_time: "14:00", end_time: "15:40", periods: "5-6节" },
    { id: "4", name: "线性代数", teacher: "赵雪梅", classroom: "教B-118", start_time: "16:00", end_time: "17:40", periods: "7-8节" }
  ]);
};

/** 获取待办数量统计 */
export const getTodoCountApi = (): Promise<TodoCount> => {
  // TODO: 对接后端 return request<TodoCount>({ url: "/home/todo-count", method: "get" });
  return mock<TodoCount>({ checklist_pending: 5, ticket_pending_confirm: 2 });
};

/** 获取报修概览统计 */
export const getRepairOverviewApi = (): Promise<RepairOverview> => {
  // TODO: 对接后端 return request<RepairOverview>({ url: "/home/repair-overview", method: "get" });
  return mock<RepairOverview>({ pending: 1, processing: 2, wait_confirm: 1 });
};

/** 获取最新校园通知 */
export const getLatestNoticesApi = (): Promise<NoticeItem[]> => {
  // TODO: 对接后端 return request<NoticeItem[]>({ url: "/home/latest-notices", method: "get" });
  return mock<NoticeItem[]>([
    { id: "1", title: "关于2026年国庆节放假安排的通知", published_at: "2026-10-28" },
    { id: "2", title: "第十二届校园文化艺术节开幕邀请", published_at: "2026-10-26" },
    { id: "3", title: "图书馆电子资源访问升级公告", published_at: "2026-10-25" }
  ]);
};