<template>
  <div
    class="user-avatar"
    :style="{ width: `${size}px`, height: `${size}px` }"
    :class="{ 'is-clickable': clickable }"
  >
    <img v-if="avatarUrl" :src="avatarUrl" :alt="name" @error="onImgError" />
    <span v-else class="user-avatar__initial">{{ initial }}</span>
  </div>
</template>

<script setup lang="ts">
// 头像展示：有头像显示图片（圆形），无头像回退首字母占位（主题色渐变）。
import { computed, ref, watch } from "vue";

const props = withDefaults(
  defineProps<{
    name: string;
    avatarUrl?: string;
    size?: number;
    clickable?: boolean;
  }>(),
  { avatarUrl: "", size: 40, clickable: false }
);

/** 图片加载失败时回退首字母（如后端文件被清理） */
const broken = ref(false);
watch(
  () => props.avatarUrl,
  () => {
    broken.value = false;
  }
);
const onImgError = () => {
  broken.value = true;
};

const avatarUrl = computed(() => (broken.value ? "" : props.avatarUrl || ""));
const initial = computed(() => (props.name || "?").trim().charAt(0).toUpperCase() || "?");
</script>

<style lang="scss" scoped>
.user-avatar {
  position: relative;
  display: grid;
  place-items: center;
  flex: none;
  border-radius: 50%;
  overflow: hidden;
  background: linear-gradient(
    160deg,
    color-mix(in srgb, var(--el-color-primary) 82%, #fff),
    var(--el-color-primary)
  );
  box-shadow: 0 6px 16px -8px color-mix(in srgb, var(--el-color-primary) 80%, transparent);
}

.user-avatar.is-clickable {
  cursor: pointer;
  transition: transform 0.18s ease, box-shadow 0.18s ease;
  &:hover {
    transform: translateY(-1px);
    box-shadow: 0 10px 22px -10px color-mix(in srgb, var(--el-color-primary) 85%, transparent);
  }
}

img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.user-avatar__initial {
  color: #fff;
  font-weight: 600;
  font-size: calc(v-bind(size) * 0.42px);
  line-height: 1;
  letter-spacing: -0.02em;
  user-select: none;
}
</style>
