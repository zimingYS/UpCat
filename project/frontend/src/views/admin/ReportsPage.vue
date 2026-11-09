<template>
  <div class="admin-page">
    <header class="page-head">
      <div>
        <h1>AI 分析报告</h1>
        <p class="page-sub">
          基于平台聚合数据生成的分析报告；当前为聚合模板引擎，接入大模型后切换为 LLM 生成
        </p>
      </div>
      <div class="flex flex-items-center gap-8px">
        <el-button :loading="loading" @click="reload">刷新</el-button>
        <el-button type="primary" :icon="Plus" @click="openGenerate">生成报告</el-button>
      </div>
    </header>

    <div class="stat-cards">
      <div class="stat-card">
        <span class="stat-num">{{ stats.total }}</span><span class="stat-label">报告总数</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.done }}</span><span class="stat-label">已完成</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.running }}</span><span class="stat-label">生成中</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.failed }}</span><span class="stat-label">失败</span>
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
      <el-select v-model="kindFilter" clearable placeholder="报告类型" @change="reload">
        <el-option label="就业质量" value="employment" />
        <el-option label="能力画像" value="ability" />
        <el-option label="市场需求" value="market" />
      </el-select>
      <el-select v-model="statusFilter" clearable placeholder="状态" @change="reload">
        <el-option label="已完成" value="done" />
        <el-option label="生成中" value="running" />
        <el-option label="失败" value="failed" />
      </el-select>
      <span class="filter-tip">共 {{ total }} 份</span>
    </div>

    <div class="table-card">
      <el-table v-loading="loading" :data="reports" stripe>
        <el-table-column label="报告标题" min-width="280">
          <template #default="{ row }">
            <div class="report-title">{{ row.title }}</div>
            <div class="report-summary">{{ row.summary || "（无摘要）" }}</div>
          </template>
        </el-table-column>
        <el-table-column label="类型" width="110">
          <template #default="{ row }">
            <el-tag size="small" effect="plain">{{ kindText(row.kind) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="统计范围" width="130">
          <template #default="{ row }">{{ scopeText(row) }}</template>
        </el-table-column>
        <el-table-column label="引擎" width="100">
          <template #default="{ row }">
            <el-tag :type="row.engine === 'llm' ? 'success' : 'info'" size="small" effect="light">
              {{ row.engine === "llm" ? "大模型" : "聚合模板" }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="状态" width="100">
          <template #default="{ row }">
            <el-tag :type="statusTagType(row.status)" size="small" effect="light">
              {{ statusText(row.status) }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="生成时间" width="130">
          <template #default="{ row }">{{ formatTime(row.created_at) }}</template>
        </el-table-column>
        <el-table-column label="操作" width="150" fixed="right">
          <template #default="{ row }">
            <el-button
              link
              type="primary"
              size="small"
              :disabled="row.status !== 'done'"
              @click="openDetail(row)"
            >
              查看
            </el-button>
            <el-button link type="danger" size="small" @click="removeReport(row)">删除</el-button>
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

    <!-- 生成报告 -->
    <el-dialog v-model="generateVisible" title="生成分析报告" width="520px" destroy-on-close>
      <el-form :model="form" label-width="86px">
        <el-form-item label="报告类型">
          <el-select v-model="form.kind" class="w-full" @change="onKindChange">
            <el-option label="就业质量" value="employment" />
            <el-option label="能力画像" value="ability" />
            <el-option label="市场需求" value="market" />
          </el-select>
        </el-form-item>
        <el-form-item label="统计范围">
          <el-select v-model="form.scope" class="w-full">
            <el-option label="全平台" value="platform" />
            <el-option label="按年级" value="grade" />
            <el-option label="按班级" value="class" />
            <el-option label="按专业" value="major" />
          </el-select>
        </el-form-item>
        <el-form-item v-if="form.scope !== 'platform'" label="范围值" required>
          <el-input v-model="form.scope_value" :placeholder="scopePlaceholder" />
        </el-form-item>
        <el-form-item label="标题" required>
          <el-input v-model="form.title" maxlength="80" show-word-limit />
        </el-form-item>
      </el-form>
      <p class="dialog-tip">
        生成只读取聚合统计（账号 / 职位 / 简历 / 投递），不包含任何学生个人信息原文。
      </p>
      <template #footer>
        <el-button @click="generateVisible = false">取消</el-button>
        <el-button type="primary" :loading="generating" @click="submitGenerate">开始生成</el-button>
      </template>
    </el-dialog>

    <!-- 报告详情 -->
    <el-drawer v-model="detailVisible" size="720px" :title="detail?.title || '报告详情'">
      <template v-if="detail">
        <div class="detail-meta">
          <el-tag size="small" effect="plain">{{ kindText(detail.kind) }}</el-tag>
          <el-tag size="small" :type="detail.engine === 'llm' ? 'success' : 'info'" effect="light">
            {{ detail.engine === "llm" ? "大模型生成" : "聚合模板生成" }}
          </el-tag>
          <span>{{ scopeText(detail) }}</span>
          <span>生成于 {{ formatTime(detail.created_at) }}</span>
        </div>

        <div class="metric-grid">
          <div class="metric-card">
            <span class="metric-label">账号</span>
            <span class="metric-value">{{ detail.metrics?.overview?.users?.total ?? 0 }}</span>
          </div>
          <div class="metric-card">
            <span class="metric-label">在招职位</span>
            <span class="metric-value">{{ detail.metrics?.overview?.jobs?.published ?? 0 }}</span>
          </div>
          <div class="metric-card">
            <span class="metric-label">简历</span>
            <span class="metric-value">{{ detail.metrics?.resumes?.total ?? 0 }}</span>
          </div>
          <div class="metric-card">
            <span class="metric-label">待审简历</span>
            <span class="metric-value">{{ detail.metrics?.resumes?.pending ?? 0 }}</span>
          </div>
        </div>

        <div class="markdown-body" v-html="renderedContent"></div>
      </template>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import { Plus, Search } from "@element-plus/icons-vue";
import { reportApi, type ReportItem, type ReportKind, type ReportScope, type ReportStats } from "@/api/admin/reports.ts";
import { renderMarkdown } from "@/utils/markdown.ts";

const loading = ref(false);
const generating = ref(false);
const reports = ref<ReportItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = 10;
const keyword = ref("");
const kindFilter = ref("");
const statusFilter = ref("");
const stats = ref<ReportStats>({ total: 0, done: 0, running: 0, failed: 0 });

const generateVisible = ref(false);
const detailVisible = ref(false);
const detail = ref<ReportItem | null>(null);

const form = reactive({
  kind: "employment" as ReportKind,
  scope: "platform" as ReportScope,
  scope_value: "",
  title: ""
});

let searchTimer: ReturnType<typeof setTimeout> | null = null;

const renderedContent = computed(() => (detail.value ? renderMarkdown(detail.value.content) : ""));

const kindText = (kind: string): string =>
  ({ employment: "就业质量", ability: "能力画像", market: "市场需求" })[kind] ?? kind;

const statusText = (status: string): string =>
  ({ pending: "排队中", running: "生成中", done: "已完成", failed: "失败" })[status] ?? status;

const statusTagType = (status: string): "success" | "warning" | "danger" | "info" =>
  status === "done" ? "success" : status === "running" || status === "pending" ? "warning" : "danger";

const scopeText = (row: ReportItem): string => {
  const base = { platform: "全平台", grade: "年级", class: "班级", major: "专业" }[row.scope] ?? row.scope;
  return row.scope === "platform" ? base : `${base} · ${row.scope_value || "—"}`;
};

const scopePlaceholder = computed(() => {
  if (form.scope === "grade") return "例如 2025 届";
  if (form.scope === "class") return "例如 计科2301";
  return "例如 计算机科学与技术";
});

const formatTime = (value: string | null): string => {
  if (!value) return "—";
  return value.replace("T", " ").slice(0, 16);
};

const fetchStats = async (): Promise<void> => {
  try {
    stats.value = await reportApi.stats();
  } catch {
    // 统计失败保留上一次数字
  }
};

const fetchList = async (): Promise<void> => {
  loading.value = true;
  try {
    const data = await reportApi.list({
      keyword: keyword.value.trim() || undefined,
      kind: kindFilter.value || undefined,
      status: statusFilter.value || undefined,
      page: page.value,
      page_size: pageSize
    });
    reports.value = data.items;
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

const defaultTitle = (kind: ReportKind): string =>
  ({
    employment: "平台就业数据概览",
    ability: "学生能力画像分析",
    market: "职位市场需求研判"
  })[kind];

const onKindChange = (): void => {
  form.title = defaultTitle(form.kind);
};

const openGenerate = (): void => {
  form.kind = "employment";
  form.scope = "platform";
  form.scope_value = "";
  form.title = defaultTitle("employment");
  generateVisible.value = true;
};

const submitGenerate = async (): Promise<void> => {
  if (!form.title.trim()) {
    ElMessage.warning("请填写报告标题");
    return;
  }
  if (form.scope !== "platform" && !form.scope_value.trim()) {
    ElMessage.warning("按年级 / 班级 / 专业统计时必须填写具体范围值");
    return;
  }
  generating.value = true;
  try {
    const report = await reportApi.generate({
      title: form.title.trim(),
      kind: form.kind,
      scope: form.scope,
      scope_value: form.scope === "platform" ? undefined : form.scope_value.trim()
    });
    ElMessage.success("报告已生成");
    generateVisible.value = false;
    await reload();
    detail.value = report;
    detailVisible.value = true;
  } finally {
    generating.value = false;
  }
};

const openDetail = async (row: ReportItem): Promise<void> => {
  // 列表不带全文时不额外请求：接口已返回 content，直接复用；此处仍取详情保证指标最新
  try {
    detail.value = await reportApi.get(row.id);
  } catch {
    detail.value = row;
  }
  detailVisible.value = true;
};

const removeReport = async (row: ReportItem): Promise<void> => {
  try {
    await ElMessageBox.confirm(`删除报告「${row.title}」后不可恢复，确定继续？`, "删除确认", {
      type: "error",
      confirmButtonText: "删除",
      cancelButtonText: "取消"
    });
  } catch {
    return;
  }
  await reportApi.remove(row.id);
  ElMessage.success("已删除");
  await reload();
};

onMounted(async () => {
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
.table-card { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; box-shadow: 0 1px 3px rgba(0,0,0,0.03); }
.report-title { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.report-summary { margin-top: 2px; font-size: 12px; color: var(--el-text-color-secondary); }
.pager { display: flex; justify-content: flex-end; margin-top: 12px; }
.dialog-tip { margin: 0; font-size: 12px; line-height: 1.6; color: var(--el-text-color-secondary); }
.detail-meta { display: flex; align-items: center; flex-wrap: wrap; gap: 10px; font-size: 12px; color: var(--el-text-color-secondary); }
.metric-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin: 14px 0 4px; }
.metric-card { padding: 12px; background: var(--el-fill-color-light); border-radius: 12px; .metric-label { display: block; font-size: 12px; color: var(--el-text-color-secondary); } .metric-value { display: block; margin-top: 4px; font-size: 20px; font-weight: 700; color: var(--el-text-color-primary); } }
.markdown-body { margin-top: 8px; font-size: 14px; line-height: 1.75; color: var(--el-text-color-regular);
  :deep(.md-h) { margin: 18px 0 8px; font-weight: 700; color: var(--el-text-color-primary); }
  :deep(.md-h1) { font-size: 20px; }
  :deep(.md-h2) { font-size: 16px; }
  :deep(.md-h3) { font-size: 14px; }
  :deep(.md-p) { margin: 8px 0; }
  :deep(.md-list) { margin: 8px 0; padding-left: 20px; }
  :deep(.md-list li) { margin: 4px 0; }
  :deep(.md-quote) { margin: 10px 0; padding: 8px 12px; font-size: 13px; color: var(--el-text-color-secondary); background: var(--el-fill-color-light); border-left: 3px solid var(--el-color-primary-light-5); border-radius: 4px; }
  :deep(.md-table-wrap) { margin: 10px 0; overflow-x: auto; }
  :deep(.md-table) { width: 100%; border-collapse: collapse; font-size: 13px; }
  :deep(.md-table th) { padding: 8px 10px; text-align: left; font-weight: 600; color: var(--el-text-color-primary); background: var(--el-fill-color-light); border: 1px solid var(--el-border-color-lighter); }
  :deep(.md-table td) { padding: 8px 10px; border: 1px solid var(--el-border-color-lighter); }
  :deep(.md-code) { padding: 1px 5px; font-size: 12px; background: var(--el-fill-color); border-radius: 4px; }
}
</style>
