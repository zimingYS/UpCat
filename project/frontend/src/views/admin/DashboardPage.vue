<template>
  <div class="dashboard" v-loading="loading">
    <header class="board-head">
      <div>
        <h1>平台大盘</h1>
        <p class="board-sub">账号 / 职位 / 知识库 / 投递的实时聚合（热点缓存 60 秒，写操作即时失效）</p>
      </div>
      <div class="flex flex-items-center gap-12px">
        <span class="update-time">{{ updatedAt ? `更新于 ${updatedAt}` : "尚未加载" }}</span>
        <el-button size="small" :loading="loading" @click="fetchOverview">
          <el-icon><Refresh /></el-icon>刷新
        </el-button>
      </div>
    </header>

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
            <span class="stat-num">{{ data.applications.offer }}</span><span class="stat-label">已发 Offer</span>
          </div>
        </div>
        <p class="stat-foot">
          {{ data.applications.total === 0 ? "投递功能尚未开放，暂无数据" : `初筛中 ${data.applications.screening}` }}
        </p>
      </article>
    </div>

    <!-- 图表区：趋势 + 职位状态 -->
    <div class="chart-row">
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>近 6 个月新增账号与职位</h2>
        </div>
        <p class="chart-tip">按 created_at 的月份归集，当天新增也会落在本月</p>
        <ChartCard :option="trendOption" height="280px" />
      </article>
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>职位状态分布</h2>
          <el-tag size="small" effect="light">共 {{ data.jobs.total }} 条</el-tag>
        </div>
        <p class="chart-tip">草稿与已下架不会出现在学生端职位广场</p>
        <ChartCard :option="jobStatusOption" height="280px" />
      </article>
    </div>

    <!-- 类目 Top + 最近文档 -->
    <div class="chart-row">
      <article class="chart-card-wrap">
        <div class="chart-head">
          <h2>职位类目分布 Top 10</h2>
          <el-tag size="small" effect="light">按职位数</el-tag>
        </div>
        <p class="chart-tip">来自 tags(kind=job_category) 与 job_tags 的实时关联</p>
        <ChartCard v-if="data.job_categories.length" :option="categoryOption" height="300px" />
        <el-empty v-else description="暂无职位分类数据" :image-size="72" />
      </article>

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
import { computed, onMounted, reactive, ref } from "vue";
import { useRouter } from "vue-router";
import * as echarts from "echarts";
import { Refresh } from "@element-plus/icons-vue";
import ChartCard from "@/components/ChartCard.vue";
import { adminOverviewApi, type AdminOverview } from "@/api/admin/dashboard.ts";

const router = useRouter();
const loading = ref(false);
const updatedAt = ref("");

/** 结构化空态：后端缺字段时也不会渲染出 undefined */
const data = reactive<AdminOverview>({
  users: { total: 0, students: 0, teachers: 0, admins: 0, active: 0 },
  jobs: { total: 0, published: 0, draft: 0, closed: 0 },
  knowledge: { documents: 0, chunks: 0, pending_review: 0, embedded_chunks: 0 },
  applications: { total: 0, submitted: 0, screening: 0, interview: 0, offer: 0 },
  trend: [],
  job_categories: [],
  recent_documents: []
});

const formatTime = (iso: string) => {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
};

const fetchOverview = async () => {
  loading.value = true;
  try {
    const res = await adminOverviewApi.get();
    Object.assign(data, res);
    const now = new Date();
    updatedAt.value = `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
  } catch (e) {
    console.error("大盘数据加载失败", e);
  } finally {
    loading.value = false;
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

/** 近 6 个月新增趋势 · 双折线 */
const trendOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  legend: { top: 0, right: 0, data: ["新增账号", "新增职位"] },
  grid: { left: 40, right: 16, top: 36, bottom: 28 },
  xAxis: {
    type: "category",
    boundaryGap: false,
    data: data.trend.map((p) => p.month)
  },
  yAxis: { type: "value", minInterval: 1 },
  series: [
    {
      name: "新增账号",
      type: "line",
      smooth: true,
      symbolSize: 6,
      data: data.trend.map((p) => p.users)
    },
    {
      name: "新增职位",
      type: "line",
      smooth: true,
      symbolSize: 6,
      data: data.trend.map((p) => p.jobs)
    }
  ]
}));

/** 职位状态分布 · 环形图 */
const jobStatusOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "item", formatter: "{b}: {c} 条 ({d}%)" },
  legend: { bottom: 0, data: ["在招", "草稿", "已下架"] },
  series: [
    {
      type: "pie",
      radius: ["50%", "72%"],
      center: ["50%", "44%"],
      avoidLabelOverlap: false,
      label: { show: true, formatter: "{b}\n{c} 条" },
      data: [
        { value: data.jobs.published, name: "在招" },
        { value: data.jobs.draft, name: "草稿" },
        { value: data.jobs.closed, name: "已下架" }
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

onMounted(fetchOverview);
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
.stat-foot {
  margin: 10px 0 0;
  padding-top: 8px;
  border-top: 1px dashed color-mix(in srgb, var(--el-border-color) 70%, transparent);
  font-size: 12px;
  color: var(--el-text-color-placeholder);
}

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

/* 最近文档 */
.doc-list { display: flex; flex-direction: column; }
.doc-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 2px;
  border-bottom: 1px solid var(--el-border-color-lighter);
}
.doc-row:last-child { border-bottom: none; }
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
}
</style>
