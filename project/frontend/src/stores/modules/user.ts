// 用户仓库
import { defineStore } from "pinia";
import { CACHE_PREFIX } from "@/config";

const userStore = defineStore("user", {
  persist: {
    key: CACHE_PREFIX + "user",
    storage: localStorage
  },
  state: (): any => {
    return {
      token: "",
      loginName: ""
    };
  },
  actions: {
    setToken(token: string) {
      this.token = token;
    },
    setLoginName(loginName: string) {
      this.loginName = loginName;
    }
  },
  getters: {}
});

export default userStore;