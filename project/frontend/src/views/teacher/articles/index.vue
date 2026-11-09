<template>
  <div class="ta-page" v-loading="loading">
    <header class="board-head">
      <div><h1>{{ $t("views.teacher.articles.title") }}</h1><p class="board-sub">{{ $t("views.teacher.articles.subtitle") }}</p></div>
      <el-button type="primary" size="small" @click="handleCreate"><el-icon><Plus /></el-icon>{{ $t("views.teacher.articles.create") }}</el-button>
    </header>
    <div class="ta-filter">
      <div class="ta-tabs">
        <button v-for="cat in categories" :key="cat.key" type="button" class="ta-tab" :class="{ active: activeCat === cat.key }" @click="activeCat = cat.key">{{ cat.label }} <span class="ta-count">{{ cat.count }}</span></button>
      </div>
      <div class="flex flex-items-center gap-8px">
        <el-select v-model="statusFilter" size="small" style="width:110px">
          <el-option :label="$t('views.teacher.articles.allStatus')" value="" />
          <el-option :label="$t('views.teacher.articles.st.published')" value="published" />
          <el-option :label="$t('views.teacher.articles.st.draft')" value="draft" />
          <el-option :label="$t('views.teacher.articles.st.offline')" value="offline" />
        </el-select>
        <el-input v-model="searchKey" size="small" style="width:200px" :placeholder="$t('views.teacher.articles.search')" :prefix-icon="Search" clearable />
      </div>
    </div>
    <el-table :data="filteredArticles" stripe>
      <el-table-column :label="$t('views.teacher.articles.t.title')" prop="title" min-width="220" />
      <el-table-column :label="$t('views.teacher.articles.t.category')" width="110">
        <template #default="{ row }"><el-tag size="small" type="info" effect="plain">{{ row.category_name || row.category || '—' }}</el-tag></template>
      </el-table-column>
      <el-table-column :label="$t('views.teacher.articles.t.status')" width="90">
        <template #default="{ row }"><el-tag :type="statusType(row.status)" size="small" effect="light">{{ statusLabel(row.status) }}</el-tag></template>
      </el-table-column>
      <el-table-column :label="$t('views.teacher.articles.t.time')" width="110">
        <template #default="{ row }">{{ fmtDate(row.published_at) }}</template>
      </el-table-column>
      <el-table-column :label="$t('views.teacher.articles.t.op')" width="200">
        <template #default="{ row }">
          <el-button text size="small" type="primary" @click="handlePreview(row)">预览</el-button>
          <el-button v-if="row.status === 'draft'" text size="small" type="success" @click="handlePublish(row)">发布</el-button>
          <el-button v-if="row.status === 'published'" text size="small" type="warning" @click="handleOffline(row)">下架</el-button>
          <el-button text size="small" type="danger" @click="handleDelete(row)">删除</el-button>
        </template>
      </el-table-column>
    </el-table>

    <el-dialog v-model="previewVisible" :title="previewing?.title ?? '预览'" width="640px">
      <template v-if="previewing">
        <p class="preview-meta">{{ previewing.author_name }} · {{ fmtDate(previewing.published_at) }}</p>
        <div class="preview-content">{{ previewing.content }}</div>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { Search, Plus } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import { articleApi, type Article } from "@/api/article.ts";

const { t } = useI18n();
const loading = ref(false);
const searchKey = ref("");
const activeCat = ref("all");
const statusFilter = ref("");
const articles = ref<Article[]>([]);
const previewVisible = ref(false);
const previewing = ref<Article | null>(null);

const categories = computed(() => {
  const list = [{ key: "all", label: t("views.teacher.articles.cat.all"), count: articles.value.length }];
  const seen = new Set<string>();
  for (const a of articles.value) {
    if (a.category && !seen.has(a.category)) {
      seen.add(a.category);
      list.push({ key: a.category, label: a.category_name || a.category, count: articles.value.filter(x => x.category === a.category).length });
    }
  }
  return list;
});

const filteredArticles = computed(() => {
  let l = articles.value.slice();
  if (activeCat.value !== "all") l = l.filter(a => a.category === activeCat.value);
  if (statusFilter.value) l = l.filter(a => a.status === statusFilter.value);
  if (searchKey.value) {
    const k = searchKey.value.toLowerCase();
    l = l.filter(a => a.title.toLowerCase().includes(k));
  }
  return l;
});

const statusLabel = (s: string) => t(`views.teacher.articles.st.${s}`);
const statusType = (s: string): "success" | "warning" | "info" => {
  if (s === "published") return "success";
  if (s === "draft") return "warning";
  return "info";
};
const fmtDate = (iso: string | null) => (iso ? iso.slice(0, 10) : "—");

const handleCreate = () => ElMessage.info(t("views.teacher.articles.createTip"));

const handlePreview = (a: Article) => {
  previewing.value = a;
  previewVisible.value = true;
};

const handlePublish = async (a: Article) => {
  try {
    await ElMessageBox.confirm(`发布文章《${a.title}》？`, "确认", { type: "warning" });
  } catch { return; }
  try {
    await articleApi.publish("teacher", a.id);
    a.status = "published";
    ElMessage.success("文章已发布");
  } catch { /* 拦截器已提示 */ }
};

const handleOffline = async (a: Article) => {
  try {
    await ElMessageBox.confirm(`下架文章《${a.title}》？`, "确认", { type: "warning" });
  } catch { return; }
  try {
    await articleApi.offline("teacher", a.id);
    a.status = "offline";
    ElMessage.success("文章已下架");
  } catch { /* 拦截器已提示 */ }
};

const handleDelete = async (a: Article) => {
  try {
    await ElMessageBox.confirm(`删除文章《${a.title}》？删除后不可恢复。`, "确认删除", { type: "warning" });
  } catch { return; }
  try {
    await articleApi.remove("teacher", a.id);
    articles.value = articles.value.filter(x => x.id !== a.id);
    ElMessage.success("删除成功");
  } catch { /* 拦截器已提示 */ }
};

onMounted(async () => {
  loading.value = true;
  try {
    const res = await articleApi.list("teacher", { page_size: 50 });
    articles.value = res.items ?? [];
  } catch {
    articles.value = [];
  } finally {
    loading.value = false;
  }
});
</script>

<style lang="scss" scoped>
.ta-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.ta-filter { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; flex-wrap: wrap; }
.ta-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.ta-tab { padding: 4px 12px; border: 0; border-radius: 8px; background: transparent; color: var(--el-text-color-regular); font: inherit; font-size: 13px; cursor: pointer; .ta-count { opacity: 0.6; margin-left: 2px; } &:hover { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); } &.active { background: var(--el-color-primary); color: #fff; } }
.preview-meta { margin: 0 0 12px; font-size: 13px; color: var(--el-text-color-secondary); }
.preview-content { white-space: pre-wrap; font-size: 14px; line-height: 1.7; color: var(--el-text-color-regular); max-height: 60vh; overflow-y: auto; }
</style>