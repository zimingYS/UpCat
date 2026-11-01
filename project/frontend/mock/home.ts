import { defineMock } from "vite-plugin-mock-dev-server";
import { ok } from "./_helper";

export default defineMock([
  {
    url: "/api/v1/home/welcome",
    method: "GET",
    body: ok({ date: "2026年11月1日 星期日", semester: "2026-2027学年第一学期", week: "第9周" })
  },
  {
    url: "/api/v1/home/today-schedule",
    method: "GET",
    body: ok([
      { id: "1", name: "高等数学(上)", teacher: "张明远", classroom: "教A-301", start_time: "08:00", end_time: "09:40", periods: "1-2节" },
      { id: "2", name: "大学英语(精读)", teacher: "李文静", classroom: "外语楼-205", start_time: "10:00", end_time: "11:40", periods: "3-4节" },
      { id: "3", name: "数据结构", teacher: "王建国", classroom: "信息楼-412", start_time: "14:00", end_time: "15:40", periods: "5-6节" },
      { id: "4", name: "线性代数", teacher: "赵雪梅", classroom: "教B-118", start_time: "16:00", end_time: "17:40", periods: "7-8节" }
    ])
  },
  { url: "/api/v1/home/todo-count", method: "GET", body: ok({ checklist_pending: 5, ticket_pending_confirm: 2 }) },
  { url: "/api/v1/home/repair-overview", method: "GET", body: ok({ pending: 1, processing: 2, wait_confirm: 1 }) },
  {
    url: "/api/v1/home/latest-notices",
    method: "GET",
    body: ok([
      { id: "1", title: "关于2026年国庆节放假安排的通知", published_at: "2026-10-28" },
      { id: "2", title: "第十二届校园文化艺术节开幕邀请", published_at: "2026-10-26" },
      { id: "3", title: "图书馆电子资源访问升级公告", published_at: "2026-10-25" }
    ])
  },
  {
    url: "/api/v1/home/summary",
    method: "GET",
    body: ok({
      processing_count: 9,
      todo_today_count: 5,
      unread_notice_count: 7,
      upcoming_events: [
        { id: "e1", title: "高等数学期中测验", start_at: "2026-11-03 10:00", location: "教A-301" },
        { id: "e2", title: "英语六级报名截止", start_at: "2026-11-05 23:59" }
      ],
      recent_applications: [
        { id: "APP20261031001", name: "事假申请（11月3日）", status: "审批中", status_type: "warning", step: "院系审批中", updated_at: "2026-10-31 11:30" },
        { id: "APP20261030002", name: "宿舍空调报修", status: "待确认", status_type: "info", step: "维修完成待确认", updated_at: "2026-10-30 14:35" },
        { id: "APP20261028003", name: "在读证明开具", status: "已通过", status_type: "success", updated_at: "2026-10-28 10:20" }
      ],
      quick_entries: [
        { key: "leave", title: "学生请假申请", dept: "学生处", count: 25 },
        { key: "certificate", title: "在读证明开具", dept: "教务处", count: 18 },
        { key: "repair", title: "宿舍报修", dept: "后勤处", count: 32 },
        { key: "scholarship", title: "奖学金申请", dept: "学工部", count: 20 }
      ]
    })
  }
]);