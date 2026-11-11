// 用户仓库
import { defineStore } from "pinia";
import { CACHE_PREFIX } from "@/config";
import { ADMIN_ROLE_KEYS } from "@/dict/user-role.ts";

interface UserState {
  token: string;
  loginName: string;
  roles: string[];
  displayName: string;
  userId: string;
  /** 头像相对路径（内置头像库或上传头像）；空串 = 未设置，展示首字母占位 */
  avatarUrl: string;
}

const userStore = defineStore("user", {
  persist: {
    key: CACHE_PREFIX + "user",
    storage: localStorage
  },
  state: (): UserState => {
    return {
      token: "",
      loginName: "",
      roles: [],
      displayName: "",
      userId: "",
      avatarUrl: ""
    };
  },
  actions: {
    setToken(token: string) {
      this.token = token;
    },
    setLoginName(loginName: string) {
      this.loginName = loginName;
    },
    setRoles(roles: string[]) {
      this.roles = roles;
    },
    setDisplayName(displayName: string) {
      this.displayName = displayName;
    },
    setUserId(userId: string) {
      this.userId = userId;
    },
    setAvatarUrl(avatarUrl: string) {
      this.avatarUrl = avatarUrl || "";
    },
    /** 退出登录：清空用户态 */
    resetUser() {
      this.token = "";
      this.loginName = "";
      this.roles = [];
      this.displayName = "";
      this.userId = "";
      this.avatarUrl = "";
    }
  },
  getters: {
    /** 是否管理员（任意 _admin 角色） */
    isAdmin: (state) => state.roles.some(r => ADMIN_ROLE_KEYS.includes(r as typeof ADMIN_ROLE_KEYS[number]))
  }
});

export default userStore;