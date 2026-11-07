<template>
  <div class="board">
    <!-- 页头 -->
    <header class="board-head">
      <div>
        <h1>{{ $t("views.teacher.board.title") }}</h1>
        <p class="board-sub">{{ $t("views.teacher.board.subtitle") }}</p>
      </div>
    </header>

    <!-- 概览统计 -->
    <div class="board-stats">
      <div v-for="s in stats" :key="s.key" class="stat-card">
        <span class="stat-num">{{ s.value }}</span>
        <span class="stat-label">{{ $t(s.label) }}</span>
      </div>
    </div>

    <!-- 筛选条 -->
    <div class="board-filter">
      <div class="flex flex-items-center gap-12px">
        <span class="filter-label">{{ $t("views.teacher.board.grade") }}</span>
        <el-select v-model="grade" size="small" style="width: 140px">
          <el-option v-for="g in grades" :key="g.value" :label="g.label" :value="g.value" />
        </el-select>
        <span class="filter-label m-l-8px">{{ $t("views.teacher.board.class") }}</span>
        <el-select v-model="cls" size="small" style="width: 140px">
          <el-option :label="$t('views.teacher.board.allClass')" value="all" />
        </el-select>
      </div>
      <span class="filter-cover">{{ $t("views.teacher.board.cover", { n: 23 }) }}</span>
    </div>

    <!-- 图表 2x2 -->
    <div class="board-grid">
      <!-- 毕业去向分布 -->
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.teacher.board.destination.title") }}</h2>
          <span class="chart-tags">
            <el-tag size="small" effect="light">{{ $t("views.teacher.board.destination.employRate", { r: "26.1%" }) }}</el-tag>
            <el-tag size="small" type="success" effect="light">{{ $t("views.teacher.board.destination.studyRate", { r: "13%" }) }}</el-tag>
          </span>
        </div>
        <p class="chart-tip">{{ $t("views.teacher.board.destination.tip") }}</p>
        <ChartCard :option="destinationOption" height="240px" />
      </article>

      <!-- 就业行业分布 -->
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.teacher.board.industry.title") }}</h2>
          <el-tag size="small" effect="light">{{ $t("views.teacher.board.industry.signed", { n: 6 }) }}</el-tag>
        </div>
        <p class="chart-tip">{{ $t("views.teacher.board.industry.tip") }}</p>
        <ChartCard :option="industryOption" height="240px" />
      </article>

      <!-- 升学院校层次 -->
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.teacher.board.schoolLevel.title") }}</h2>
          <el-tag size="small" type="success" effect="light">{{ $t("views.teacher.board.schoolLevel.study", { n: 3 }) }}</el-tag>
        </div>
        <p class="chart-tip">{{ $t("views.teacher.board.schoolLevel.tip") }}</p>
        <ChartCard :option="schoolLevelOption" height="240px" />
      </article>

      <!-- 月度投递趋势 -->
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.teacher.board.trend.title") }}</h2>
          <span class="chart-tags">
            <el-tag size="small" effect="light">{{ $t("views.teacher.board.trend.total", { n: 98 }) }}</el-tag>
            <el-tag size="small" type="warning" effect="light">{{ $t("views.teacher.board.trend.peak", { m: "2026-10", n: 96 }) }}</el-tag>
          </span>
        </div>
        <p class="chart-tip">{{ $t("views.teacher.board.trend.tip") }}</p>
        <ChartCard :option="trendOption" height="240px" />
      </article>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";

const grade = ref("all");
const cls = ref("all");
const grades = [
  { value: "all", label: "全部" },
  { value: "2022", label: "2022级 (7)" },
  { value: "2023", label: "2023级 (0)" },
  { value: "2024", label: "2024级 (7)" }
];

const stats = [
  { key: "cover", value: 23, label: "views.teacher.board.stats.cover" },
  { key: "logged", value: 10, label: "views.teacher.board.stats.logged" },
  { key: "interview", value: 33, label: "views.teacher.board.stats.interview" },
  { key: "offer", value: 5, label: "views.teacher.board.stats.offer" }
];

/** 毕业去向分布 · 环形图 */
const destinationOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "item", formatter: "{b}: {c}人 ({d}%)" },
  legend: { bottom: 0, data: ["就业", "升学", "待业"] },
  series: [{
    type: "pie",
    radius: ["45%", "70%"],
    center: ["50%", "44%"],
    avoidLabelOverlap: false,
    label: { show: true, formatter: "{b}\n{d}%" },
    data: [
      { value: 6, name: "就业" },
      { value: 3, name: "升学" },
      { value: 1, name: "待业" }
    ]
  }]
}));

/** 就业行业分布 · 水平条形图 */
const industryOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
  grid: { left: 88, right: 24, top: 10, bottom: 24 },
  xAxis: { type: "value", max: 4, splitNumber: 4 },
  yAxis: { type: "category", data: ["技术类", "职能支持类", "产品与运营类", "其他"] },
  series: [{
    type: "bar",
    data: [3, 1, 1, 1],
    barWidth: 14,
    itemStyle: { borderRadius: [0, 4, 4, 0] },
    label: { show: true, position: "right", formatter: "{c}人" }
  }]
}));

/** 升学院校层次 · 堆叠柱状图 */
const schoolLevelOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
  legend: { bottom: 0, data: ["985", "211", "双一流", "双非", "海外", "其他"] },
  grid: { left: 36, right: 16, top: 10, bottom: 48 },
  xAxis: { type: "category", data: ["2024", "2025", "2026"] },
  yAxis: { type: "value", max: 2 },
  series: [
    { name: "985", type: "bar", stack: "s", data: [0, 0, 1] },
    { name: "211", type: "bar", stack: "s", data: [1, 0, 1] },
    { name: "双一流", type: "bar", stack: "s", data: [0, 1, 0] },
    { name: "双非", type: "bar", stack: "s", data: [0, 0, 1] },
    { name: "海外", type: "bar", stack: "s", data: [0, 0, 0] },
    { name: "其他", type: "bar", stack: "s", data: [0, 0, 0] }
  ]
}));

/** 月度投递趋势 · 折线图 */
const trendOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  grid: { left: 44, right: 16, top: 16, bottom: 28 },
  xAxis: { type: "category", boundaryGap: false, data: ["04", "05", "06", "07", "08", "09", "10"] },
  yAxis: { type: "value", max: 100 },
  series: [{
    type: "line",
    smooth: true,
    symbolSize: 6,
    data: [2, 3, 5, 8, 12, 20, 96],
    areaStyle: { opacity: 0.15 }
  }]
}));
</script>

<style lang="scss" scoped>
.board {
  color: var(--el-text-color-primary);
}

.board-head {
  margin-bottom: 16px;
}
.board-head h1 {
  margin: 0;
  font-size: 22px;
  font-weight: 600;
  letter-spacing: -0.02em;
}
.board-sub {
  margin: 6px 0 0;
  font-size: 13px;
  color: var(--el-text-color-secondary);
}

/* 概览统计 */
.board-stats {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 12px;
  margin-bottom: 16px;
}
.stat-card {
  display: flex;
  flex-direction: column;
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 14px;
}
.stat-num {
  font-size: 28px;
  font-weight: 700;
  color: var(--el-color-primary);
}
.stat-label {
  margin-top: 4px;
  font-size: 13px;
  color: var(--el-text-color-secondary);
}

/* 筛选条 */
.board-filter {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 16px;
  margin-bottom: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 14px;
}
.filter-label {
  font-size: 13px;
  color: var(--el-text-color-secondary);
}
.filter-cover {
  font-size: 13px;
  color: var(--el-text-color-secondary);
}

/* 图表网格 */
.board-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 16px;
}
.chart-card-wrap {
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.chart-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.chart-head h2 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
  letter-spacing: -0.01em;
}
.chart-tags {
  display: inline-flex;
  gap: 6px;
}
.chart-tip {
  margin: 4px 0 12px;
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

/* 响应式 */
@media (max-width: 960px) {
  .board-stats { grid-template-columns: repeat(2, 1fr); }
  .board-grid { grid-template-columns: 1fr; }
  .board-filter { flex-direction: column; align-items: flex-start; }
}
</style>