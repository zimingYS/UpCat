<template>
  <div class="board" v-loading="loading">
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

    <!-- 图表 2x2 -->
    <div class="board-grid">
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.teacher.board.destination.title") }}</h2>
          <span class="chart-tags">
            <el-tag size="small" effect="light">{{ $t("views.teacher.board.destination.employRate", { r: employRate }) }}</el-tag>
            <el-tag size="small" type="success" effect="light">{{ $t("views.teacher.board.destination.studyRate", { r: studyRate }) }}</el-tag>
          </span>
        </div>
        <p class="chart-tip">{{ $t("views.teacher.board.destination.tip") }}</p>
        <ChartCard :option="destinationOption" height="240px" />
      </article>

      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.teacher.board.industry.title") }}</h2>
          <el-tag size="small" effect="light">{{ $t("views.teacher.board.industry.signed", { n: summary.employment }) }}</el-tag>
        </div>
        <p class="chart-tip">{{ $t("views.teacher.board.industry.tip") }}</p>
        <ChartCard :option="industryOption" height="240px" />
      </article>

      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.teacher.board.schoolLevel.title") }}</h2>
          <el-tag size="small" type="success" effect="light">{{ $t("views.teacher.board.schoolLevel.study", { n: summary.further_study }) }}</el-tag>
        </div>
        <p class="chart-tip">{{ $t("views.teacher.board.schoolLevel.tip") }}</p>
        <ChartCard :option="schoolLevelOption" height="240px" />
      </article>

      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>职位发布概览</h2>
          <el-tag size="small" effect="light">在招 {{ jobStats.published }}</el-tag>
        </div>
        <p class="chart-tip">本人发布的职位状态分布</p>
        <ChartCard :option="jobOption" height="240px" />
      </article>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, reactive } from "vue";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";
import { getTeacherDestinationsApi, type DestinationTeacherItem } from "@/api/destination.ts";
import { jobApi, type JobStats } from "@/api/job.ts";

const loading = ref(false);
const students = ref<DestinationTeacherItem[]>([]);
const summary = reactive({ further_study: 0, employment: 0, job_hunting: 0, pending: 0 });
const jobStats = reactive<JobStats>({ total: 0, published: 0, draft: 0, closed: 0 });

const confirmedCount = computed(() => students.value.filter(s => s.status === "confirmed").length);
const total = computed(() => summary.further_study + summary.employment + summary.job_hunting || students.value.length);
const employRate = computed(() => {
  const base = total.value || 1;
  return ((summary.employment / base) * 100).toFixed(1) + "%";
});
const studyRate = computed(() => {
  const base = total.value || 1;
  return ((summary.further_study / base) * 100).toFixed(1) + "%";
});

const stats = computed(() => [
  { key: "cover", value: students.value.length, label: "views.teacher.board.stats.cover" },
  { key: "logged", value: confirmedCount.value, label: "views.teacher.board.stats.logged" },
  { key: "interview", value: jobStats.published, label: "views.teacher.board.stats.interview" },
  { key: "offer", value: summary.employment, label: "views.teacher.board.stats.offer" }
]);

/** 毕业去向分布 · 环形图 */
const destinationOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "item", formatter: "{b}: {c}人 ({d}%)" },
  legend: { bottom: 0, data: ["就业", "升学", "求职中"] },
  series: [{
    type: "pie",
    radius: ["45%", "70%"],
    center: ["50%", "44%"],
    avoidLabelOverlap: false,
    label: { show: true, formatter: "{b}\n{d}%" },
    data: [
      { value: summary.employment, name: "就业" },
      { value: summary.further_study, name: "升学" },
      { value: summary.job_hunting, name: "求职中" }
    ]
  }]
}));

/** 就业行业分布 · 水平条形图（按 company 聚合） */
const industryOption = computed<echarts.EChartsOption>(() => {
  const map = new Map<string, number>();
  for (const s of students.value) {
    if (s.kind === "employment" && s.company) map.set(s.company, (map.get(s.company) ?? 0) + 1);
  }
  const entries = Array.from(map.entries()).sort((a, b) => b[1] - a[1]).slice(0, 6);
  return {
    tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
    grid: { left: 100, right: 24, top: 10, bottom: 24 },
    xAxis: { type: "value", max: Math.max(...entries.map(e => e[1]), 1) },
    yAxis: { type: "category", data: entries.map(e => e[0]) },
    series: [{
      type: "bar",
      data: entries.map(e => e[1]),
      barWidth: 14,
      itemStyle: { borderRadius: [0, 4, 4, 0] },
      label: { show: true, position: "right", formatter: "{c}人" }
    }]
  };
});

/** 升学院校层次 · 堆叠柱状图（按 institution_name 聚合） */
const schoolLevelOption = computed<echarts.EChartsOption>(() => {
  const map = new Map<string, number>();
  for (const s of students.value) {
    if (s.kind === "further_study" && s.institution_name) map.set(s.institution_name, (map.get(s.institution_name) ?? 0) + 1);
  }
  const entries = Array.from(map.entries()).sort((a, b) => b[1] - a[1]).slice(0, 8);
  return {
    tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
    grid: { left: 120, right: 24, top: 10, bottom: 24 },
    xAxis: { type: "value", max: Math.max(...entries.map(e => e[1]), 1) },
    yAxis: { type: "category", data: entries.map(e => e[0]) },
    series: [{
      type: "bar",
      data: entries.map(e => e[1]),
      barWidth: 14,
      itemStyle: { borderRadius: [0, 4, 4, 0] },
      label: { show: true, position: "right", formatter: "{c}人" }
    }]
  };
});

/** 职位发布概览 · 环形图 */
const jobOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "item", formatter: "{b}: {c} ({d}%)" },
  legend: { bottom: 0, data: ["已发布", "草稿", "已关闭"] },
  series: [{
    type: "pie",
    radius: ["45%", "70%"],
    center: ["50%", "44%"],
    avoidLabelOverlap: false,
    label: { show: true, formatter: "{b}\n{d}%" },
    data: [
      { value: jobStats.published, name: "已发布" },
      { value: jobStats.draft, name: "草稿" },
      { value: jobStats.closed, name: "已关闭" }
    ]
  }]
}));

onMounted(async () => {
  loading.value = true;
  try {
    const [destRes, jobRes] = await Promise.all([
      getTeacherDestinationsApi().catch(() => null),
      jobApi.managedStats("teacher", true).catch(() => null)
    ]);
    if (destRes) {
      students.value = destRes.items ?? [];
      Object.assign(summary, destRes.summary ?? {});
    }
    if (jobRes) Object.assign(jobStats, jobRes);
  } finally {
    loading.value = false;
  }
});
</script>

<style lang="scss" scoped>
.board { color: var(--el-text-color-primary); }
.board-head { margin-bottom: 16px; }
.board-head h1 { margin: 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }
.board-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }

.board-stats { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; margin-bottom: 16px; }
.stat-card { display: flex; flex-direction: column; padding: 16px 18px; background: color-mix(in srgb, var(--el-bg-color) 88%, transparent); border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent); border-radius: 14px; }
.stat-num { font-size: 28px; font-weight: 700; color: var(--el-color-primary); }
.stat-label { margin-top: 4px; font-size: 13px; color: var(--el-text-color-secondary); }

.board-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 16px; }
.chart-card-wrap { padding: 18px 20px; background: color-mix(in srgb, var(--el-bg-color) 88%, transparent); border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent); border-radius: 16px; }
.chart-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.chart-head h2 { margin: 0; font-size: 16px; font-weight: 600; letter-spacing: -0.01em; }
.chart-tags { display: inline-flex; gap: 6px; }
.chart-tip { margin: 4px 0 12px; font-size: 12px; color: var(--el-text-color-secondary); }

@media (max-width: 960px) {
  .board-stats { grid-template-columns: repeat(2, 1fr); }
  .board-grid { grid-template-columns: 1fr; }
}
</style>