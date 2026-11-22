<script setup lang="ts">
/**
 * AI 效果评估面板（管理端）：
 * 全站对话反馈聚合 —— 满意率、7/30 天反馈量、按天趋势、差评原因 Top。
 * 数据源 /admin/feedback/stats；无反馈时渲染结构化空态。
 */
import { computed, onMounted, ref } from "vue";
import type { EChartsOption } from "echarts";
import ChartCard from "@/components/ChartCard.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { feedbackApi, type FeedbackStats } from "@/api/admin/feedback.ts";

const loading = ref(false);
const stats = ref<FeedbackStats>({
  total: 0,
  likes: 0,
  dislikes: 0,
  satisfaction: 0,
  last_7d: 0,
  last_30d: 0,
  daily: [],
  top_remarks: [],
});

const satisfactionPct = computed(() =>
  stats.value.total > 0 ? `${Math.round(stats.value.satisfaction * 100)}%` : "—",
);

/** 近 30 天趋势：赞/踩双折线。 */
const trendOption = computed<EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  legend: { data: ["点赞", "点踩"], top: 0, right: 0 },
  grid: { left: 8, right: 8, top: 32, bottom: 0, containLabel: true },
  xAxis: {
    type: "category",
    data: stats.value.daily.map((d) => d.day.slice(5)),
    axisLabel: { fontSize: 10 },
  },
  yAxis: { type: "value", minInterval: 1 },
  series: [
    {
      name: "点赞",
      type: "line",
      smooth: true,
      showSymbol: false,
      data: stats.value.daily.map((d) => d.likes),
      itemStyle: { color: "#67C23A" },
    },
    {
      name: "点踩",
      type: "line",
      smooth: true,
      showSymbol: false,
      data: stats.value.daily.map((d) => d.dislikes),
      itemStyle: { color: "#F56C6C" },
    },
  ],
}));

async function load() {
  loading.value = true;
  try {
    stats.value = await feedbackApi.stats();
  } finally {
    loading.value = false;
  }
}

onMounted(load);
defineExpose({ reload: load });
</script>

<template>
  <div v-loading="loading" class="feedback-eval">
    <div class="eval-stats">
      <AdminStat :value="stats.total" label="反馈总数" />
      <AdminStat :value="satisfactionPct" label="满意率" tone="ok" />
      <AdminStat :value="stats.likes" label="点赞" tone="ok" />
      <AdminStat :value="stats.dislikes" label="点踩" tone="danger" />
      <AdminStat :value="stats.last_7d" label="近 7 天" tone="primary" />
      <AdminStat :value="stats.last_30d" label="近 30 天" tone="muted" />
    </div>

    <div class="eval-body">
      <div class="eval-trend">
        <div class="block-label">反馈趋势（近 30 天）</div>
        <ChartCard v-if="stats.total > 0" :option="trendOption" height="220px" />
        <div v-else class="eval-empty">暂无反馈数据，学生点赞/点踩后自动汇总</div>
      </div>

      <div class="eval-remarks">
        <div class="block-label">差评原因 Top（改进方向）</div>
        <template v-if="stats.top_remarks.length">
          <div v-for="r in stats.top_remarks" :key="r.remark" class="remark-row">
            <span class="remark-text" :title="r.remark">{{ r.remark }}</span>
            <span class="remark-count">{{ r.count }}</span>
          </div>
        </template>
        <div v-else class="eval-empty">暂无差评原因记录</div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.feedback-eval {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.eval-stats {
  display: flex;
  flex-wrap: wrap;
  gap: 24px;
}

.eval-body {
  display: grid;
  grid-template-columns: 2fr 1fr;
  gap: 20px;
}

@media (max-width: 900px) {
  .eval-body {
    grid-template-columns: 1fr;
  }
}

.block-label {
  font-size: 13px;
  font-weight: 600;
  margin-bottom: 10px;
}

.eval-empty {
  height: 120px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 13px;
}

.remark-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 8px 0;
  border-bottom: 1px solid var(--el-border-color-lighter);
}

.remark-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
}

.remark-count {
  flex-shrink: 0;
  font-weight: 600;
}
</style>
