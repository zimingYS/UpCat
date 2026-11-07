<template>
  <div class="board-page">
    <!-- 欢迎横幅 -->
    <div class="board-welcome">
      <h2>{{ $t("views.portal.board.hello", { name: userStore.loginName || $t("views.portal.board.student") }) }}</h2>
      <p>{{ $t("views.portal.board.semester", { s: "2026-2027 秋", w: "第 8 周" }) }}</p>
    </div>

    <!-- 指标卡 -->
    <div class="stat-grid">
      <div class="stat-card" v-for="s in stats" :key="s.key">
        <el-icon :size="22" class="stat-icon"><component :is="s.icon" /></el-icon>
        <div class="stat-body">
          <span class="stat-num">{{ s.value }}</span>
          <span class="stat-label">{{ s.label }}</span>
        </div>
      </div>
    </div>

    <!-- 图表区 -->
    <div class="chart-grid">
      <article class="chart-box">
        <header><h3>{{ $t("views.portal.board.scoreTrend") }}</h3><span class="chart-tip">{{ $t("views.portal.board.scoreTip") }}</span></header>
        <ChartCard :option="scoreOption" height="220px" />
      </article>
      <article class="chart-box">
        <header><h3>{{ $t("views.portal.board.applyDist") }}</h3><span class="chart-tip">{{ $t("views.portal.board.applyTip") }}</span></header>
        <ChartCard :option="applyOption" height="220px" />
      </article>
      <article class="chart-box">
        <header><h3>{{ $t("views.portal.board.assessRadar") }}</h3><span class="chart-tip">{{ $t("views.portal.board.radarTip") }}</span></header>
        <ChartCard :option="radarOption" height="220px" />
      </article>
    </div>

    <!-- 待办 + 目标 -->
    <div class="todo-goal">
      <article class="todo-box">
        <header><h3>{{ $t("views.portal.board.todo") }}</h3></header>
        <div class="todo-list">
          <label v-for="td in todos" :key="td.id" class="todo-item">
            <el-checkbox v-model="td.done" />
            <span :class="{ done: td.done }">{{ td.text }}</span>
          </label>
        </div>
      </article>
      <article class="goal-box">
        <header><h3>{{ $t("views.portal.board.goal") }}</h3></header>
        <div class="goal-list">
          <div v-for="g in goals" :key="g.name" class="goal-item">
            <div class="goal-head"><span>{{ g.name }}</span><span class="goal-pct">{{ g.pct }}%</span></div>
            <el-progress :percentage="g.pct" :stroke-width="6" :show-text="false" />
          </div>
        </div>
      </article>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import * as echarts from "echarts";
import { Aim, Calendar, Promotion, Trophy } from "@element-plus/icons-vue";
import ChartCard from "@/components/ChartCard.vue";
import useUserStore from "@/stores/modules/user.ts";

const { t } = useI18n();
const userStore = useUserStore();

const stats = computed(() => [
  { key: "goal", icon: Aim, value: "211 计算机", label: t("views.portal.board.sGoal") },
  { key: "days", icon: Calendar, value: 23, label: t("views.portal.board.sDays") },
  { key: "apply", icon: Promotion, value: 12, label: t("views.portal.board.sApply") },
  { key: "offer", icon: Trophy, value: 2, label: t("views.portal.board.sOffer") }
]);

const todos = ref([
  { id: 1, done: true, text: "完善「Java后端投递版」简历项目经历" },
  { id: 2, done: false, text: "投递字节跳动 Java后端校招岗位" },
  { id: 3, done: false, text: "准备网易测试开发一面（算法 + 项目）" },
  { id: 4, done: false, text: "复习 MySQL 索引与事务隔离级别" }
]);

const goals = ref([
  { name: "算法刷题（目标 150 题）", pct: 64 },
  { name: "项目沉淀（目标 3 个）", pct: 80 },
  { name: "模拟面试（目标 8 次）", pct: 50 }
]);

const scoreOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  grid: { left: 40, right: 16, top: 16, bottom: 28 },
  xAxis: { type: "category", boundaryGap: false, data: ["3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月"] },
  yAxis: { type: "value", min: 60, max: 100 },
  series: [{
    type: "line", smooth: true, symbolSize: 6, lineStyle: { width: 3 }, areaStyle: { opacity: 0.15 },
    data: [72, 75, 78, 80, 83, 85, 88, 91]
  }]
}));

const applyOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  grid: { left: 40, right: 16, top: 16, bottom: 28 },
  xAxis: { type: "category", data: ["已投递", "已查看", "笔试中", "面试中", "已 Offer", "已拒绝"] },
  yAxis: { type: "value" },
  series: [{ type: "bar", barWidth: 24, itemStyle: { borderRadius: [4, 4, 0, 0] }, data: [12, 8, 4, 3, 2, 1] }]
}));

const radarOption = computed<echarts.EChartsOption>(() => ({
  tooltip: {},
  radar: {
    indicator: [
      { name: "算法", max: 100 },
      { name: "工程", max: 100 },
      { name: "沟通", max: 100 },
      { name: "表达", max: 100 },
      { name: "学习力", max: 100 },
      { name: "抗压", max: 100 }
    ],
    radius: 70
  },
  series: [{ type: "radar", areaStyle: { opacity: 0.2 }, data: [{ value: [82, 75, 68, 70, 88, 72] }] }]
}));
</script>

<style lang="scss" scoped>
.board-page { display: flex; flex-direction: column; gap: 14px; }

.board-welcome {
  border-radius: 14px; padding: 22px 26px; color: #fff;
  background: linear-gradient(135deg, rgba(var(--el-color-primary-rgb), 0.92), rgba(var(--el-color-primary-rgb), 0.72)),
    radial-gradient(400px circle at 90% 10%, rgba(255, 255, 255, 0.25), transparent 70%);
  h2 { font-size: 22px; font-weight: 700; margin: 0; }
  p { font-size: 13px; opacity: 0.9; margin: 6px 0 0; }
}

.stat-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 14px; }
.stat-card {
  display: flex; align-items: center; gap: 12px; padding: 16px;
  background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px;
  .stat-icon { color: var(--el-color-primary); }
  .stat-body { display: flex; flex-direction: column; }
  .stat-num { font-size: 20px; font-weight: 700; color: var(--el-text-color-primary); }
  .stat-label { font-size: 12px; color: var(--el-text-color-secondary); margin-top: 2px; }
}

.chart-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; }
.chart-box {
  padding: 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px;
  header { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 8px; h3 { margin: 0; font-size: 15px; font-weight: 600; } .chart-tip { font-size: 12px; color: var(--el-text-color-secondary); } }
}

.todo-goal { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
.todo-box, .goal-box {
  padding: 14px 18px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px;
  header h3 { margin: 0 0 10px; font-size: 15px; font-weight: 600; }
}
.todo-list { display: flex; flex-direction: column; gap: 8px; }
.todo-item { display: flex; align-items: center; gap: 8px; font-size: 14px; cursor: pointer; .done { text-decoration: line-through; color: var(--el-text-color-secondary); } }
.goal-list { display: flex; flex-direction: column; gap: 14px; }
.goal-item { .goal-head { display: flex; justify-content: space-between; font-size: 13px; margin-bottom: 4px; .goal-pct { color: var(--el-color-primary); font-weight: 600; } } }

@media (max-width: 1100px) { .chart-grid { grid-template-columns: 1fr; } .stat-grid { grid-template-columns: repeat(2, 1fr); } .todo-goal { grid-template-columns: 1fr; } }
</style>