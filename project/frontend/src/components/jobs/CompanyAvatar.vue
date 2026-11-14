<template>
  <span class="company-avatar" :style="box" :title="company || undefined">
    <img v-if="src && !failed" :src="src" alt="" loading="lazy" @error="failed = true" />
    <span v-else class="company-initial" :style="{ fontSize: `${Math.round(size * 0.4)}px` }">{{ letter }}</span>
  </span>
</template>

<script setup lang="ts">
/**
 * 公司头像：优先使用后台维护的 logo（同公司共享），
 * 未维护时回退到内置品牌图 / 几何占位；图片加载失败再回退首字块。
 */
import { computed, ref, watch } from "vue";
import { companyLogo } from "@/views/jobs/utils.ts";

const props = withDefaults(
  defineProps<{
    company?: string | null;
    logo?: string | null;
    size?: number;
    radius?: number;
  }>(),
  { company: "", logo: null, size: 36, radius: 10 }
);

const failed = ref(false);
watch(
  () => [props.logo, props.company],
  () => {
    failed.value = false;
  }
);

const src = computed<string>(() => {
  const custom = (props.logo ?? "").trim();
  return custom || companyLogo(props.company ?? "");
});
const letter = computed(() => (props.company ?? "").trim().charAt(0).toUpperCase() || "?");
const box = computed(() => ({
  width: `${props.size}px`,
  height: `${props.size}px`,
  borderRadius: `${props.radius}px`
}));
</script>

<style lang="scss" scoped>
.company-avatar {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: none;
  overflow: hidden;
  background: var(--el-fill-color);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .company-initial {
    font-weight: 700;
    color: #fff;
    background: linear-gradient(135deg, var(--el-color-primary), color-mix(in srgb, var(--el-color-primary) 45%, #7c4dff));
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
  }
}
</style>
