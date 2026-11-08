<template>
  <div class="articles-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.admin.articles.title") }}</h1>
        <p class="board-sub">{{ $t("views.admin.articles.subtitle") }}</p>
      </div>
      <div class="flex flex-items-center gap-12px">
        <span class="stat-inline">
          {{ $t("views.admin.articles.stats.published") }} <b>{{ publishedCount }}</b>
          · {{ $t("views.admin.articles.stats.reads") }} <b>{{ totalReads }}</b>
        </span>
        <el-button type="primary" size="small" @click="handlePublish">
          <el-icon><Plus /></el-icon>{{ $t("views.admin.articles.publish") }}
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
        <el-select v-model="statusFilter" size="small" style="width: 120px" :placeholder="$t('views.admin.articles.filter.status')">
          <el-option :label="$t('views.admin.articles.filter.allStatus')" value="" />
          <el-option :label="$t('views.admin.articles.status.published')" value="published" />
          <el-option :label="$t('views.admin.articles.status.draft')" value="draft" />
          <el-option :label="$t('views.admin.articles.status.offline')" value="offline" />
        </el-select>
        <el-input v-model="searchKey" size="small" style="width: 220px" :placeholder="$t('views.admin.articles.filter.search')" :prefix-icon="Search" clearable />
      </div>
    </div>

    <!-- 文章表格 -->
    <article class="table-card">
      <el-table :data="filteredArticles" stripe style="width: 100%">
        <el-table-column :label="$t('views.admin.articles.table.cover')" width="72" align="center">
          <template #default="{ row }">
            <el-avatar :size="40" shape="square" :src="row.cover || undefined">{{ row.title.slice(0, 1) }}</el-avatar>
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.articles.table.article')" min-width="280">
          <template #default="{ row }">
            <div class="doc-cell">
              <span class="doc-title">{{ row.title }}</span>
              <span class="doc-summary">{{ row.summary }}</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.articles.table.category')" width="110" prop="category" />
        <el-table-column :label="$t('views.admin.articles.table.author')" width="90" prop="author" />
        <el-table-column :label="$t('views.admin.articles.table.reads')" width="80" prop="reads" align="right" />
        <el-table-column :label="$t('views.admin.articles.table.status')" width="90" align="center">
          <template #default="{ row }">
            <el-tag size="small" :type="statusTagType(row.status)" effect="light">{{ statusLabel(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.articles.table.publishTime')" width="150" prop="publishTime" />
        <el-table-column :label="$t('views.admin.articles.table.operation')" width="160" align="center">
          <template #default>
            <el-button text size="small" type="primary">{{ $t("views.admin.articles.op.edit") }}</el-button>
            <el-button text size="small" type="primary">{{ $t("views.admin.articles.op.preview") }}</el-button>
            <el-button text size="small" type="primary">{{ $t("views.admin.articles.op.more") }}</el-button>
          </template>
        </el-table-column>
      </el-table>
    </article>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { Plus, Search } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";
import { tagApi } from "@/api/tag.ts";

const { t } = useI18n();

interface ArticleRow {
  id: number;
  title: string;
  summary: string;
  cover: string;
  category: string;
  catKey: string;
  author: string;
  reads: number;
  status: "published" | "draft" | "offline";
  publishTime: string;
}

const articles = ref<ArticleRow[]>([
  { id: 1, title: "Java 校招面试：从线程池参数到订单幂等", summary: "线程池核心参数与幂等设计实战", cover: "", category: "指导文章", catKey: "guide", author: "李文静", reads: 171, status: "published", publishTime: "2026-10-23 21:53" },
  { id: 2, title: "秋季咨询答疑：英港新硕士申请", summary: "项目清单、材料版本与条件录取", cover: "", category: "留学资讯", catKey: "abroad", author: "李文静", reads: 126, status: "published", publishTime: "2026-10-23 22:53" },
  { id: 3, title: "前端面试与作品集：列表性能、异步请求和可访问性", summary: "前端校招面试高频考点", cover: "", category: "指导文章", catKey: "guide", author: "王志远", reads: 237, status: "published", publishTime: "2026-10-23 10:53" },
  { id: 4, title: "数据分析校招：指标口径、SQL 与业务复盘", summary: "数据分析岗位面试准备", cover: "", category: "指导文章", catKey: "guide", author: "陈瑞梅", reads: 304, status: "published", publishTime: "2026-10-22 23:53" },
  { id: 5, title: "行为面试 STAR 训练：团队冲突与失败复盘", summary: "STAR 法行为面试技巧", cover: "", category: "指导文章", catKey: "guide", author: "赵建国", reads: 371, status: "published", publishTime: "2026-10-22 12:53" },
  { id: 6, title: "测试开发准备：从需求分析到接口自动化", summary: "测试开发岗位全流程准备", cover: "", category: "指导文章", catKey: "guide", author: "李文静", reads: 438, status: "published", publishTime: "2026-10-22 01:53" },
  { id: 7, title: "考研报名与网上确认：材料清单", summary: "报名流程与材料准备指南", cover: "", category: "考研政策", catKey: "postgrad", author: "王志远", reads: 512, status: "published", publishTime: "2026-10-21 15:30" },
  { id: 8, title: "校园招聘核验：识别收费陷阱", summary: "防骗指南与招聘信息核验", cover: "", category: "就业政策", catKey: "employ", author: "陈瑞梅", reads: 289, status: "published", publishTime: "2026-10-20 09:12" },
  { id: 9, title: "留学申请文书：个人陈述开篇三法", summary: "PS 开篇技巧与范例", cover: "", category: "留学资讯", catKey: "abroad", author: "赵建国", reads: 198, status: "draft", publishTime: "—" },
  { id: 10, title: "秋招行动指南：会前筛选、现场投递", summary: "秋招全流程行动指南", cover: "", category: "就业政策", catKey: "employ", author: "李文静", reads: 0, status: "offline", publishTime: "2026-10-18 14:00" }
]);

const activeCat = ref("");
const statusFilter = ref("");
const searchKey = ref("");

const catCount = (key: string) => (key ? articles.value.filter((a) => a.catKey === key).length : articles.value.length);

const tagList = ref<{ slug: string; name: string }[]>([]);
const fetchCats = async () => {
  try {
    const tags = await tagApi.list(false, "article_category");
    tagList.value = tags.map((t) => ({ slug: t.slug, name: t.name }));
  } catch (e) {
    console.error("文章分类标签加载失败", e);
  }
};
onMounted(fetchCats);

const categories = computed(() => [
  { key: "", label: t("views.admin.articles.cat.all"), count: catCount("") },
  ...tagList.value.map((tag) => ({ key: tag.slug, label: tag.name, count: catCount(tag.slug) }))
]);

const filteredArticles = computed(() => {
  return articles.value.filter((a) => {
    if (activeCat.value && a.catKey !== activeCat.value) return false;
    if (statusFilter.value && a.status !== statusFilter.value) return false;
    if (searchKey.value && !a.title.includes(searchKey.value) && !a.summary.includes(searchKey.value)) return false;
    return true;
  });
});

const publishedCount = computed(() => articles.value.filter((a) => a.status === "published").length);
const totalReads = computed(() => {
  const total = articles.value.reduce((sum, a) => sum + a.reads, 0);
  return total >= 10000 ? `${(total / 10000).toFixed(1)}w` : `${total}`;
});

const statusTagType = (status: string) => {
  if (status === "published") return "success" as const;
  if (status === "draft") return "info" as const;
  return "warning" as const;
};
const statusLabel = (status: string) => {
  if (status === "published") return t("views.admin.articles.status.published");
  if (status === "draft") return t("views.admin.articles.status.draft");
  return t("views.admin.articles.status.offline");
};

const handlePublish = () => { /* TODO: 发布文章 */ };
</script>

<style lang="scss" scoped>
.articles-page { color: var(--el-text-color-primary); }

.board-head {
  display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; margin-bottom: 16px;
}
.board-head h1 { margin: 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }
.board-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
.stat-inline { font-size: 13px; color: var(--el-text-color-secondary); }
.stat-inline b { color: var(--el-color-primary); font-weight: 600; }

.filter-bar {
  display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 16px; flex-wrap: wrap;
}
.cat-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.cat-tab {
  display: inline-flex; align-items: center; gap: 4px; height: 30px; padding: 0 12px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px; background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  color: var(--el-text-color-regular); font: inherit; font-size: 13px; cursor: pointer; transition: all 0.18s ease;
}
.cat-tab:hover { color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent); }
.cat-tab.active {
  background: color-mix(in srgb, var(--el-color-primary) 16%, var(--el-bg-color));
  color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent); font-weight: 600;
}
.cat-count { font-size: 12px; opacity: 0.7; }

.table-card {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.doc-cell { display: flex; flex-direction: column; gap: 2px; }
.doc-title { font-size: 13px; font-weight: 500; }
.doc-summary { font-size: 12px; color: var(--el-text-color-secondary); }

@media (max-width: 960px) { .filter-bar { flex-direction: column; align-items: stretch; } }
</style>