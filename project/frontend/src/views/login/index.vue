<template>
  <div class="login-page w-screen h-screen" :style="pageWallStyle">
    <!-- 书法风景背景：追风赶月莫停留，平芜尽处是春山（整页铺满，供右侧玻璃真实折射） -->
    <div class="scenery-bg"></div>
    <div class="scenery-shade"></div>

    <!-- 登录工具栏 -->
    <div class="login-toolbar">
      <ThemeColor></ThemeColor>
      <Language></Language>
      <GlassToggle></GlassToggle>
      <Dark></Dark>
    </div>

    <el-row class="login-row h-100%">
      <el-col :lg="16" :md="12" :sm="15" :xs="0" class="login-showcase">
        <div class="bei-an-hao select-none <md:hidden">
          <span class="text-white/90">升学猫 UpCat · 2026 · Demo</span>
        </div>
      </el-col>

      <el-col :lg="8" :md="12" :sm="9" :xs="24" class="login-form-side dark:bg-#0C0C0C bg-gray-50">
        <!-- lens 舞台：开启液态玻璃时创建 WebGL 折射，背景与整页风景严格对齐 -->
        <div ref="stageRef" class="login-stage" :class="{ 'is-lens': glassOn }">
          <div class="login-card" :class="{ 'lg-surface': glassOn }" :data-glass="glassOn ? 'panel' : undefined">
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
                <div class="input-glass" data-glass="small">
                  <el-input type="text" :placeholder="$t('menu.login.form.loginName')" :suffix-icon="User" v-model="loginForm.loginName" />
                </div>
              </el-form-item>
              <el-form-item prop="password">
                <div class="input-glass" data-glass="small">
                  <el-input type="password" :placeholder="$t('menu.login.form.password')" show-password :suffix-icon="Lock" v-model="loginForm.password" />
                </div>
              </el-form-item>
              <el-form-item prop="securityCode">
                <div class="input-glass" data-glass="small">
                  <el-input type="text" :placeholder="$t('menu.login.form.securityCode')" :suffix-icon="Open" v-model="loginForm.securityCode" @keydown.enter="handleLogin" />
                </div>
              </el-form-item>
              <el-form-item>
                <el-image class="w-100px h-30px border-1px border-solid border-[--el-border-color-light] rounded-4px" :src="loginForm.captchaPicture" @click="handleCaptcha" />
                <el-button text size="small" class="m-l-6px" @click="handleCaptcha">
                  <div class="text-gray-400 hover:text-[--el-color-primary] select-none">{{ $t("menu.login.picture") }}</div>
                </el-button>
              </el-form-item>
              <!-- 登录按钮 -->
              <el-form-item>
                <el-button data-glass="tab" type="primary" v-if="!loading" class="w-100% bg-[--el-color-primary]" round @click="handleLogin">{{ $t("menu.login.in") }}</el-button>
                <el-button data-glass="tab" type="primary" v-else class="w-100%" round :loading="loading">{{ $t("menu.login.loading") }}</el-button>
              </el-form-item>
              <!-- 去注册 -->
              <div class="w-100% text-center">
                <router-link class="text-14px text-gray-400 hover:text-[--el-color-primary]" :to="REGISTER_URL">{{ $t("menu.login.toRegister") }}</router-link>
              </div>
            </el-form>
            <!-- 演示账号快速填充：3 学生 / 2 教师 / 1 管理员 -->
            <div class="demo-card">
              <p class="demo-title">{{ $t("menu.login.demoAccount") }}</p>
              <div class="demo-grid">
                <button
                  v-for="acc in demoAccounts"
                  :key="acc.username"
                  type="button"
                  class="demo-btn"
                  :class="acc.role"
                  @click="fillDemo(acc)"
                >
                  <span class="demo-name">{{ acc.name }}</span>
                  <span class="demo-role">{{ $t(`menu.login.demo.${acc.role}`) }}</span>
                </button>
              </div>
            </div>
            <div class="bei-an-hao select-none lg:hidden md:hidden">
              <span class="text-[--el-text-color-primary]">升学猫 UpCat · 2026 · Demo</span>
            </div>
          </div>
        </div>
      </el-col>
    </el-row>
  </div>
</template>

<script lang="ts" setup>
import { User, Lock, Open } from "@element-plus/icons-vue";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { REGISTER_URL } from "@/config/index.ts";
import logo from "@/assets/images/logo/UpCat.jpg";
import { useSiteStore } from "@/stores/modules/site.ts";
import Dark from "@/layouts/components/Header/components/Dark.vue";
import Language from "@/layouts/components/Header/components/Language.vue";
import GlassToggle from "@/components/GlassToggle.vue";
import ThemeColor from "./components/ThemeColor.vue";
import { useLoginForm } from "./composables/useLoginForm.ts";
import useGlobalStore from "@/stores/modules/global.ts";
import "@/lens/tokens.css";
import "@/lens/components.css";
import { createGlassSystem, type GlassSystem } from "@/lens/index.js";

const { loginFormRef, loading, loginForm, loginRules, handleCaptcha, handleLogin } = useLoginForm();
const globalStore = useGlobalStore();

/** 演示账号快速填充：3 学生 / 2 教师 / 1 管理员（与后端种子数据一致，密码均为 abc123456） */
const demoAccounts = [
  { role: "student", username: "student", name: "沈亦然" },
  { role: "student", username: "zhangwei", name: "张予安" },
  { role: "student", username: "linyang", name: "林砚舟" },
  { role: "teacher", username: "teacher", name: "苏清和" },
  { role: "teacher", username: "wangzhiyuan", name: "汪知远" },
  { role: "admin", username: "admin", name: "顾清晏" }
];

const fillDemo = (acc: { username: string }) => {
  loginForm.loginName = acc.username;
  loginForm.password = "abc123456";
};

/* ---------------- lens 液态玻璃 ---------------- */

const glassOn = computed(() => globalStore.glassMode);
// 站点统一壁纸分配：登录页由管理端「网站管理」指定（公开接口，未登录可读）
const siteStore = useSiteStore();
void siteStore.fetch();
const stageRef = ref<HTMLElement | null>(null);
let system: GlassSystem | null = null;
let resizeTimer: number | undefined;

/** 预热背景图，保证首次绘制就有真实风景 */
const loadImage = (src: string) =>
  new Promise<HTMLImageElement>((resolve) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = () => resolve(img);
    img.src = src;
  });

/**
 * 把整页背景按 cover 规则画进 lens 的采样画布，并换算到舞台的视口偏移，
 * 让玻璃折射的正是它背后那块风景（与 CSS 背景像素级对齐）。
 * `wallImg` 是可变引用：换壁纸时只替换图片再 setScene 重绘，不重建 WebGL 系统。
 */
let wallImg: HTMLImageElement | null = null;
const makeArtwork = () => (ctx: CanvasRenderingContext2D, info: { width: number; height: number }) => {
  const img = wallImg;
  const { width, height } = info;
  const el = stageRef.value;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  ctx.fillStyle = "#bfe0f2";
  ctx.fillRect(0, 0, width, height);
  if (!img?.naturalWidth || !rect.width || !rect.height) return;
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const scale = Math.max(vw / img.naturalWidth, vh / img.naturalHeight);
  const dw = img.naturalWidth * scale;
  const dh = img.naturalHeight * scale;
  const dx = (vw - dw) / 2;
  const dy = (vh - dh) / 2;
  const k = width / rect.width; // 纹理像素 / CSS 像素
  const dark = document.documentElement.classList.contains("dark");
  ctx.save();
  ctx.scale(k, k);
  ctx.translate(-rect.left, -rect.top);
  ctx.drawImage(img, dx, dy, dw, dh);
  // 复刻 .scenery-shade 遮罩，画布内外色调一致，否则会显出一块亮带
  if (dark) {
    ctx.fillStyle = "rgba(4, 6, 10, 0.32)";
    ctx.fillRect(0, 0, vw, vh);
  }
  const fade = dark ? 0.22 : 0.2;
  const alpha = dark ? 0.55 : 0.32;
  const g = ctx.createLinearGradient(0, vh, 0, vh * (1 - fade));
  g.addColorStop(0, `rgba(0, 0, 0, ${alpha})`);
  g.addColorStop(1, "rgba(0, 0, 0, 0)");
  ctx.fillStyle = g;
  ctx.fillRect(0, vh * (1 - fade), vw, vh * fade);
  ctx.restore();
};

/** 登录页 CSS 背景跟随站点壁纸分配（lens 画布用同一张图，保证画布内外一致）
 *
 * 取值链：用户自选 > 登录页分配 > 站点默认 > 内置默认。
 * 只在 siteStore 变化时重算，用户点选壁纸（globalStore.wallpaperPick）同样会触发。
 */
const loginWallId = computed(
  () => globalStore.wallpaperPick || siteStore.wallpaperLogin || siteStore.wallpaperDefault
);
const loginWallSrc = computed(() => siteStore.wallpaperSrcOf(loginWallId.value));
const pageWallStyle = computed<Record<string, string>>(() => ({
  "--app-wallpaper": `url("${loginWallSrc.value}")`
}));

const mountLens = async () => {
  await nextTick();
  if (system || !stageRef.value) return;
  // 站点壁纸分配是异步拉取的：必须等 fetch 完成再取值，否则首渲染永远回退默认
  await siteStore.fetch();
  const img = await loadImage(loginWallSrc.value);
  if (system || !glassOn.value || !stageRef.value) return;
  wallImg = img;
  system = createGlassSystem(stageRef.value, {
    scene: "aurora", // 实际画面由 artwork 提供
    material: "clear",
    motion: false,
    artwork: makeArtwork()
  });
  // 默认 brightness 0.95 会让画布区域比 CSS 背景暗 5%，显出色带，校正回 1
  system.renderer?.set({ brightness: 1 });
};

/** 壁纸切换后重绘折射贴图（CSS 背景由 pageWallStyle 自动跟随） */
watch(loginWallSrc, async (src) => {
  if (!system) return;
  const img = await loadImage(src);
  if (!img.naturalWidth) return;
  wallImg = img;
  system.setScene("aurora");
});

const unmountLens = () => {
  system?.destroy();
  system = null;
};

/** 窗口尺寸变化后重绘采样画布（artwork 存在时 setScene 会重新回调） */
const handleResize = () => {
  window.clearTimeout(resizeTimer);
  resizeTimer = window.setTimeout(() => system?.setScene("aurora"), 180);
};

watch(glassOn, (on) => (on ? mountLens() : unmountLens()));

/** 暗色切换后遮罩参数变化，重绘采样画布 */
watch(
  () => globalStore.isDark,
  () => window.setTimeout(() => system?.setScene("aurora"), 60)
);

onMounted(() => {
  window.addEventListener("resize", handleResize);
  if (glassOn.value) mountLens();
});

onBeforeUnmount(() => {
  window.removeEventListener("resize", handleResize);
  window.clearTimeout(resizeTimer);
  unmountLens();
});
</script>

<style lang="scss" scoped>
.login-page {
  position: relative;
  overflow: hidden;
}

/* 整页风景背景 */
.scenery-bg {
  position: fixed;
  inset: 0;
  z-index: 0;
  background: var(--app-wallpaper) center/cover no-repeat;
}
.scenery-shade {
  position: fixed;
  inset: 0;
  z-index: 1;
  pointer-events: none;
  background: linear-gradient(to top, rgba(0, 0, 0, 0.32), transparent 20%);
}
html.dark .scenery-shade {
  background: linear-gradient(to top, rgba(0, 0, 0, 0.55), transparent 22%), rgba(4, 6, 10, 0.32);
}

.login-row {
  position: relative;
  z-index: 2;
}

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

/* 舞台：普通模式只是居中容器，液态玻璃模式下作为 lens stage */
.login-stage {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}
.login-stage.is-lens {
  width: 100%;
  height: 100%;
  background: transparent !important;
  border-radius: 0 !important;
  overflow: visible !important;
  --lg-color-text: #22252b;
}
html.dark .login-stage.is-lens {
  --lg-color-text: #eef2f7;
  --lg-surface-fallback: rgba(20, 24, 32, 0.45);
}

.login-card {
  display: flex;
  flex-direction: column;
  align-items: center;
}
/* 液态玻璃下的悬浮玻璃卡片 */
.login-stage.is-lens .login-card {
  width: 336px;
  max-width: calc(100% - 8px);
  padding: 34px 34px 22px;
  border-radius: 34px;
  border: 1px solid rgba(255, 255, 255, 0.5);
  color: #26303c;
}
/* 玻璃上的次级文字加深，保证可读 */
.login-stage.is-lens .login-card .text-gray-400 {
  color: #5c6672 !important;
}
html.dark .login-stage.is-lens .login-card {
  border-color: rgba(255, 255, 255, 0.14);
  color: #eef2f7;
}
html.dark .login-stage.is-lens .login-card .text-gray-400 {
  color: #aeb6c2 !important;
}

/* Chrome/QQ 自动填充会给原生输入框强加白底色块（UA 样式 inset 阴影），需同等手段抵消 */
.login-stage {
  :deep(.el-input__inner) {
    background-color: transparent !important;
  }
  :deep(input:-webkit-autofill),
  :deep(input:-webkit-autofill:hover),
  :deep(input:-webkit-autofill:focus) {
    -webkit-box-shadow: 0 0 0 1000px transparent inset !important;
    box-shadow: 0 0 0 1000px transparent inset !important;
    background-color: transparent !important;
    -webkit-text-fill-color: inherit;
    caret-color: currentColor;
    transition: background-color 999999s ease-in-out 0s;
  }
}

/* 液态玻璃下的输入框：底色交给 canvas 折射，DOM 只保留文字与图标 */
.input-glass {
  width: 100%;
  border-radius: 12px;
}
.login-stage.is-lens {
  :deep(.el-input__wrapper) {
    background: transparent !important;
    box-shadow: none !important;
  }
  :deep(.el-input__inner) {
    color: #22252b;
    &::placeholder {
      color: rgba(34, 37, 43, 0.5);
    }
  }
  :deep(.el-input__suffix .el-icon) {
    color: rgba(34, 37, 43, 0.6);
  }
  /* 登录按钮：半透明主题色玻璃，边缘高光 */
  :deep(.el-button--primary) {
    background: color-mix(in srgb, var(--el-color-primary) 46%, transparent) !important;
    border-color: rgba(255, 255, 255, 0.45) !important;
    color: #fff !important;
    backdrop-filter: blur(4px);
  }
  :deep(.el-button--primary:hover),
  :deep(.el-button--primary:focus) {
    background: color-mix(in srgb, var(--el-color-primary) 60%, transparent) !important;
  }
}
html.dark .login-stage.is-lens {
  :deep(.el-input__inner) {
    color: #eef2f7;
    &::placeholder {
      color: rgba(238, 242, 247, 0.45);
    }
  }
  :deep(.el-input__suffix .el-icon) {
    color: rgba(238, 242, 247, 0.55);
  }
}
/* WebGL 不可用（fallback 模式）：用 CSS 毛玻璃模拟，保持玻璃质感而非白底 */
.login-stage.fallback {
  .lg-surface,
  :deep(.lg-surface) {
    background: rgba(255, 255, 255, 0.18) !important;
    backdrop-filter: blur(26px) saturate(160%) !important;
    -webkit-backdrop-filter: blur(26px) saturate(160%) !important;
  }
  :deep(.el-input__wrapper) {
    background: rgba(255, 255, 255, 0.26) !important;
    backdrop-filter: blur(14px) saturate(150%);
    -webkit-backdrop-filter: blur(14px) saturate(150%);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.5) !important;
  }
  :deep(.el-button--primary) {
    background: color-mix(in srgb, var(--el-color-primary) 46%, transparent) !important;
    border-color: rgba(255, 255, 255, 0.45) !important;
    color: #fff !important;
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
  }
}
html.dark .login-stage.fallback {
  .lg-surface,
  :deep(.lg-surface) {
    background: rgba(16, 20, 28, 0.45) !important;
  }
  :deep(.el-input__wrapper) {
    background: rgba(255, 255, 255, 0.08) !important;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.14) !important;
  }
}

/* 演示账号快速填充卡片：3 学生 / 2 教师 / 1 管理员 */
.demo-card {
  width: 260px; margin-top: 12px; padding: 12px 14px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 14px;
}
.demo-title { margin: 0 0 8px; font-size: 12px; color: var(--el-text-color-secondary); text-align: center; }
.demo-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
.demo-btn {
  display: flex; flex-direction: column; align-items: center; gap: 2px;
  padding: 7px 2px; border: 1px solid transparent; border-radius: 10px;
  background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
  color: var(--el-text-color-regular); font: inherit; font-size: 12px;
  cursor: pointer; transition: all 0.18s ease;
}
.demo-btn:hover {
  background: color-mix(in srgb, var(--el-color-primary) 16%, transparent);
  border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent);
  transform: translateY(-1px);
}
.demo-name { font-weight: 600; font-size: 12.5px; }
.demo-role { font-size: 10.5px; opacity: 0.72; }
/* 角色色标：教师青色 / 管理员橙色 */
.demo-btn.teacher { background: color-mix(in srgb, #13c2c2 10%, transparent); }
.demo-btn.teacher:hover { background: color-mix(in srgb, #13c2c2 20%, transparent); border-color: color-mix(in srgb, #13c2c2 45%, transparent); }
.demo-btn.admin { background: color-mix(in srgb, #fa8c16 12%, transparent); }
.demo-btn.admin:hover { background: color-mix(in srgb, #fa8c16 22%, transparent); border-color: color-mix(in srgb, #fa8c16 50%, transparent); }

/* 液态玻璃模式下，卡片内的次级表面也保持轻量透明 */
.login-stage.is-lens .demo-card {
  background: rgba(255, 255, 255, 0.24);
  border-color: rgba(255, 255, 255, 0.45);
  backdrop-filter: blur(10px);
}
html.dark .login-stage.is-lens .demo-card {
  background: rgba(255, 255, 255, 0.08);
  border-color: rgba(255, 255, 255, 0.14);
}
</style>
