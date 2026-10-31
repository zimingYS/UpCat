import { CACHE_PREFIX } from "@/config";

/**
 * 从 localStorage 读取 token（与 user store 持久化 key 一致）
 */
export const getToken = (): string => {
  try {
    const koiUser = window.localStorage.getItem(CACHE_PREFIX + "user");
    if (koiUser != null && koiUser != "" && koiUser != undefined) {
      const parseKoiUser = JSON.parse(koiUser);
      const keys = Object.keys(parseKoiUser);
      if (keys.includes("token")) {
        return parseKoiUser.token;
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
export const koiSessionStorage = {
  set(key: string, value: any) {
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
export const koiLocalStorage = {
  set(key: string, value: any) {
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