import type { FormRules } from "element-plus";
import { useI18n } from "vue-i18n";

/**
 * 登录 / 注册共用的账号与口令校验规则。
 *
 * 两侧结构完全一致（同一正则、同一长度区间、同一触发时机），仅文案 key 前缀不同，
 * 故收敛到此单一实现；调用方按需补充自有字段（如注册的 confirmPassword）。
 *
 * @param scope locales 中的 key 前缀：menu.login.rules.* / menu.register.rules.*
 */
export function useAuthRules<T extends object>(scope: "login" | "register"): FormRules<T> {
  const { t } = useI18n();
  const key = (field: string, rule: string): string => `menu.${scope}.rules.${field}.${rule}`;
  // 泛型 T 的键在函数内不可知，对象字面量无法直接证明与 FormRules<T> 重叠，
  // 经 unknown 双重转换；调用方拿到的是与自身表单类型匹配的 FormRules<T>。
  return {
    loginName: [
      { required: true, message: t(key("loginName", "required")), trigger: "blur" },
      {
        validator: (_rule: unknown, value: string, callback: (error?: Error) => void) => {
          if (!/^[a-zA-Z0-9]+$/.test(value)) {
            callback(new Error(t(key("loginName", "validator"))));
          } else {
            callback();
          }
        },
        trigger: "blur"
      }
    ],
    password: [
      { required: true, message: t(key("password", "required")), trigger: "blur" },
      { min: 6, max: 20, message: t(key("password", "validator1")), trigger: "blur" },
      {
        validator: (_rule: unknown, value: string, callback: (error?: Error) => void) => {
          if (!/^(?=.*\d)(?=.*[a-zA-Z]).+$/.test(value)) {
            callback(new Error(t(key("password", "validator2"))));
          } else {
            callback();
          }
        },
        trigger: "blur"
      }
    ],
    securityCode: [
      { required: true, message: t(key("securityCode", "required")), trigger: "blur" }
    ]
  } as unknown as FormRules<T>;
}
