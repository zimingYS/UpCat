<template>
  <el-icon :size="props.size">
    <component v-if="!props.name.startsWith(SVG_PREFIX)" :is="props.name"></component>
    <component v-if="props.name.startsWith(SVG_PREFIX)" :is="'SvgIcon'" :name="props.name.slice(SVG_PREFIX.length)" :width="props.size" :height="props.size"></component>
  </el-icon>
</template>

<script setup lang="ts">
import { SVG_PREFIX } from '@/config/index.ts';

interface IGlobalIconProps {
  name?: string;
  size?: number | string;
}

const props = withDefaults(defineProps<IGlobalIconProps>(), {
  name: "Sunny",
  size: "18"
});
</script>

<style lang="scss" scoped></style>