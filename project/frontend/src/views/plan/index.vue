<template>
  <div class="plan-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.plan.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.plan.subtitle") }}</p>
      </div>
      <el-button type="primary" size="small" @click="handleAddTarget"><el-icon><Plus /></el-icon>{{ $t("views.portal.plan.addTarget") }}</el-button>
    </header>

    <!-- 目标卡片（冲/稳/保） -->
    <div class="target-grid">
      <article v-for="tg in targets" :key="tg.id" class="target-card" :class="tg.level">
        <div class="target-head">
          <span class="target-badge" :class="tg.level">{{ $t(`views.portal.plan.${tg.level}`) }}</span>
          <span class="target-school">{{ tg.school }}</span>
        </div>
        <p class="target-major">{{ tg.major }}</p>
        <div class="target-info">
          <span>{{ $t("views.portal.plan.cutoff", { n: tg.line }) }}</span>
          <span>{{ $t("views.portal.plan.gap", { n: tg.gap }) }}</span>
        </div>
        <div class="target-actions">
          <el-button size="small" type="primary" @click="generatePlan(tg)">{{ $t("views.portal.plan.generate") }}</el-button>
          <el-button size="small" @click="editTarget(tg)">{{ $t("views.portal.plan.edit") }}</el-button>
        </div>
      </article>
    </div>

    <div class="plan-layout">
      <!-- 左侧：AI 方案 + 时间轴 -->
      <section class="plan-main">
        <article class="plan-section">
          <header><h3>{{ $t("views.portal.plan.aiScheme") }}</h3><span class="plan-tip">{{ $t("views.portal.plan.aiTip") }}</span></header>
          <div class="timeline">
            <div v-for="(tl, idx) in timeline" :key="idx" class="tl-item">
              <div class="tl-dot" :class="{ done: tl.done }"></div>
              <div class="tl-body">
                <span class="tl-phase">{{ tl.phase }}</span>
                <span class="tl-time">{{ tl.time }}</span>
                <p class="tl-desc">{{ tl.desc }}</p>
                <div class="tl-tags">
                  <el-tag v-for="s in tl.subjects" :key="s" size="small" type="info" effect="plain">{{ s }}</el-tag>
                </div>
              </div>
            </div>
          </div>
        </article>
      </section>

      <!-- 右侧：备考打卡 + 成绩趋势 -->
      <aside class="plan-side">
        <article class="plan-section">
          <header><h3>{{ $t("views.portal.plan.checkin") }}</h3><span class="plan-tip">{{ $t("views.portal.plan.checkinTip", { n: checkinDays }) }}</span></header>
          <div class="checkin-grid">
            <div v-for="d in 21" :key="d" class="checkin-cell" :class="{ done: d <= checkinDays }">{{ d }}</div>
          </div>
        </article>
        <article class="plan-section">
          <header><h3>{{ $t("views.portal.plan.scoreTrend") }}</h3></header>
          <ChartCard :option="scoreOption" height="180px" />
        </article>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Plus } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";

const { t } = useI18n();

interface Target { id: string; level: "reach" | "stable" | "safe"; school: string; major: string; line: number; gap: number; }

const targets = ref<Target[]>([
  { id: "t1", level: "reach", school: "清华大学", major: "计算机科学与技术", line: 349, gap: 8 },
  { id: "t2", level: "stable", school: "北京邮电大学", major: "计算机科学与技术", line: 337, gap: -4 },
  { id: "t3", level: "safe", school: "西安电子科技大学", major: "信息与通信工程", line: 337, gap: -4 }
]);

const timeline = ref([
  { phase: t("views.portal.plan.phase1"), time: "9-10月", desc: t("views.portal.plan.phase1Desc"), subjects: ["数学", "英语"], done: false },
  { phase: t("views.portal.plan.phase2"), time: "10-11月", desc: t("views.portal.plan.phase2Desc"), subjects: ["数学", "英语", "政治"], done: true },
  { phase: t("views.portal.plan.phase3"), time: "11-12月", desc: t("views.portal.plan.phase3Desc"), subjects: ["数学", "英语", "政治", "专业课"], done: false },
  { phase: t("views.portal.plan.phase4"), time: "12月", desc: t("views.portal.plan.phase4Desc"), subjects: ["全真模拟", "查漏补缺"], done: false }
]);

const checkinDays = ref(23);

const scoreOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  grid: { left: 40, right: 16, top: 16, bottom: 28 },
  xAxis: { type: "category", boundaryGap: false, data: ["3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月"] },
  yAxis: { type: "value", min: 60, max: 100 },
  series: [{ type: "line", smooth: true, symbolSize: 6, areaStyle: { opacity: 0.15 }, data: [72, 75, 78, 80, 83, 85, 88, 91] }]
}));

const handleAddTarget = () => ElMessage.info(t("views.portal.plan.addTargetTip"));
const generatePlan = (tg: Target) => ElMessage.success(t("views.portal.plan.generateMsg", { s: tg.school }));
const editTarget = (tg: Target) => ElMessage.info(t("views.portal.plan.editMsg", { s: tg.school }));
</script>

<style lang="scss" scoped>
.plan-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }

.target-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; }
.target-card {
  padding: 16px; border: 1px solid var(--el-border-color-light); border-radius: 14px; background: var(--el-bg-color);
  .target-head { display: flex; align-items: center; gap: 8px; .target-school { font-size: 16px; font-weight: 600; color: var(--el-text-color-primary); } }
  .target-badge { padding: 2px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; &.reach { background: color-mix(in srgb, #f56c6c 16%, transparent); color: #f56c6c; } &.stable { background: color-mix(in srgb, #e6a23c 16%, transparent); color: #e6a23c; } &.safe { background: color-mix(in srgb, #67c23a 16%, transparent); color: #67c23a; } }
  .target-major { margin: 8px 0; font-size: 14px; color: var(--el-text-color-regular); }
  .target-info { display: flex; gap: 16px; font-size: 13px; color: var(--el-text-color-secondary); margin-bottom: 12px; }
  .target-actions { display: flex; gap: 8px; }
}

.plan-layout { display: grid; grid-template-columns: 1fr 340px; gap: 14px; align-items: start; }
.plan-section {
  padding: 14px 18px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px;
  margin-bottom: 14px;
  header { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 12px; h3 { margin: 0; font-size: 15px; font-weight: 600; } .plan-tip { font-size: 12px; color: var(--el-text-color-secondary); } }
}

.timeline { position: relative; padding-left: 20px; }
.tl-item { position: relative; padding-bottom: 18px; &::before { content: ""; position: absolute; left: -14px; top: 8px; bottom: 0; width: 2px; background: var(--el-border-color-lighter); } &:last-child::before { display: none; } }
.tl-dot { position: absolute; left: -20px; top: 4px; width: 12px; height: 12px; border-radius: 50%; background: var(--el-fill-color); border: 2px solid var(--el-border-color); &.done { background: var(--el-color-primary); border-color: var(--el-color-primary); } }
.tl-body { .tl-phase { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } .tl-time { font-size: 12px; color: var(--el-text-color-secondary); margin-left: 8px; } .tl-desc { margin: 4px 0 6px; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); } .tl-tags { display: flex; flex-wrap: wrap; gap: 4px; } }

.checkin-grid { display: grid; grid-template-columns: repeat(7, 1fr); gap: 4px; }
.checkin-cell { aspect-ratio: 1; display: flex; align-items: center; justify-content: center; border-radius: 6px; font-size: 12px; background: var(--el-fill-color-light); color: var(--el-text-color-secondary); &.done { background: var(--el-color-primary); color: #fff; } }

@media (max-width: 900px) { .target-grid { grid-template-columns: 1fr; } .plan-layout { grid-template-columns: 1fr; } }
</style>