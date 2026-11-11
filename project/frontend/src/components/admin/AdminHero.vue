<script setup lang="ts">
/**
 * 管理端统一页头卡（Apple 风）。
 * 标题 / 副标题 / 右上操作 / 统计条 / 工具行（tab + 筛选）全部收进这一张卡。
 * 视觉规范见 styles/admin-hero.scss，与 /ai 页面同一套材质。
 */
defineProps<{
  title: string;
  subtitle?: string;
}>();
</script>

<template>
  <section class="admin-hero">
    <div class="admin-hero__top">
      <div class="admin-hero__heading">
        <h1>{{ title }}</h1>
        <p v-if="subtitle || $slots.subtitle">
          <slot name="subtitle">{{ subtitle }}</slot>
        </p>
      </div>
      <div v-if="$slots.actions" class="admin-hero__actions">
        <slot name="actions" />
      </div>
    </div>

    <div v-if="$slots.stats" class="admin-hero__stats">
      <slot name="stats" />
    </div>

    <div v-if="$slots.toolbar" class="admin-hero__toolbar">
      <slot name="toolbar" />
    </div>
  </section>
</template>
