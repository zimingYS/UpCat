<template>
  <div class="admin-shell is-flow" v-loading="loading">
    <AdminHero :title="$t('views.teacher.board.title')" :subtitle="$t('views.teacher.board.subtitle')">
      <template #stats>
        <AdminStat v-for="s in stats" :key="s.key" :value="s.value" :label="$t(s.label)" />
      </template>
    </AdminHero>

    <!-- 待办：学生端承诺「等老师确认」，这里必须接得住 -->
    <article v-if="pendingReview || resumePending || reschedulePending" class="todo-strip">
      <el-icon class="todo-icon"><Bell /></el-icon>
      <span class="todo-lead">等你处理</span>
      <button v-if="pendingReview" type="button" class="todo-chip" @click="router.push('/teacher/students')">
        去向登记待确认 <b>{{ pendingReview }}</b> 条
        <el-icon><ArrowRight /></el-icon>
      </button>
      <button v-if="resumePending" type="button" class="todo-chip" @click="router.push('/teacher/resumes')">
        简历待审核 <b>{{ resumePending }}</b> 篇
        <el-icon><ArrowRight /></el-icon>
      </button>
      <button
        v-if="reschedulePending"
        type="button"
        class="todo-chip"
        @click="router.push('/teacher/applications')"
      >
        面试改期申请 <b>{{ reschedulePending }}</b> 条
        <el-icon><ArrowRight /></el-icon>
      </button>
    </article>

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
        <ChartCard v-if="summary.further_study > 0" :option="schoolLevelOption" height="240px" />
        <p v-else class="chart-empty">{{ $t("views.teacher.board.schoolLevel.empty") }}</p>
      </article>

      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>职位热度：浏览与投递</h2>
          <el-tag size="small" effect="light">我的在招 {{ jobStats.published }}</el-tag>
        </div>
        <p class="chart-tip">
          按浏览量取前 6 个职位；浏览高但投递为 0，说明 JD 或要求需要调整
        </p>
        <ChartCard v-if="myJobs.length" :option="jobTrafficOption" height="240px" />
        <p v-else class="chart-empty">还没有发布职位，去「招聘信息」新建一条试试</p>
      </article>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, reactive } from "vue";
import { useRouter } from "vue-router";
import { Bell, ArrowRight } from "@element-plus/icons-vue";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { getTeacherDestinationsApi, type DestinationTeacherItem } from "@/api/destination.ts";
import { jobApi, type FlowInterview, type FlowOffer, type Job, type JobStats } from "@/api/job.ts";
import { resumeApi } from "@/api/resume.ts";

const router = useRouter();
const loading = ref(false);
/** 待审核简历数（教师可见范围） */
const resumePending = ref(0);
const students = ref<DestinationTeacherItem[]>([]);
const summary = reactive({ further_study: 0, employment: 0, job_hunting: 0, pending: 0 });
/** 待确认去向数：summary.pending 来自 /teacher/destinations */
const pendingReview = computed(() => summary.pending);
const jobStats = reactive<JobStats>({ total: 0, published: 0, draft: 0, closed: 0, expired: 0, total_applications: 0, total_views: 0 });
const flowInterviews = ref<FlowInterview[]>([]);
const flowOffers = ref<FlowOffer[]>([]);
/** 本人发布的职位（含浏览 / 投递计数），用于职位热度图 */
const myJobs = ref<Job[]>([]);

/** 学生提交的面试改期申请（待老师协调） */
const reschedulePending = computed(
  () => flowInterviews.value.filter((i) => !!i.reschedule_note && (i.status === "scheduled" || i.status === "confirmed")).length
);

/** 进行中面试：已安排待进行（scheduled / confirmed） */
const ongoingInterviews = computed(() => flowInterviews.value.filter((i) => i.status === "scheduled" || i.status === "confirmed").length);
/** 已接受 Offer */
const acceptedOffers = computed(() => flowOffers.value.filter((o) => o.status === "accepted").length);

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
  { key: "interview", value: ongoingInterviews.value, label: "views.teacher.board.stats.interview" },
  { key: "offer", value: acceptedOffers.value, label: "views.teacher.board.stats.offer" }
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
    xAxis: { type: "value", minInterval: 1, max: Math.max(...entries.map(e => e[1]), 1) },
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
    xAxis: { type: "value", minInterval: 1, max: Math.max(...entries.map(e => e[1]), 1) },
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

/** 职位热度：浏览 / 投递 · 双系列横向条形（取浏览量前 6） */
const jobTrafficOption = computed<echarts.EChartsOption>(() => {
  const rows = myJobs.value
    .slice()
    .sort((a, b) => b.view_count - a.view_count)
    .slice(0, 6);
  const titles = rows.map((j) => (j.title.length > 10 ? `${j.title.slice(0, 10)}…` : j.title));
  return {
    tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
    legend: { bottom: 0, data: ["浏览", "投递"] },
    grid: { left: 4, right: 28, top: 6, bottom: 34, containLabel: true },
    xAxis: { type: "value", minInterval: 1 },
    yAxis: { type: "category", inverse: true, data: titles, axisLabel: { width: 96, overflow: "truncate" } },
    series: [
      {
        name: "浏览",
        type: "bar",
        barWidth: 9,
        barGap: "30%",
        itemStyle: { borderRadius: [0, 4, 4, 0], color: "#a8c7fa" },
        data: rows.map((j) => j.view_count)
      },
      {
        name: "投递",
        type: "bar",
        barWidth: 9,
        itemStyle: { borderRadius: [0, 4, 4, 0] },
        label: { show: true, position: "right", formatter: "{c}" },
        data: rows.map((j) => j.application_count)
      }
    ]
  };
});

onMounted(async () => {
  loading.value = true;
  try {
    const [destRes, jobRes, interviews, offers, jobs, resumeStats] = await Promise.all([
      getTeacherDestinationsApi().catch(() => null),
      jobApi.managedStats("teacher", true).catch(() => null),
      jobApi.flowInterviews(200).catch(() => null),
      jobApi.flowOffers(200).catch(() => null),
      jobApi.managedList("teacher", { mine: true, page: 1, page_size: 100 }).catch(() => null),
      resumeApi.stats("teacher").catch(() => null)
    ]);
    if (destRes) {
      students.value = destRes.items ?? [];
      Object.assign(summary, destRes.summary ?? {});
    }
    if (jobRes) Object.assign(jobStats, jobRes);
    if (interviews) flowInterviews.value = interviews;
    if (offers) flowOffers.value = offers;
    if (jobs) myJobs.value = jobs.items ?? [];
    if (resumeStats) resumePending.value = resumeStats.pending ?? 0;
  } finally {
    loading.value = false;
  }
});
</script>

<style lang="scss" scoped>
.board-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 12px; }
.chart-card-wrap {
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow:
    0 1px 2px rgba(16, 24, 40, 0.03),
    0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px);
}
.chart-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.chart-head h2 { margin: 0; font-size: 15px; font-weight: 600; letter-spacing: -0.01em; }
.chart-tags { display: inline-flex; gap: 6px; flex-wrap: wrap; justify-content: flex-end; }
.chart-tip { margin: 5px 0 12px; font-size: 11.5px; color: var(--el-text-color-secondary); }
.chart-empty { padding: 90px 0; text-align: center; font-size: 12.5px; color: var(--el-text-color-placeholder); }

/* 待办条 */
.todo-strip {
  display: flex; align-items: center; flex-wrap: wrap; gap: 10px;
  margin-bottom: 12px; padding: 11px 14px;
  border-radius: 16px;
  background: color-mix(in srgb, var(--el-color-warning) 9%, var(--el-bg-color));
  border: 1px solid color-mix(in srgb, var(--el-color-warning) 28%, transparent);
  .todo-icon { color: var(--el-color-warning); font-size: 16px; }
  .todo-lead { font-size: 12.5px; font-weight: 600; color: var(--el-text-color-primary); }
  .todo-chip {
    display: inline-flex; align-items: center; gap: 5px;
    padding: 5px 11px; border-radius: 999px; cursor: pointer;
    font-size: 12px; color: var(--el-text-color-regular);
    background: var(--el-bg-color);
    border: 1px solid color-mix(in srgb, var(--el-color-warning) 30%, transparent);
    transition: border-color 0.18s ease, color 0.18s ease;
    b { color: var(--el-color-warning); font-variant-numeric: tabular-nums; }
    .el-icon { color: var(--el-color-warning); }
    &:hover { border-color: var(--el-color-warning); color: var(--el-text-color-primary); }
    &.is-static { cursor: default; &:hover { border-color: color-mix(in srgb, var(--el-color-warning) 30%, transparent); color: var(--el-text-color-regular); } }
  }
}

@media (max-width: 1200px) {
  .board-grid { grid-template-columns: 1fr; }
}
</style>