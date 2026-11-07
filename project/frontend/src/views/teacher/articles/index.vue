<template>
  <div class="ta-page">
    <header class="board-head">
      <div><h1>{{ $t("views.teacher.articles.title") }}</h1><p class="board-sub">{{ $t("views.teacher.articles.subtitle") }}</p></div>
      <el-button type="primary" size="small" @click="handleCreate"><el-icon><Plus /></el-icon>{{ $t("views.teacher.articles.create") }}</el-button>
    </header>
    <div class="ta-filter">
      <div class="ta-tabs">
        <button v-for="cat in categories" :key="cat.key" type="button" class="ta-tab" :class="{ active: activeCat === cat.key }" @click="activeCat = cat.key">{{ cat.label }} <span class="ta-count">{{ cat.count }}</span></button>
      </div>
      <div class="flex flex-items-center gap-8px">
        <el-select v-model="statusFilter" size="small" style="width:100px"><el-option :label="$t('views.teacher.articles.allStatus')" value="" /><el-option :label="$t('views.teacher.articles.st.published')" value="published" /><el-option :label="$t('views.teacher.articles.st.draft')" value="draft" /><el-option :label="$t('views.teacher.articles.st.offline')" value="offline" /></el-select>
        <el-input v-model="searchKey" size="small" style="width:180px" :placeholder="$t('views.teacher.articles.search')" :prefix-icon="Search" clearable />
      </div>
    </div>
    <el-table :data="filteredArticles" stripe>
      <el-table-column :label="$t('views.teacher.articles.t.title')" prop="title" min-width="200" />
      <el-table-column :label="$t('views.teacher.articles.t.category')" width="100"><template #default="{ row }"><el-tag size="small" type="info" effect="plain">{{ catLabel(row.category) }}</el-tag></template></el-table-column>
      <el-table-column :label="$t('views.teacher.articles.t.reads')" prop="reads" width="80" />
      <el-table-column :label="$t('views.teacher.articles.t.status')" width="80"><template #default="{ row }"><el-tag :type="row.status === 'published' ? 'success' : row.status === 'draft' ? 'warning' : 'info'" size="small" effect="light">{{ statusLabel(row.status) }}</el-tag></template></el-table-column>
      <el-table-column :label="$t('views.teacher.articles.t.time')" prop="publishedAt" width="90" />
      <el-table-column :label="$t('views.teacher.articles.t.op')" width="140">
        <template #default="{ row }">
          <el-button text size="small" type="primary" @click="handleEdit(row)">{{ $t("views.teacher.articles.edit") }}</el-button>
          <el-button text size="small" @click="handlePreview(row)">{{ $t("views.teacher.articles.preview") }}</el-button>
        </template>
      </el-table-column>
    </el-table>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useI18n } from "vue-i18n";
import { Search, Plus } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
const { t } = useI18n();
interface Article { id: string; title: string; category: string; status: "published" | "draft" | "offline"; reads: number; publishedAt: string; }
const searchKey = ref(""); const activeCat = ref("all"); const statusFilter = ref("");
const articles = ref<Article[]>([
  { id: "a1", title: "2027 考研计算机方向院校难度梯队", category: "policy", status: "published", reads: 3280, publishedAt: "10-22" },
  { id: "a2", title: "秋招 Java 后端高频面试题汇总", category: "career", status: "published", reads: 5120, publishedAt: "10-21" },
  { id: "a3", title: "英国 CS 硕士申请指南", category: "abroad", status: "published", reads: 1860, publishedAt: "10-20" },
  { id: "a4", title: "简历项目经历怎么写才能通过大厂初筛", category: "career", status: "published", reads: 4250, publishedAt: "10-19" },
  { id: "a5", title: "考研复试英语自我介绍模板", category: "policy", status: "draft", reads: 0, publishedAt: "—" },
  { id: "a6", title: "大模型方向校招岗位画像", category: "career", status: "published", reads: 3890, publishedAt: "10-17" },
  { id: "a7", title: "香港高校 CS 申请时间线", category: "abroad", status: "offline", reads: 1520, publishedAt: "10-16" }
]);
const categories = computed(() => [
  { key: "all", label: t("views.teacher.articles.cat.all"), count: articles.value.length },
  { key: "policy", label: t("views.teacher.articles.cat.policy"), count: articles.value.filter(a => a.category === "policy").length },
  { key: "career", label: t("views.teacher.articles.cat.career"), count: articles.value.filter(a => a.category === "career").length },
  { key: "abroad", label: t("views.teacher.articles.cat.abroad"), count: articles.value.filter(a => a.category === "abroad").length }
]);
const filteredArticles = computed(() => { let l = articles.value.slice(); if (activeCat.value !== "all") l = l.filter(a => a.category === activeCat.value); if (statusFilter.value) l = l.filter(a => a.status === statusFilter.value); if (searchKey.value) { const k = searchKey.value.toLowerCase(); l = l.filter(a => a.title.toLowerCase().includes(k)); } return l; });
const catLabel = (c: string) => categories.value.find(x => x.key === c)?.label ?? c;
const statusLabel = (s: string) => t(`views.teacher.articles.st.${s}`);
const handleCreate = () => ElMessage.info(t("views.teacher.articles.createTip"));
const handleEdit = (a: Article) => ElMessage.info(t("views.teacher.articles.editMsg", { t: a.title }));
const handlePreview = (a: Article) => ElMessage.info(t("views.teacher.articles.previewMsg", { t: a.title }));
</script>

<style lang="scss" scoped>
.ta-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.ta-filter { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; flex-wrap: wrap; }
.ta-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.ta-tab { padding: 4px 12px; border: 0; border-radius: 8px; background: transparent; color: var(--el-text-color-regular); font: inherit; font-size: 13px; cursor: pointer; .ta-count { opacity: 0.6; margin-left: 2px; } &:hover { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); } &.active { background: var(--el-color-primary); color: #fff; } }
</style>