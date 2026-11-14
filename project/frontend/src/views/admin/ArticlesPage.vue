<template>
  <div class="admin-shell" v-loading="loading">
    <AdminHero title="资讯文章" subtitle="撰写并发布学生端资讯，支持草稿、预览、发布与下架">
      <template #actions>
        <el-button type="primary" :icon="Plus" @click="openCreate">新建文章</el-button>
      </template>

      <template #stats>
        <AdminStat :value="stats.total" label="文章总数" />
        <AdminStat :value="stats.published" label="已发布" tone="ok" />
        <AdminStat :value="countByStatus('draft')" label="草稿" tone="muted" />
        <AdminStat :value="countByStatus('offline')" label="已下架" tone="warn" />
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
          <el-select v-model="statusFilter" class="admin-field" style="width: 128px">
            <el-option label="全部状态" value="" />
            <el-option label="已发布" value="published" />
            <el-option label="草稿" value="draft" />
            <el-option label="已下架" value="offline" />
          </el-select>
          <el-input
            v-model="searchKey"
            class="admin-field"
            style="width: 240px"
            placeholder="搜索标题 / 摘要"
            :prefix-icon="Search"
            clearable
          />
        </div>
      </template>
    </AdminHero>

    <!-- 文章列表：抽屉卡片行 -->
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
          <span class="row-cat">{{ row.category_name || "未分类" }}</span>
          <span class="row-author">{{ row.author_name || "—" }}</span>
          <span class="row-reads">{{ formatViews(row.views_count) }}</span>
          <span class="row-status">
            <el-tag :type="statusType(row.status)" size="small" effect="light">{{ statusLabel(row.status) }}</el-tag>
          </span>
          <span class="row-time">{{ fmtTime(row.published_at) }}</span>
          <span class="row-ops">
            <button type="button" class="op" @click="openEdit(row)">编辑</button>
            <button type="button" class="op" @click="openPreview(row)">预览</button>
            <el-dropdown trigger="click" @command="(cmd: string) => handleCommand(cmd, row)">
              <button type="button" class="op">
                更多<el-icon class="op-arrow"><ArrowDown /></el-icon>
              </button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item v-if="row.status !== 'published'" command="publish">发布</el-dropdown-item>
                  <el-dropdown-item v-if="row.status === 'published'" command="offline">下架</el-dropdown-item>
                  <el-dropdown-item command="delete" divided>删除</el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </span>
        </div>
      </div>
      <p v-else-if="!loading" class="empty-tip">暂无文章，点右上角「新建文章」开始创作。</p>
    </div>

    <!-- 新建 / 编辑抽屉 -->
    <el-drawer
      v-model="drawerVisible"
      :title="editingId ? '编辑文章' : '新建文章'"
      size="980px"
      :destroy-on-close="true"
      class="publish-drawer"
    >
      <div class="drawer-body">
        <p class="drawer-desc">正文支持 Markdown：标题、列表、表格与代码块；封面可选本地上传或 URL。</p>
        <div class="drawer-grid">
          <!-- 左：表单 -->
          <div class="drawer-form">
            <label class="field-label">标题 <i>*</i></label>
            <el-input v-model="form.title" maxlength="60" show-word-limit placeholder="例如：秋招行动指南：会前筛选、现场投递" />

            <div class="field-row">
              <div class="field-col">
                <label class="field-label">分类 <i>*</i></label>
                <el-select v-model="form.category" placeholder="选择文章分类" class="w-full">
                  <el-option v-for="cat in categories" :key="cat.slug" :label="cat.name" :value="cat.slug" />
                </el-select>
              </div>
              <div class="field-col field-col-2">
                <label class="field-label">摘要</label>
                <el-input
                  v-model="form.summary"
                  type="textarea"
                  :rows="2"
                  maxlength="200"
                  show-word-limit
                  resize="none"
                  placeholder="留空时自动取正文前 60 字"
                />
              </div>
            </div>

            <label class="field-label">正文</label>
            <div class="md-editor" :class="{ previewing: editorPreview }">
              <div v-if="!editorPreview" class="md-toolbar">
                <button type="button" title="引用" @click="mdWrap('> ', '')"><el-icon><ChatDotRound /></el-icon></button>
                <button type="button" @click="mdWrap('## ', '')">H1</button>
                <button type="button" @click="mdWrap('### ', '')">H2</button>
                <button type="button" @click="mdWrap('#### ', '')">H3</button>
                <span class="toolbar-divider" />
                <button type="button" title="加粗" @click="mdWrap('**', '**')"><b>B</b></button>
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
                  <el-icon><View /></el-icon>预览
                </button>
              </div>
              <div v-else class="md-preview-head">
                <span class="md-preview-tag">预览</span>
                <button type="button" class="toolbar-toggle" @click="editorPreview = false">
                  <el-icon><EditPen /></el-icon>编辑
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
                placeholder="支持 Markdown：## 标题、- 列表、**粗体**、| 表格 |"
              />
              <div v-else class="md-preview md-content" v-html="renderedContent" />
            </div>
          </div>

          <!-- 右：封面 + 说明 -->
          <div class="drawer-side">
            <section class="side-card">
              <h4>封面</h4>
              <div class="cover-box" :class="{ filled: !!form.cover_url }" @click="coverInputRef?.click()">
                <img v-if="form.cover_url" :src="form.cover_url" alt="" />
                <template v-else>
                  <el-icon class="cover-icon"><UploadFilled /></el-icon>
                  <span class="cover-text">上传封面图</span>
                </template>
              </div>
              <input
                ref="coverInputRef"
                type="file"
                accept="image/jpeg,image/png,image/gif,image/bmp,image/webp"
                class="cover-file"
                @change="handleCoverFile"
              />
              <el-input v-model="form.cover_url" placeholder="封面图 URL（可留空）" clearable />
              <button type="button" class="cover-recommend" @click="useRecommendCover">
                随机推荐封面
              </button>
              <p class="side-tip">建议 640×360 比例；本地图片最大 5MB。</p>
            </section>

            <section class="side-card">
              <h4>发布说明</h4>
              <ul class="notes-list">
                <li>正文至少 40 字才能发布，草稿可先保存；</li>
                <li>发布后学生端资讯页立即可见；</li>
                <li>下架不删内容，可再次发布；</li>
                <li>删除不可恢复，请谨慎操作。</li>
              </ul>
            </section>
          </div>
        </div>
      </div>
      <template #footer>
        <div class="drawer-footer">
          <el-button @click="drawerVisible = false">取消</el-button>
          <el-button v-if="!editingId || editingStatus !== 'published'" :loading="saving" @click="submit(false)">
            保存草稿
          </el-button>
          <el-button type="primary" :loading="saving" @click="submit(true)">
            {{ editingId && editingStatus === "published" ? "保存" : "保存并发布" }}
          </el-button>
        </div>
      </template>
    </el-drawer>

    <!-- 预览弹窗 -->
    <el-dialog v-model="previewVisible" title="文章预览" width="680px" top="6vh">
      <template v-if="previewing">
        <h2 class="preview-title">{{ previewing.title }}</h2>
        <p class="preview-meta">
          <span class="preview-author">作者：{{ previewing.author_name || "—" }}</span>
          · {{ fmtTime(previewing.published_at) }} · {{ formatViews(previewing.views_count) }} 阅读
        </p>
        <div class="md-content preview-content" v-html="previewHtml" />
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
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
  View
} from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { articleApi, type ArticleItem, type ArticleStats } from "@/api/admin/articles.ts";
import { tagApi } from "@/api/tag.ts";

const loading = ref(false);
const saving = ref(false);
const searchKey = ref("");
const activeCat = ref("all");
const statusFilter = ref("");
const articles = ref<ArticleItem[]>([]);
const categories = ref<{ slug: string; name: string }[]>([]);
const stats = ref<ArticleStats>({ total: 0, published: 0, draft: 0, offline: 0, total_views: 0 });

const md = new MarkdownIt({ html: false, linkify: true, breaks: true });

/** 固定四类 Tab（与 tags(kind='article_category') 字典一致），未分类计入全部 */
const CATEGORY_KEYS = ["employ", "postgrad", "abroad", "guide"] as const;
const CATEGORY_NAMES: Record<string, string> = {
  employ: "就业政策",
  postgrad: "考研政策",
  abroad: "留学资讯",
  guide: "指导文章"
};

const catTabs = computed(() => [
  { key: "all", label: "全部", count: articles.value.length },
  ...CATEGORY_KEYS.map((key) => ({
    key,
    label: CATEGORY_NAMES[key] ?? key,
    count: articles.value.filter((a) => a.category === key).length
  })),
  { key: "uncategorized", label: "未分类", count: articles.value.filter((a) => !a.category).length }
]);

const filteredArticles = computed(() => {
  let list = articles.value.slice();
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

const statusLabel = (s: string): string => ({ draft: "草稿", published: "已发布", offline: "已下架" })[s] ?? s;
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
  const idx = Math.floor(Math.random() * 50) + 1;
  form.cover_url = `/article-covers/cover-${String(idx).padStart(2, "0")}.svg`;
};

/** 本地选择封面图 → 转 dataURL 预览（>5MB 拒绝） */
const handleCoverFile = (event: Event): void => {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  if (file.size > 5 * 1024 * 1024) {
    ElMessage.warning("封面图不能超过 5MB");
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

const openEdit = (row: ArticleItem): void => {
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
    ElMessage.warning("请填写文章标题");
    return false;
  }
  if (!form.content.trim()) {
    ElMessage.warning("请填写正文");
    return false;
  }
  if (publish && form.content.trim().length < 40) {
    ElMessage.warning("正文至少 40 字才能发布，可先保存草稿");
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
      category: form.category || null
    };
    if (editingId.value) {
      await articleApi.update(editingId.value, payload);
      if (publish && editingStatus.value !== "published") {
        await articleApi.publish(editingId.value);
        ElMessage.success("已保存并发布");
      } else {
        ElMessage.success("已保存");
      }
    } else {
      await articleApi.create({ ...payload, publish });
      ElMessage.success(publish ? "已发布" : "草稿已保存");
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
const handleCommand = async (cmd: string, row: ArticleItem): Promise<void> => {
  if (cmd === "publish" || cmd === "offline") {
    const label = cmd === "publish" ? "发布" : "下架";
    try {
      await ElMessageBox.confirm(`确定${label}《${row.title}》？`, `${label}确认`, {
        type: "warning",
        confirmButtonText: label,
        cancelButtonText: "取消"
      });
    } catch {
      return;
    }
    try {
      if (cmd === "publish") await articleApi.publish(row.id);
      else await articleApi.offline(row.id);
      ElMessage.success(`已${label}`);
      await reload();
    } catch {
      // 拦截器已提示
    }
  } else if (cmd === "delete") {
    try {
      await ElMessageBox.confirm(`删除《${row.title}》后不可恢复，确定继续？`, "删除确认", {
        type: "error",
        confirmButtonText: "删除",
        cancelButtonText: "取消"
      });
    } catch {
      return;
    }
    try {
      await articleApi.remove(row.id);
      ElMessage.success("已删除");
      await reload();
    } catch {
      // 拦截器已提示
    }
  }
};

// ---- 预览 ----
const previewVisible = ref(false);
const previewing = ref<ArticleItem | null>(null);
const previewHtml = computed(() => (previewing.value ? md.render(previewing.value.content || "") : ""));
const openPreview = (row: ArticleItem): void => {
  previewing.value = row;
  previewVisible.value = true;
};

const reload = async (): Promise<void> => {
  loading.value = true;
  try {
    const [res, stat] = await Promise.all([
      articleApi.list({ page_size: 200 }),
      articleApi.stats().catch(() => stats.value)
    ]);
    articles.value = res.items ?? [];
    stats.value = stat;
  } catch {
    // 拦截器已提示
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
.row-author { width: 72px; flex: none; font-size: 12px; color: var(--el-text-color-secondary); text-align: center; }
.row-reads { width: 60px; flex: none; font-size: 12px; color: var(--el-text-color-secondary); text-align: right; font-variant-numeric: tabular-nums; }
.row-status { width: 76px; flex: none; text-align: center; }
.row-time { width: 110px; flex: none; font-size: 12px; color: var(--el-text-color-secondary); text-align: center; font-variant-numeric: tabular-nums; }
.row-ops { width: 172px; flex: none; display: flex; align-items: center; justify-content: flex-end; gap: 6px;
  .op {
    padding: 3px 8px; border: 0; background: transparent; border-radius: 6px; cursor: pointer;
    font-size: 12px; color: var(--el-color-primary);
    display: inline-flex; align-items: center; gap: 2px;
    &:hover { background: var(--el-fill-color); }
  }
  .op-arrow { font-size: 12px; }
}

/* 抽屉布局（与教师端一致） */
.drawer-body { padding-right: 4px; }
.drawer-desc { margin: 0 0 12px; font-size: 12px; color: var(--el-text-color-secondary); }
.drawer-grid { display: grid; grid-template-columns: 1fr 260px; gap: 16px; align-items: start; }
.drawer-form { min-width: 0; display: flex; flex-direction: column; gap: 10px; }
.field-label { font-size: 12px; color: var(--el-text-color-secondary);
  i { color: var(--el-color-danger); font-style: normal; margin-left: 2px; }
}
.field-row { display: flex; gap: 12px;
  .field-col { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 6px; }
  .field-col-2 { flex: 1.6; }
}
.drawer-side { display: flex; flex-direction: column; gap: 12px; }
.side-card { padding: 14px; background: var(--el-fill-color-lighter); border-radius: 12px;
  h4 { margin: 0 0 10px; font-size: 13px; }
}
.cover-box {
  height: 132px; border: 1px dashed var(--el-border-color); border-radius: 10px; margin-bottom: 8px;
  display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px;
  color: var(--el-text-color-placeholder); cursor: pointer; overflow: hidden;
  &:hover { border-color: var(--el-color-primary); }
  &.filled { border-style: solid; }
  img { width: 100%; height: 100%; object-fit: cover; }
  .cover-icon { font-size: 26px; }
  .cover-text { font-size: 12px; }
}
.cover-file { display: none; }
.cover-recommend {
  margin-top: 8px; width: 100%; padding: 5px 0; border: 1px dashed var(--el-border-color); border-radius: 8px;
  background: transparent; font-size: 12px; color: var(--el-color-primary); cursor: pointer;
  &:hover { background: var(--el-fill-color); }
}
.side-tip { margin: 8px 0 0; font-size: 11px; color: var(--el-text-color-placeholder); }
.notes-list { margin: 0; padding-left: 16px; font-size: 12px; color: var(--el-text-color-secondary); line-height: 1.8; }
.drawer-footer { display: flex; justify-content: flex-end; gap: 8px; }

/* Markdown 编辑器 */
.md-editor { border: 1px solid var(--el-border-color); border-radius: 10px; overflow: hidden;
  .md-toolbar { display: flex; align-items: center; gap: 2px; padding: 4px 8px; border-bottom: 1px solid var(--el-border-color-lighter); background: var(--el-fill-color-lighter);
    button { border: 0; background: transparent; padding: 4px 7px; border-radius: 6px; cursor: pointer; font-size: 12px; color: var(--el-text-color-regular); display: inline-flex; align-items: center;
      &:hover { background: var(--el-fill-color); }
    }
    .toolbar-divider { width: 1px; height: 14px; background: var(--el-border-color); margin: 0 4px; }
    .toolbar-spacer { flex: 1; }
    .toolbar-toggle { color: var(--el-color-primary); display: inline-flex; align-items: center; gap: 3px; }
  }
  .md-preview-head { display: flex; align-items: center; gap: 8px; padding: 6px 10px; border-bottom: 1px solid var(--el-border-color-lighter); background: var(--el-fill-color-lighter);
    .md-preview-tag { font-size: 11px; color: var(--el-color-primary); }
    .toolbar-toggle { border: 0; background: transparent; font-size: 12px; color: var(--el-color-primary); cursor: pointer; display: inline-flex; align-items: center; gap: 3px; }
  }
  .md-textarea { --el-input-border-radius: 0; }
  .md-preview { padding: 12px 16px; max-height: 480px; overflow-y: auto; }
  &.previewing .md-preview { min-height: 300px; }
}

/* Markdown 渲染 */
.md-content { font-size: 13px; line-height: 1.75; color: var(--el-text-color-primary);
  h2 { font-size: 16px; margin: 16px 0 8px; }
  h3 { font-size: 14px; margin: 14px 0 6px; }
  ul { padding-left: 20px; }
  code { background: var(--el-fill-color); padding: 1px 5px; border-radius: 4px; font-size: 12px; }
  table { border-collapse: collapse; width: 100%;
    th, td { border: 1px solid var(--el-border-color); padding: 5px 9px; font-size: 12px; text-align: left; }
  }
  blockquote { margin: 8px 0; padding: 6px 12px; border-left: 3px solid var(--el-color-primary); color: var(--el-text-color-secondary); background: var(--el-fill-color-lighter); }
}

/* 预览弹窗 */
.preview-title { margin: 0 0 6px; font-size: 20px; }
.preview-meta { margin: 0 0 14px; font-size: 12px; color: var(--el-text-color-secondary);
  .preview-author { color: var(--el-text-color-regular); }
}
.preview-content { max-height: 60vh; overflow-y: auto; }

@media (max-width: 1080px) {
  .drawer-grid { grid-template-columns: 1fr; }
  .row-author, .row-time { display: none; }
}
</style>
