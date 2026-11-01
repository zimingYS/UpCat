/**
 * 办事大厅 API —— 可办事项浏览
 * 暂用 mock 数据，后续对接 Rust 后端 /api/v1/hall/*
 * 真实调用示例：return request<T>({ url: "/hall/items", method: "get", params });
 */
const mock = <T>(data: T, delay = 300): Promise<T> =>
  new Promise((resolve) => setTimeout(() => resolve(data), delay));

/** 事项分类 */
export interface HallCategory {
  key: string;
  label: string;
}

/** 可办事项 */
export interface HallItem {
  id: string;
  title: string;
  description: string;
  category: string;
  icon: string;
  handler_count: number;
}

/** 获取事项分类列表 */
export const getHallCategoriesApi = (): Promise<HallCategory[]> => {
  // TODO: 对接后端 return request<HallCategory[]>({ url: "/hall/categories", method: "get" });
  return mock<HallCategory[]>([
    { key: "all", label: "全部" },
    { key: "status", label: "学籍" },
    { key: "exam", label: "考试" },
    { key: "scholarship", label: "奖助学金" },
    { key: "dorm", label: "宿舍" },
    { key: "leave", label: "请假" },
    { key: "graduate", label: "毕业" }
  ]);
};

/** 获取可办事项列表（可按分类与关键字过滤） */
export const getHallItemsApi = (params?: { category?: string; keyword?: string }): Promise<HallItem[]> => {
  // TODO: 对接后端 return request<HallItem[]>({ url: "/hall/items", method: "get", params });
  const all: HallItem[] = [
    { id: "1", title: "学籍信息变更申请", description: "修改姓名、身份证等学籍关键信息", category: "status", icon: "EditPen", handler_count: 1280 },
    { id: "2", title: "在读证明开具", description: "在线申请开具在读证明电子件", category: "status", icon: "Document", handler_count: 860 },
    { id: "3", title: "考试报名", description: "英语四六级、计算机等级考试报名", category: "exam", icon: "EditPen", handler_count: 2340 },
    { id: "4", title: "成绩复查申请", description: "对期末成绩有异议可申请复查", category: "exam", icon: "View", handler_count: 320 },
    { id: "5", title: "国家奖学金申请", description: "品学兼优学生国家奖学金评审", category: "scholarship", icon: "GoldMedal", handler_count: 410 },
    { id: "6", title: "助学金申请", description: "家庭经济困难学生助学金", category: "scholarship", icon: "Coin", handler_count: 670 },
    { id: "7", title: "宿舍调换申请", description: "申请调换宿舍床位或房间", category: "dorm", icon: "House", handler_count: 540 },
    { id: "8", title: "宿舍报修", description: "在线提交宿舍设施报修工单", category: "dorm", icon: "Tools", handler_count: 1890 },
    { id: "9", title: "学生请假申请", description: "事假、病假在线请假审批", category: "leave", icon: "Calendar", handler_count: 1560 },
    { id: "10", title: "销假申请", description: "请假结束后提交销假", category: "leave", icon: "CircleCheck", handler_count: 980 },
    { id: "11", title: "毕业离校手续", description: "毕业生离校各项手续办理", category: "graduate", icon: "Promotion", handler_count: 720 },
    { id: "12", title: "学位证明开具", description: "已毕业学生学位证明申请", category: "graduate", icon: "Document", handler_count: 230 }
  ];
  const category = params?.category;
  const keyword = params?.keyword?.trim();
  const list = all.filter((i) => {
    const catOk = !category || category === "all" || i.category === category;
    const kwOk = !keyword || i.title.includes(keyword) || i.description.includes(keyword);
    return catOk && kwOk;
  });
  return mock<HallItem[]>(list);
};