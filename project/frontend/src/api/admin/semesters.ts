import { request } from "@/utils/request.ts";

export interface Period { index: number; start: string; end: string; }
export interface SemesterItem {
  id: string;
  name: string;
  code: string;
  start_date: string;
  end_date: string;
  is_current: boolean;
  status: string;
  periods: Period[];
}

export const semestersAdminApi = {
  list: () =>
    request<SemesterItem[]>({ url: "/admin/semesters", method: "get" }),
  create: (data: Partial<SemesterItem>) =>
    request<SemesterItem>({ url: "/admin/semesters", method: "post", data })
};