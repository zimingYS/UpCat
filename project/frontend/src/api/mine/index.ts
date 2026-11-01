/**
 * 我的申请 API —— 申请记录与详情
 * 暂用 mock 数据，后续对接 Rust 后端 /api/v1/applications/*
 * 真实调用示例：return request<T>({ url: "/applications", method: "get", params });
 */
const mock = <T>(data: T, delay = 300): Promise<T> =>
  new Promise((resolve) => setTimeout(() => resolve(data), delay));

/** 申请状态枚举 */
export type ApplicationStatus = "pending" | "processing" | "wait_confirm" | "done" | "cancelled";

/** 申请记录 */
export interface ApplicationItem {
  id: string;
  type: string;
  title: string;
  status: ApplicationStatus;
  submitted_at: string;
}

/** 处理历史时间线节点 */
export interface ProcessNode {
  id: string;
  action: string;
  operator: string;
  time: string;
  remark: string;
}

/** 申请详情 */
export interface ApplicationDetail {
  id: string;
  type: string;
  title: string;
  status: ApplicationStatus;
  submitted_at: string;
  content: string;
  history: ProcessNode[];
}

/** 分页结果 */
export interface PageResult<T> {
  list: T[];
  total: number;
}

/** 状态中文映射 */
export const statusLabel: Record<ApplicationStatus, string> = {
  pending: "待受理",
  processing: "处理中",
  wait_confirm: "待确认",
  done: "已完成",
  cancelled: "已取消"
};

const mockList: ApplicationItem[] = [
  { id: "APP20261031001", type: "请假", title: "事假申请（11月3日）", status: "processing", submitted_at: "2026-10-31 09:12" },
  { id: "APP20261030002", type: "报修", title: "宿舍空调报修", status: "wait_confirm", submitted_at: "2026-10-30 14:35" },
  { id: "APP20261028003", type: "学籍", title: "在读证明开具", status: "done", submitted_at: "2026-10-28 10:20" },
  { id: "APP20261025004", type: "考试", title: "英语六级报名", status: "done", submitted_at: "2026-10-25 16:48" },
  { id: "APP20261020005", type: "奖助学金", title: "国家奖学金申请", status: "processing", submitted_at: "2026-10-20 11:05" },
  { id: "APP20261018006", type: "宿舍", title: "宿舍调换申请", status: "cancelled", submitted_at: "2026-10-18 08:30" },
  { id: "APP20261015007", type: "报修", title: "卫生间水管漏水报修", status: "done", submitted_at: "2026-10-15 21:10" },
  { id: "APP20261012008", type: "请假", title: "病假申请（10月13日）", status: "done", submitted_at: "2026-10-12 18:22" }
];

/** 获取我的申请列表（支持状态筛选与分页） */
export const getMyApplicationsApi = (params: {
  status?: ApplicationStatus | "all";
  page: number;
  page_size: number;
}): Promise<PageResult<ApplicationItem>> => {
  // TODO: 对接后端 return request<PageResult<ApplicationItem>>({ url: "/applications", method: "get", params });
  let list = mockList;
  if (params.status && params.status !== "all") {
    list = mockList.filter((i) => i.status === params.status);
  }
  const total = list.length;
  const start = (params.page - 1) * params.page_size;
  const paged = list.slice(start, start + params.page_size);
  return mock<PageResult<ApplicationItem>>({ list: paged, total });
};

/** 获取申请详情（含处理历史时间线） */
export const getApplicationDetailApi = (id: string): Promise<ApplicationDetail> => {
  // TODO: 对接后端 return request<ApplicationDetail>({ url: `/applications/${id}`, method: "get" });
  const found = mockList.find((i) => i.id === id);
  return mock<ApplicationDetail>({
    id,
    type: found?.type ?? "请假",
    title: found?.title ?? "申请详情",
    status: found?.status ?? "processing",
    submitted_at: found?.submitted_at ?? "",
    content: "因家中有事需请假一天，请假时间为11月3日全天，期间课程已与同学协调，望批准。",
    history: [
      { id: "h1", action: "提交申请", operator: "本人", time: found?.submitted_at ?? "2026-10-31 09:12", remark: "申请已提交，等待受理" },
      { id: "h2", action: "辅导员受理", operator: "刘老师", time: "2026-10-31 10:05", remark: "材料齐全，转院系审批" },
      { id: "h3", action: "院系审批中", operator: "教务处", time: "2026-10-31 11:30", remark: "等待院系领导审批" }
    ]
  });
};