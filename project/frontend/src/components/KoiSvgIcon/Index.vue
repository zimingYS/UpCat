<template>
  <svg :style="{ width: `${width}px`, height: `${height}px`, color: color || 'inherit' }">
    <use :xlink:href="prefix + name"></use>
  </svg>
</template>

<script setup lang="ts">
defineProps({
  prefix: {
    type: String,
    default: "#icon-"
  },
  name: String,
  color: {
    type: String,
    default: ""
  },
  width: {
    type: [String, Number],
    default: "18"
  },
  height: {
    type: [String, Number],
    default: "18"
  }
});
</script>
<style scoped></style>