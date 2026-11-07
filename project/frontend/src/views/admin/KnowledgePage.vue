<template>
  <div class="knowledge-page">
    <!-- 页头 -->
    <header class="board-head">
      <div>
        <h1>{{ $t("views.admin.knowledgeManage.title") }}</h1>
        <p class="board-sub">{{ $t("views.admin.knowledgeManage.subtitle") }}</p>
      </div>
      <div class="flex flex-items-center gap-12px">
        <span class="stat-inline">
          {{ $t("views.admin.knowledgeManage.stats.doc") }} <b>{{ totalDocs }}</b>
          · {{ $t("views.admin.knowledgeManage.stats.vectorized") }} <b>{{ vectorized }}</b>
          · {{ $t("views.admin.knowledgeManage.stats.pending") }} <b>{{ pending }}</b>
        </span>
        <el-button type="primary" size="small" @click="handleAdd">
          <el-icon><Plus /></el-icon>{{ $t("views.admin.knowledgeManage.add") }}
        </el-button>
      </div>
    </header>

    <!-- 筛选区 -->
    <div class="filter-bar">
      <div class="cat-tabs">
        <button
          v-for="cat in categories"
          :key="cat.key"
          type="button"
          class="cat-tab"
          :class="{ active: activeCat === cat.key }"
          @click="activeCat = cat.key"
        >
          {{ cat.label }} <span class="cat-count">{{ cat.count }}</span>
        </button>
      </div>
      <div class="flex flex-items-center gap-8px">
        <el-select v-model="vectorFilter" size="small" style="width: 120px" :placeholder="$t('views.admin.knowledgeManage.filter.vectorStatus')">
          <el-option label="全部" value="" />
          <el-option :label="$t('views.admin.knowledgeManage.status.done')" value="done" />
          <el-option :label="$t('views.admin.knowledgeManage.status.pending')" value="pending" />
        </el-select>
        <el-input v-model="searchKey" size="small" style="width: 180px" :placeholder="$t('views.admin.knowledgeManage.filter.search')" :prefix-icon="Search" clearable />
      </div>
    </div>

    <!-- 主体：表格 + 右侧边栏 -->
    <div class="main-grid">
      <!-- 左侧表格 -->
      <article class="table-card">
        <el-table :data="filteredDocs" stripe style="width: 100%">
          <el-table-column :label="$t('views.admin.knowledgeManage.table.doc')" min-width="240">
            <template #default="{ row }">
              <div class="doc-cell">
                <span class="doc-title">{{ row.title }}</span>
                <span class="doc-summary">{{ row.summary }}</span>
              </div>
            </template>
          </el-table-column>
          <el-table-column :label="$t('views.admin.knowledgeManage.table.category')" width="110" prop="category" />
          <el-table-column :label="$t('views.admin.knowledgeManage.table.source')" width="130" prop="source" />
          <el-table-column :label="$t('views.admin.knowledgeManage.table.words')" width="80" prop="words" align="right" />
          <el-table-column :label="$t('views.admin.knowledgeManage.table.vector')" width="90" align="center">
            <template #default="{ row }">
              <el-tag size="small" :type="row.vectorStatus === 'done' ? 'primary' : 'info'" effect="light">
                {{ row.vectorStatus === 'done' ? $t('views.admin.knowledgeManage.status.done') : $t('views.admin.knowledgeManage.status.pending') }}
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column :label="$t('views.admin.knowledgeManage.table.operation')" width="180" align="center">
            <template #default>
              <el-button text size="small" type="primary">{{ $t('views.admin.knowledgeManage.op.edit') }}</el-button>
              <el-button text size="small" type="primary">{{ $t('views.admin.knowledgeManage.op.revector') }}</el-button>
              <el-button text size="small" type="danger">{{ $t('views.admin.knowledgeManage.op.delete') }}</el-button>
            </template>
          </el-table-column>
        </el-table>
      </article>

      <!-- 右侧边栏 -->
      <aside class="side-cards">
        <!-- 语料分布 -->
        <div class="side-card">
          <div class="card-head">
            <h2>{{ $t("views.admin.knowledgeManage.distribution.title") }}</h2>
            <el-tag size="small" effect="light">
              {{ $t("views.admin.knowledgeManage.distribution.coverage", { pct: 99, done: 100, total: 101 }) }}
            </el-tag>
          </div>
          <ChartCard :option="distOption" height="200px" />
        </div>

        <!-- 检索测试 -->
        <div class="side-card">
          <div class="card-head">
            <h2>{{ $t("views.admin.knowledgeManage.test.title") }}</h2>
          </div>
          <p class="card-tip">{{ $t("views.admin.knowledgeManage.test.tip") }}</p>
          <el-input
            v-model="testQuery"
            type="textarea"
            :rows="2"
            :placeholder="$t('views.admin.knowledgeManage.test.placeholder')"
          />
          <el-button type="primary" size="small" class="m-t-8px w-100%" @click="handleTest">
            {{ $t("views.admin.knowledgeManage.test.btn") }}
          </el-button>
        </div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import * as echarts from "echarts";
import { Plus, Search } from "@element-plus/icons-vue";
import ChartCard from "@/components/ChartCard.vue";

const totalDocs = 101;
const vectorized = 100;
const pending = 1;

const categories = [
  { key: "", label: "全部", count: 101 },
  { key: "resume", label: "简历指南", count: 27 },
  { key: "employ", label: "就业政策", count: 22 },
  { key: "postgrad", label: "考研政策", count: 21 },
  { key: "interview", label: "面试题库", count: 18 },
  { key: "abroad", label: "留学指南", count: 13 }
];

const activeCat = ref("");
const vectorFilter = ref("");
const searchKey = ref("");
const testQuery = ref("");

interface DocRow {
  id: number;
  title: string;
  summary: string;
  category: string;
  catKey: string;
  source: string;
  words: number;
  vectorStatus: "done" | "pending";
}

const documents = ref<DocRow[]>([
  { id: 1, title: "待处理上传：收到多个 Offer 后，薪...", summary: "薪资谈判技巧与多 Offer 取舍策略", category: "就业政策", catKey: "employ", source: "file_86_offer", words: 495, vectorStatus: "pending" },
  { id: 2, title: "考研报名与网上确认：材料清单、信...", summary: "报名流程与材料准备指南", category: "考研政策", catKey: "postgrad", source: "article_34", words: 742, vectorStatus: "done" },
  { id: 3, title: "校园招聘核验：识别收费陷阱与信息...", summary: "防骗指南与招聘信息核验", category: "就业政策", catKey: "employ", source: "article_26", words: 755, vectorStatus: "done" },
  { id: 4, title: "秋季招聘会行动指南：会前筛筛、现...", summary: "秋招全流程行动指南", category: "就业政策", catKey: "employ", source: "article_28", words: 739, vectorStatus: "done" },
  { id: 5, title: "考研强化冲刺：错题归因、模拟考...", summary: "冲刺阶段复习策略", category: "考研政策", catKey: "postgrad", source: "article_31", words: 751, vectorStatus: "done" },
  { id: 6, title: "推免材料准备：研究兴趣、个人陈述...", summary: "推免申请材料撰写指南", category: "考研政策", catKey: "postgrad", source: "article_32", words: 732, vectorStatus: "done" },
  { id: 7, title: "考研择校工作表：把冲稳保建立在分...", summary: "择校策略与分数匹配", category: "考研政策", catKey: "postgrad", source: "article_30", words: 753, vectorStatus: "done" },
  { id: 8, title: "简历项目经历 STAR 法：情境任务...", summary: "STAR 法写项目经历", category: "简历指南", catKey: "resume", source: "article_12", words: 680, vectorStatus: "done" },
  { id: 9, title: "面试被问项目难点怎么回答：结构...", summary: "项目难点回答框架", category: "面试题库", catKey: "interview", source: "article_45", words: 520, vectorStatus: "done" },
  { id: 10, title: "留学申请文书：个人陈述开篇三法...", summary: "PS 开篇技巧", category: "留学指南", catKey: "abroad", source: "article_50", words: 610, vectorStatus: "done" }
]);

const filteredDocs = computed(() => {
  return documents.value.filter((doc) => {
    if (activeCat.value && doc.catKey !== activeCat.value) return false;
    if (vectorFilter.value && doc.vectorStatus !== vectorFilter.value) return false;
    if (searchKey.value && !doc.title.includes(searchKey.value) && !doc.source.includes(searchKey.value)) return false;
    return true;
  });
});

/** 语料分布 · 水平条形 */
const distOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis", axisPointer: { type: "shadow" }, formatter: "{b}: {c}篇" },
  grid: { left: 80, right: 32, top: 8, bottom: 24 },
  xAxis: { type: "value", max: 30 },
  yAxis: { type: "category", data: ["简历指南", "就业政策", "考研政策", "面试题库", "留学指南"] },
  series: [{
    type: "bar",
    data: [27, 22, 21, 18, 13],
    barWidth: 10,
    itemStyle: { borderRadius: [0, 4, 4, 0] },
    label: { show: true, position: "right", formatter: "{c}" }
  }]
}));

const handleAdd = () => { /* TODO: 新增文档 */ };
const handleTest = () => { /* TODO: 检索测试 */ };
</script>

<style lang="scss" scoped>
.knowledge-page { color: var(--el-text-color-primary); }

.board-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 16px;
}
.board-head h1 { margin: 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }
.board-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
.stat-inline { font-size: 13px; color: var(--el-text-color-secondary); }
.stat-inline b { color: var(--el-color-primary); font-weight: 600; }

/* 筛选区 */
.filter-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 16px;
  flex-wrap: wrap;
}
.cat-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.cat-tab {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  height: 30px;
  padding: 0 12px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  color: var(--el-text-color-regular);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
  transition: all 0.18s ease;
}
.cat-tab:hover { color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent); }
.cat-tab.active {
  background: color-mix(in srgb, var(--el-color-primary) 16%, var(--el-bg-color));
  color: var(--el-color-primary);
  border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent);
  font-weight: 600;
}
.cat-count { font-size: 12px; opacity: 0.7; }

/* 主体 grid */
.main-grid {
  display: grid;
  grid-template-columns: 3fr 1fr;
  gap: 16px;
}

.table-card {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}

.doc-cell { display: flex; flex-direction: column; gap: 2px; }
.doc-title { font-size: 13px; font-weight: 500; }
.doc-summary { font-size: 12px; color: var(--el-text-color-secondary); }

/* 右侧边栏 */
.side-cards { display: flex; flex-direction: column; gap: 16px; }
.side-card {
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 8px; }
.card-head h2 { margin: 0; font-size: 16px; font-weight: 600; letter-spacing: -0.01em; }
.card-tip { margin: 0 0 8px; font-size: 12px; color: var(--el-text-color-secondary); }

/* 响应式 */
@media (max-width: 960px) {
  .main-grid { grid-template-columns: 1fr; }
  .filter-bar { flex-direction: column; align-items: stretch; }
}
</style>