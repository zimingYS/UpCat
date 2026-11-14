<template>
  <div class="admin-shell" v-loading="loading">
    <AdminHero :title="$t('views.teacher.articles.title')" :subtitle="$t('views.teacher.articles.subtitle')">
      <template #actions>
        <el-button type="primary" :icon="Plus" @click="openCreate">{{ $t("views.teacher.articles.publishBtn") }}</el-button>
      </template>

      <template #stats>
        <AdminStat :value="articles.length" :label="$t('views.teacher.articles.stAll')" />
        <AdminStat :value="stats.published" :label="$t('views.teacher.articles.st.published')" tone="ok" />
        <AdminStat :value="countByStatus('draft')" :label="$t('views.teacher.articles.st.draft')" tone="muted" />
        <AdminStat :value="countByStatus('offline')" :label="$t('views.teacher.articles.st.offline')" tone="warn" />
        <AdminStat :value="formatViews(stats.total_views)" label="累计阅读" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left hero-cats">
          <div class="admin-tabs">
            <button
              v-for="cat in catTabs"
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
          <div class="admin-tabs scope-tabs" role="group">
            <button
              type="button"
              class="admin-tab"
              :class="{ 'is-active': !mineOnly }"
              @click="mineOnly = false"
            >
              {{ $t("views.teacher.articles.scope.all") }}<span class="tab-count">{{ articles.length }}</span>
            </button>
            <button
              type="button"
              class="admin-tab"
              :class="{ 'is-active': mineOnly }"
              @click="mineOnly = true"
            >
              {{ $t("views.teacher.articles.scope.mine") }}<span class="tab-count">{{ mineCount }}</span>
            </button>
          </div>
          <el-select v-model="statusFilter" class="admin-field" style="width: 128px">
            <el-option :label="$t('views.teacher.articles.stAll')" value="" />
            <el-option v-for="st in ['published', 'draft', 'offline']" :key="st" :label="$t(`views.teacher.articles.st.${st}`)" :value="st" />
          </el-select>
          <el-input
            v-model="searchKey"
            class="admin-field"
            style="width: 240px"
            :placeholder="$t('views.teacher.articles.search')"
            :prefix-icon="Search"
            clearable
          />
        </div>
      </template>
    </AdminHero>

    <!-- 文章列表 -->
    <div class="admin-surface table-card">
      <div v-if="filteredArticles.length" class="article-rows">
        <div v-for="row in filteredArticles" :key="row.id" class="article-row">
          <img v-if="row.cover_url" :src="row.cover_url" class="row-cover" alt="" />
          <div v-else class="row-cover row-cover-empty">
            <el-icon><Picture /></el-icon>
          </div>
          <div class="row-main">
            <h3 class="row-title">{{ row.title }}</h3>
            <p class="row-summary">{{ row.summary || "—" }}</p>
          </div>
          <span class="row-cat">{{ row.category_name || $t("views.teacher.articles.cat.uncategorized") }}</span>
          <span class="row-reads">{{ formatViews(row.views_count) }}</span>
          <span class="row-status">
            <el-tag :type="statusType(row.status)" size="small" effect="light">{{ statusLabel(row.status) }}</el-tag>
          </span>
          <span class="row-time">{{ fmtTime(row.published_at) }}</span>
          <span class="row-ops">
            <button type="button" class="op" @click="openEdit(row)">{{ $t("views.teacher.articles.op.edit") }}</button>
            <button type="button" class="op" @click="openPreview(row)">{{ $t("views.teacher.articles.op.preview") }}</button>
            <el-dropdown trigger="click" @command="(cmd: string) => handleCommand(cmd, row)">
              <button type="button" class="op">
                {{ $t("views.teacher.articles.op.more") }}<el-icon class="op-arrow"><ArrowDown /></el-icon>
              </button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item v-if="row.status !== 'published'" command="publish">
                    {{ $t("views.teacher.articles.op.publish") }}
                  </el-dropdown-item>
                  <el-dropdown-item v-if="row.status === 'published'" command="offline">
                    {{ $t("views.teacher.articles.op.offline") }}
                  </el-dropdown-item>
                  <el-dropdown-item command="delete" divided>{{ $t("views.teacher.articles.op.delete") }}</el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </span>
        </div>
      </div>
      <p v-else-if="!loading" class="empty-tip">
        {{ mineOnly ? $t("views.teacher.articles.emptyMine") : $t("views.teacher.articles.empty") }}
      </p>
    </div>

    <!-- 发布 / 编辑抽屉 -->
    <el-drawer
      v-model="drawerVisible"
      :title="editingId ? $t('views.teacher.articles.drawer.editTitle') : $t('views.teacher.articles.drawer.createTitle')"
      size="980px"
      :destroy-on-close="true"
      class="publish-drawer"
    >
      <div class="drawer-body">
        <p class="drawer-desc">{{ $t("views.teacher.articles.drawer.desc") }}</p>
        <div class="drawer-grid">
          <!-- 左：表单 -->
          <div class="drawer-form">
            <label class="field-label">{{ $t("views.teacher.articles.drawer.title") }} <i>*</i></label>
            <el-input v-model="form.title" maxlength="60" show-word-limit :placeholder="$t('views.teacher.articles.drawer.titlePh')" />

            <div class="field-row">
              <div class="field-col">
                <label class="field-label">{{ $t("views.teacher.articles.drawer.category") }} <i>*</i></label>
                <el-select v-model="form.category" :placeholder="$t('views.teacher.articles.drawer.categoryPh')" class="w-full">
                  <el-option v-for="cat in categories" :key="cat.slug" :label="cat.name" :value="cat.slug" />
                </el-select>
              </div>
              <div class="field-col field-col-2">
                <label class="field-label">{{ $t("views.teacher.articles.drawer.summary") }}</label>
                <el-input
                  v-model="form.summary"
                  type="textarea"
                  :rows="2"
                  maxlength="200"
                  show-word-limit
                  resize="none"
                  :placeholder="$t('views.teacher.articles.drawer.summaryPh')"
                />
              </div>
            </div>

            <label class="field-label">{{ $t("views.teacher.articles.drawer.content") }}</label>
            <div class="md-editor" :class="{ previewing: editorPreview }">
              <div v-if="!editorPreview" class="md-toolbar">
                <button type="button" title="引用" @click="mdWrap('> ', '')"><el-icon><ChatDotRound /></el-icon></button>
                <button type="button" @click="mdWrap('## ', '')">H1</button>
                <button type="button" @click="mdWrap('### ', '')">H2</button>
                <button type="button" @click="mdWrap('#### ', '')">H3</button>
                <span class="toolbar-divider" />
                <button type="button" title="加粗" @click="mdWrap('**', '**')"><b>B</b></button>
                <button type="button" title="下划线" @click="mdWrap('<u>', '</u>')"><u>U</u></button>
                <button type="button" title="斜体" @click="mdWrap('*', '*')"><i>I</i></button>
                <button type="button" title="删除线" @click="mdWrap('~~', '~~')"><s>S</s></button>
                <span class="toolbar-divider" />
                <button type="button" title="无序列表" @click="mdWrap('- ', '')"><el-icon><List /></el-icon></button>
                <button type="button" title="待办" @click="mdWrap('- [ ] ', '')"><el-icon><Finished /></el-icon></button>
                <span class="toolbar-divider" />
                <button type="button" title="链接" @click="mdInsert('[链接文字](https://)')"><el-icon><Link /></el-icon></button>
                <button type="button" title="图片" @click="mdInsert('![图片描述](https://)')"><el-icon><Picture /></el-icon></button>
                <button type="button" title="表格" @click="mdInsert('| 列1 | 列2 | 列3 |\n| --- | --- | --- |\n| 内容 | 内容 | 内容 |')"><el-icon><Grid /></el-icon></button>
                <button type="button" title="代码" @click="mdWrap('`', '`')"><el-icon><Tickets /></el-icon></button>
                <span class="toolbar-spacer" />
                <button type="button" class="toolbar-toggle" @click="editorPreview = true">
                  <el-icon><View /></el-icon>{{ $t("views.teacher.articles.drawer.preview") }}
                </button>
              </div>
              <div v-else class="md-preview-head">
                <span class="md-preview-tag">{{ $t("views.teacher.articles.drawer.preview") }}</span>
                <button type="button" class="toolbar-toggle" @click="editorPreview = false">
                  <el-icon><EditPen /></el-icon>{{ $t("views.teacher.articles.drawer.edit") }}
                </button>
              </div>
              <el-input
                v-if="!editorPreview"
                ref="contentRef"
                v-model="form.content"
                type="textarea"
                :rows="16"
                resize="vertical"
                class="md-textarea"
                :placeholder="$t('views.teacher.articles.drawer.contentPh')"
              />
              <div v-else class="md-preview md-content" v-html="renderedContent" />
            </div>
          </div>

          <!-- 右：封面 + 发布说明 -->
          <div class="drawer-side">
            <section class="side-card">
              <h4>{{ $t("views.teacher.articles.drawer.cover") }}</h4>
              <div class="cover-box" :class="{ filled: !!form.cover_url }" @click="coverInputRef?.click()">
                <img v-if="form.cover_url" :src="form.cover_url" alt="" />
                <template v-else>
                  <el-icon class="cover-icon"><UploadFilled /></el-icon>
                  <span class="cover-text">{{ $t("views.teacher.articles.drawer.coverUpload") }}</span>
                </template>
              </div>
              <input
                ref="coverInputRef"
                type="file"
                accept="image/jpeg,image/png,image/gif,image/bmp,image/webp"
                class="cover-file"
                @change="handleCoverFile"
              />
              <el-input v-model="form.cover_url" :placeholder="$t('views.teacher.articles.drawer.coverUrl')" clearable />
              <button type="button" class="cover-recommend" @click="useRecommendCover">
                {{ $t("views.teacher.articles.drawer.coverRecommend") }}
              </button>
              <p class="side-tip">{{ $t("views.teacher.articles.drawer.coverTip") }}</p>
            </section>

            <section class="side-card">
              <h4>{{ $t("views.teacher.articles.drawer.notes") }}</h4>
              <ul class="notes-list">
                <li>{{ $t("views.teacher.articles.drawer.note1") }}</li>
                <li>{{ $t("views.teacher.articles.drawer.note2") }}</li>
                <li>{{ $t("views.teacher.articles.drawer.note3") }}</li>
                <li>{{ $t("views.teacher.articles.drawer.note4") }}</li>
              </ul>
            </section>

            <section class="side-card author-card">
              <h4>{{ $t("views.teacher.articles.drawer.author") }}</h4>
              <p class="author-line">
                <el-icon><User /></el-icon>
                {{ userStore.displayName || userStore.loginName || "—" }}
              </p>
            </section>
          </div>
        </div>
      </div>
      <template #footer>
        <div class="drawer-footer">
          <el-button @click="drawerVisible = false">{{ $t("views.teacher.articles.drawer.cancel") }}</el-button>
          <el-button v-if="!editingId || editingStatus === 'draft'" :loading="saving" @click="submit(false)">
            {{ $t("views.teacher.articles.drawer.saveDraft") }}
          </el-button>
          <el-button type="primary" :loading="saving" @click="submit(true)">
            {{ editingId && editingStatus === "published" ? $t("views.teacher.articles.drawer.save") : $t("views.teacher.articles.drawer.publish") }}
          </el-button>
        </div>
      </template>
    </el-drawer>

    <!-- 预览弹窗 -->
    <el-dialog v-model="previewVisible" :title="$t('views.teacher.articles.previewTitle')" width="680px" top="6vh">
      <template v-if="previewing">
        <h2 class="preview-title">{{ previewing.title }}</h2>
        <p class="preview-meta">
          <span class="preview-author">{{ $t("views.teacher.articles.authorLabel") }}：{{ previewing.author_name }}</span>
          · {{ fmtTime(previewing.published_at) }} · {{ formatViews(previewing.views_count) }} {{ $t("views.portal.news.readsUnit") }}
        </p>
        <div class="md-content preview-content" v-html="previewHtml" />
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { useI18n } from "vue-i18n";
import MarkdownIt from "markdown-it";
import {
  ArrowDown,
  ChatDotRound,
  EditPen,
  Finished,
  Grid,
  Link,
  List,
  Picture,
  Plus,
  Search,
  Tickets,
  UploadFilled,
  User,
  View
} from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { articleApi, type Article, type ArticleStats } from "@/api/article.ts";
import { tagApi } from "@/api/tag.ts";
import useUserStore from "@/stores/modules/user.ts";

const { t } = useI18n();
const userStore = useUserStore();
const loading = ref(false);
const saving = ref(false);
const searchKey = ref("");
const activeCat = ref("all");
const statusFilter = ref("");
/** 只看「我发布的」：教师端默认可见全部文章，勾选后按 author_id 收窄到当前账号 */
const mineOnly = ref(false);
const articles = ref<Article[]>([]);
const categories = ref<{ slug: string; name: string }[]>([]);
const stats = ref<ArticleStats>({ total: 0, published: 0, draft: 0, offline: 0, total_views: 0 });

const md = new MarkdownIt({ html: false, linkify: true, breaks: true });

/** 固定四类 Tab（与 tags(kind='article_category') 字典一致），未分类计入全部 */
const CATEGORY_KEYS = ["employ", "postgrad", "abroad", "guide"] as const;

/** 当前身份发布过的文章（用于「我发布的」计数与筛选） */
const mineArticles = computed(() => {
  const uid = userStore.userId;
  return uid ? articles.value.filter((a) => a.author_id === uid) : [];
});
const mineCount = computed(() => mineArticles.value.length);

/** 「我发布的」作用域内的文章：分类 tab 计数与列表都基于它，切到「我发布的」后计数同步收窄 */
const scopedArticles = computed(() => (mineOnly.value ? mineArticles.value : articles.value));

const catTabs = computed(() => [
  { key: "all", label: t("views.teacher.articles.cat.all"), count: scopedArticles.value.length },
  ...CATEGORY_KEYS.map((key) => ({
    key,
    label: t(`views.teacher.articles.cat.${key}`),
    count: scopedArticles.value.filter((a) => a.category === key).length
  })),
  {
    key: "uncategorized",
    label: t("views.teacher.articles.cat.uncategorized"),
    count: scopedArticles.value.filter((a) => !a.category).length
  }
]);

const filteredArticles = computed(() => {
  let list = scopedArticles.value.slice();
  if (activeCat.value === "uncategorized") list = list.filter((a) => !a.category);
  else if (activeCat.value !== "all") list = list.filter((a) => a.category === activeCat.value);
  if (statusFilter.value) list = list.filter((a) => a.status === statusFilter.value);
  if (searchKey.value) {
    const k = searchKey.value.toLowerCase();
    list = list.filter((a) => a.title.toLowerCase().includes(k) || a.summary.toLowerCase().includes(k));
  }
  return list.sort((a, b) => (b.published_at ?? b.created_at).localeCompare(a.published_at ?? a.created_at));
});

const countByStatus = (s: string): number => articles.value.filter((a) => a.status === s).length;

const statusLabel = (s: string) => t(`views.teacher.articles.st.${s}`);
const statusType = (s: string): "success" | "warning" | "info" =>
  s === "published" ? "success" : s === "draft" ? "warning" : "info";

const formatViews = (n: number): string => (n >= 10000 ? `${(n / 1000).toFixed(1)}k` : String(n ?? 0));
const fmtTime = (iso: string | null) => (iso ? iso.replace("T", " ").slice(0, 16) : "—");

// ---- 抽屉表单 ----
const drawerVisible = ref(false);
const editingId = ref<string | null>(null);
const editingStatus = ref<string>("draft");
const editorPreview = ref(false);
const contentRef = ref<InstanceType<typeof import("element-plus")["ElInput"]> | null>(null);
const coverInputRef = ref<HTMLInputElement | null>(null);
const form = reactive({
  title: "",
  summary: "",
  content: "",
  cover_url: "",
  category: ""
});

const renderedContent = computed(() => md.render(form.content || ""));

const useRecommendCover = (): void => {
  const cat = form.category || "guide";
  form.cover_url = `https://picsum.photos/seed/upcat-${cat}/640/360`;
};

/** 本地选择封面图 → 转 dataURL 预览（>5MB 拒绝） */
const handleCoverFile = (event: Event): void => {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  if (file.size > 5 * 1024 * 1024) {
    ElMessage.warning(t("views.teacher.articles.drawer.coverTip"));
    input.value = "";
    return;
  }
  const reader = new FileReader();
  reader.onload = () => {
    form.cover_url = String(reader.result ?? "");
  };
  reader.readAsDataURL(file);
  input.value = "";
};

/** Markdown 工具栏：在光标处包裹/插入语法 */
const mdWrap = (prefix: string, suffix: string): void => {
  const el = contentRef.value?.textarea as HTMLTextAreaElement | undefined;
  if (!el) return;
  const start = el.selectionStart ?? 0;
  const end = el.selectionEnd ?? 0;
  const selected = form.content.slice(start, end);
  const lineStart = form.content.lastIndexOf("\n", start - 1) + 1;
  const blockPrefix = start === lineStart ? prefix : `\n${prefix}`;
  form.content =
    form.content.slice(0, start) + blockPrefix + selected + suffix + form.content.slice(end);
  requestAnimationFrame(() => {
    el.focus();
    const pos = start + blockPrefix.length + selected.length;
    el.setSelectionRange(pos, pos);
  });
};

const mdInsert = (snippet: string): void => {
  const el = contentRef.value?.textarea as HTMLTextAreaElement | undefined;
  if (!el) {
    form.content += snippet;
    return;
  }
  const pos = el.selectionEnd ?? form.content.length;
  form.content = form.content.slice(0, pos) + snippet + form.content.slice(pos);
  requestAnimationFrame(() => {
    el.focus();
    const next = pos + snippet.length;
    el.setSelectionRange(next, next);
  });
};

const resetForm = (): void => {
  form.title = "";
  form.summary = "";
  form.content = "";
  form.cover_url = "";
  form.category = "";
  editorPreview.value = false;
};

const openCreate = (): void => {
  editingId.value = null;
  editingStatus.value = "draft";
  resetForm();
  if (categories.value.length === 1) form.category = categories.value[0]?.slug ?? "";
  drawerVisible.value = true;
};

const openEdit = (row: Article): void => {
  editingId.value = row.id;
  editingStatus.value = row.status;
  form.title = row.title;
  form.summary = row.summary;
  form.content = row.content;
  form.cover_url = row.cover_url ?? "";
  form.category = row.category ?? "";
  editorPreview.value = false;
  drawerVisible.value = true;
};

const validate = (publish: boolean): boolean => {
  if (!form.title.trim()) {
    ElMessage.warning(t("views.teacher.articles.needTitle"));
    return false;
  }
  if (!form.category) {
    ElMessage.warning(t("views.teacher.articles.needCategory"));
    return false;
  }
  if (!form.content.trim()) {
    ElMessage.warning(t("views.teacher.articles.needContent"));
    return false;
  }
  if (publish && form.content.trim().length < 40) {
    ElMessage.warning(t("views.teacher.articles.needLen"));
    return false;
  }
  return true;
};

const submit = async (publish: boolean): Promise<void> => {
  if (!validate(publish)) return;
  saving.value = true;
  try {
    const payload = {
      title: form.title.trim(),
      summary: form.summary.trim(),
      content: form.content,
      cover_url: form.cover_url.trim() || null,
      category: form.category || undefined
    };
    if (editingId.value) {
      await articleApi.update("teacher", editingId.value, payload);
      if (publish && editingStatus.value === "draft") {
        await articleApi.publish("teacher", editingId.value);
        ElMessage.success(t("views.teacher.articles.publishedMsg"));
      } else {
        ElMessage.success(t("views.teacher.articles.savedMsg"));
      }
    } else {
      await articleApi.create("teacher", { ...payload, publish });
      ElMessage.success(publish ? t("views.teacher.articles.publishedMsg") : t("views.teacher.articles.savedDraftMsg"));
    }
    drawerVisible.value = false;
    await reload();
  } catch {
    // 拦截器已提示
  } finally {
    saving.value = false;
  }
};

// ---- 行操作 ----
const handleCommand = async (cmd: string, row: Article): Promise<void> => {
  if (cmd === "publish") {
    try {
      await ElMessageBox.confirm(
        t("views.teacher.articles.publishConfirm", { t: row.title }),
        t("views.teacher.articles.op.publish"),
        { type: "warning", confirmButtonText: t("views.teacher.articles.op.publish"), cancelButtonText: t("views.teacher.articles.drawer.cancel") }
      );
    } catch {
      return;
    }
    try {
      await articleApi.publish("teacher", row.id);
      ElMessage.success(t("views.teacher.articles.publishedMsg"));
      await reload();
    } catch {
      // 拦截器已提示
    }
  } else if (cmd === "offline") {
    try {
      await ElMessageBox.confirm(
        t("views.teacher.articles.offlineConfirm", { t: row.title }),
        t("views.teacher.articles.op.offline"),
        { type: "warning", confirmButtonText: t("views.teacher.articles.op.offline"), cancelButtonText: t("views.teacher.articles.drawer.cancel") }
      );
    } catch {
      return;
    }
    try {
      await articleApi.offline("teacher", row.id);
      ElMessage.success(t("views.teacher.articles.offlinedMsg"));
      await reload();
    } catch {
      // 拦截器已提示
    }
  } else if (cmd === "delete") {
    try {
      await ElMessageBox.confirm(
        t("views.teacher.articles.deleteConfirm", { t: row.title }),
        t("views.teacher.articles.op.delete"),
        { type: "error", confirmButtonText: t("views.teacher.articles.op.delete"), cancelButtonText: t("views.teacher.articles.drawer.cancel") }
      );
    } catch {
      return;
    }
    try {
      await articleApi.remove("teacher", row.id);
      ElMessage.success(t("views.teacher.articles.deletedMsg"));
      await reload();
    } catch {
      // 拦截器已提示
    }
  }
};

// ---- 预览 ----
const previewVisible = ref(false);
const previewing = ref<Article | null>(null);
const previewHtml = computed(() => (previewing.value ? md.render(previewing.value.content || "") : ""));
const openPreview = (row: Article): void => {
  previewing.value = row;
  previewVisible.value = true;
};

const reload = async (): Promise<void> => {
  loading.value = true;
  try {
    const [res, stat] = await Promise.all([
      articleApi.list("teacher", { page_size: 100 }),
      articleApi.stats("teacher").catch(() => stats.value)
    ]);
    articles.value = res.items ?? [];
    stats.value = stat;
  } catch {
    articles.value = [];
  } finally {
    loading.value = false;
  }
};

onMounted(async () => {
  try {
    const tags = await tagApi.list(false, "article_category");
    categories.value = tags.map((tag) => ({ slug: tag.slug, name: tag.name }));
  } catch {
    categories.value = [];
  }
  await reload();
});
</script>

<style lang="scss" scoped>
/* 分类 chips：横向滚动，避免多分类把工具行撑高换行 */
.scope-tabs {
  flex: none;
}
.hero-cats {
  min-width: 0; overflow: hidden;
  .admin-tabs {
    max-width: 100%; overflow-x: auto; padding-bottom: 3px;
    &::-webkit-scrollbar { height: 3px; }
    &::-webkit-scrollbar-thumb { border-radius: 2px; background: var(--el-border-color); }
  }
}

.table-card {
  padding: 6px 0; overflow-y: auto;
  .empty-tip { margin: 0; padding: 48px 0; text-align: center; font-size: 13px; color: var(--el-text-color-secondary); }
}
.article-rows { display: flex; flex-direction: column; }
.article-row {
  display: flex; align-items: center; gap: 14px; padding: 13px 20px; border-bottom: 1px solid var(--el-border-color-lighter);
  &:last-child { border-bottom: 0; }
  &:hover { background: var(--el-fill-color-lighter); }
}
.row-cover {
  width: 64px; height: 40px; border-radius: 6px; object-fit: cover; flex: none; background: var(--el-fill-color);
}
.row-cover-empty {
  display: flex; align-items: center; justify-content: center; color: var(--el-text-color-placeholder); font-size: 18px;
}
.row-main { flex: 1; min-width: 0;
  .row-title { margin: 0 0 3px; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row-summary { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
}
.row-cat { width: 76px; flex: none; font-size: 12px; color: var(--el-color-primary); text-align: center; }
.row-reads { width: 56px; flex: none; font-size: 12.5px; color: var(--el-text-color-regular); text-align: center; font-variant-numeric: tabular-nums; }
.row-status { width: 72px; flex: none; text-align: center; }
.row-time { width: 130px; flex: none; font-size: 12.5px; color: var(--el-text-color-secondary); text-align: center; font-variant-numeric: tabular-nums; }
.row-ops { display: flex; align-items: center; gap: 2px; flex: none;
  .op { display: inline-flex; align-items: center; gap: 2px; padding: 4px 8px; border: 0; background: transparent; font: inherit; font-size: 12.5px; color: var(--el-color-primary); cursor: pointer; border-radius: 6px;
    &:hover { background: var(--el-color-primary-light-9); } }
  .op-arrow { font-size: 12px; }
}

// ---- 抽屉 ----
.drawer-body { display: flex; flex-direction: column; gap: 12px; }
.drawer-desc { margin: 0; font-size: 13px; color: var(--el-text-color-secondary); }
.drawer-grid { display: grid; grid-template-columns: 1fr 264px; gap: 20px; align-items: start; }
.drawer-form { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
.field-label { font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); i { color: var(--el-color-danger); font-style: normal; margin-left: 2px; } }
.field-row { display: grid; grid-template-columns: 220px 1fr; gap: 16px; }
.field-col { display: flex; flex-direction: column; gap: 8px; }

.md-editor {
  border: 1px solid var(--el-border-color); border-radius: 10px; overflow: hidden;
  &:focus-within { border-color: var(--el-color-primary); }
  &.previewing { display: flex; flex-direction: column; }
}
.md-toolbar {
  display: flex; align-items: center; gap: 2px; padding: 6px 10px; border-bottom: 1px solid var(--el-border-color-lighter);
  background: var(--el-fill-color-lighter); flex-wrap: wrap;
  button {
    display: inline-flex; align-items: center; justify-content: center; min-width: 28px; height: 28px; padding: 0 6px;
    border: 0; border-radius: 6px; background: transparent; color: var(--el-text-color-regular); font: inherit; font-size: 12.5px; cursor: pointer;
    &:hover { background: var(--el-fill-color); color: var(--el-color-primary); }
  }
  .toolbar-divider { width: 1px; height: 16px; background: var(--el-border-color); margin: 0 6px; }
  .toolbar-spacer { flex: 1; }
  .toolbar-toggle { color: var(--el-color-primary); font-weight: 600; gap: 4px; }
}
.md-preview-head {
  display: flex; align-items: center; justify-content: space-between; padding: 6px 10px;
  border-bottom: 1px solid var(--el-border-color-lighter); background: var(--el-fill-color-lighter);
  .md-preview-tag { font-size: 12.5px; font-weight: 600; color: var(--el-color-primary); }
}
.md-textarea {
  :deep(.el-textarea__inner) {
    border-radius: 0; border: 0; box-shadow: none; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    font-size: 13px; line-height: 1.7;
  }
}
.md-preview-head .toolbar-toggle {
  display: inline-flex; align-items: center; gap: 4px; padding: 4px 10px; border: 0; border-radius: 6px;
  background: transparent; font: inherit; font-size: 12.5px; color: var(--el-color-primary); font-weight: 600; cursor: pointer;
  &:hover { background: var(--el-fill-color); }
}

.drawer-side { display: flex; flex-direction: column; gap: 14px; }
.side-card {
  border: 1px solid var(--el-border-color-light); border-radius: 12px; padding: 14px;
  h4 { margin: 0 0 10px; font-size: 13.5px; font-weight: 700; color: var(--el-text-color-primary); }
}
.cover-box {
  display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px;
  height: 150px; border: 1px dashed var(--el-border-color); border-radius: 10px; margin-bottom: 10px;
  cursor: pointer; overflow: hidden; background: var(--el-fill-color-lighter);
  &:hover { border-color: var(--el-color-primary); }
  &.filled { border-style: solid; }
  img { width: 100%; height: 100%; object-fit: cover; }
  .cover-icon { font-size: 26px; color: var(--el-text-color-placeholder); }
  .cover-text { font-size: 12px; color: var(--el-text-color-secondary); text-align: center; padding: 0 12px; }
}
.cover-file { display: none; }
.cover-recommend {
  width: 100%; margin-top: 10px; padding: 7px 0; border: 1px solid var(--el-border-color); border-radius: 8px;
  background: var(--el-bg-color); font: inherit; font-size: 12.5px; color: var(--el-text-color-regular); cursor: pointer;
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
}
.side-tip { margin: 10px 0 0; font-size: 11.5px; line-height: 1.6; color: var(--el-text-color-secondary); }
.notes-list { margin: 0; padding-left: 16px; display: flex; flex-direction: column; gap: 8px;
  li { font-size: 12.5px; line-height: 1.6; color: var(--el-text-color-regular); } }
.author-card .author-line { display: flex; align-items: center; gap: 6px; margin: 0; font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }

.drawer-footer { display: flex; justify-content: flex-end; gap: 10px; }

// ---- 预览 ----
.preview-title { margin: 0 0 8px; font-size: 20px; font-weight: 700; color: var(--el-text-color-primary); }
.preview-meta { margin: 0 0 16px; font-size: 13px; color: var(--el-text-color-secondary);
  .preview-author { color: var(--el-color-primary); font-weight: 600; } }
.preview-content { max-height: 58vh; overflow-y: auto; border: 1px solid var(--el-border-color-lighter); border-radius: 10px; padding: 18px; }

// Markdown 渲染通用样式
.md-content {
  font-size: 13.5px; line-height: 1.75; color: var(--el-text-color-regular); word-break: break-word;
  :deep(h1), :deep(h2), :deep(h3), :deep(h4) { color: var(--el-text-color-primary); margin: 14px 0 8px; line-height: 1.4; }
  :deep(h1) { font-size: 18px; } :deep(h2) { font-size: 16px; } :deep(h3) { font-size: 14.5px; }
  :deep(p) { margin: 8px 0; }
  :deep(ul), :deep(ol) { margin: 8px 0; padding-left: 22px; }
  :deep(blockquote) { margin: 10px 0; padding: 8px 14px; border-left: 3px solid var(--el-color-primary); background: var(--el-color-primary-light-9); border-radius: 0 8px 8px 0; color: var(--el-text-color-regular); }
  :deep(code) { padding: 1px 6px; border-radius: 5px; background: var(--el-fill-color); font-family: ui-monospace, Menlo, Consolas, monospace; font-size: 12.5px; }
  :deep(table) { border-collapse: collapse; margin: 10px 0; width: 100%;
    th, td { border: 1px solid var(--el-border-color-lighter); padding: 7px 10px; font-size: 13px; text-align: left; }
    th { background: var(--el-fill-color-lighter); font-weight: 600; } }
  :deep(img) { max-width: 100%; border-radius: 8px; }
}
</style>
