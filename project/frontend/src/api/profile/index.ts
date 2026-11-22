/**
 * 个人中心 API —— 资料与密码
 * 对接 Rust 后端 GET/PATCH /me、POST /me/password
 */
import { request } from "@/utils/request.ts";

/** 用户基本信息（对齐后端 GET /me 的 MeData） */
export interface UserProfile {
  id: string;
  username: string;
  display_name: string;
  student_no: string | null;
  college: string | null;
  major: string | null;
  grade: string | null;
  /** 班级（学籍档案抽屉） */
  class_name: string | null;
  /** GPA（4 分制，文本承载） */
  gpa: string | null;
  /** 目标方向：employ / kaoyan / baoyan / abroad / undecided */
  goal_direction: string | null;
  /** 已选技能标签 slug 列表（字典见 tags kind=skill） */
  skill_tags: string[];
  /** 指导老师显示名（管理端分配，学生只读）；null = 未分配 */
  advisor_name: string | null;
  /** 头像相对路径（内置头像库或上传头像），null = 未设置 */
  avatar_url: string | null;
  email: string | null;
  phone: string | null;
  gender: string | null;
  age: number | null;
  bio: string | null;
  /** 注册时间（RFC3339），个人中心「账户概览」用 */
  created_at: string | null;
  roles: string[];
}

/** 学籍档案写入（抽屉保存；字段缺省 = 不修改，空串 = 清空） */
export interface StudentFilePatch {
  student_no?: string;
  grade?: string;
  class_name?: string;
  major?: string;
  gpa?: string;
  goal_direction?: string;
  /** 整体替换技能标签（空数组清空） */
  skill_tags?: string[];
}

/** 获取用户资料（GET /me） */
export const getProfileApi = (): Promise<UserProfile> => {
  return request<UserProfile>({ url: "/me", method: "get" });
};

/** 更新用户资料（PATCH /me；字段缺省 = 不修改，空串 = 清空；学籍字段写入 student_profiles） */
export interface ProfilePatchResult {
  email: string | null;
  phone: string | null;
  gender: string | null;
  age: number | null;
  bio: string | null;
  student_no?: string | null;
  grade?: string | null;
  class_name?: string | null;
  major?: string | null;
  gpa?: string | null;
  goal_direction?: string | null;
  skill_tags?: string[];
}

export const updateProfileApi = (
  data: Partial<Pick<UserProfile, "display_name" | "email" | "phone" | "gender" | "age" | "bio">> & StudentFilePatch
): Promise<ProfilePatchResult> => {
  return request({ url: "/me", method: "patch", data });
};

/** 修改密码（POST /me/password） */
export const changePasswordApi = (oldPassword: string, newPassword: string): Promise<void> => {
  return request({ url: "/me/password", method: "post", data: { old_password: oldPassword, new_password: newPassword } });
};
