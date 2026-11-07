<template>
  <div class="w-screen h-screen">
    <el-row class="h-100%">
      <!-- 登录工具栏 -->
      <div class="login-toolbar">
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
              {{ $t("menu.login.welcome") }} {{ $t("menu.login.title") }}
            </div>
            <div class="text-16px text-[--el-text-color-primary] font-400 text-center <md:hidden">
              {{ $t("menu.login.description") }}
            </div>
          </div>
          <div class="bei-an-hao select-none <md:hidden">
            <a class="text-[--el-text-color-primary]" href="https://beian.miit.gov.cn/" target="_blank"
              >{{ $t("menu.login.beiAnHao") }}：豫ICP备2022022094号-1</a
            >
          </div>
        </div>
      </el-col>
      <el-col :lg="8" :md="12" :sm="9" :xs="24" class="dark:bg-#0C0C0C bg-gray-50 flex flex-items-center flex-justify-center flex-col">
        <div class="flex flex-items-center">
          <el-image class="rounded-full w-36px h-36px" :src="logo" />
          <div class="m-l-6px font-500 text-xl">{{ $t("menu.login.title") }}</div>
        </div>
        <div class="flex flex-items-center space-x-12px text-gray-400 m-y-18px">
          <span class="h-1px w-64px bg-gray-300 inline-block"></span>
          <span class="text-center">{{ $t("menu.login.account") }}</span>
          <span class="h-1px w-64px bg-gray-300 inline-block"></span>
        </div>
        <!-- 输入框盒子 -->
        <el-form ref="loginFormRef" :model="loginForm" :rules="loginRules" class="w-260px">
          <el-form-item prop="loginName">
            <el-input type="text" :placeholder="$t('menu.login.form.loginName')" :suffix-icon="User" v-model="loginForm.loginName" />
          </el-form-item>
          <el-form-item prop="password">
            <el-input type="password" :placeholder="$t('menu.login.form.password')" show-password :suffix-icon="Lock" v-model="loginForm.password" />
          </el-form-item>
          <el-form-item prop="securityCode">
            <el-input type="text" :placeholder="$t('menu.login.form.securityCode')" :suffix-icon="Open" v-model="loginForm.securityCode" @keydown.enter="handleLogin" />
          </el-form-item>
          <el-form-item>
            <el-image class="w-100px h-30px border-1px border-solid border-[--el-border-color-light] rounded-4px" :src="loginForm.captchaPicture" @click="handleCaptcha" />
            <el-button text size="small" class="m-l-6px" @click="handleCaptcha">
              <div class="text-gray-400 hover:text-[--el-color-primary] select-none">{{ $t("menu.login.picture") }}</div>
            </el-button>
          </el-form-item>
          <!-- 登录按钮 -->
          <el-form-item>
            <el-button type="primary" v-if="!loading" class="w-100% bg-[--el-color-primary]" round v-throttle:3000="handleLogin">{{ $t("menu.login.in") }}</el-button>
            <el-button type="primary" v-else class="w-100%" round :loading="loading">{{ $t("menu.login.loading") }}</el-button>
          </el-form-item>
          <!-- 去注册 -->
          <div class="w-100% text-center">
            <router-link class="text-14px text-gray-400 hover:text-[--el-color-primary]" :to="REGISTER_URL">{{ $t("menu.login.toRegister") }}</router-link>
          </div>
        </el-form>
        <!-- 演示账号快速填充 -->
        <div class="demo-card">
          <p class="demo-title">{{ $t("menu.login.demoAccount") }}</p>
          <div class="demo-buttons">
            <button
              v-for="acc in demoAccounts"
              :key="acc.role"
              type="button"
              class="demo-btn"
              @click="fillDemo(acc)"
            >
              <span class="demo-role">{{ acc.role }}</span>
              <span class="demo-desc">{{ $t(`menu.login.demo.${acc.role}`) }}</span>
            </button>
          </div>
        </div>
        <div class="bei-an-hao select-none lg:hidden md:hidden">
          <a class="text-[--el-text-color-primary]" href="https://beian.miit.gov.cn/" target="_blank"
            >{{ $t("menu.login.beiAnHao") }}：豫ICP备2022022094号-1</a
          >
        </div>
      </el-col>
    </el-row>
  </div>
</template>

<script lang="ts" setup>
import { User, Lock, Open } from "@element-plus/icons-vue";
import { REGISTER_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/UpCat.jpg";
import bg from "@/assets/images/login/bg.png";
import Dark from "@/layouts/components/Header/components/Dark.vue";
import Language from "@/layouts/components/Header/components/Language.vue";
import ThemeColor from "./components/ThemeColor.vue";
import { useLoginForm } from "./composables/useLoginForm.ts";

const { loginFormRef, loading, loginForm, loginRules, handleCaptcha, handleLogin } = useLoginForm();

/** 演示账号快速填充 */
const demoAccounts = [
  { role: "student", username: "student", password: "abc123456" },
  { role: "teacher", username: "teacher", password: "abc123456" },
  { role: "admin", username: "admin", password: "abc123456" }
];
const fillDemo = (acc: { username: string; password: string }) => {
  loginForm.loginName = acc.username;
  loginForm.password = acc.password;
};
</script>

<style lang="scss" scoped>
.login-toolbar {
  display: flex; align-items: center; position: absolute; top: 8px; right: 8px; z-index: 10;
  height: 40px; padding: 2px 12px; background: #f4f4f5; border: 1px solid #e4e7ed;
  border-radius: 20px; box-shadow: 0 4px 12px rgb(0 0 0 / 15%); transition: all 300ms ease;
}
html.dark .login-toolbar { background: #141414; border-color: #4c4d4f; box-shadow: 0 4px 12px rgba(255, 255, 255, 0.1); }
.bei-an-hao {
  position: absolute !important; bottom: 0 !important; left: 50% !important;
  transform: translateX(-50%) !important; font-size: 12px; font-weight: normal;
  text-align: center; z-index: 10 !important; white-space: nowrap; padding-bottom: 10px; width: 100%;
  a { font-size: 12px; }
}
.login-background {
  position: relative; overflow: hidden;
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
  position: absolute; top: 0; left: 0; width: 100%; height: 100%;
  background: rgba(255, 255, 255, 0.08); backdrop-filter: blur(36px); -webkit-backdrop-filter: blur(36px);
  border-right: 1px solid rgba(255, 255, 255, 0.2); z-index: 1; pointer-events: none;
}
html.dark .glass-overlay { background: rgba(0, 0, 0, 0.2); border-right: 1px solid rgba(255, 255, 255, 0.2); }
.content-layer { position: absolute; z-index: 2; top: 50%; left: 50%; transform: translate(-50%, -50%); width: 100%; text-align: center; }
.animate-float-picture { animation: float-picture 5s linear 0ms infinite; }
@keyframes float-picture {
  0% { transform: translateY(0); }
  50% { transform: translateY(-20px); }
  100% { transform: translateY(0); }
}
/* 演示账号快速填充卡片 */
.demo-card {
  width: 260px; margin-top: 12px; padding: 12px 14px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 14px;
}
.demo-title { margin: 0 0 8px; font-size: 12px; color: var(--el-text-color-secondary); text-align: center; }
.demo-buttons { display: flex; gap: 6px; }
.demo-btn {
  flex: 1; display: flex; flex-direction: column; align-items: center; gap: 2px;
  padding: 8px 4px; border: 0; border-radius: 10px;
  background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
  color: var(--el-text-color-regular); font: inherit; font-size: 12px;
  cursor: pointer; transition: all 0.18s ease;
}
.demo-btn:hover { background: color-mix(in srgb, var(--el-color-primary) 16%, transparent); color: var(--el-color-primary); }
.demo-role { font-weight: 600; font-size: 13px; }
.demo-desc { font-size: 11px; opacity: 0.7; }
</style>
