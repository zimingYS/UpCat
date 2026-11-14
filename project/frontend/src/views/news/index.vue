<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('views.portal.news.title')" :subtitle="$t('views.portal.news.subtitle')">
      <template #stats>
        <AdminStat :value="articles.length" :label="$t('views.portal.news.title')" />
        <AdminStat :value="filteredArticles.length" :label="$t('views.portal.news.filtered')" tone="primary" />
      </template>
      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="cat in categories"
              :key="cat.key"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': activeCat === cat.key }"
              @click="activeCat = cat.key"
            >
              {{ cat.label }}<span class="tab-count">{{ cat.count }}</span>
            </button>
          </div>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-input v-model="searchKey" class="admin-field" style="width: 240px" :placeholder="$t('views.portal.news.search')" :prefix-icon="Search" clearable />
        </div>
      </template>
    </AdminHero>

    <div class="news-layout">
      <!-- 主区：文章列表 -->
      <section class="news-main">
        <div v-loading="loading" class="news-list">
          <article v-for="a in pagedArticles" :key="a.id" class="news-card" @click="goDetail(a.id)">
            <div class="news-card-body">
              <h3>{{ a.title }}</h3>
              <p class="news-summary">{{ a.summary }}</p>
              <div class="news-card-foot">
                <el-tag size="small" type="primary" effect="plain">{{ catLabel(a.category) }}</el-tag>
                <span class="news-author"><el-icon><User /></el-icon>{{ $t("views.portal.news.publishedBy", { name: a.author_name }) }}</span>
                <span class="news-meta">{{ fmtDate(a.published_at) }} · {{ formatViews(a.views_count) }} {{ $t("views.portal.news.readsUnit") }}</span>
              </div>
            </div>
            <img v-if="a.cover_url" :src="a.cover_url" class="news-card-cover" alt="" />
          </article>
          <p v-if="!loading && !filteredArticles.length" class="news-empty">{{ $t("views.portal.news.search") }}</p>
        </div>
      </section>

      <!-- 右侧：热门阅读 + 分页（同一张卡，底部与左侧列表对齐） -->
      <aside class="news-side">
        <section class="side-card">
          <header class="side-head"><h3>{{ $t("views.portal.news.hotRank") }}</h3></header>
          <ol class="hot-list">
            <li v-for="(h, idx) in hotList" :key="h.id" class="hot-item" @click="goDetail(h.id)">
              <span class="hot-idx" :class="{ top: idx < 3 }">{{ idx + 1 }}</span>
              <span class="hot-title">{{ h.title }}</span>
              <span class="hot-reads">{{ formatViews(h.views_count) }}</span>
            </li>
          </ol>

          <footer class="side-pager">
            <p class="pager-tip">{{ $t("views.portal.news.pageInfo", { total: filteredArticles.length }) }}</p>
            <el-pagination
              v-model:current-page="page"
              small
              background
              layout="prev, pager, next"
              :page-size="pageSize"
              :total="filteredArticles.length"
            />
          </footer>
        </section>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from "vue";
import { useRouter } from "vue-router";
import { Search, User } from "@element-plus/icons-vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { useI18n } from "vue-i18n";
import { articleApi, type Article } from "@/api/article.ts";

const { t } = useI18n();
const router = useRouter();

const loading = ref(false);
const searchKey = ref("");
const activeCat = ref("all");
const articles = ref<Article[]>([]);

/** 分类 Tab 与教师端/管理端共用 tags(kind='article_category') 字典 */
const CATEGORY_KEYS = ["employ", "postgrad", "abroad", "guide"] as const;

const CAT_I18N: Record<string, string> = {
  employ: "views.portal.news.cat.jiuye",
  postgrad: "views.portal.news.cat.kaoyan",
  abroad: "views.portal.news.cat.liuxue",
  guide: "views.portal.news.cat.jiuye"
};

const categories = computed(() => [
  { key: "all", label: t("views.portal.news.cat.all"), count: articles.value.length },
  ...CATEGORY_KEYS.map((key) => ({
    key,
    label: t(CAT_I18N[key] ?? `views.teacher.articles.cat.${key}`),
    count: articles.value.filter((a) => a.category === key).length
  }))
]);

const catLabel = (c: string | null): string => {
  if (!c) return t("views.portal.news.cat.all");
  const hit = categories.value.find((x) => x.key === c);
  return hit?.label ?? c;
};

const filteredArticles = computed(() => {
  let list = articles.value.slice();
  if (activeCat.value !== "all") list = list.filter((a) => a.category === activeCat.value);
  if (searchKey.value) {
    const k = searchKey.value.toLowerCase();
    list = list.filter((a) => a.title.toLowerCase().includes(k) || a.summary.toLowerCase().includes(k));
  }
  return list.sort((a, b) => (b.published_at ?? "").localeCompare(a.published_at ?? ""));
});

const hotList = computed(() =>
  articles.value.slice().sort((a, b) => b.views_count - a.views_count).slice(0, 10)
);

/** 客户端分页：每页 6 张卡，筛选变更回到第 1 页，越界自动回退 */
const page = ref(1);
const pageSize = 6;

const pagedArticles = computed(() => {
  const start = (page.value - 1) * pageSize;
  return filteredArticles.value.slice(start, start + pageSize);
});

watch([activeCat, searchKey], () => {
  page.value = 1;
});

watch(
  () => filteredArticles.value.length,
  (total) => {
    const maxPage = Math.max(1, Math.ceil(total / pageSize));
    if (page.value > maxPage) page.value = maxPage;
  }
);

const fmtDate = (iso: string | null) => (iso ? iso.slice(0, 10) : "—");
const formatViews = (n: number): string => (n >= 10000 ? `${(n / 1000).toFixed(1)}k` : String(n ?? 0));

/** 进入文章详情页（详情页内记录一次阅读，阅读量 +1） */
const goDetail = (id: string): void => {
  router.push({ name: "newsDetail", params: { id } });
};

onMounted(async () => {
  loading.value = true;
  try {
    const res = await articleApi.publishedList({ page_size: 50 });
    articles.value = res.items ?? [];
  } catch {
    articles.value = [];
  } finally {
    loading.value = false;
  }
});
</script>

<style lang="scss" scoped>
.news-layout { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 12px; align-items: stretch; }

.news-main { display: flex; flex-direction: column; min-width: 0; }

/* 右栏：热门阅读 + 分页同一张卡，拉伸到与左侧列表等高，分页贴底对齐 */
.news-side { display: flex; min-width: 0; }
.side-card {
  flex: 1;
  min-width: 0; /* flex 子项默认 min-width:auto，分页按钮会把它撑出 300px 列宽 */
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 22px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.28);
  backdrop-filter: saturate(180%) blur(18px);
}
.side-head h3 { margin: 0 0 12px; font-size: 14px; font-weight: 600; letter-spacing: -0.02em; color: var(--el-text-color-primary); }

.news-list { display: flex; flex-direction: column; gap: 10px; min-height: 120px; }
.news-empty { margin: 0; padding: 40px 0; text-align: center; font-size: 13px; color: var(--el-text-color-secondary); }
.news-card {
  display: flex; gap: 14px; padding: 16px 18px; cursor: pointer;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 18px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  transition: box-shadow 0.2s, transform 0.2s;
  &:hover { transform: translateY(-1px); box-shadow: 0 1px 2px rgba(16, 24, 40, 0.05), 0 22px 46px -26px rgba(16, 24, 40, 0.3); }
  .news-card-body { flex: 1; min-width: 0; h3 { margin: 0 0 6px; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); } .news-summary { margin: 0 0 8px; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; } .news-card-foot { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; } }
  .news-card-cover { width: 96px; height: 72px; border-radius: 8px; object-fit: cover; flex: none; }
}
.news-author { display: inline-flex; align-items: center; gap: 3px; font-size: 12px; font-weight: 600; color: var(--el-color-primary); }
.news-meta { font-size: 12px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }

.hot-list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 8px;
}
.hot-item {
  display: flex; align-items: center; gap: 8px; padding: 7px 4px; border-radius: 10px; cursor: pointer;
  .hot-idx { width: 20px; height: 20px; display: flex; align-items: center; justify-content: center; border-radius: 4px; font-size: 12px; font-weight: 600; background: var(--el-fill-color); color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; &.top { background: var(--el-color-danger); color: var(--el-color-white); } }
  .hot-title { flex: 1; min-width: 0; font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hot-reads { font-size: 11px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); }
}

/* 分页卡片：并入热门卡底部，与左侧列表底边对齐 */
.side-pager {
  flex: 0 0 auto;
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  .pager-tip { margin: 0; font-size: 11.5px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
  :deep(.el-pagination) { justify-content: center; flex-wrap: wrap; row-gap: 6px; max-width: 100%; }
  :deep(.el-pagination.is-background .el-pager li) { border-radius: 9px; }
}

@media (max-width: 900px) { .news-layout { grid-template-columns: 1fr; } .news-side { display: block; } .side-card { height: auto; } }
</style>
