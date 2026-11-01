import { defineMock } from "vite-plugin-mock-dev-server";
import { ok } from "./_helper";

const docs = [
  { id: "r1", title: "学生学籍管理规定", publisher: "教务处", doc_no: "校教〔2024〕12号", version: "v3.2", effective_date: "2024-09-01", status: "effective", category: "student_status", content: "为规范学生学籍管理...", clauses: [{ id: "c1", clause_no: "第三条", title: "学籍注册", content: "新生持录取通知书按期到校办理入学手续。" }] },
  { id: "r2", title: "学生请假与考勤管理办法", publisher: "学生处", doc_no: "校学〔2024〕08号", version: "v2.1", effective_date: "2024-03-01", status: "effective", category: "leave", content: "学生请假需提前申请...", clauses: [{ id: "c1", clause_no: "第五条", title: "请假审批", content: "事假需辅导员审批，超过3天需院系审批。" }] },
  { id: "r3", title: "学生宿舍管理规定", publisher: "后勤处", doc_no: "校后〔2024〕03号", version: "v4.0", effective_date: "2024-09-01", status: "effective", category: "dorm", content: "宿舍管理遵循...", clauses: [{ id: "c1", clause_no: "第八条", title: "宿舍报修", content: "宿舍设施故障可通过线上平台提交报修工单。" }] },
  { id: "r4", title: "国家奖学金评审办法", publisher: "学工部", doc_no: "校学〔2024〕15号", version: "v1.5", effective_date: "2024-09-15", status: "effective", category: "scholarship", content: "国家奖学金评审...", clauses: [{ id: "c1", clause_no: "第四条", title: "申请条件", content: "品学兼优，综合测评排名前5%。" }] },
  { id: "r5", title: "考试管理工作规定", publisher: "教务处", doc_no: "校教〔2023〕20号", version: "v2.0", effective_date: "2023-09-01", status: "effective", category: "exam", content: "考试管理...", clauses: [] },
  { id: "r6", title: "毕业生离校手续办理办法", publisher: "教务处", doc_no: "校教〔2023〕18号", version: "v1.2", effective_date: "2023-06-01", status: "effective", category: "graduation", content: "毕业生离校...", clauses: [] }
];

export default defineMock([
  {
    url: "/api/v1/regulations",
    method: "GET",
    response: (req, res) => {
      const keyword = (req.query.keyword as string) || "";
      const category = (req.query.category as string) || "";
      const page = parseInt((req.query.page as string) || "1", 10);
      const pageSize = parseInt((req.query.page_size as string) || "10", 10);
      let list = docs;
      if (keyword) list = list.filter((d) => d.title.includes(keyword));
      if (category && category !== "all") list = list.filter((d) => d.category === category);
      const total = list.length;
      const start = (page - 1) * pageSize;
      res.json(ok({ list: list.slice(start, start + pageSize), total }));
    }
  },
  {
    url: "/api/v1/regulations/:id",
    method: "GET",
    response: (req, res) => {
      const id = (req.params as { id: string }).id;
      res.json(ok(docs.find((d) => d.id === id) ?? docs[0]));
    }
  },
  {
    url: "/api/v1/regulations/categories",
    method: "GET",
    body: ok([
      { value: "all", label: "全部" },
      { value: "student_status", label: "学籍管理" },
      { value: "exam", label: "考试管理" },
      { value: "scholarship", label: "奖助学金" },
      { value: "dorm", label: "宿舍管理" },
      { value: "leave", label: "请假考勤" },
      { value: "graduation", label: "毕业" }
    ])
  }
]);