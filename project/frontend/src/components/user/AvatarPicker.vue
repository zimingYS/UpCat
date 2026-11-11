<template>
  <Teleport to="body">
    <transition name="av-fade">
      <div v-if="visible" class="av-overlay" @click.self="close">
        <!-- 视图一：头像库 -->
        <div v-if="mode === 'gallery'" class="av-dialog" role="dialog" aria-modal="true">
          <header class="av-head">
            <div>
              <h3>{{ $t("views.portal.avatar.title") }}</h3>
              <small>{{ $t("views.portal.avatar.subtitle", { size: "512×512", format: "JPEG" }) }}</small>
            </div>
            <button type="button" class="av-close" aria-label="close" @click="close">
              <el-icon><Close /></el-icon>
            </button>
          </header>

          <div class="av-body" v-loading="loading">
            <div class="av-current">
              <UserAvatar :name="displayName" :avatar-url="currentUrl" :size="88" />
              <small>{{ $t("views.portal.avatar.current") }}</small>
            </div>

            <div class="av-grid">
              <button
                v-for="item in presets"
                :key="item.key"
                type="button"
                class="av-cell"
                :class="{ 'is-active': currentUrl === item.url }"
                :title="item.key"
                @click="choosePreset(item)"
              >
                <img :src="item.url" :alt="item.key" loading="lazy" />
                <span v-if="currentUrl === item.url" class="av-check"><el-icon><Check /></el-icon></span>
              </button>
            </div>
          </div>

          <footer class="av-foot">
            <el-button :icon="RefreshLeft" :loading="removing" @click="resetAvatar">
              {{ $t("views.portal.avatar.reset") }}
            </el-button>
            <div class="av-foot-right">
              <el-button @click="close">{{ $t("common.btn.cancel") }}</el-button>
              <el-button type="primary" :icon="Upload" @click="pickFile">
                {{ $t("views.portal.avatar.upload") }}
              </el-button>
            </div>
            <input
              ref="fileInput"
              type="file"
              accept="image/jpeg,image/png,image/webp"
              class="av-file-input"
              @change="onFileChange"
            />
          </footer>
        </div>

        <!-- 视图二：裁剪 -->
        <div v-else class="av-dialog" role="dialog" aria-modal="true">
          <header class="av-head">
            <div>
              <h3>{{ $t("views.portal.avatar.cropTitle") }}</h3>
              <small>{{ $t("views.portal.avatar.cropHint") }}</small>
            </div>
            <button type="button" class="av-close" aria-label="close" @click="backToGallery">
              <el-icon><Close /></el-icon>
            </button>
          </header>

          <div class="av-body av-crop-body">
            <div
              class="crop-box"
              @pointerdown.prevent="onPointerDown"
              @pointermove.prevent="onPointerMove"
              @pointerup="onPointerUp"
              @pointercancel="onPointerUp"
              @wheel.prevent="onWheel"
            >
              <img
                v-if="cropImgSrc"
                ref="cropImg"
                class="crop-img"
                :src="cropImgSrc"
                :style="cropStyle"
                draggable="false"
                alt=""
                @load="recomputeCover"
              />
              <div class="crop-mask" />
            </div>
            <aside class="crop-side">
              <div class="crop-preview-wrap">
                <img v-if="previewUrl" :src="previewUrl" class="crop-preview" alt="" />
                <UserAvatar v-else :name="displayName" :size="96" />
              </div>
              <small>{{ $t("views.portal.avatar.preview") }}</small>
              <el-slider
                v-model="zoomPct"
                :min="zoomMin"
                :max="zoomMax"
                :step="1"
                vertical
                height="120px"
                class="crop-zoom"
              />
              <span class="crop-rule">{{ $t("views.portal.avatar.rule") }}</span>
            </aside>
          </div>

          <footer class="av-foot">
            <el-button @click="backToGallery">{{ $t("views.portal.avatar.back") }}</el-button>
            <div class="av-foot-right">
              <el-button @click="backToGallery">{{ $t("common.btn.cancel") }}</el-button>
              <el-button type="primary" :icon="CircleCheck" :loading="uploading" @click="confirmCrop">
                {{ $t("views.portal.avatar.confirm") }}
              </el-button>
            </div>
          </footer>
        </div>
      </div>
    </transition>
  </Teleport>
</template>

<script setup lang="ts">
// 头像库选择器：内置头像网格 + 本地上传（方形裁剪 → 512×512 JPEG）。
// 材质走「苹果风」统一方案：22px 毛玻璃卡、主题变量、柔和双层投影。
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
import { Check, CircleCheck, Close, RefreshLeft, Upload } from "@element-plus/icons-vue";
import UserAvatar from "@/components/user/UserAvatar.vue";
import {
  getAvatarPresetsApi,
  removeAvatarApi,
  setPresetAvatarApi,
  uploadAvatarApi,
  type PresetAvatar,
} from "@/api/profile/avatar.ts";

const props = withDefaults(
  defineProps<{
    visible: boolean;
    displayName: string;
    currentUrl?: string;
  }>(),
  { currentUrl: "" }
);

const emit = defineEmits<{
  (e: "update:visible", value: boolean): void;
  (e: "updated", url: string): void;
}>();

const { t } = useI18n();

const mode = ref<"gallery" | "crop">("gallery");
const loading = ref(false);
const removing = ref(false);
const uploading = ref(false);
const presets = ref<PresetAvatar[]>([]);
/** 弹窗内「当前头像」乐观更新；关闭时由父组件同步进 store */
const currentUrl = ref(props.currentUrl || "");

watch(
  () => props.visible,
  (open) => {
    if (open) {
      mode.value = "gallery";
      currentUrl.value = props.currentUrl || "";
      loadPresets();
    }
  }
);

watch(
  () => props.currentUrl,
  (url) => {
    if (mode.value === "gallery") currentUrl.value = url || "";
  }
);

const loadPresets = async () => {
  if (presets.value.length) return;
  loading.value = true;
  try {
    const res = await getAvatarPresetsApi();
    presets.value = res.items;
  } catch {
    ElMessage.error(t("views.portal.avatar.loadFail"));
  } finally {
    loading.value = false;
  }
};

const close = () => emit("update:visible", false);

/* ================= 内置头像 ================= */
const choosePreset = async (item: PresetAvatar) => {
  if (currentUrl.value === item.url) return;
  try {
    const res = await setPresetAvatarApi(item.key);
    currentUrl.value = res.avatar_url || item.url;
    emit("updated", currentUrl.value);
    ElMessage.success(t("msg.avatarUpdated"));
  } catch {
    ElMessage.error(t("views.portal.avatar.saveFail"));
  }
};

const resetAvatar = async () => {
  removing.value = true;
  try {
    await removeAvatarApi();
    currentUrl.value = "";
    emit("updated", "");
    ElMessage.success(t("msg.avatarReset"));
  } catch {
    ElMessage.error(t("views.portal.avatar.saveFail"));
  } finally {
    removing.value = false;
  }
};

/* ================= 上传与裁剪 ================= */
const fileInput = ref<HTMLInputElement>();
const cropImg = ref<HTMLImageElement>();
const cropImgSrc = ref("");
const cropFile = ref<File | null>(null);

const BOX = 300; // 裁剪框边长（显示像素）
const OUT = 512; // 输出像素（与内置头像库规格一致：512×512 JPEG）
const ZOOM_MIN = 100;
const ZOOM_MAX = 300;

const zoomPct = ref(100);
const zoomMin = ZOOM_MIN;
const zoomMax = ZOOM_MAX;
/** 归一化位移：-0.55..0.55（图片超出框外的可移动范围比例） */
const offsetU = ref(0);
const offsetV = ref(0);

const coverScale = ref(1);
const dispW = ref(0);
const dispH = ref(0);

const dragging = ref(false);
const dragStart = ref({ x: 0, y: 0, u: 0, v: 0 });

const previewUrl = ref("");
let previewTimer: ReturnType<typeof setTimeout> | null = null;

const cropStyle = computed(() => ({
  width: `${dispW.value}px`,
  height: `${dispH.value}px`,
  left: `${BOX / 2 - dispW.value / 2 - offsetU.value * Math.max(0, (dispW.value - BOX) / 2)}px`,
  top: `${BOX / 2 - dispH.value / 2 - offsetV.value * Math.max(0, (dispH.value - BOX) / 2)}px`,
}));

const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

const syncGeometry = () => {
  const img = cropImg.value;
  if (!img || !img.naturalWidth) return;
  const s = coverScale.value * (zoomPct.value / 100);
  dispW.value = img.naturalWidth * s;
  dispH.value = img.naturalHeight * s;
  schedulePreview();
};

const recomputeCover = () => {
  const img = cropImg.value;
  if (!img || !img.naturalWidth) return;
  coverScale.value = Math.max(BOX / img.naturalWidth, BOX / img.naturalHeight);
  offsetU.value = 0;
  offsetV.value = 0;
  syncGeometry();
};

watch(zoomPct, syncGeometry);
watch(offsetU, syncGeometry);
watch(offsetV, syncGeometry);

/* 拖动：像素位移 → 归一化位移 */
const onPointerDown = (e: PointerEvent) => {
  dragging.value = true;
  (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
  dragStart.value = { x: e.clientX, y: e.clientY, u: offsetU.value, v: offsetV.value };
};
const onPointerMove = (e: PointerEvent) => {
  if (!dragging.value) return;
  const img = cropImg.value;
  if (!img || !img.naturalWidth) return;
  const s = coverScale.value * (zoomPct.value / 100);
  dispW.value = img.naturalWidth * s;
  dispH.value = img.naturalHeight * s;
  const rangeX = Math.max(1, (dispW.value - BOX) / 2);
  const rangeY = Math.max(1, (dispH.value - BOX) / 2);
  const du = ((e.clientX - dragStart.value.x) / rangeX) * 0.55;
  const dv = ((e.clientY - dragStart.value.y) / rangeY) * 0.55;
  offsetU.value = clamp(dragStart.value.u + du, -0.55, 0.55);
  offsetV.value = clamp(dragStart.value.v + dv, -0.55, 0.55);
};
const onPointerUp = () => {
  dragging.value = false;
};
const onWheel = (e: WheelEvent) => {
  zoomPct.value = Math.round(clamp(zoomPct.value + (e.deltaY > 0 ? -8 : 8), ZOOM_MIN, ZOOM_MAX));
};

/** 圆形实时预览（120ms 防抖） */
const schedulePreview = () => {
  if (previewTimer) clearTimeout(previewTimer);
  previewTimer = setTimeout(renderPreview, 120);
};

const renderPreview = () => {
  const img = cropImg.value;
  if (!img || !img.naturalWidth) return;
  const c = document.createElement("canvas");
  c.width = 96;
  c.height = 96;
  const ctx = c.getContext("2d");
  if (!ctx) return;
  drawToCanvas(ctx, 96);
  previewUrl.value = c.toDataURL("image/jpeg", 0.9);
};

/** 把当前裁剪几何绘制到指定边长的 canvas（裁剪框 → 输出尺寸线性放大） */
const drawToCanvas = (ctx: CanvasRenderingContext2D, size: number) => {
  const img = cropImg.value;
  if (!img) return;
  const factor = size / BOX;
  const w = dispW.value * factor;
  const h = dispH.value * factor;
  const shiftX = offsetU.value * Math.max(0, (dispW.value - BOX) / 2) * factor;
  const shiftY = offsetV.value * Math.max(0, (dispH.value - BOX) / 2) * factor;
  const cx = size / 2 - shiftX;
  const cy = size / 2 - shiftY;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(img, cx - w / 2, cy - h / 2, w, h);
};

const pickFile = () => fileInput.value?.click();

const onFileChange = (e: Event) => {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  if (!/^image\/(jpeg|png|webp)$/.test(file.type)) {
    ElMessage.error(t("views.portal.avatar.typeFail"));
    return;
  }
  if (file.size > 10 * 1024 * 1024) {
    ElMessage.error(t("views.portal.avatar.tooLarge"));
    return;
  }
  cropFile.value = file;
  cropImgSrc.value = URL.createObjectURL(file);
  zoomPct.value = 100;
  offsetU.value = 0;
  offsetV.value = 0;
  previewUrl.value = "";
  mode.value = "crop";
};

const backToGallery = () => {
  mode.value = "gallery";
  cropImgSrc.value = "";
  cropFile.value = null;
  previewUrl.value = "";
};

const confirmCrop = async () => {
  const img = cropImg.value;
  if (!img || !cropFile.value) return;
  uploading.value = true;
  try {
    const c = document.createElement("canvas");
    c.width = OUT;
    c.height = OUT;
    const ctx = c.getContext("2d");
    if (!ctx) throw new Error("canvas");
    drawToCanvas(ctx, OUT);
    const blob: Blob | null = await new Promise((resolve) =>
      c.toBlob((b) => resolve(b), "image/jpeg", 0.92)
    );
    if (!blob) throw new Error("blob");
    const res = await uploadAvatarApi(blob);
    currentUrl.value = res.avatar_url || "";
    emit("updated", currentUrl.value);
    ElMessage.success(t("msg.avatarUpdated"));
    close();
  } catch {
    ElMessage.error(t("views.portal.avatar.saveFail"));
  } finally {
    uploading.value = false;
  }
};
</script>

<style lang="scss" scoped>
/* ---------- 遮罩与弹窗卡（苹果风：22px 毛玻璃） ---------- */
.av-overlay {
  position: fixed;
  inset: 0;
  z-index: 2200;
  display: grid;
  place-items: center;
  padding: 24px;
  background: color-mix(in srgb, #0b1220 34%, transparent);
  backdrop-filter: blur(6px);
}

.av-dialog {
  width: min(560px, 100%);
  max-height: calc(100vh - 48px);
  display: flex;
  flex-direction: column;
  padding: 20px 20px 16px;
  border-radius: 22px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.28);
  backdrop-filter: saturate(180%) blur(18px);
}

.av-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  flex: 0 0 auto;
  h3 {
    margin: 0;
    font-size: 18px;
    font-weight: 600;
    letter-spacing: -0.02em;
    color: var(--el-text-color-primary);
  }
  small {
    display: block;
    margin-top: 3px;
    font-size: 12px;
    line-height: 1.6;
    color: var(--el-text-color-secondary);
  }
}

.av-close {
  display: grid;
  place-items: center;
  flex: none;
  width: 30px;
  height: 30px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);
  border-radius: 10px;
  background: transparent;
  color: var(--el-text-color-secondary);
  cursor: pointer;
  transition: color 0.18s ease, border-color 0.18s ease;
  &:hover {
    color: var(--el-text-color-primary);
    border-color: color-mix(in srgb, var(--el-border-color) 90%, transparent);
  }
}

.av-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 16px 2px 6px;
}

/* ---------- 头像库视图 ---------- */
.av-current {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  margin-bottom: 14px;
  small {
    font-size: 11.5px;
    color: var(--el-text-color-secondary);
  }
}

.av-grid {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 10px;
}

.av-cell {
  position: relative;
  aspect-ratio: 1;
  padding: 0;
  border: 2px solid transparent;
  border-radius: 16px;
  background: transparent;
  cursor: pointer;
  overflow: hidden;
  transition: transform 0.16s ease, border-color 0.16s ease, box-shadow 0.16s ease;
  &:hover {
    transform: translateY(-2px);
    box-shadow: 0 8px 18px -10px rgba(16, 24, 40, 0.35);
  }
  &.is-active {
    border-color: var(--el-color-primary);
    box-shadow: 0 8px 18px -10px color-mix(in srgb, var(--el-color-primary) 80%, transparent);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
}

.av-check {
  position: absolute;
  right: 6px;
  bottom: 6px;
  display: grid;
  place-items: center;
  width: 20px;
  height: 20px;
  border-radius: 50%;
  background: var(--el-color-primary);
  color: #fff;
  font-size: 12px;
}

/* ---------- 裁剪视图 ---------- */
.av-crop-body {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 168px;
  gap: 14px;
}

.crop-box {
  position: relative;
  width: 300px;
  height: 300px;
  margin: 0 auto;
  border-radius: 16px;
  overflow: hidden;
  background: color-mix(in srgb, var(--el-fill-color) 60%, transparent);
  cursor: grab;
  touch-action: none;
  user-select: none;
  &:active { cursor: grabbing; }
}

.crop-img {
  position: absolute;
  max-width: none;
  pointer-events: none;
}

.crop-mask {
  position: absolute;
  inset: 0;
  pointer-events: none;
  border-radius: 16px;
  box-shadow: inset 0 0 0 9999px color-mix(in srgb, #0b1220 28%, transparent);
  /* 圆形裁剪指示区（与最终圆形头像一致） */
  &::after {
    content: "";
    position: absolute;
    left: 50%;
    top: 50%;
    width: 220px;
    height: 220px;
    transform: translate(-50%, -50%);
    border-radius: 50%;
    box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.85), 0 0 0 1.5px color-mix(in srgb, var(--el-color-primary) 70%, transparent);
  }
}

.crop-side {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 12px 8px;
  border-radius: 14px;
  background: color-mix(in srgb, var(--el-fill-color) 42%, transparent);
  small {
    font-size: 11.5px;
    color: var(--el-text-color-secondary);
  }
}

.crop-preview-wrap {
  width: 96px;
  height: 96px;
  border-radius: 50%;
  overflow: hidden;
}

.crop-preview {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.crop-zoom { margin-top: 6px; }

.crop-rule {
  font-size: 10.5px;
  line-height: 1.5;
  text-align: center;
  color: var(--el-text-color-secondary);
}

/* ---------- 底部操作 ---------- */
.av-foot {
  flex: 0 0 auto;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding-top: 12px;
  border-top: 1px solid color-mix(in srgb, var(--el-border-color) 40%, transparent);
}

.av-foot-right {
  display: flex;
  align-items: center;
  gap: 10px;
}

.av-file-input {
  display: none;
}

/* 过渡 */
.av-fade-enter-active,
.av-fade-leave-active {
  transition: opacity 0.18s ease;
  .av-dialog { transition: transform 0.18s ease; }
}
.av-fade-enter-from,
.av-fade-leave-to {
  opacity: 0;
  .av-dialog { transform: translateY(10px) scale(0.98); }
}

@media (max-width: 640px) {
  .av-grid { grid-template-columns: repeat(3, 1fr); }
  .av-crop-body { grid-template-columns: 1fr; }
  .crop-side { flex-direction: row; justify-content: space-around; }
}
</style>
