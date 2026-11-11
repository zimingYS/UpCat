<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('views.portal.news.title')" :subtitle="$t('views.portal.news.subtitle')">
      <template #stats>
        <AdminStat :value="articles.length" :label="$t('views.portal.news.title')" />
        <AdminStat :value="filteredArticles.length" label="当前筛选" tone="primary" />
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
          <article v-for="a in filteredArticles" :key="a.id" class="news-card" @click="openArticle(a)">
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

      <!-- 右侧：热门排行 -->
      <aside class="news-side">
        <section class="hot-box">
          <header><h3>{{ $t("views.portal.news.hotRank") }}</h3></header>
          <ol class="hot-list">
            <li v-for="(h, idx) in hotList" :key="h.id" class="hot-item" @click="openArticle(h)">
              <span class="hot-idx" :class="{ top: idx < 3 }">{{ idx + 1 }}</span>
              <span class="hot-title">{{ h.title }}</span>
              <span class="hot-reads">{{ formatViews(h.views_count) }}</span>
            </li>
          </ol>
        </section>
      </aside>
    </div>

    <!-- 文章详情弹窗 -->
    <el-dialog v-model="detailVisible" :title="selected?.title ?? ''" width="720px" top="5vh" @closed="selected = null">
      <template v-if="selected">
        <p class="detail-meta">
          <span class="detail-author"><el-icon><User /></el-icon>{{ $t("views.portal.news.publishedBy", { name: selected.author_name }) }}</span>
          · {{ fmtDate(selected.published_at) }} · {{ formatViews(selected.views_count) }} {{ $t("views.portal.news.readsUnit") }}
        </p>
        <div class="md-content detail-body" v-html="detailHtml" />
        <div v-if="related.length" class="detail-related">
          <h4>{{ $t("views.portal.news.related") }}</h4>
          <button v-for="r in related" :key="r.id" type="button" class="related-item" @click="openArticle(r)">{{ r.title }}</button>
        </div>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { Search, User } from "@element-plus/icons-vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { useI18n } from "vue-i18n";
import MarkdownIt from "markdown-it";
import { articleApi, type Article } from "@/api/article.ts";

const { t } = useI18n();
const md = new MarkdownIt({ html: false, linkify: true, breaks: true });

const loading = ref(false);
const searchKey = ref("");
const activeCat = ref("all");
const articles = ref<Article[]>([]);

const detailVisible = ref(false);
const selected = ref<Article | null>(null);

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
  articles.value.slice().sort((a, b) => b.views_count - a.views_count).slice(0, 6)
);

const detailHtml = computed(() => (selected.value ? md.render(selected.value.content || "") : ""));

const related = computed(() => {
  if (!selected.value) return [];
  return articles.value
    .filter((a) => a.id !== selected.value!.id && a.category === selected.value!.category)
    .slice(0, 3);
});

const fmtDate = (iso: string | null) => (iso ? iso.slice(0, 10) : "—");
const formatViews = (n: number): string => (n >= 10000 ? `${(n / 1000).toFixed(1)}k` : String(n ?? 0));

/** 打开详情并记录一次阅读（阅读量 +1） */
const openArticle = async (a: Article): Promise<void> => {
  selected.value = a;
  detailVisible.value = true;
  try {
    const views = await articleApi.recordRead(a.id);
    a.views_count = views;
  } catch {
    // 计数失败不影响阅读
  }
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
.news-layout { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 12px; }

.news-main { display: flex; flex-direction: column; gap: 12px; min-width: 0; }

/* 右栏随滚动吸附，消除长列表旁的大片空白 */
.news-side { display: flex; flex-direction: column; gap: 14px; align-self: start; position: sticky; top: 0; }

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

.hot-box {
  padding: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  header h3 { margin: 0 0 12px; font-size: 14px; font-weight: 600; letter-spacing: -0.01em; }
}
.hot-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
.hot-item {
  display: flex; align-items: center; gap: 8px; padding: 6px 4px; border-radius: 6px; cursor: pointer;
  .hot-idx { width: 20px; height: 20px; display: flex; align-items: center; justify-content: center; border-radius: 4px; font-size: 12px; font-weight: 600; background: var(--el-fill-color); color: var(--el-text-color-secondary); &.top { background: var(--el-color-danger); color: #fff; } }
  .hot-title { flex: 1; font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hot-reads { font-size: 11px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); }
}

.detail-meta { display: flex; align-items: center; gap: 8px; margin: 0 0 14px; font-size: 13px; color: var(--el-text-color-secondary);
  .detail-author { display: inline-flex; align-items: center; gap: 3px; font-weight: 600; color: var(--el-color-primary); } }

.detail-related { margin-top: 18px; h4 { margin: 0 0 8px; font-size: 13px; font-weight: 600; color: var(--el-text-color-secondary); } .related-item { display: block; width: 100%; text-align: left; padding: 8px 10px; border: 0; border-radius: 8px; background: var(--el-fill-color-light); font: inherit; font-size: 13px; cursor: pointer; margin-bottom: 4px; &:hover { background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); color: var(--el-color-primary); } } }

// Markdown 渲染通用样式（与教师端预览一致）
.md-content {
  font-size: 14px; line-height: 1.8; color: var(--el-text-color-regular); word-break: break-word;
  :deep(h1), :deep(h2), :deep(h3), :deep(h4) { color: var(--el-text-color-primary); margin: 14px 0 8px; line-height: 1.4; }
  :deep(h1) { font-size: 18px; } :deep(h2) { font-size: 16px; } :deep(h3) { font-size: 14.5px; }
  :deep(p) { margin: 8px 0; }
  :deep(ul), :deep(ol) { margin: 8px 0; padding-left: 22px; }
  :deep(blockquote) { margin: 10px 0; padding: 8px 14px; border-left: 3px solid var(--el-color-primary); background: var(--el-color-primary-light-9); border-radius: 0 8px 8px 0; }
  :deep(code) { padding: 1px 6px; border-radius: 5px; background: var(--el-fill-color); font-family: ui-monospace, Menlo, Consolas, monospace; font-size: 12.5px; }
  :deep(table) { border-collapse: collapse; margin: 10px 0; width: 100%;
    th, td { border: 1px solid var(--el-border-color-lighter); padding: 7px 10px; font-size: 13px; text-align: left; }
    th { background: var(--el-fill-color-lighter); font-weight: 600; } }
  :deep(img) { max-width: 100%; border-radius: 8px; }
}

@media (max-width: 900px) { .news-layout { grid-template-columns: 1fr; } }
</style>
