import { request } from "@/utils/request.ts";

export interface WorkflowItem {
  id: string;
  name: string;
  code: string;
  department: string;
  cycle: string;
  process: string;
  materials: string[];
  status: string;
}

export const workflowsAdminApi = {
  list: (params?: { keyword?: string; status?: string }) =>
    request<WorkflowItem[]>({ url: "/admin/workflows", method: "get", params }),
  create: (data: Partial<WorkflowItem>) =>
    request<WorkflowItem>({ url: "/admin/workflows", method: "post", data }),
  update: (id: string, data: Partial<WorkflowItem>) =>
    request<WorkflowItem>({ url: `/admin/workflows/${id}`, method: "patch", data }),
  publish: (id: string) =>
    request<WorkflowItem>({ url: `/admin/workflows/${id}/publish`, method: "post" })
};