/**
 * 个人中心 API —— 资料、课程、工单、对话、反馈
 * 暂用 mock 数据，后续对接 Rust 后端 /api/v1/profile/*
 * 真实调用示例：return request<T>({ url: "/profile", method: "get" });
 */
const mock = <T>(data: T, delay = 300): Promise<T> =>
  new Promise((resolve) => setTimeout(() => resolve(data), delay));

/** 用户基本信息 */
export interface UserProfile {
  id: string;
  avatar: string;
  name: string;
  student_no: string;
  school: string;
  college: string;
  major: string;
  grade: string;
  nickname: string;
  phone: string;
  email: string;
}

/** 我的课程 */
export interface MyCourse {
  id: string;
  name: string;
  teacher: string;
  credit: number;
  classroom: string;
  schedule: string;
}

/** 我的工单 */
export interface MyTicket {
  id: string;
  title: string;
  type: string;
  status: string;
  created_at: string;
}

/** 对话会话 */
export interface ChatSession {
  id: string;
  title: string;
  message_count: number;
  last_time: string;
}

/** 反馈记录 */
export interface FeedbackItem {
  id: string;
  question: string;
  rating: string;
  remark: string;
  time: string;
}

/** 获取用户资料 */
export const getProfileApi = (): Promise<UserProfile> => {
  // TODO: 对接后端 return request<UserProfile>({ url: "/profile", method: "get" });
  return mock<UserProfile>({
    id: "u001",
    avatar: "",
    name: "陈思远",
    student_no: "202401010326",
    school: "华东理工大学",
    college: "信息科学与工程学院",
    major: "计算机科学与技术",
    grade: "2024级",
    nickname: "思远",
    phone: "138****6688",
    email: "chensy@stu.edu.cn"
  });
};

/** 更新用户资料（昵称/手机/邮箱） */
export const updateProfileApi = (data: Partial<Pick<UserProfile, "nickname" | "phone" | "email">>): Promise<void> => {
  // TODO: 对接后端 return request<void>({ url: "/profile", method: "put", data });
  return new Promise((resolve) => setTimeout(() => resolve(), 300));
};

/** 获取我的课程（本学期） */
export const getMyCoursesApi = (): Promise<MyCourse[]> => {
  // TODO: 对接后端 return request<MyCourse[]>({ url: "/profile/courses", method: "get" });
  return mock<MyCourse[]>([
    { id: "c1", name: "高等数学(上)", teacher: "张明远", credit: 4, classroom: "教A-301", schedule: "周一 1-2节、周三 1-2节" },
    { id: "c2", name: "大学英语(精读)", teacher: "李文静", credit: 3, classroom: "外语楼-205", schedule: "周二 3-4节、周四 3-4节" },
    { id: "c3", name: "数据结构", teacher: "王建国", credit: 4, classroom: "信息楼-412", schedule: "周一 5-6节、周五 5-6节" },
    { id: "c4", name: "线性代数", teacher: "赵雪梅", credit: 3, classroom: "教B-118", schedule: "周三 7-8节" },
    { id: "c5", name: "计算机组成原理", teacher: "孙志强", credit: 4, classroom: "信息楼-308", schedule: "周二 1-2节、周四 1-2节" }
  ]);
};

/** 获取我的报修工单 */
export const getMyTicketsApi = (): Promise<MyTicket[]> => {
  // TODO: 对接后端 return request<MyTicket[]>({ url: "/profile/tickets", method: "get" });
  return mock<MyTicket[]>([
    { id: "T20261030001", title: "宿舍空调不制冷", type: "电器报修", status: "处理中", created_at: "2026-10-30 14:35" },
    { id: "T20261015002", title: "卫生间水管漏水", type: "水暖报修", status: "已完成", created_at: "2026-10-15 21:10" },
    { id: "T20261008003", title: "门锁损坏", type: "家具报修", status: "已完成", created_at: "2026-10-08 10:20" }
  ]);
};

/** 获取 AI 对话历史会话列表 */
export const getChatHistoryApi = (): Promise<ChatSession[]> => {
  // TODO: 对接后端 return request<ChatSession[]>({ url: "/profile/chats", method: "get" });
  return mock<ChatSession[]>([
    { id: "s1", title: "请假流程咨询", message_count: 8, last_time: "2026-10-31 09:30" },
    { id: "s2", title: "奖学金申请条件", message_count: 12, last_time: "2026-10-28 20:15" },
    { id: "s3", title: "宿舍调换政策", message_count: 6, last_time: "2026-10-25 14:48" },
    { id: "s4", title: "成绩复查怎么办理", message_count: 5, last_time: "2026-10-20 11:22" }
  ]);
};

/** 获取回答反馈记录 */
export const getFeedbackListApi = (): Promise<FeedbackItem[]> => {
  // TODO: 对接后端 return request<FeedbackItem[]>({ url: "/profile/feedbacks", method: "get" });
  return mock<FeedbackItem[]>([
    { id: "f1", question: "如何申请国家奖学金？", rating: "满意", remark: "回答很详细，对我帮助很大", time: "2026-10-28 20:18" },
    { id: "f2", question: "请假需要哪些材料？", rating: "满意", remark: "", time: "2026-10-31 09:32" },
    { id: "f3", question: "宿舍调换的流程是什么？", rating: "一般", remark: "希望可以更具体一些", time: "2026-10-25 14:50" }
  ]);
};