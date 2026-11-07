<template>
  <div class="dashboard">
    <!-- 页头 -->
    <header class="board-head">
      <div>
        <h1>{{ $t("views.admin.dashboard.title") }}</h1>
        <p class="board-sub">{{ $t("views.admin.dashboard.subtitle") }}</p>
      </div>
      <div class="flex flex-items-center gap-12px">
        <span class="update-time">{{ $t("views.admin.dashboard.updated", { time: "01:22" }) }}</span>
        <el-button size="small" @click="refresh">
          <el-icon><Refresh /></el-icon>{{ $t("views.admin.dashboard.refresh") }}
        </el-button>
      </div>
    </header>

    <!-- 概览统计 4 区 -->
    <div class="stats-grid">
      <article class="stat-block">
        <h3>{{ $t("views.admin.dashboard.stats.userScale") }}</h3>
        <div class="stat-rows">
          <div class="stat-row"><span class="stat-num">{{ 28 }}</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.totalUser") }}</span></div>
          <div class="stat-row"><span class="stat-num">{{ 23 }}</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.student") }}</span></div>
          <div class="stat-row"><span class="stat-num">{{ 4 }}</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.teacher") }}</span></div>
        </div>
      </article>
      <article class="stat-block">
        <h3>{{ $t("views.admin.dashboard.stats.destination") }}</h3>
        <div class="stat-rows">
          <div class="stat-row"><span class="stat-num">{{ 10 }}</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.logged") }}</span></div>
          <div class="stat-row"><span class="stat-num">{{ 6 }}</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.employ") }}</span></div>
          <div class="stat-row"><span class="stat-num">{{ 3 }}</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.study") }}</span></div>
          <div class="stat-row"><span class="stat-num">{{ 4 }}</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.pending") }}</span></div>
        </div>
      </article>
      <article class="stat-block">
        <h3>{{ $t("views.admin.dashboard.stats.usage") }}</h3>
        <div class="stat-rows">
          <div class="stat-row"><span class="stat-num">{{ 39 }}</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.totalRun") }}</span></div>
          <div class="stat-row"><span class="stat-num">{{ 39 }}</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.recent7d") }}</span></div>
        </div>
      </article>
      <article class="stat-block">
        <h3>{{ $t("views.admin.dashboard.stats.ratio") }}</h3>
        <div class="stat-rows">
          <div class="stat-row"><span class="stat-num">26.1%</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.employRate") }}</span></div>
          <div class="stat-row"><span class="stat-num">13%</span><span class="stat-label">{{ $t("views.admin.dashboard.stats.studyRate") }}</span></div>
        </div>
      </article>
    </div>

    <!-- 图表区：折线 + 环形 -->
    <div class="chart-row">
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.admin.dashboard.trend.title") }}</h2>
        </div>
        <p class="chart-tip">{{ $t("views.admin.dashboard.trend.tip") }}</p>
        <ChartCard :option="trendOption" height="280px" />
      </article>
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.admin.dashboard.pie.title") }}</h2>
          <el-tag size="small" effect="light">{{ $t("views.admin.dashboard.pie.pending", { n: 4 }) }}</el-tag>
        </div>
        <p class="chart-tip">{{ $t("views.admin.dashboard.pie.tip") }}</p>
        <ChartCard :option="pieOption" height="280px" />
      </article>
    </div>

    <!-- 排行榜区：院校 Top10 + 岗位 Top10 -->
    <div class="chart-row">
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.admin.dashboard.schoolRank.title") }}</h2>
          <el-tag size="small" effect="light">{{ $t("views.admin.dashboard.schoolRank.total", { n: 49 }) }}</el-tag>
        </div>
        <p class="chart-tip">{{ $t("views.admin.dashboard.schoolRank.tip") }}</p>
        <ChartCard :option="schoolRankOption" height="300px" />
      </article>
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>{{ $t("views.admin.dashboard.jobRank.title") }}</h2>
          <el-tag size="small" effect="light">{{ $t("views.admin.dashboard.jobRank.total", { n: 98 }) }}</el-tag>
        </div>
        <p class="chart-tip">{{ $t("views.admin.dashboard.jobRank.tip") }}</p>
        <ChartCard :option="jobRankOption" height="300px" />
      </article>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import * as echarts from "echarts";
import { Refresh } from "@element-plus/icons-vue";
import ChartCard from "@/components/ChartCard.vue";

const refresh = () => window.location.reload();

/** 升学与就业月度趋势 · 双折线 */
const trendOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  legend: { top: 0, right: 0, data: ["就业登记", "升学登记"] },
  grid: { left: 40, right: 16, top: 36, bottom: 28 },
  xAxis: { type: "category", boundaryGap: false, data: ["26-06", "26-07", "26-08", "26-09", "26-10"] },
  yAxis: { type: "value", max: 3 },
  series: [
    { name: "就业登记", type: "line", smooth: true, symbolSize: 6, data: [0, 1, 1, 2, 6] },
    { name: "升学登记", type: "line", smooth: true, symbolSize: 6, data: [0, 0, 1, 1, 3] }
  ]
}));

/** 全校去向分布 · 环形图 */
const pieOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "item", formatter: "{b}: {c}条 ({d}%)" },
  legend: { bottom: 0, data: ["就业", "升学", "待业"] },
  series: [{
    type: "pie",
    radius: ["50%", "72%"],
    center: ["50%", "44%"],
    avoidLabelOverlap: false,
    label: { show: true, formatter: "{b}\n{c}条·{d}%" },
    data: [
      { value: 6, name: "就业" },
      { value: 3, name: "升学" },
      { value: 1, name: "待业" }
    ]
  }]
}));

/** 热门目标院校 Top10 · 水平条形 */
const schoolRankOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis", axisPointer: { type: "shadow" }, formatter: "{b}: {c}人" },
  grid: { left: 110, right: 32, top: 10, bottom: 24 },
  xAxis: { type: "value", max: 15 },
  yAxis: { type: "category", data: ["杭州电子科技大学", "苏州大学", "浙江工业大学", "南京理工大学", "东华大学", "上海大学", "江南大学", "河海大学", "南京邮电大学", "中国计量大学"] },
  series: [{
    type: "bar",
    data: [12, 11, 9, 8, 7, 6, 5, 4, 3, 2],
    barWidth: 12,
    itemStyle: { borderRadius: [0, 4, 4, 0] },
    label: { show: true, position: "right", formatter: "{c}人" }
  }]
}));

/** 热门岗位类目 Top10 · 水平条形 */
const jobRankOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis", axisPointer: { type: "shadow" }, formatter: "{b}: {c}次" },
  grid: { left: 100, right: 32, top: 10, bottom: 24 },
  xAxis: { type: "value", max: 70 },
  yAxis: { type: "category", data: ["技术类", "金融类", "产品与运营类", "职能支持类", "设计类", "市场类", "教育类", "制造类", "医疗类", "其他"] },
  series: [{
    type: "bar",
    data: [63, 15, 9, 4, 3, 2, 1, 1, 0, 0],
    barWidth: 12,
    itemStyle: { borderRadius: [0, 4, 4, 0] },
    label: { show: true, position: "right", formatter: "{c}次" }
  }]
}));
</script>

<style lang="scss" scoped>
.dashboard { color: var(--el-text-color-primary); }

.board-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 16px;
}
.board-head h1 { margin: 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }
.board-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
.update-time { font-size: 12px; color: var(--el-text-color-secondary); }

/* 概览统计 4 区 */
.stats-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 12px;
  margin-bottom: 16px;
}
.stat-block {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 14px;
}
.stat-block h3 { margin: 0 0 10px; font-size: 13px; font-weight: 600; color: var(--el-text-color-secondary); }
.stat-rows { display: flex; flex-wrap: wrap; gap: 16px; }
.stat-row { display: flex; flex-direction: column; }
.stat-num { font-size: 22px; font-weight: 700; color: var(--el-color-primary); }
.stat-label { margin-top: 2px; font-size: 12px; color: var(--el-text-color-secondary); }

/* 图表行 */
.chart-row {
  display: grid;
  grid-template-columns: 3fr 2fr;
  gap: 16px;
  margin-bottom: 16px;
}
.chart-row:last-child { grid-template-columns: 1fr 1fr; margin-bottom: 0; }
.chart-card-wrap {
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.chart-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.chart-head h2 { margin: 0; font-size: 16px; font-weight: 600; letter-spacing: -0.01em; }
.chart-tip { margin: 4px 0 12px; font-size: 12px; color: var(--el-text-color-secondary); }

/* 响应式 */
@media (max-width: 960px) {
  .stats-grid { grid-template-columns: repeat(2, 1fr); }
  .chart-row { grid-template-columns: 1fr; }
}
</style>