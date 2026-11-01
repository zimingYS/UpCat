<template>
  <svg :style="{ width: `${width}px`, height: `${height}px`, color: color || 'inherit' }">
    <use :xlink:href="prefix + name"></use>
  </svg>
</template>

<script setup lang="ts">
interface ISvgIconProps {
  prefix?: string;
  name: string;
  color?: string;
  width?: string | number;
  height?: string | number;
}
withDefaults(defineProps<ISvgIconProps>(), {
  prefix: "#icon-",
  color: "",
  width: "18",
  height: "18"
});
</script>
<style scoped></style>