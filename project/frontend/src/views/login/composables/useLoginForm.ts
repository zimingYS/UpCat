import { ref, reactive, onMounted } from "vue";
import type { FormInstance, FormRules } from "element-plus";
import { notifyMsgWarning, notifyMsgError, notifyMsgSuccess } from "@/utils/notify.ts";
import { useRouter, useRoute } from "vue-router";
import { loginApi, getCaptchaApi } from "@/api/auth/index.ts";
import useUserStore from "@/stores/modules/user.ts";
import { HOME_URL, REGISTER_URL } from "@/config/index.ts";
import { useI18n } from "vue-i18n";

interface ILoginUser {
  loginName: string;
  password: string;
  securityCode: string;
  codeKey: string;
  captchaPicture: string;
}

/** 登录表单逻辑：表单数据、校验规则、登录提交、验证码获取 */
export function useLoginForm() {
  const { t } = useI18n();
  const userStore = useUserStore();
  const router = useRouter();
  const route = useRoute();

  const loginFormRef = ref<FormInstance>();
  const loading = ref(false);

  const loginForm = reactive<ILoginUser>({
    loginName: "",
    password: "",
    securityCode: "",
    codeKey: "",
    captchaPicture: ""
  });

  const loginRules = reactive<FormRules<ILoginUser>>({
    loginName: [
      { required: true, message: t("menu.login.rules.loginName.required"), trigger: "blur" },
      {
        validator: (_rule: unknown, value: string, callback: (error?: Error) => void) => {
          if (!/^[a-zA-Z0-9]+$/.test(value)) {
            callback(new Error(t("menu.login.rules.loginName.validator")));
          } else {
            callback();
          }
        },
        trigger: "blur"
      }
    ],
    password: [
      { required: true, message: t("menu.login.rules.password.required"), trigger: "blur" },
      { min: 6, max: 20, message: t("menu.login.rules.password.validator1"), trigger: "blur" },
      {
        validator: (_rule: unknown, value: string, callback: (error?: Error) => void) => {
          if (!/^(?=.*\d)(?=.*[a-zA-Z]).+$/.test(value)) {
            callback(new Error(t("menu.login.rules.password.validator2")));
          } else {
            callback();
          }
        },
        trigger: "blur"
      }
    ],
    securityCode: [{ required: true, message: t("menu.login.rules.securityCode.required"), trigger: "blur" }]
  });

  /** 获取验证码 —— 调用 Rust 后端 */
  const handleCaptcha = async () => {
    try {
      const res = await getCaptchaApi();
      loginForm.codeKey = res.code_key;
      loginForm.captchaPicture = res.captcha_picture;
    } catch (error) {
      console.log(error);
      notifyMsgError(t("msg.yzmFail"));
    }
  };

  /** 登录 —— 调用 Rust 后端 */
  const handleLogin = () => {
    if (loading.value) return; // 请求进行中忽略重复点击（防抖）
    if (!loginFormRef.value) return;
    loginFormRef.value.validate(async (valid: boolean, fields?: unknown) => {
      const { loginName, password, securityCode, codeKey } = loginForm;
      if (valid) {
        try {
          loading.value = true;
          // 1、调用 Rust 登录接口
          const res = await loginApi({ username: loginName, password, code_key: codeKey, security_code: securityCode });
          userStore.setToken(res.access_token);

          if (!userStore.token) {
            notifyMsgWarning(t("msg.logIn"));
            router.replace(REGISTER_URL);
            return;
          }

          // 2、保存用户信息
          userStore.setLoginName(loginName);
          userStore.setRoles(res.user.roles || []);
          userStore.setDisplayName(res.user.display_name || "");
          userStore.setUserId(res.user.id);
          userStore.setAvatarUrl(res.user.avatar_url || "");

          // 3、根据角色跳转（admin→管理端，teacher→教师端，student→学生端）
          // 角色分流优先：redirect 仅对 student 生效，避免 teacher/admin 被回弹到学生端。
          const roles = res.user.roles || [];
          const isAdmin = roles.some((r: string) => r === "admin");
          const isTeacher = roles.some((r: string) => r === "teacher");
          const redirect = isAdmin
            ? "/admin/dashboard"
            : isTeacher
              ? "/teacher/board"
              : (route.query.redirect as string) || HOME_URL;
          notifyMsgSuccess(t("msg.loginSuccess"));
          try {
            await router.replace(redirect);
          } catch (navError) {
            // 导航被打断（如懒加载 chunk 失效）时兜底整页跳转，保证登录后一定能离开登录页
            console.log("登录后路由跳转失败，降级整页跳转", navError);
            window.location.replace(redirect);
          }
        } catch (error) {
          console.log("登录失败", error);
          // 刷新验证码
          handleCaptcha();
        } finally {
          loading.value = false;
        }
      } else {
        console.log("登录校验失败", fields);
        notifyMsgError(t("msg.validFail"));
      }
    });
  };

  onMounted(() => {
    handleCaptcha();
  });

  return {
    loginFormRef,
    loading,
    loginForm,
    loginRules,
    handleCaptcha,
    handleLogin
  };
}