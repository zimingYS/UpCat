<template>
  <div class="admin-shell is-flow" v-loading="loading">
    <AdminHero
      title="平台总览"
      subtitle="账号、职位、投递、知识库与 AI 调用的实时数据，每分钟自动刷新"
    >
      <template #actions>
        <span class="update-time">{{ updatedAt ? `更新于 ${updatedAt}` : "尚未加载" }}</span>
        <el-button :icon="Refresh" :loading="loading" @click="fetchOverview()">刷新</el-button>
      </template>
    </AdminHero>

    <!-- 概览统计 4 区 -->
    <div class="stats-grid">
      <article class="stat-block">
        <h3>账号规模</h3>
        <div class="stat-rows">
          <div class="stat-row">
            <span class="stat-num">{{ data.users.total }}</span><span class="stat-label">总账号</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.users.students }}</span><span class="stat-label">学生</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.users.teachers }}</span><span class="stat-label">教师</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.users.admins }}</span><span class="stat-label">管理员</span>
          </div>
        </div>
        <p class="stat-foot">启用中 {{ data.users.active }} / 停用 {{ data.users.total - data.users.active }}</p>
      </article>

      <article class="stat-block">
        <h3>职位规模</h3>
        <div class="stat-rows">
          <div class="stat-row">
            <span class="stat-num">{{ data.jobs.total }}</span><span class="stat-label">全部职位</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.jobs.published }}</span><span class="stat-label">在招</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.jobs.draft }}</span><span class="stat-label">草稿</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.jobs.closed }}</span><span class="stat-label">已下架</span>
          </div>
        </div>
        <p class="stat-foot">在招占比 {{ publishedRatio }}</p>
      </article>

      <article class="stat-block">
        <h3>知识库</h3>
        <div class="stat-rows">
          <div class="stat-row">
            <span class="stat-num">{{ data.knowledge.documents }}</span><span class="stat-label">文档</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.knowledge.chunks }}</span><span class="stat-label">有效片段</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.knowledge.pending_review }}</span><span class="stat-label">待审</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.knowledge.embedded_chunks }}</span><span class="stat-label">已向量化</span>
          </div>
        </div>
        <p class="stat-foot">
          {{ data.knowledge.embedded_chunks > 0 ? "向量检索可用" : "未配置 AI_*，检索走关键词兜底" }}
        </p>
      </article>

      <article class="stat-block">
        <h3>投递漏斗</h3>
        <div class="stat-rows">
          <div class="stat-row">
            <span class="stat-num">{{ data.applications.total }}</span><span class="stat-label">总投递</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.applications.submitted }}</span><span class="stat-label">待初筛</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.applications.interview }}</span><span class="stat-label">面试中</span>
          </div>
          <div class="stat-row">
            <span class="stat-num">{{ data.applications.offer }}</span><span class="stat-label">Offer 待答复</span>
          </div>
        </div>
        <p class="stat-foot">
          <template v-if="data.applications.total === 0">投递功能尚未开放，暂无数据</template>
          <template v-else>
            初筛 {{ data.applications.screening }} · 已接受 {{ data.applications.accepted }} · 已结束
            {{ data.applications.rejected }}｜各项合计等于总投递
          </template>
        </p>
      </article>
    </div>

    <!-- 去向构成 + 类目 Top -->
    <div class="chart-row">
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>学生去向构成</h2>
          <el-tag size="small" effect="light">已填报 {{ data.outcomes.total }} / {{ data.users.students }}</el-tag>
        </div>
        <p class="chart-tip">
          按 career_outcomes 的 kind 归集；未填报 {{ unfilled }} 人{{ data.outcomes.pending_review > 0 ? `，待教师确认 ${data.outcomes.pending_review} 条` : "" }}
        </p>
        <ChartCard :option="outcomeOption" height="280px" />
      </article>
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>职位类目分布 Top 10</h2>
          <el-tag size="small" effect="light">按职位数</el-tag>
        </div>
        <p class="chart-tip">来自 tags(kind=job_category) 与 job_tags 的实时关联</p>
        <ChartCard v-if="data.job_categories.length" :option="categoryOption" height="280px" />
        <el-empty v-else description="暂无职位分类数据" :image-size="72" />
      </article>
    </div>

    <!-- 最近入库文档（整行，两列排布） -->
    <div class="chart-row is-docs">
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>最近入库文档</h2>
          <el-button link type="primary" size="small" @click="goKnowledge">知识库管理</el-button>
        </div>
        <p class="chart-tip">按上传时间倒序，取最近 5 篇</p>
        <div v-if="data.recent_documents.length" class="doc-list">
          <div v-for="doc in data.recent_documents" :key="doc.id" class="doc-row">
            <div class="doc-main">
              <p class="doc-title">{{ doc.title }}</p>
              <p class="doc-time">{{ formatTime(doc.created_at) }}</p>
            </div>
            <el-tag size="small" :type="statusTagType(doc.publish_status)" effect="light">
              {{ statusText(doc.publish_status) }}
            </el-tag>
          </div>
        </div>
        <el-empty v-else description="知识库还没有文档" :image-size="72" />
      </article>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from "vue";
import { useRouter } from "vue-router";
import * as echarts from "echarts";
import { Refresh } from "@element-plus/icons-vue";
import ChartCard from "@/components/ChartCard.vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import { adminOverviewApi, type AdminOverview } from "@/api/admin/dashboard.ts";

const router = useRouter();
const loading = ref(false);
const updatedAt = ref("");

/** 结构化空态：后端缺字段时也不会渲染出 undefined */
const data = reactive<AdminOverview>({
  users: { total: 0, students: 0, teachers: 0, admins: 0, active: 0 },
  jobs: { total: 0, published: 0, draft: 0, closed: 0 },
  knowledge: { documents: 0, chunks: 0, pending_review: 0, embedded_chunks: 0 },
  applications: { total: 0, submitted: 0, screening: 0, interview: 0, offer: 0, accepted: 0, rejected: 0 },
  outcomes: { total: 0, employment: 0, further_study: 0, job_hunting: 0, pending_review: 0 },
  job_categories: [],
  recent_documents: []
});

const formatTime = (iso: string) => {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
};

/** silent=true 时用于 60s 轮询：不打断阅读（不显示全屏 loading 遮罩） */
const fetchOverview = async (silent = false) => {
  if (!silent) loading.value = true;
  try {
    const res = await adminOverviewApi.get();
    Object.assign(data, res);
    const now = new Date();
    updatedAt.value = `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
  } catch (e) {
    console.error("大盘数据加载失败", e);
  } finally {
    if (!silent) loading.value = false;
  }
};

const publishedRatio = computed(() => {
  if (!data.jobs.total) return "0%";
  return `${Math.round((data.jobs.published / data.jobs.total) * 100)}%`;
});

const statusText = (status: string) =>
  ({ draft: "草稿", pending_review: "待审核", published: "已发布", archived: "已归档" })[status] ?? status;

const statusTagType = (status: string) => {
  if (status === "published") return "success" as const;
  if (status === "pending_review") return "warning" as const;
  if (status === "archived") return "info" as const;
  return "info" as const;
};

/** 未填报去向的学生数（students - 已填报，兜底不为负） */
const unfilled = computed(() => Math.max(data.users.students - data.outcomes.total, 0));

/** 学生去向构成 · 环形图 */
const outcomeOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "item", formatter: "{b}: {c} 人 ({d}%)" },
  legend: { bottom: 0, data: ["就业", "升学", "求职中", "未填报"] },
  series: [
    {
      type: "pie",
      radius: ["50%", "72%"],
      center: ["50%", "44%"],
      avoidLabelOverlap: false,
      label: { show: true, formatter: "{b}\n{c} 人" },
      data: [
        { value: data.outcomes.employment, name: "就业" },
        { value: data.outcomes.further_study, name: "升学" },
        { value: data.outcomes.job_hunting, name: "求职中" },
        { value: unfilled.value, name: "未填报" }
      ]
    }
  ]
}));

/** 职位类目 Top 10 · 水平条形 */
const categoryOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis", axisPointer: { type: "shadow" }, formatter: "{b}: {c} 条" },
  grid: { left: 110, right: 32, top: 10, bottom: 24 },
  xAxis: { type: "value", minInterval: 1 },
  yAxis: {
    type: "category",
    inverse: true,
    data: data.job_categories.map((c) => c.name)
  },
  series: [
    {
      type: "bar",
      data: data.job_categories.map((c) => c.count),
      barWidth: 12,
      itemStyle: { borderRadius: [0, 4, 4, 0] },
      label: { show: true, position: "right", formatter: "{c} 条" }
    }
  ]
}));

const goKnowledge = () => router.push("/admin/knowledge");

/** 60s 静默轮询，兑现页头「每分钟自动刷新」的承诺 */
let poller: number | undefined;
onMounted(() => {
  void fetchOverview();
  poller = window.setInterval(() => void fetchOverview(true), 60_000);
});
onUnmounted(() => {
  if (poller) window.clearInterval(poller);
});
</script>

<style lang="scss" scoped>
.update-time { font-size: 12px; color: var(--el-text-color-secondary); }

/* 概览统计 4 区：与页头卡同材质 */
.stats-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 12px;
}
.stat-block {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow:
    0 1px 2px rgba(16, 24, 40, 0.03),
    0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px);
}
.stat-block h3 { margin: 0 0 12px; font-size: 12.5px; font-weight: 600; letter-spacing: 0.02em; color: var(--el-text-color-secondary); }
.stat-rows { display: flex; flex-wrap: wrap; gap: 16px; }
.stat-row { display: flex; flex-direction: column; }
.stat-num { font-size: 22px; font-weight: 600; letter-spacing: -0.02em; font-variant-numeric: tabular-nums; color: var(--el-color-primary); }
.stat-label { margin-top: 2px; font-size: 11.5px; color: var(--el-text-color-secondary); }
.stat-foot {
  margin: 12px 0 0;
  padding-top: 8px;
  border-top: 1px solid color-mix(in srgb, var(--el-border-color) 32%, transparent);
  font-size: 11.5px;
  color: var(--el-text-color-placeholder);
}

/* 图表行 */
.chart-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}
.chart-row.is-docs { grid-template-columns: 1fr; }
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
.chart-tip { margin: 5px 0 12px; font-size: 11.5px; color: var(--el-text-color-secondary); }

/* 最近文档：整行宽度下两列排布 */
.doc-list { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); column-gap: 24px; }
.doc-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 2px;
  border-bottom: 1px solid var(--el-border-color-lighter);
}
.doc-row:nth-last-child(-n + 2) { border-bottom: none; }
.doc-main { min-width: 0; }
.doc-title {
  margin: 0;
  font-size: 13px;
  font-weight: 500;
  color: var(--el-text-color-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.doc-time { margin: 4px 0 0; font-size: 12px; color: var(--el-text-color-placeholder); }

/* 响应式 */
@media (max-width: 960px) {
  .stats-grid { grid-template-columns: repeat(2, 1fr); }
  .chart-row { grid-template-columns: 1fr; }
  .doc-list { grid-template-columns: 1fr; }
  .doc-row:nth-last-child(-n + 2) { border-bottom: 1px solid var(--el-border-color-lighter); }
  .doc-row:last-child { border-bottom: none; }
}
</style>
