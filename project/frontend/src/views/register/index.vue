<template>
  <div class="w-screen h-screen">
    <el-row class="h-100%">
      <!-- 工具栏 -->
      <div class="flex flex-items-center pos-absolute top-8px right-8px z-10 h-40px p-y-2px p-x-12px bg-#F4F4F5 dark:bg-#141414 border-1px border-solid border-#E4E7ED dark:border-#4C4D4F rounded-20px shadow-[0_4px_12px_rgb(0_0_0_/_15%)] dark:shadow-[0_4px_12px_rgba(255,255,255,0.1)] transition-all transition-300ms transition-ease">
        <ThemeColor></ThemeColor>
        <Language></Language>
        <Dark></Dark>
      </div>

      <el-col :lg="16" :md="12" :sm="15" :xs="0" class="flex flex-items-center flex-justify-center">
        <div class="login-background w-100% h-100%">
          <div class="glass-overlay"></div>
          <div class="pos-absolute text-center select-none transition-all transition-ease transition-500 content-layer">
            <el-image
              class="w-360px max-w-500px h-336px m-b-50px animate-float-picture <md:hidden <lg:h-320px <lg:max-w-400px"
              :src="bg"
            />
            <div class="text-2xl font-400 text-[--el-text-color-primary] m-b-8px text-center <lg:text-xl <md:hidden">
              {{ $t("menu.register.welcome") }}
            </div>
            <div class="text-16px text-[--el-text-color-primary] font-400 text-center <md:hidden">
              {{ $t("menu.register.description") }}
            </div>
          </div>
        </div>
      </el-col>
      <el-col
        :lg="8"
        :md="12"
        :sm="9"
        :xs="24"
        class="dark:bg-#0C0C0C bg-gray-50 flex flex-items-center flex-justify-center flex-col"
      >
        <div class="flex flex-items-center">
          <el-image class="rounded-full w-36px h-36px" :src="logo" />
          <div class="m-l-6px font-500 text-xl">{{ $t("menu.register.title") }}</div>
        </div>
        <div class="flex flex-items-center space-x-12px text-gray-400 m-y-18px">
          <span class="h-1px w-64px bg-gray-300 inline-block"></span>
          <span class="text-center">{{ $t("menu.register.account") }}</span>
          <span class="h-1px w-64px bg-gray-300 inline-block"></span>
        </div>
        <el-form ref="registerFormRef" :model="registerForm" :rules="registerRules" class="w-260px">
          <el-form-item prop="loginName">
            <el-input
              type="text"
              :placeholder="$t('menu.register.form.loginName')"
              :suffix-icon="User"
              v-model="registerForm.loginName"
            />
          </el-form-item>
          <el-form-item prop="displayName">
            <el-input
              type="text"
              :placeholder="$t('menu.register.form.displayNamePlaceholder')"
              :suffix-icon="User"
              v-model="registerForm.displayName"
            />
          </el-form-item>
          <el-form-item prop="password">
            <el-input
              type="password"
              :placeholder="$t('menu.register.form.password')"
              show-password
              :suffix-icon="Lock"
              v-model="registerForm.password"
            />
          </el-form-item>
          <el-form-item prop="confirmPassword">
            <el-input
              type="password"
              :placeholder="$t('menu.register.form.confirmPassword')"
              show-password
              :suffix-icon="Lock"
              v-model="registerForm.confirmPassword"
            />
          </el-form-item>
          <el-form-item prop="securityCode">
            <el-input
              type="text"
              :placeholder="$t('menu.register.form.securityCode')"
              :suffix-icon="Open"
              v-model="registerForm.securityCode"
              @keydown.enter="handleRegister"
            ></el-input>
          </el-form-item>
          <el-form-item>
            <el-image
              class="w-100px h-30px border-1px border-solid border-[--el-border-color-light] rounded-4px"
              :src="registerForm.captchaPicture"
              @click="handleCaptcha"
            />
            <el-button text size="small" class="m-l-6px" @click="handleCaptcha">
              <div class="text-gray-400 hover:text-[--el-color-primary] select-none">{{ $t("menu.login.picture") }}</div>
            </el-button>
          </el-form-item>
          <el-form-item>
            <el-button
              type="primary"
              v-if="!loading"
              class="w-100% bg-[--el-color-primary]"
              round
              v-throttle:3000="handleRegister"
              >{{ $t("menu.register.in") }}</el-button
            >
            <el-button type="primary" v-else class="w-100%" round :loading="loading">{{ $t("menu.register.loading") }}</el-button>
          </el-form-item>
          <!-- 去登录 -->
          <div class="w-100% text-center">
            <router-link class="text-14px text-gray-400 hover:text-[--el-color-primary]" :to="LOGIN_URL">
              {{ $t("menu.register.toLogin") }}
            </router-link>
          </div>
        </el-form>
      </el-col>
    </el-row>

  </div>
</template>

<script lang="ts" setup>
import { User, Lock, Open } from "@element-plus/icons-vue";
import { ref, reactive, onMounted } from "vue";

import type { FormInstance, FormRules } from "element-plus";
import { ElMessageBox } from "element-plus";
import { notifyMsgError, notifyMsgSuccess } from "@/utils/notify.ts";
import { useRouter } from "vue-router";
import { registerApi, getCaptchaApi } from "@/api/auth/index.ts";
import { LOGIN_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/UpCat.jpg";
import bg from "@/assets/images/login/bg.png";
import Dark from "@/layouts/components/Header/components/Dark.vue";

import Language from "@/layouts/components/Header/components/Language.vue";
import ThemeColor from "@/views/login/components/ThemeColor.vue";
import { useI18n } from "vue-i18n";

const { t } = useI18n();
const router = useRouter();
const registerFormRef = ref<FormInstance>();
const loading = ref(false);

interface IRegisterUser {
  loginName: string;
  displayName: string;
  password: string;
  confirmPassword: string;
  securityCode: string;
  codeKey: string;
  captchaPicture: string;
}

const registerForm = reactive<IRegisterUser>({
  loginName: "",
  displayName: "",
  password: "",
  confirmPassword: "",
  securityCode: "",
  codeKey: "",
  captchaPicture: ""
});

const registerRules = reactive<FormRules<IRegisterUser>>({
  loginName: [
    { required: true, message: t("menu.register.rules.loginName.required"), trigger: "blur" },
    {
      validator: (_rule: unknown, value: string, callback: (error?: Error) => void) => {
        if (!/^[a-zA-Z0-9]+$/.test(value)) {
          callback(new Error(t("menu.register.rules.loginName.validator")));
        } else {
          callback();
        }
      },
      trigger: "blur"
    }
  ],
  password: [
    { required: true, message: t("menu.register.rules.password.required"), trigger: "blur" },
    { min: 6, max: 20, message: t("menu.register.rules.password.validator1"), trigger: "blur" },
    {
      validator: (_rule: unknown, value: string, callback: (error?: Error) => void) => {
        if (!/^(?=.*\d)(?=.*[a-zA-Z]).+$/.test(value)) {
          callback(new Error(t("menu.register.rules.password.validator2")));
        } else {
          callback();
        }
      },
      trigger: "blur"
    }
  ],
  confirmPassword: [
    { required: true, message: t("menu.register.rules.confirmPassword.required"), trigger: "blur" },
    {
      validator: (_rule: unknown, value: string, callback: (error?: Error) => void) => {
        if (value !== registerForm.password) {
          callback(new Error(t("menu.register.rules.confirmPassword.validator")));
        } else {
          callback();
        }
      },
      trigger: "blur"
    }
  ],
  securityCode: [{ required: true, message: t("menu.register.rules.securityCode.required"), trigger: "blur" }]
});

/** 获取验证码 */
const handleCaptcha = async () => {
  try {
    const res = await getCaptchaApi();
    registerForm.codeKey = res.code_key;
    registerForm.captchaPicture = res.captcha_picture;
  } catch (error) {
    console.log(error);
    notifyMsgError(t("msg.yzmFail"));
  }
};

onMounted(() => {
  handleCaptcha();
  // 注册功能建设中：进入即提示，关闭（含右上角 ×）后回登录页
  ElMessageBox.alert(t("menu.register.buildingTip"), t("menu.register.buildingTitle"), {
    confirmButtonText: t("menu.register.buildingBack"),
    type: "warning",
    showClose: true,
    closeOnClickModal: false,
    closeOnPressEscape: false
  })
    .catch(() => undefined)
    .finally(() => {
      void router.replace(LOGIN_URL);
    });
});

/** 注册 —— 调用 Rust 后端 */
const handleRegister = () => {
  if (!registerFormRef.value) return;
  registerFormRef.value.validate(async (valid: boolean, fields?: unknown) => {
    const { loginName, displayName, password, securityCode, codeKey } = registerForm;
    if (valid) {
      try {
        loading.value = true;
        await registerApi({ username: loginName, password, display_name: displayName || undefined, code_key: codeKey, security_code: securityCode });
        notifyMsgSuccess(t("msg.registerSuccess"));
        await router.replace(LOGIN_URL);
      } catch (error) {
        console.log("注册失败", error);
        handleCaptcha();
      } finally {
        loading.value = false;
      }
    } else {
      console.log("注册校验失败", fields);
      notifyMsgError(t("msg.validFail"));
    }
  });
};
</script>

<style lang="scss" scoped>
.login-background {
  position: relative;
  overflow: hidden;
  background:
    radial-gradient(ellipse 600px 450px at 85% 20%, rgba(var(--el-color-primary-rgb), 0.10), transparent 70%),
    radial-gradient(500px circle at 25% 80%, rgba(var(--el-color-primary-rgb), 0.09), transparent 65%),
    radial-gradient(350px circle at 50% 50%, rgba(var(--el-color-primary-rgb), 0.08), transparent 60%),
    var(--el-bg-color-page, #F8F8F8);
}

html.dark .login-background {
  background:
    radial-gradient(ellipse 600px 450px at 85% 20%, rgba(255, 255, 255, 0.35), transparent 70%),
    radial-gradient(500px circle at 25% 80%, rgba(255, 255, 255, 0.32), transparent 65%),
    radial-gradient(350px circle at 50% 50%, rgba(255, 255, 255, 0.30), transparent 60%),
    #03020c;
}

.glass-overlay {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background: rgba(255, 255, 255, 0.08);
  backdrop-filter: blur(36px);
  -webkit-backdrop-filter: blur(36px);
  border-right: 1px solid rgba(255, 255, 255, 0.2);
  z-index: 1;
  pointer-events: none;
}

html.dark .glass-overlay {
  background: rgba(0, 0, 0, 0.2);
  border-right: 1px solid rgba(255, 255, 255, 0.2);
}

.content-layer {
  position: absolute;
  z-index: 2;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  width: 100%;
  text-align: center;
}

.animate-float-picture {
  animation: float-picture 5s linear 0ms infinite;
}

@keyframes float-picture {
  0% { transform: translateY(0); }
  50% { transform: translateY(-20px); }
  100% { transform: translateY(0); }
}
</style>
