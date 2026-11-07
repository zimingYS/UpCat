<template>
  <div class="chart-card" :style="{ height }">
    <div ref="el" class="chart-card-canvas"></div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch, shallowRef } from "vue";
import * as echarts from "echarts";

const props = withDefaults(defineProps<{
  option: echarts.EChartsOption;
  height?: string;
}>(), {
  height: "200px"
});

const el = ref<HTMLDivElement>();
const chart = shallowRef<echarts.ECharts>();
let ro: ResizeObserver | null = null;

/** 从主题变量取色阶，使图表跟随 --el-color-primary */
const palette = (): string[] => {
  const p = getComputedStyle(document.documentElement).getPropertyValue("--el-color-primary").trim() || "#0071E3";
  return [p, "#5AB0F0", "#7BD3F6", "#A8E0F9", "#C8EEFB", "#E5F5FE"];
};

const buildOption = (): echarts.EChartsOption => ({
  color: palette(),
  textStyle: { fontFamily: "inherit" },
  ...props.option
});

onMounted(() => {
  if (!el.value) return;
  chart.value = echarts.init(el.value);
  chart.value.setOption(buildOption());
  ro = new ResizeObserver(() => chart.value?.resize());
  ro.observe(el.value);
});

watch(() => props.option, () => chart.value?.setOption(buildOption(), true), { deep: true });

onBeforeUnmount(() => {
  ro?.disconnect();
  chart.value?.dispose();
});
</script>

<style lang="scss" scoped>
.chart-card { width: 100%; }
.chart-card-canvas { width: 100%; height: 100%; }
</style>