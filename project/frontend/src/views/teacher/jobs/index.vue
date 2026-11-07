<template>
  <div class="tj-page">
    <header class="board-head">
      <div><h1>{{ $t("views.teacher.jobs.title") }}</h1><p class="board-sub">{{ $t("views.teacher.jobs.subtitle") }}</p></div>
      <el-button type="primary" size="small" @click="handlePublish"><el-icon><Plus /></el-icon>{{ $t("views.teacher.jobs.publish") }}</el-button>
    </header>
    <div class="tj-layout">
      <section class="tj-main">
        <div class="tj-filter">
          <el-input v-model="searchKey" size="small" style="width:180px" :placeholder="$t('views.teacher.jobs.search')" :prefix-icon="Search" clearable />
          <el-select v-model="cityFilter" size="small" style="width:100px" :placeholder="$t('views.teacher.jobs.city')">
            <el-option :label="$t('views.teacher.jobs.allCity')" value="" />
            <el-option v-for="c in cities" :key="c" :label="c" :value="c" />
          </el-select>
        </div>
        <el-table :data="filteredJobs" stripe @row-click="selectJob" highlight-current-row>
          <el-table-column :label="$t('views.teacher.jobs.t.position')" prop="position" />
          <el-table-column :label="$t('views.teacher.jobs.t.company')" prop="company" width="120" />
          <el-table-column :label="$t('views.teacher.jobs.t.city')" prop="city" width="70" />
          <el-table-column :label="$t('views.teacher.jobs.t.salary')" prop="salary" width="90" />
          <el-table-column :label="$t('views.teacher.jobs.t.edu')" prop="education" width="70" />
          <el-table-column :label="$t('views.teacher.jobs.t.status')" width="80">
            <template #default="{ row }"><el-tag :type="row.status === 'open' ? 'success' : 'info'" size="small" effect="light">{{ row.status === 'open' ? $t('views.teacher.jobs.open') : $t('views.teacher.jobs.closed') }}</el-tag></template>
          </el-table-column>
        </el-table>
      </section>
      <aside class="tj-side" v-if="current">
        <h3>{{ current.position }}</h3>
        <p class="tj-side-meta">{{ current.company }} · {{ current.city }} · {{ current.salary }} · {{ current.education }}</p>
        <div class="tj-detail-section"><h4>{{ $t("views.teacher.jobs.require") }}</h4><p>{{ current.require }}</p></div>
        <div class="tj-detail-section"><h4>{{ $t("views.teacher.jobs.duty") }}</h4><p>{{ current.duty }}</p></div>
        <div class="tj-detail-actions">
          <el-button size="small" @click="handleEdit(current)">{{ $t("views.teacher.jobs.edit") }}</el-button>
          <el-button size="small" :type="current.status === 'open' ? 'warning' : 'success'" @click="toggleStatus(current)">{{ current.status === 'open' ? $t('views.teacher.jobs.close') : $t('views.teacher.jobs.reopen') }}</el-button>
        </div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useI18n } from "vue-i18n";
import { Search, Plus } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";

const { t } = useI18n();
interface Job { id: string; position: string; company: string; city: string; salary: string; education: string; status: "open" | "closed"; require: string; duty: string; }

const searchKey = ref(""); const cityFilter = ref(""); const cities = ["北京", "武汉", "上海", "深圳"];
const selectedId = ref("j1");
const jobs = ref<Job[]>([
  { id: "j1", position: "Java后端开发工程师", company: "字节跳动", city: "北京", salary: "20-40K", education: "本科", status: "open", require: "熟悉 Java/Spring/MySQL/Redis，了解分布式系统设计。", duty: "负责核心业务服务设计与开发，支撑高并发场景。" },
  { id: "j2", position: "测试开发工程师", company: "网易", city: "武汉", salary: "3-8K", education: "本科", status: "open", require: "熟悉 Python/Java，掌握自动化测试框架。", duty: "分析需求风险、设计自动化回归用例、维护测试数据。" },
  { id: "j3", position: "大模型应用工程师", company: "百度", city: "北京", salary: "22-45K", education: "本科", status: "open", require: "熟悉 Python/LangChain/RAG，有 LLM 应用经验。", duty: "设计 RAG 与 Agent 编排方案，对接业务知识库。" },
  { id: "j4", position: "前端开发工程师", company: "蚂蚁集团", city: "杭州", salary: "18-35K", education: "本科", status: "closed", require: "熟悉 Vue/React/TypeScript。", duty: "构建企业级中后台前端架构。" },
  { id: "j5", position: "数据分析师", company: "美团", city: "上海", salary: "15-25K", education: "本科", status: "open", require: "熟悉 SQL/Python/Pandas。", duty: "基于海量交易数据建模分析，输出业务增长策略。" }
]);
const filteredJobs = computed(() => { let l = jobs.value.slice(); if (cityFilter.value) l = l.filter(j => j.city === cityFilter.value); if (searchKey.value) { const k = searchKey.value.toLowerCase(); l = l.filter(j => j.position.toLowerCase().includes(k) || j.company.toLowerCase().includes(k)); } return l; });
const current = computed(() => jobs.value.find(j => j.id === selectedId.value) ?? null);
const selectJob = (row: Job) => { selectedId.value = row.id; };
const handlePublish = () => ElMessage.info(t("views.teacher.jobs.publishTip"));
const handleEdit = (j: Job) => ElMessage.info(t("views.teacher.jobs.editMsg", { p: j.position }));
const toggleStatus = (j: Job) => { j.status = j.status === "open" ? "closed" : "open"; ElMessage.success(j.status === "open" ? t("views.teacher.jobs.reopened") : t("views.teacher.jobs.closedMsg")); };
</script>

<style lang="scss" scoped>
.tj-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.tj-layout { display: grid; grid-template-columns: 1fr 320px; gap: 14px; align-items: start; }
.tj-main { display: flex; flex-direction: column; gap: 10px; }
.tj-filter { display: flex; gap: 8px; }
.tj-side { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; h3 { margin: 0 0 4px; font-size: 16px; font-weight: 600; } .tj-side-meta { margin: 0 0 12px; font-size: 13px; color: var(--el-text-color-secondary); } .tj-detail-section { margin-bottom: 12px; h4 { margin: 0 0 4px; font-size: 14px; font-weight: 600; } p { margin: 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); } } .tj-detail-actions { display: flex; gap: 8px; } }
@media (max-width: 900px) { .tj-layout { grid-template-columns: 1fr; } }
</style>