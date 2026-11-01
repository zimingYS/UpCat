import { CACHE_PREFIX } from "@/config";

/**
 * 从 localStorage 读取 token（与 user store 持久化 key 一致）
 */
export const getToken = (): string => {
  try {
    const appUser = window.localStorage.getItem(CACHE_PREFIX + "user");
    if (appUser != null && appUser != "" && appUser != undefined) {
      const parseAppUser = JSON.parse(appUser);
      const keys = Object.keys(parseAppUser);
      if (keys.includes("token")) {
        return parseAppUser.token;
      }
    }
  } catch (e) {
    // ignore
  }
  return "";
};

/**
 * window.sessionStorage 封装
 */
export const appSessionStorage = {
  set(key: string, value: string) {
    window.sessionStorage.setItem(CACHE_PREFIX + key, value);
  },
  get(key: string) {
    return window.sessionStorage.getItem(CACHE_PREFIX + key);
  },
  remove(key: string) {
    window.sessionStorage.removeItem(CACHE_PREFIX + key);
  },
  clear() {
    window.sessionStorage.clear();
  }
};

/**
 * window.localStorage 封装
 */
export const appLocalStorage = {
  set(key: string, value: string) {
    window.localStorage.setItem(CACHE_PREFIX + key, value);
  },
  get(key: string) {
    return window.localStorage.getItem(CACHE_PREFIX + key);
  },
  remove(key: string) {
    window.localStorage.removeItem(CACHE_PREFIX + key);
  },
  clear() {
    window.localStorage.clear();
  }
};