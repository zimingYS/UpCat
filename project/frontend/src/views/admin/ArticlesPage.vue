<template>
  <div class="admin-page">
    <header class="page-head">
      <div>
        <h1>资讯文章</h1>
        <p class="page-sub">维护学生端资讯内容：草稿、发布、下架与分类归属</p>
      </div>
      <el-button type="primary" :icon="Plus" @click="openCreate">新建文章</el-button>
    </header>

    <div class="stat-cards">
      <div class="stat-card">
        <span class="stat-num">{{ stats.total }}</span><span class="stat-label">文章总数</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.published }}</span><span class="stat-label">已发布</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.draft }}</span><span class="stat-label">草稿</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.offline }}</span><span class="stat-label">已下架</span>
      </div>
    </div>

    <div class="filter-bar">
      <el-input
        v-model="keyword"
        placeholder="搜索标题 / 摘要"
        :prefix-icon="Search"
        clearable
        class="filter-search"
        @input="onSearchInput"
        @clear="onSearchClear"
        @keyup.enter="reload"
      />
      <el-select v-model="statusFilter" clearable placeholder="状态筛选" @change="reload">
        <el-option label="已发布" value="published" />
        <el-option label="草稿" value="draft" />
        <el-option label="已下架" value="offline" />
      </el-select>
      <el-button :loading="loading" @click="reload">刷新</el-button>
      <span class="filter-tip">共 {{ total }} 篇</span>
    </div>

    <div class="content-layout">
      <!-- 左侧分类：分类字典来自 tags(kind='article_category') -->
      <aside class="cat-panel">
        <button
          type="button"
          class="cat-item"
          :class="{ active: categoryFilter === '' }"
          @click="selectCategory('')"
        >
          全部分类
        </button>
        <button
          v-for="cat in categories"
          :key="cat.slug"
          type="button"
          class="cat-item"
          :class="{ active: categoryFilter === cat.slug }"
          @click="selectCategory(cat.slug)"
        >
          {{ cat.name }}
        </button>
        <p v-if="!categories.length" class="cat-empty">分类字典为空，请先在「标签管理」中维护 article_category</p>
      </aside>

      <div class="table-card">
        <el-table v-loading="loading" :data="articles" stripe>
          <el-table-column label="标题" min-width="300">
            <template #default="{ row }">
              <div class="article-title">{{ row.title }}</div>
              <div class="article-summary">{{ row.summary || "（无摘要）" }}</div>
            </template>
          </el-table-column>
          <el-table-column label="分类" width="120">
            <template #default="{ row }">
              <el-tag v-if="row.category_name" size="small" effect="plain">{{ row.category_name }}</el-tag>
              <span v-else class="text-muted">未分类</span>
            </template>
          </el-table-column>
          <el-table-column label="作者" width="100">
            <template #default="{ row }">{{ row.author_name }}</template>
          </el-table-column>
          <el-table-column label="状态" width="100">
            <template #default="{ row }">
              <el-tag :type="statusTagType(row.status)" size="small" effect="light">
                {{ statusText(row.status) }}
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column label="发布时间" width="130">
            <template #default="{ row }">{{ formatTime(row.published_at) }}</template>
          </el-table-column>
          <el-table-column label="操作" width="230" fixed="right">
            <template #default="{ row }">
              <el-button link type="primary" size="small" @click="openEdit(row)">编辑</el-button>
              <el-button
                v-if="row.status !== 'published'"
                link
                type="success"
                size="small"
                @click="changeStatus(row, 'publish')"
              >
                发布
              </el-button>
              <el-button
                v-else
                link
                type="warning"
                size="small"
                @click="changeStatus(row, 'offline')"
              >
                下架
              </el-button>
              <el-button link type="danger" size="small" @click="removeArticle(row)">删除</el-button>
            </template>
          </el-table-column>
        </el-table>

        <div class="pager">
          <el-pagination
            v-model:current-page="page"
            :page-size="pageSize"
            :total="total"
            layout="total, prev, pager, next"
            background
            @current-change="fetchList"
          />
        </div>
      </div>
    </div>

    <!-- 新建 / 编辑 -->
    <el-dialog
      v-model="dialogVisible"
      :title="editingId ? '编辑文章' : '新建文章'"
      width="760px"
      top="6vh"
      destroy-on-close
    >
      <el-form :model="form" label-width="76px">
        <el-form-item label="标题" required>
          <el-input v-model="form.title" maxlength="120" show-word-limit placeholder="例如：秋招行动指南：会前筛选、现场投递" />
        </el-form-item>
        <el-form-item label="分类">
          <el-select v-model="form.category" clearable placeholder="选择文章分类" class="w-full">
            <el-option v-for="cat in categories" :key="cat.slug" :label="cat.name" :value="cat.slug" />
          </el-select>
        </el-form-item>
        <el-form-item label="摘要">
          <el-input
            v-model="form.summary"
            maxlength="200"
            show-word-limit
            placeholder="留空时自动取正文前 60 字"
          />
        </el-form-item>
        <el-form-item label="封面">
          <el-input v-model="form.cover_url" placeholder="封面图 URL（可留空）" />
        </el-form-item>
        <el-form-item label="正文" required>
          <el-input
            v-model="form.content"
            type="textarea"
            :rows="14"
            resize="vertical"
            placeholder="支持 Markdown：## 标题、- 列表、**粗体**、| 表格 |"
          />
          <div class="form-tip">正文至少 40 字才能发布；草稿可先保存。</div>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button v-if="!editingId" :loading="saving" @click="submit(false)">保存草稿</el-button>
        <el-button type="primary" :loading="saving" @click="submit(true)">
          {{ editingId ? "保存" : "保存并发布" }}
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { onMounted, reactive, ref } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import { Plus, Search } from "@element-plus/icons-vue";
import { articleApi, type ArticleItem, type ArticleStats } from "@/api/admin/articles.ts";
import { tagApi } from "@/api/tag.ts";

interface CategoryOption {
  slug: string;
  name: string;
}

const loading = ref(false);
const saving = ref(false);
const articles = ref<ArticleItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = 10;
const keyword = ref("");
const statusFilter = ref("");
const categoryFilter = ref("");
const categories = ref<CategoryOption[]>([]);
const stats = ref<ArticleStats>({ total: 0, published: 0, draft: 0, offline: 0 });

const dialogVisible = ref(false);
const editingId = ref<string | null>(null);
const form = reactive({
  title: "",
  summary: "",
  content: "",
  cover_url: "",
  category: "" as string | null
});

let searchTimer: ReturnType<typeof setTimeout> | null = null;

const statusText = (status: string): string =>
  ({ draft: "草稿", published: "已发布", offline: "已下架" })[status] ?? status;

const statusTagType = (status: string): "success" | "info" | "warning" =>
  status === "published" ? "success" : status === "draft" ? "info" : "warning";

/** 统一时间展示：去掉秒与 T，后端返回 RFC3339。 */
const formatTime = (value: string | null): string => {
  if (!value) return "—";
  return value.replace("T", " ").slice(0, 16);
};

const fetchStats = async (): Promise<void> => {
  try {
    stats.value = await articleApi.stats();
  } catch {
    // 统计失败不影响列表，保留上一次数字
  }
};

const fetchList = async (): Promise<void> => {
  loading.value = true;
  try {
    const data = await articleApi.list({
      keyword: keyword.value.trim() || undefined,
      status: statusFilter.value || undefined,
      category: categoryFilter.value || undefined,
      page: page.value,
      page_size: pageSize
    });
    articles.value = data.items;
    total.value = data.total;
  } finally {
    loading.value = false;
  }
};

const reload = async (): Promise<void> => {
  page.value = 1;
  await Promise.all([fetchList(), fetchStats()]);
};

const onSearchInput = (): void => {
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    page.value = 1;
    void fetchList();
  }, 300);
};

const onSearchClear = (): void => {
  if (searchTimer) clearTimeout(searchTimer);
  page.value = 1;
  void fetchList();
};

const selectCategory = (slug: string): void => {
  categoryFilter.value = slug;
  page.value = 1;
  void fetchList();
};

const fetchCategories = async (): Promise<void> => {
  try {
    const tags = await tagApi.list(false, "article_category");
    categories.value = tags.map((t) => ({ slug: t.slug, name: t.name }));
  } catch {
    categories.value = [];
  }
};

const resetForm = (): void => {
  form.title = "";
  form.summary = "";
  form.content = "";
  form.cover_url = "";
  form.category = "";
};

const openCreate = (): void => {
  editingId.value = null;
  resetForm();
  if (categories.value.length === 1) form.category = categories.value[0]?.slug ?? "";
  dialogVisible.value = true;
};

const openEdit = (row: ArticleItem): void => {
  editingId.value = row.id;
  form.title = row.title;
  form.summary = row.summary;
  form.content = row.content;
  form.cover_url = row.cover_url ?? "";
  form.category = row.category ?? "";
  dialogVisible.value = true;
};

const submit = async (publish: boolean): Promise<void> => {
  if (!form.title.trim()) {
    ElMessage.warning("请填写文章标题");
    return;
  }
  if (!form.content.trim()) {
    ElMessage.warning("请填写正文");
    return;
  }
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
      // 编辑时发布状态由列表操作控制，保存只改内容
      await articleApi.update(editingId.value, payload);
      ElMessage.success("已保存");
    } else {
      await articleApi.create({ ...payload, publish });
      ElMessage.success(publish ? "已发布" : "草稿已保存");
    }
    dialogVisible.value = false;
    await reload();
  } finally {
    saving.value = false;
  }
};

const changeStatus = async (row: ArticleItem, action: "publish" | "offline"): Promise<void> => {
  const label = action === "publish" ? "发布" : "下架";
  try {
    await ElMessageBox.confirm(`确定${label}《${row.title}》？`, `${label}确认`, {
      type: "warning",
      confirmButtonText: label,
      cancelButtonText: "取消"
    });
  } catch {
    return;
  }
  if (action === "publish") await articleApi.publish(row.id);
  else await articleApi.offline(row.id);
  ElMessage.success(`已${label}`);
  await reload();
};

const removeArticle = async (row: ArticleItem): Promise<void> => {
  try {
    await ElMessageBox.confirm(`删除《${row.title}》后不可恢复，确定继续？`, "删除确认", {
      type: "error",
      confirmButtonText: "删除",
      cancelButtonText: "取消"
    });
  } catch {
    return;
  }
  await articleApi.remove(row.id);
  ElMessage.success("已删除");
  await reload();
};

onMounted(async () => {
  await fetchCategories();
  await reload();
});
</script>

<style lang="scss" scoped>
.admin-page { display: flex; flex-direction: column; gap: 12px; }
.page-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; h1 { margin: 0; font-size: 22px; font-weight: 700; color: var(--el-text-color-primary); } .page-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.stat-cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 12px; }
.stat-card { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; box-shadow: 0 1px 3px rgba(0,0,0,0.03); .stat-num { display: block; font-size: 28px; font-weight: 700; color: var(--el-text-color-primary); } .stat-label { display: block; margin-top: 4px; font-size: 13px; color: var(--el-text-color-secondary); } }
.filter-bar { display: flex; align-items: center; gap: 12px; padding: 12px 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; .filter-search { width: 260px; } }
.filter-tip { margin-left: auto; font-size: 12px; color: var(--el-text-color-secondary); }
.content-layout { display: grid; grid-template-columns: 180px 1fr; gap: 12px; align-items: start; }
.cat-panel { display: flex; flex-direction: column; gap: 4px; padding: 10px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; position: sticky; top: 12px; }
.cat-item { padding: 9px 12px; text-align: left; font-size: 13px; color: var(--el-text-color-regular); background: transparent; border: none; border-radius: 8px; cursor: pointer; transition: background 0.15s; &:hover { background: var(--el-fill-color-light); } &.active { color: var(--el-color-primary); background: var(--el-color-primary-light-9); font-weight: 600; } }
.cat-empty { margin: 8px 4px 0; font-size: 12px; line-height: 1.6; color: var(--el-text-color-secondary); }
.table-card { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; box-shadow: 0 1px 3px rgba(0,0,0,0.03); }
.article-title { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.article-summary { margin-top: 2px; font-size: 12px; color: var(--el-text-color-secondary); }
.text-muted { font-size: 12px; color: var(--el-text-color-secondary); }
.form-tip { margin-top: 4px; font-size: 12px; color: var(--el-text-color-secondary); }
.pager { display: flex; justify-content: flex-end; margin-top: 12px; }
</style>
