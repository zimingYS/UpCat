<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="article?.title ?? $t('views.portal.news.detail.loading')" :subtitle="$t('views.portal.news.subtitle')">
      <template #actions>
        <el-button :icon="Back" @click="goBack">{{ $t("views.portal.news.detail.back") }}</el-button>
      </template>
      <template #stats>
        <AdminStat :value="catLabel(article?.category)" :label="$t('views.portal.news.detail.category')" tone="primary" />
        <AdminStat :value="formatViews(article?.views_count ?? 0)" :label="$t('views.portal.news.readsUnit')" />
        <AdminStat :value="fmtDate(article?.published_at)" :label="$t('views.portal.news.detail.publishedAt')" />
      </template>
    </AdminHero>

    <div v-loading="loading" class="news-detail-layout">
      <!-- 主区：文章正文 -->
      <section class="news-detail-main">
        <p v-if="loadError" class="news-detail-empty">{{ $t("views.portal.news.detail.notFound") }}</p>
        <article v-else class="news-article-card">
          <header class="news-article-head">
            <h2>{{ article?.title }}</h2>
            <p class="news-article-meta">
              <span class="news-article-author"><el-icon><User /></el-icon>{{ $t("views.portal.news.publishedBy", { name: article?.author_name ?? "" }) }}</span>
              <span>· {{ fmtDate(article?.published_at) }}</span>
              <span>· {{ formatViews(article?.views_count ?? 0) }} {{ $t("views.portal.news.readsUnit") }}</span>
            </p>
          </header>
          <img v-if="article?.cover_url" :src="article.cover_url" class="news-article-cover" alt="" />
          <div class="md-content" v-html="contentHtml" />
        </article>
      </section>

      <!-- 右侧：相关阅读 -->
      <aside class="news-detail-side">
        <section v-if="related.length" class="related-box">
          <header><h3>{{ $t("views.portal.news.related") }}</h3></header>
          <button v-for="r in related" :key="r.id" type="button" class="related-item" @click="openRelated(r.id)">
            <span class="related-title">{{ r.title }}</span>
            <span class="related-meta">{{ fmtDate(r.published_at) }} · {{ formatViews(r.views_count) }} {{ $t("views.portal.news.readsUnit") }}</span>
          </button>
        </section>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from "vue";
import { useRouter, useRoute } from "vue-router";
import { Back, User } from "@element-plus/icons-vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { useI18n } from "vue-i18n";
import MarkdownIt from "markdown-it";
import { articleApi, type Article } from "@/api/article.ts";

const { t } = useI18n();
const router = useRouter();
const route = useRoute();
const md = new MarkdownIt({ html: false, linkify: true, breaks: true });

const loading = ref(false);
const loadError = ref(false);
const article = ref<Article | null>(null);
const related = ref<Article[]>([]);

/** 分类文案与列表页共用 tags(kind='article_category') 字典 */
const CAT_I18N: Record<string, string> = {
  employ: "views.portal.news.cat.jiuye",
  postgrad: "views.portal.news.cat.kaoyan",
  abroad: "views.portal.news.cat.liuxue",
  guide: "views.portal.news.cat.jiuye"
};

const catLabel = (c: string | null | undefined): string => {
  if (!c) return t("views.portal.news.cat.all");
  return t(CAT_I18N[c] ?? "views.portal.news.cat.all");
};

const contentHtml = computed(() => (article.value ? md.render(article.value.content || "") : ""));

const fmtDate = (iso: string | null | undefined) => (iso ? iso.slice(0, 10) : "—");
const formatViews = (n: number): string => (n >= 10000 ? `${(n / 1000).toFixed(1)}k` : String(n ?? 0));

/** 返回资讯中心：只在「上一页就是列表」时才后退，否则直接跳列表，
 *  避免从「相关阅读」连续跳转后按返回退到的是上一篇详情。 */
const goBack = (): void => {
  const back = (window.history.state?.back ?? "") as string;
  const backPath = (back.split("?")[0] ?? "").replace(/\/+$/, "");
  if (backPath === "/news") router.back();
  else router.push({ name: "news" });
};

/** 相关阅读跳转：同一路由换参数，由下方 watch 触发重新加载 */
const openRelated = (id: string): void => {
  if (id === String(route.params.id ?? "")) return;
  router.push({ name: "newsDetail", params: { id } });
};

/** 详情页在 /news/:id 之间复用组件，换文章时把主区滚回顶部 */
const scrollToTop = (): void => {
  document.querySelector<HTMLElement>(".layout-main")?.scrollTo({ top: 0 });
};

const loadRelated = async (current: Article): Promise<void> => {
  try {
    const res = await articleApi.publishedList({ page_size: 50 });
    // 加载期间已切到别的文章，丢弃过期结果
    if (article.value?.id !== current.id) return;
    const items = res.items ?? [];
    related.value = items
      .filter((a) => a.id !== current.id && a.category === current.category)
      .slice(0, 5);
    // 同分类不足时用最新文章补位
    if (related.value.length < 3) {
      const fill = items.filter(
        (a) => a.id !== current.id && !related.value.some((r) => r.id === a.id)
      );
      related.value = [...related.value, ...fill.slice(0, 5 - related.value.length)];
    }
  } catch {
    related.value = [];
  }
};

/** 请求序号：快速连续切换文章时只认最后一次，避免旧响应覆盖新内容 */
let loadSeq = 0;

const loadArticle = async (id: string): Promise<void> => {
  if (!id) {
    article.value = null;
    related.value = [];
    loadError.value = true;
    return;
  }
  const seq = ++loadSeq;
  loading.value = true;
  loadError.value = false;
  try {
    const data = await articleApi.publishedDetail(id);
    if (seq !== loadSeq) return;
    article.value = data;
    void loadRelated(data);
    // 记录一次阅读（阅读量 +1，失败不影响展示）
    try {
      const views = await articleApi.recordRead(id);
      if (seq === loadSeq && article.value) article.value.views_count = views;
    } catch {
      /* ignore */
    }
  } catch {
    if (seq !== loadSeq) return;
    article.value = null;
    related.value = [];
    loadError.value = true;
  } finally {
    if (seq === loadSeq) loading.value = false;
  }
};

onMounted(() => {
  void loadArticle(String(route.params.id ?? ""));
  scrollToTop();
});

// 相关阅读 / 浏览器前进后退都会走到这里：参数变化即重新加载
watch(
  () => route.params.id,
  (newId, oldId) => {
    if (!newId || String(newId) === String(oldId)) return;
    scrollToTop();
    void loadArticle(String(newId));
  }
);
</script>

<style lang="scss" scoped>
.news-detail-layout { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 12px; }
.news-detail-side { display: flex; flex-direction: column; gap: 14px; align-self: start; position: sticky; top: 0; }

.news-detail-empty { margin: 0; padding: 60px 0; text-align: center; font-size: 13px; color: var(--el-text-color-secondary); }

.news-article-card {
  padding: 26px 30px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.news-article-head {
  h2 { margin: 0 0 10px; font-size: 21px; font-weight: 700; line-height: 1.35; color: var(--el-text-color-primary); letter-spacing: -0.01em; }
}
.news-article-meta { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; margin: 0 0 16px; font-size: 13px; color: var(--el-text-color-secondary);
  .news-article-author { display: inline-flex; align-items: center; gap: 3px; font-weight: 600; color: var(--el-color-primary); } }
.news-article-cover { width: 100%; max-height: 360px; object-fit: cover; border-radius: 14px; margin-bottom: 18px; }

.related-box {
  padding: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  header h3 { margin: 0 0 12px; font-size: 14px; font-weight: 600; letter-spacing: -0.01em; }
}
.related-item {
  display: flex; flex-direction: column; gap: 3px; width: 100%; text-align: left; padding: 9px 10px;
  border: 0; border-radius: 10px; background: transparent; font: inherit; cursor: pointer; margin-bottom: 2px;
  .related-title { font-size: 13px; font-weight: 500; color: var(--el-text-color-primary); line-height: 1.4; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .related-meta { font-size: 11px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); .related-title { color: var(--el-color-primary); } }
}

// Markdown 富文本正文（与项目通用 .md-content 规范一致）
.md-content {
  font-size: 14px; line-height: 1.8; color: var(--el-text-color-regular); word-break: break-word;
  :deep(h1), :deep(h2), :deep(h3), :deep(h4) { color: var(--el-text-color-primary); margin: 14px 0 8px; line-height: 1.4; }
  :deep(h1) { font-size: 18px; } :deep(h2) { font-size: 16px; } :deep(h3) { font-size: 14.5px; }
  :deep(p) { margin: 8px 0; }
  :deep(ul), :deep(ol) { margin: 8px 0; padding-left: 22px; }
  :deep(blockquote) { margin: 10px 0; padding: 8px 14px; border-left: 3px solid var(--el-color-primary); background: var(--el-color-primary-light-9); border-radius: 0 8px 8px 0; }
  :deep(code) { padding: 1px 6px; border-radius: 5px; background: var(--el-fill-color); font-family: ui-monospace, Menlo, Consolas, monospace; font-size: 12.5px; }
  :deep(pre) { margin: 10px 0; padding: 10px 12px; border-radius: 10px; background: var(--el-fill-color-light); overflow-x: auto; code { background: transparent; padding: 0; } }
  :deep(table) { border-collapse: collapse; margin: 10px 0; width: 100%;
    th, td { border: 1px solid var(--el-border-color-lighter); padding: 7px 10px; font-size: 13px; text-align: left; }
    th { background: var(--el-fill-color-lighter); font-weight: 600; } }
  :deep(img) { max-width: 100%; border-radius: 8px; }
}

@media (max-width: 900px) { .news-detail-layout { grid-template-columns: 1fr; } }
</style>
