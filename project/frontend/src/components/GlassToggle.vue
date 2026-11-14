<template>
  <div class="glass-group">
    <el-tooltip :content="on ? $t('header.glassMode.off') : $t('header.glassMode.on')" placement="bottom" :show-after="260">
      <button
        type="button"
        class="glass-toggle"
        :class="{ on }"
        :aria-pressed="on"
        :aria-label="on ? $t('header.glassMode.off') : $t('header.glassMode.on')"
        @click="toggle"
      >
        <!-- 水滴 + 玻璃高光 -->
        <svg class="glass-icon" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path
            class="drop"
            d="M12 3.1c3.62 4.22 6.05 7.45 6.05 10.25a6.05 6.05 0 1 1-12.1 0C5.95 10.55 8.38 7.32 12 3.1Z"
            stroke="currentColor"
            stroke-width="1.55"
            stroke-linejoin="round"
          />
          <path d="M9.35 13.4a2.65 2.65 0 0 0 2.65 2.65" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" opacity="0.72" />
          <circle class="spark" cx="14.9" cy="9.6" r="1.15" fill="currentColor" opacity="0.55" />
        </svg>
      </button>
    </el-tooltip>

    <!-- 效果调节：仅在玻璃开启时出现 -->
    <el-popover
      v-if="on"
      v-model:visible="panelOpen"
      placement="bottom-end"
      :width="286"
      trigger="click"
      popper-class="glass-tuning-pop"
      :show-after="80"
    >
      <template #reference>
        <button type="button" class="glass-tune" :aria-label="$t('header.glassTuning.title')" :title="$t('header.glassTuning.title')">
          <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path d="M4 7h9M17 7h3M4 17h3M11 17h9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
            <circle cx="15" cy="7" r="2.1" stroke="currentColor" stroke-width="1.5" />
            <circle cx="9" cy="17" r="2.1" stroke="currentColor" stroke-width="1.5" />
          </svg>
        </button>
      </template>

      <div class="tune-body">
        <div class="tune-head">
          <span>{{ $t("header.glassTuning.title") }}</span>
          <span class="tune-live">{{ $t("header.glassTuning.live") }}</span>
        </div>

        <div class="tune-presets">
          <button
            v-for="preset in presets"
            :key="preset.key"
            type="button"
            :class="{ active: activePreset === preset.key }"
            @click="applyPreset(preset)"
          >
            {{ $t(preset.label) }}
          </button>
        </div>

        <!-- 默认开关：决定未手动切换过的访客进入站点时是否自动开启玻璃 -->
        <div class="tune-default">
          <div class="tune-default__text">
            <span class="tune-label">{{ $t("header.glassTuning.defaultOn") }}</span>
            <span class="tune-default__hint">{{ $t("header.glassTuning.defaultHint") }}</span>
          </div>
          <el-switch :model-value="defaultOn" size="small" @change="setDefaultOn" />
        </div>

        <div class="tune-row">
          <span class="tune-label">{{ $t("header.glassTuning.refraction") }}<b>{{ Math.round(tune.refraction * 100) }}</b></span>
          <el-slider v-model="tune.refraction" :min="0" :max="1" :step="0.02" :show-tooltip="false" size="small" />
        </div>
        <div class="tune-row">
          <span class="tune-label">{{ $t("header.glassTuning.dispersion") }}<b>{{ Math.round(tune.dispersion * 100) }}</b></span>
          <el-slider v-model="tune.dispersion" :min="0" :max="1" :step="0.02" :show-tooltip="false" size="small" />
        </div>
        <div class="tune-row">
          <span class="tune-label">{{ $t("header.glassTuning.blur") }}<b>{{ Math.round(tune.blur * 100) }}</b></span>
          <el-slider v-model="tune.blur" :min="0" :max="1" :step="0.02" :show-tooltip="false" size="small" />
        </div>
        <div class="tune-row">
          <span class="tune-label">{{ $t("header.glassTuning.bgBlur") }}<b>{{ tune.backgroundBlur }}px</b></span>
          <el-slider v-model="tune.backgroundBlur" :min="0" :max="24" :step="1" :show-tooltip="false" size="small" />
        </div>
        <div class="tune-row">
          <span class="tune-label">{{ $t("header.glassTuning.specular") }}<b>{{ tune.specular.toFixed(2) }}</b></span>
          <el-slider v-model="tune.specular" :min="0" :max="1.6" :step="0.05" :show-tooltip="false" size="small" />
        </div>
        <div class="tune-row">
          <span class="tune-label">{{ $t("header.glassTuning.warmth") }}<b>{{ warmthText }}</b></span>
          <el-slider v-model="tune.warmth" :min="-1" :max="1" :step="0.05" :show-tooltip="false" size="small" />
        </div>

        <div class="tune-wallpaper">
          <div class="wp-head">
            <span class="tune-label">{{ $t("header.wallpaper.title") }}</span>
            <button v-if="globalStore.wallpaperPick" type="button" class="wp-follow" @click="globalStore.setGlobalState('wallpaperPick', '')">
              {{ $t("header.wallpaper.follow") }}
            </button>
          </div>
          <div class="wp-list">
            <button
              v-for="w in siteStore.wallpaperOptions"
              :key="w.id"
              type="button"
              class="wp-item"
              :class="{ active: effectiveWallId === w.id }"
              :title="w.label ? $t(w.label) : w.name"
              @click="globalStore.setGlobalState('wallpaperPick', w.id)"
            >
              <img :src="w.src" alt="" />
              <span v-if="w.id === siteStore.wallpaperDefault" class="wp-badge">{{ $t("header.wallpaper.default") }}</span>
            </button>
          </div>
        </div>

        <div class="tune-foot">
          <span class="tune-hint">{{ $t("header.glassTuning.hint") }}</span>
          <button type="button" class="tune-reset" @click="applyPreset(defaultPreset)">{{ $t("header.glassTuning.reset") }}</button>
        </div>
      </div>
    </el-popover>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import useGlobalStore from "@/stores/modules/global.ts";
import { useSiteStore } from "@/stores/modules/site.ts";

const globalStore = useGlobalStore();
const siteStore = useSiteStore();
void siteStore.fetch();
const on = computed(() => globalStore.glassMode);
const panelOpen = ref(false);

/** 当前实际生效的壁纸：用户自选 > 主界面分配 > 站点默认 */
const effectiveWallId = computed(
  () => globalStore.wallpaperPick || siteStore.wallpaperMain || siteStore.wallpaperDefault
);

/** 与 App.vue 迁移用的同一组默认值（clear 材质 + 高光 1 / 色温 0） */
const TUNING_DEFAULTS = { refraction: 0.65, blur: 0.12, dispersion: 0.35, backgroundBlur: 0, specular: 1, warmth: 0 };

const tune = reactive({ ...TUNING_DEFAULTS, ...globalStore.glassTuning });

/** 色温读数：负=冷 / 0=中性 / 正=暖 */
const warmthText = computed(() => {
  const v = tune.warmth ?? 0;
  return (v > 0 ? "+" : "") + v.toFixed(2);
});

interface Preset {
  key: string;
  label: string;
  value: { refraction: number; blur: number; dispersion: number; backgroundBlur: number };
}

const presets: Preset[] = [
  {
    key: "clear",
    label: "header.glassTuning.presetClear",
    // 与登录页 clear 材质完全一致（tokens.js）+ 背景全清晰：折射最真实
    value: { refraction: 0.65, blur: 0.12, dispersion: 0.35, backgroundBlur: 0 }
  },
  {
    key: "standard",
    label: "header.glassTuning.presetStandard",
    value: { refraction: 0.88, blur: 0.26, dispersion: 0.68, backgroundBlur: 6 }
  },
  {
    key: "thick",
    label: "header.glassTuning.presetThick",
    value: { refraction: 1, blur: 0.52, dispersion: 0.9, backgroundBlur: 12 }
  }
];

// 「恢复默认」回到 clear（登录页同款），而不是最厚的 standard
const defaultPreset = presets[0] as Preset;

const activePreset = computed(() => {
  const hit = presets.find((p) =>
    (Object.keys(p.value) as (keyof Preset["value"])[]).every((k) => Math.abs(p.value[k] - tune[k]) < 0.011)
  );
  return hit?.key ?? "";
});

const applyPreset = (preset: Preset) => {
  Object.assign(tune, preset.value);
};

/** 默认开关（新访客进入站点时的初始状态） */
const defaultOn = computed(() => globalStore.glassDefault !== false);

const setDefaultOn = (value: string | number | boolean) => {
  const on = Boolean(value);
  // 改默认值同时应用当前会话，避免「点了没反应」
  globalStore.$patch({ glassDefault: on, glassMode: on, glassUserSet: false });
};

const toggle = () => {
  // 手动切换后记录用户意愿，后续启动不再套用默认值
  globalStore.$patch({ glassMode: !globalStore.glassMode, glassUserSet: true });
};

// 面板改动实时写回全局（lens 舞台会 watch 并即时应用）
watch(
  tune,
  (value) => globalStore.setGlobalState("glassTuning", { ...value }),
  { deep: true }
);

// 外部（如预设被重置）变化时同步回本地
watch(
  () => globalStore.glassTuning,
  (value) => Object.assign(tune, value),
  { deep: true }
);
</script>

<style lang="scss" scoped>
.glass-group {
  display: inline-flex;
  align-items: center;
  gap: 2px;
}

.glass-toggle {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--el-text-color-primary);
  cursor: pointer;
  transition: background-color 0.25s ease, color 0.25s ease, transform 0.25s cubic-bezier(0.34, 1.4, 0.64, 1);

  &:hover {
    background: rgba(0, 0, 0, 0.06);
    transform: scale(1.04);
  }

  &:active {
    transform: scale(0.94);
  }

  &:focus-visible {
    outline: 2px solid var(--el-color-primary);
    outline-offset: 2px;
  }

  .glass-icon {
    width: 20px;
    height: 20px;
    overflow: visible;
  }

  /* 关闭态：线性描边水滴 */
  .drop {
    fill: transparent;
    transition: fill 0.3s ease;
  }

  /* 开启态：液体玻璃水滴——填充渐变感 + 光晕 */
  &.on {
    color: var(--el-color-primary);

    .drop {
      fill: color-mix(in srgb, var(--el-color-primary) 26%, transparent);
      filter: drop-shadow(0 0 6px color-mix(in srgb, var(--el-color-primary) 45%, transparent));
    }

    .spark {
      opacity: 0.95;
    }

    &::after {
      content: "";
      position: absolute;
      top: 6px;
      right: 6px;
      width: 6px;
      height: 6px;
      border-radius: 50%;
      background: var(--el-color-primary);
      box-shadow: 0 0 8px var(--el-color-primary);
      animation: glass-pulse 2.4s ease-in-out infinite;
    }
  }
}

.glass-tune {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 26px;
  height: 26px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--el-color-primary);
  cursor: pointer;
  opacity: 0.75;
  transition: opacity 0.2s ease, background-color 0.2s ease, transform 0.2s ease;

  svg {
    width: 16px;
    height: 16px;
  }

  &:hover {
    opacity: 1;
    background: color-mix(in srgb, var(--el-color-primary) 12%, transparent);
    transform: scale(1.06);
  }

  &:focus-visible {
    outline: 2px solid var(--el-color-primary);
    outline-offset: 2px;
  }
}

html.dark .glass-toggle:hover {
  background: rgba(255, 255, 255, 0.12);
}

@keyframes glass-pulse {
  0%, 100% { opacity: 0.45; transform: scale(0.85); }
  50% { opacity: 1; transform: scale(1.1); }
}

@media (prefers-reduced-motion: reduce) {
  .glass-toggle,
  .glass-toggle.on::after {
    animation: none;
    transition: none;
  }
}
</style>

<style lang="scss">
/* 调节面板（teleport 到 body，不能用 scoped） */
.glass-tuning-pop {
  padding: 0 !important;
  border-radius: 16px !important;
  overflow: hidden;

  .tune-body {
    padding: 14px 16px 12px;
  }

  .tune-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    font-size: 13px;
    font-weight: 600;
    color: var(--el-text-color-primary);
    margin-bottom: 10px;
  }

  .tune-live {
    font-size: 11px;
    font-weight: 400;
    color: var(--el-color-primary);
  }

  .tune-default {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
    border: 1px solid color-mix(in srgb, var(--el-color-primary) 18%, transparent);

    &__text {
      display: flex;
      flex-direction: column;
      gap: 2px;
      min-width: 0;
    }

    &__hint {
      font-size: 11px;
      line-height: 1.4;
      color: var(--el-text-color-secondary);
    }
  }

  .tune-presets {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
    margin-bottom: 8px;

    button {
      padding: 6px 0;
      font-size: 12px;
      border-radius: 8px;
      border: 1px solid var(--el-border-color-lighter);
      background: color-mix(in srgb, var(--el-bg-color) 60%, transparent);
      color: var(--el-text-color-regular);
      cursor: pointer;
      transition: all 0.18s ease;

      &:hover {
        border-color: var(--el-color-primary);
        color: var(--el-color-primary);
      }

      &.active {
        border-color: var(--el-color-primary);
        background: color-mix(in srgb, var(--el-color-primary) 14%, transparent);
        color: var(--el-color-primary);
        font-weight: 600;
      }
    }
  }

  .tune-row {
    margin-top: 6px;

    .tune-label {
      display: flex;
      justify-content: space-between;
      font-size: 12px;
      color: var(--el-text-color-regular);

      b {
        font-weight: 600;
        font-variant-numeric: tabular-nums;
        color: var(--el-text-color-primary);
      }
    }

    .el-slider {
      --el-slider-height: 4px;
      --el-slider-button-size: 12px;
      margin: 0 2px;
    }
  }

  .tune-wallpaper {
    margin-top: 8px;

    .wp-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
    }

    .wp-follow {
      font-size: 11px;
      padding: 2px 6px;
      border: 0;
      border-radius: 6px;
      background: transparent;
      color: var(--el-color-primary);
      cursor: pointer;

      &:hover {
        background: color-mix(in srgb, var(--el-color-primary) 12%, transparent);
      }
    }

    .wp-list {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 6px;
      margin-top: 5px;
      max-height: 138px;
      overflow-y: auto;
      padding-right: 2px;
    }

    .wp-item {
      position: relative;
      padding: 0;
      height: 40px;
      border-radius: 8px;
      overflow: hidden;
      border: 1.5px solid transparent;
      cursor: pointer;
      background: var(--el-fill-color-light);
      transition: border-color 0.18s ease, transform 0.18s ease;

      img {
        display: block;
        width: 100%;
        height: 100%;
        object-fit: cover;
      }

      .wp-badge {
        position: absolute;
        left: 3px;
        bottom: 3px;
        padding: 0 4px;
        border-radius: 4px;
        font-size: 9px;
        line-height: 14px;
        color: #fff;
        background: rgba(0, 0, 0, 0.42);
        backdrop-filter: blur(4px);
      }

      &:hover {
        transform: translateY(-1px);
      }

      &.active {
        border-color: var(--el-color-primary);
        box-shadow: 0 0 0 2px color-mix(in srgb, var(--el-color-primary) 24%, transparent);

        .wp-badge {
          background: var(--el-color-primary);
        }
      }
    }
  }

  .tune-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 10px;
    padding-top: 8px;
    border-top: 1px solid var(--el-border-color-lighter);

    .tune-hint {
      font-size: 11px;
      color: var(--el-text-color-secondary);
    }

    .tune-reset {
      font-size: 11px;
      border: 0;
      background: transparent;
      color: var(--el-color-primary);
      cursor: pointer;
      padding: 2px 4px;

      &:hover {
        text-decoration: underline;
      }
    }
  }
}
</style>
