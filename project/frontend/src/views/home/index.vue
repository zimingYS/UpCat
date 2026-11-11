<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('views.portal.board.title')" :subtitle="$t('views.portal.board.subtitle')">
      <template #actions>
        <span class="head-meta">{{ $t("views.portal.board.dataUpdated", { time: updatedAt }) }}</span>
      </template>
    </AdminHero>

    <!-- 指标条 -->
    <section class="metric-strip">
      <div class="metric">
        <b>{{ board.targets_total }}</b>
        <span class="m-label">{{ $t("views.portal.board.mTargets") }}</span>
        <small>{{ $t("views.portal.board.mTargetsSub", { p: board.targets_preparing, d: board.targets_done }) }}</small>
      </div>
      <div class="metric">
        <b>{{ board.checkin_days }}<i>{{ $t("views.portal.board.unitDay") }}</i></b>
        <span class="m-label">{{ $t("views.portal.board.mCheckin") }}</span>
        <small>{{ $t("views.portal.board.mCheckinSub") }}</small>
      </div>
      <div class="metric">
        <b>{{ board.applications_total }}</b>
        <span class="m-label">{{ $t("views.portal.board.mApply") }}</span>
        <small>{{ $t("views.portal.board.mApplySub") }}</small>
      </div>
      <div class="metric">
        <b>{{ board.interviews_total }}</b>
        <span class="m-label">{{ $t("views.portal.board.mInterview") }}</span>
        <small>{{ $t("views.portal.board.mInterviewSub") }}</small>
      </div>
      <div class="metric">
        <b>{{ board.offers_total }}</b>
        <span class="m-label">{{ $t("views.portal.board.mOffer") }}</span>
        <small>{{ $t("views.portal.board.mOfferSub", { n: board.offers_pending_count }) }}</small>
      </div>
      <div class="metric">
        <b class="code" :class="{ none: !board.holland }">{{ board.holland?.code ?? $t("views.portal.board.mCodeNone") }}</b>
        <span class="m-label">{{ $t("views.portal.board.mCode") }}</span>
        <button v-if="!board.holland" type="button" class="mini-link" @click="router.push('/assessment')">
          {{ $t("views.portal.board.goAssess") }}
        </button>
        <small v-else class="m-label">&nbsp;</small>
      </div>
    </section>

    <!-- 主体两列 -->
    <div class="board-grid">
      <!-- 左列 -->
      <div class="col-left">
        <!-- 模拟成绩走势 -->
        <article class="panel">
          <header class="p-head">
            <div>
              <h3>{{ $t("views.portal.board.scoreTrend") }}</h3>
              <p v-if="board.plan">{{ board.plan.title }} v{{ board.plan.version }}</p>
            </div>
            <div v-if="scoreStats" class="p-meta">
              <span>{{ $t("views.portal.board.latest", { n: scoreStats.latest }) }}</span>
              <span>{{ $t("views.portal.board.best", { n: scoreStats.best }) }}</span>
              <span>{{ $t("views.portal.board.records", { n: scoreStats.count }) }}</span>
            </div>
          </header>
          <ChartCard v-if="scoreStats" :option="scoreOption" height="240px" />
          <div v-else class="p-empty">
            <p>{{ $t("views.portal.board.emptyScore") }}</p>
            <button type="button" class="ghost-btn" @click="router.push('/plan')">
              {{ $t("views.portal.board.goPlan") }}
            </button>
          </div>
        </article>

        <!-- 投递进展分布 -->
        <article class="panel">
          <header class="p-head">
            <div>
              <h3>{{ $t("views.portal.board.applyDist") }}</h3>
              <p>{{ $t("views.portal.board.applyTip") }}</p>
            </div>
            <span v-if="board.applications_total > 0" class="converting">
              {{ $t("views.portal.board.converting", { a: converting, b: board.applications_total }) }}
            </span>
          </header>
          <ChartCard v-if="board.applications_total > 0" :option="applyOption" height="240px" />
          <div v-else class="p-empty">
            <p>{{ $t("views.portal.board.emptyApply") }}</p>
            <button type="button" class="ghost-btn" @click="router.push('/jobs')">
              {{ $t("views.portal.board.goJobs") }}
            </button>
          </div>
        </article>
      </div>

      <!-- 右列 -->
      <div class="col-right">
        <!-- 当前规划 -->
        <article class="panel">
          <header class="p-head">
            <h3>{{ $t("views.portal.board.currentPlan") }}</h3>
            <span v-if="board.plan?.phase_title" class="phase-tag">{{ board.plan.phase_title }}</span>
            <button
              v-if="board.plan"
              type="button"
              class="p-link"
              @click="router.push('/plan')"
            >
              {{ $t("views.portal.board.continuePlan") }}
            </button>
          </header>
          <template v-if="board.plan">
            <p class="plan-title">{{ board.plan.title }}</p>
            <div class="plan-progress">
              <el-progress
                :percentage="board.plan.progress"
                :stroke-width="8"
                :show-text="false"
              />
              <span class="pct">{{ board.plan.progress }}% <small>v{{ board.plan.version }}</small></span>
            </div>
          </template>
          <div v-else class="p-empty slim">
            <p>{{ $t("views.portal.board.noPlan") }}</p>
            <button type="button" class="ghost-btn" @click="router.push('/plan')">
              {{ $t("views.portal.board.createPlan") }}
            </button>
          </div>
        </article>

        <!-- 近期待办 -->
        <article class="panel">
          <header class="p-head">
            <h3>{{ $t("views.portal.board.todos") }}</h3>
            <span v-if="todoItems.length" class="count-tag">
              {{ $t("views.portal.board.todosBadge", { n: todoItems.length }) }}
            </span>
          </header>
          <ul v-if="todoItems.length" class="todo-list">
            <li v-for="item in todoItems" :key="item.key" class="todo-row">
              <span class="dot" :class="item.kind" aria-hidden="true" />
              <div class="todo-main">
                <p class="todo-title">{{ item.title }}</p>
                <p class="todo-desc">{{ item.desc }}</p>
              </div>
              <div class="todo-side">
                <time>{{ item.time }}</time>
                <button type="button" class="mini-link" @click="router.push('/interview')">
                  {{ $t("views.portal.board.handle") }}
                </button>
              </div>
            </li>
          </ul>
          <p v-else class="p-empty slim">{{ $t("views.portal.board.noTodos") }}</p>
        </article>

        <!-- 职业测评画像 -->
        <article class="panel">
          <header class="p-head">
            <h3>{{ $t("views.portal.board.radar") }}</h3>
            <button
              v-if="board.holland"
              type="button"
              class="p-link"
              @click="router.push('/assessment')"
            >
              {{ $t("views.portal.board.fullReport") }}
            </button>
          </header>
          <div v-if="board.holland" class="radar-wrap">
            <ChartCard :option="radarOption" height="200px" class="radar-chart" />
            <div class="radar-side">
              <b class="code big">{{ board.holland.code }}</b>
              <small>{{ $t("views.portal.board.doneAt", { date: formatDay(board.holland.created_at) }) }}</small>
              <button type="button" class="mini-link" @click="router.push('/assessment')">
                {{ $t("views.portal.board.retake") }}
              </button>
            </div>
          </div>
          <div v-else class="p-empty slim">
            <p>{{ $t("views.portal.board.emptyRadar") }}</p>
            <button type="button" class="ghost-btn" @click="router.push('/assessment')">
              {{ $t("views.portal.board.goAssess") }}
            </button>
          </div>
        </article>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import { getDashboardApi } from "@/api/home";
import type { OfferTodo, StudentBoard } from "@/api/home";
import { useRouter } from "vue-router";

const { t } = useI18n();
const router = useRouter();

const board = ref<StudentBoard>({
  targets_total: 0,
  targets_preparing: 0,
  targets_done: 0,
  checkin_days: 0,
  mock_scores: [],
  applications_total: 0,
  apps_by_status: [],
  interviews_total: 0,
  upcoming_interviews: [],
  offers_total: 0,
  offers_pending_count: 0,
  offers_pending: [],
  holland: null,
  plan: null
});
const updatedAt = ref("");

onMounted(async () => {
  updatedAt.value = new Date().toLocaleTimeString("zh-CN", { hour: "2-digit", minute: "2-digit" });
  getDashboardApi()
    .then((data) => {
      if (data.board) board.value = data.board;
    })
    .catch(() => {
      /* 看板保持空态，不阻塞页面 */
    });
});

/** 模考统计：最新 / 最高 / 记录次数 */
const scoreStats = computed(() => {
  const scores = board.value.mock_scores;
  if (!scores.length) return null;
  return {
    latest: scores.at(-1)?.score ?? 0,
    best: Math.max(...scores.map((point) => point.score)),
    count: scores.length
  };
});

const scoreOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  grid: { left: 44, right: 20, top: 18, bottom: 30 },
  xAxis: {
    type: "category",
    boundaryGap: false,
    data: board.value.mock_scores.map((point) => point.date.slice(5))
  },
  yAxis: { type: "value", scale: true },
  series: [{
    type: "line",
    symbolSize: 7,
    lineStyle: { width: 3 },
    areaStyle: { opacity: 0.12 },
    data: board.value.mock_scores.map((point) => point.score)
  }]
}));

/** 状态桶：submitted/screening/interview/offer(含 accepted)/closed(rejected+withdrawn) */
const applyBuckets = computed(() => {
  const map = new Map(board.value.apps_by_status);
  const get = (keys: string[]) => keys.reduce((sum, key) => sum + (map.get(key) ?? 0), 0);
  return [
    { key: "submitted", label: t("views.portal.board.statusSubmitted"), value: get(["submitted"]) },
    { key: "screening", label: t("views.portal.board.statusScreening"), value: get(["screening"]) },
    { key: "interview", label: t("views.portal.board.statusInterview"), value: get(["interview"]) },
    { key: "offer", label: t("views.portal.board.statusOffer"), value: get(["offer", "accepted"]) },
    { key: "closed", label: t("views.portal.board.statusClosed"), value: get(["rejected", "withdrawn"]) }
  ];
});

/** 转化中 = 未进入终态的投递数 */
const converting = computed(() => {
  const closed = applyBuckets.value.find((bucket) => bucket.key === "closed")?.value ?? 0;
  return board.value.applications_total - closed;
});

const applyOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
  grid: { left: 80, right: 44, top: 10, bottom: 10 },
  xAxis: { type: "value", splitLine: { show: false }, axisLabel: { show: false } },
  yAxis: {
    type: "category",
    inverse: true,
    data: applyBuckets.value.map((bucket) => bucket.label),
    axisLine: { show: false },
    axisTick: { show: false }
  },
  series: [{
    type: "bar",
    barWidth: 14,
    itemStyle: { borderRadius: [0, 7, 7, 0] },
    label: { show: true, position: "right", fontWeight: 600 },
    data: applyBuckets.value.map((bucket) => bucket.value)
  }]
}));

const radarOption = computed<echarts.EChartsOption>(() => {
  const scores = (board.value.holland?.scores ?? {}) as Record<string, unknown>;
  const pick = (...keys: string[]) => {
    for (const key of keys) {
      const value = scores[key];
      if (typeof value === "number") return value;
    }
    return 0;
  };
  const indicators = [
    { name: t("views.portal.board.radarR"), max: 100, key: "R" },
    { name: t("views.portal.board.radarI"), max: 100, key: "I" },
    { name: t("views.portal.board.radarA"), max: 100, key: "A" },
    { name: t("views.portal.board.radarS"), max: 100, key: "S" },
    { name: t("views.portal.board.radarE"), max: 100, key: "E" },
    { name: t("views.portal.board.radarC"), max: 100, key: "C" }
  ];
  return {
    tooltip: {},
    radar: { indicator: indicators, radius: 68 },
    series: [{
      type: "radar",
      areaStyle: { opacity: 0.2 },
      data: [{ value: indicators.map((item) => pick(item.key, item.key.toLowerCase())) }]
    }]
  };
});

interface TodoItemView {
  key: string;
  kind: "offer" | "interview";
  title: string;
  desc: string;
  time: string;
}

const formatMinute = (iso: string | null): string => {
  if (!iso) return "";
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return "";
  return `${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")} ${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}`;
};

const formatDay = (iso: string): string => iso.slice(0, 10);

const offerDesc = (item: OfferTodo): string =>
  [item.company, item.position, item.salary].filter(Boolean).join(" · ");

const todoItems = computed<TodoItemView[]>(() => {
  const offers: TodoItemView[] = board.value.offers_pending.map((item) => ({
    key: `offer-${item.id}`,
    kind: "offer",
    title: t("views.portal.board.todoOffer"),
    desc: offerDesc(item),
    time: formatMinute(item.expires_at)
  }));
  const interviews: TodoItemView[] = board.value.upcoming_interviews.map((item) => ({
    key: `itv-${item.id}`,
    kind: "interview",
    title: t("views.portal.board.todoInterview"),
    desc: `${item.company ?? item.job_title ?? ""} · 第 ${item.round} 轮 · ${item.mode === "onsite" ? t("views.portal.board.modeOnsite") : t("views.portal.board.modeOnline")}`.replace(/^ · /, ""),
    time: formatMinute(item.scheduled_at)
  }));
  return [...offers, ...interviews].slice(0, 5);
});
</script>

<style lang="scss" scoped>
.head-meta { font-size: 12px; color: var(--el-text-color-secondary); .realtime { color: var(--el-color-primary); font-weight: 600; } }

/* 指标条：单卡 6 格 */
.metric-strip {
  display: grid; grid-template-columns: repeat(6, 1fr);
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  padding: 16px 6px;
  .metric {
    display: flex; flex-direction: column; gap: 3px; padding: 2px 18px;
    & + .metric { border-left: 1px solid var(--el-border-color-lighter); }
    b { font-size: 24px; font-weight: 700; line-height: 1.2;
        i { font-style: normal; font-size: 13px; font-weight: 600; margin-left: 2px; } }
    .m-label { font-size: 13px; color: var(--el-text-color-regular); }
    small { font-size: 12px; color: var(--el-text-color-secondary); }
  }
  .code { color: var(--el-color-primary); letter-spacing: 1px; }
  .code.none { font-size: 16px; color: var(--el-text-color-secondary); }
}

.board-grid { display: grid; grid-template-columns: 1.55fr minmax(0, 1fr); gap: 12px; flex: 1; min-height: 0; }
.col-left, .col-right { display: flex; flex-direction: column; gap: 12px; min-height: 0; }
.board-grid .panel { flex: 1 1 auto; }

.panel {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}

.p-head {
  display: flex; align-items: center; gap: 10px; margin-bottom: 12px;
  h3 { margin: 0; font-size: 15px; font-weight: 600; }
  p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); }
  .p-meta { margin-left: auto; display: flex; gap: 12px; font-size: 12px; color: var(--el-text-color-secondary); }
  .p-link { margin-left: auto; }
  .p-link + .p-meta { margin-left: 12px; }
}

.phase-tag {
  padding: 2px 10px; border-radius: 999px; font-size: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  color: var(--el-color-primary);
}
.count-tag {
  margin-left: auto; padding: 2px 10px; border-radius: 999px; font-size: 12px;
  background: color-mix(in srgb, var(--el-color-warning) 12%, transparent);
  color: var(--el-color-warning);
}
.converting { margin-left: auto; font-size: 12px; color: var(--el-text-color-secondary); b { color: var(--el-color-primary); } }

.plan-title { margin: 0 0 10px; font-size: 13px; color: var(--el-text-color-regular); }
.plan-progress { display: flex; align-items: center; gap: 10px;
  :deep(.el-progress) { flex: 1; }
  .pct { font-size: 14px; font-weight: 700; color: var(--el-color-primary); small { font-weight: 400; color: var(--el-text-color-secondary); } }
}

.todo-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; }
.todo-row {
  display: flex; align-items: flex-start; gap: 10px; padding: 10px 0;
  & + .todo-row { border-top: 1px solid var(--el-border-color-lighter); }
  .dot { width: 8px; height: 8px; border-radius: 50%; margin-top: 6px; flex: none;
         &.offer { background: var(--el-color-warning); } &.interview { background: var(--el-color-primary); } }
  .todo-main { flex: 1; min-width: 0;
    .todo-title { margin: 0; font-size: 13px; font-weight: 600; }
    .todo-desc { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary);
                 overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } }
  .todo-side { display: flex; flex-direction: column; align-items: flex-end; gap: 4px; flex: none;
    time { font-size: 12px; color: var(--el-text-color-secondary); } }
}

.radar-wrap { display: flex; align-items: center; gap: 8px; .radar-chart { flex: 1; } }
.radar-side { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 0 10px; }
.code.big { font-size: 26px; color: var(--el-color-primary); letter-spacing: 2px; }
.radar-side small { font-size: 12px; color: var(--el-text-color-secondary); }

.mini-link, .p-link {
  border: 0; background: none; padding: 0; font: inherit; font-size: 12.5px;
  color: var(--el-color-primary); cursor: pointer;
  &:hover { text-decoration: underline; }
}

.p-empty {
  display: flex; flex-direction: column; align-items: center; gap: 10px;
  padding: 28px 0 20px; text-align: center;
  p { margin: 0; font-size: 13px; color: var(--el-text-color-secondary); }
  &.slim { padding: 12px 0 6px; text-align: left; flex-direction: row; justify-content: space-between; align-items: center; }
}
.ghost-btn {
  padding: 6px 16px; border-radius: 999px; font: inherit; font-size: 12.5px; cursor: pointer;
  border: 1px solid color-mix(in srgb, var(--el-color-primary) 40%, transparent);
  color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 14%, transparent); }
}

@media (max-width: 1100px) {
  .board-grid { grid-template-columns: 1fr; }
  .metric-strip { grid-template-columns: repeat(3, 1fr); row-gap: 14px;
    .metric:nth-child(4) { border-left: 0; } }
}
</style>
