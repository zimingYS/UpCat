import { defineMock } from "vite-plugin-mock-dev-server";
import { ok, created } from "./_helper";

const semesters = [
  { id: "s1", name: "2026秋季学期", code: "2026-2", start_date: "2026-09-01", end_date: "2027-01-17", is_current: true, status: "active", periods: [
    { index: 1, start: "08:00", end: "08:45" }, { index: 2, start: "08:55", end: "09:40" }, { index: 3, start: "10:00", end: "10:45" }, { index: 4, start: "10:55", end: "11:40" },
    { index: 5, start: "14:00", end: "14:45" }, { index: 6, start: "14:55", end: "15:40" }, { index: 7, start: "16:00", end: "16:45" }, { index: 8, start: "16:55", end: "17:40" }
  ]},
  { id: "s2", name: "2026春季学期", code: "2026-1", start_date: "2026-02-24", end_date: "2026-06-28", is_current: false, status: "active", periods: [
    { index: 1, start: "08:00", end: "08:45" }, { index: 2, start: "08:55", end: "09:40" }, { index: 3, start: "10:00", end: "10:45" }, { index: 4, start: "10:55", end: "11:40" }
  ]},
  { id: "s3", name: "2025秋季学期", code: "2025-2", start_date: "2025-09-01", end_date: "2026-01-18", is_current: false, status: "archived", periods: [
    { index: 1, start: "08:00", end: "08:45" }, { index: 2, start: "08:55", end: "09:40" }
  ]}
];

export default defineMock([
  {
    url: "/api/v1/admin/semesters",
    method: "GET",
    body: ok({ total: semesters.length, items: semesters })
  },
  {
    url: "/api/v1/admin/semesters",
    method: "POST",
    body: (req) => {
      const body = req.body as Record<string, unknown>;
      const item = { id: "s" + Date.now(), is_current: false, status: "active", ...body };
      semesters.push(item as any);
      return created(item);
    }
  }
]);