<template>
  <div class="admin-shell">
    <AdminHero :title="hero.title" :subtitle="hero.subtitle">
      <template #actions>
        <el-button :icon="Refresh" :loading="loading" @click="reload">刷新</el-button>
        <el-button type="primary" @click="openGenerate">生成报告</el-button>
      </template>

      <template #stats>
        <AdminStat :value="stats.total" :label="mode === 'teacher' ? '我的报告' : '报告总数'" />
        <AdminStat :value="stats.done" label="已生成" tone="ok" />
        <AdminStat :value="stats.running" label="生成中" tone="warn" />
        <AdminStat :value="stats.failed" label="失败" tone="danger" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="tab in statusTabs"
              :key="tab.key"
              type="button"
              class="admin-tab"
              :class="{ active: statusFilter === tab.key }"
              @click="switchTab(tab.key)"
            >{{ tab.label }}</button>
          </div>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-select v-model="kindFilter" clearable placeholder="报告类型" class="admin-field" style="width: 128px" @change="reload">
            <el-option label="就业进展" value="employment" />
            <el-option label="能力画像" value="ability" />
            <el-option label="市场需求" value="market" />
          </el-select>
          <el-input
            v-model="keyword"
            placeholder="搜索报告标题"
            :prefix-icon="Search"
            clearable
            class="admin-field"
            style="width: 220px"
            @input="onSearchInput"
            @clear="onSearchClear"
          />
        </div>
      </template>
    </AdminHero>

    <div class="report-grid" :class="{ 'is-focus': focusMode }">
      <!-- 左：报告历史 -->
      <aside v-if="!focusMode" class="history-panel">
        <p v-if="mode === 'teacher'" class="history-scope-note">
          仅显示我生成的报告，管理端发布的报告不可见
        </p>
        <div v-if="!listLoading && !reports.length" class="history-empty">
          {{ statusFilter === "" ? "还没有报告，点击右上角生成" : "没有符合条件的报告" }}
        </div>
        <button
          v-for="r in reports"
          :key="r.id"
          type="button"
          class="history-item"
          :class="{ active: selectedId === r.id, failed: r.status === 'failed' }"
          @click="selectReport(r)"
        >
          <span class="hi-top">
            <i class="scope-chip">{{ scopeChip(r) }}</i>
            <i class="state-chip" :class="r.status">{{ statusText(r.status) }}</i>
          </span>
          <span class="hi-title">{{ r.title }}</span>
          <span class="hi-sub">
            {{ formatTime(r.created_at) }} · 覆盖 {{ r.metrics?.cohort?.students ?? 0 }} 人
          </span>
        </button>
        <div v-if="total > pageSize" class="history-pager">
          <el-pagination
            v-model:current-page="page"
            :page-size="pageSize"
            :total="total"
            layout="prev, pager, next"
            small
            background
            @current-change="fetchList"
          />
        </div>
      </aside>

      <!-- 右：报告详情 -->
      <section class="detail-panel" v-loading="detailLoading">
        <template v-if="detail">
          <div class="detail-head">
            <div class="dh-main">
              <h2 class="dh-title">{{ detail.title }}</h2>
              <p class="dh-meta">
                <i class="scope-chip">{{ scopeChip(detail) }}</i>
                <span v-if="detail.generated_by_name">{{ detail.generated_by_name }} 生成</span>
                <span>生成于 {{ formatTime(detail.finished_at || detail.created_at) }}</span>
                <i class="engine-chip">{{ detail.engine === "llm" ? "大模型" : "聚合模板" }}</i>
              </p>
            </div>
            <div class="dh-actions">
              <el-button size="small" @click="copyAll">复制全文</el-button>
              <el-button size="small" type="danger" plain @click="removeReport">删除</el-button>
              <el-button size="small" :icon="focusMode ? Close : FullScreen" circle @click="focusMode = !focusMode" />
            </div>
          </div>

          <div class="figure-strip">
            <div v-for="f in figures" :key="f.label" class="figure">
              <b>{{ f.value }}</b>
              <small>{{ f.label }}</small>
            </div>
          </div>

          <div class="report-body markdown-body" v-html="renderedContent"></div>
        </template>

        <div v-else class="detail-empty">
          <p>{{ statusFilter === "" ? "从左侧选择一份报告查看详情" : "没有符合条件的报告" }}</p>
        </div>
      </section>
    </div>

    <!-- 生成报告 -->
    <el-dialog v-model="generateVisible" title="生成分析报告" width="520px" destroy-on-close>
      <el-form :model="form" label-width="86px">
        <el-form-item label="报告类型">
          <el-select v-model="form.kind" class="w-full" @change="onKindChange">
            <el-option label="就业进展" value="employment" />
            <el-option label="能力画像" value="ability" />
            <el-option label="市场需求" value="market" />
          </el-select>
        </el-form-item>
        <el-form-item label="统计范围">
          <el-select v-model="form.scope" class="w-full" @change="onScopeChange">
            <el-option :label="mode === 'teacher' ? '全部我的学生' : '全平台'" value="platform" />
            <el-option label="按年级" value="grade" />
            <el-option label="按班级" value="class" />
            <el-option label="按专业" value="major" />
          </el-select>
        </el-form-item>
        <el-form-item v-if="form.scope !== 'platform'" label="范围值" required>
          <el-select
            v-model="form.scope_value"
            class="w-full"
            filterable
            :loading="optionsLoading"
            :placeholder="scopePlaceholder"
            no-data-text="该口径下暂无学生数据"
          >
            <el-option
              v-for="opt in currentOptions"
              :key="opt.value"
              :value="opt.value"
              :label="`${opt.label}（${opt.students} 人）`"
            />
          </el-select>
          <p class="scope-hint">
            <template v-if="selectedStudents != null">
              该范围覆盖 <b>{{ selectedStudents }}</b> 名学生<template v-if="cohortTotal">（口径内共 {{ cohortTotal }} 人）</template>
            </template>
            <template v-else>选项来自学生真实学籍档案，选中后自动带出覆盖人数</template>
          </p>
        </el-form-item>
        <el-form-item label="标题" required>
          <el-input v-model="form.title" maxlength="80" show-word-limit />
        </el-form-item>
        <el-form-item label="生成引擎">
          <el-select v-model="form.engine" class="w-full">
            <el-option label="聚合模板（rule，稳定秒级）" value="rule" />
            <el-option label="大模型润色（llm，需配置密钥）" value="llm" />
          </el-select>
          <p class="scope-hint">
            两种引擎使用同一份业务表聚合指标；模型不可用时自动降级为聚合模板，并在报告正文注明，不会以模板冒充大模型。
          </p>
        </el-form-item>
      </el-form>
      <p class="dialog-tip">
        {{ mode === "teacher"
          ? "生成只聚合本人指导学生的去向登记与投递数据，不包含任何学生个人信息原文。"
          : "生成只读取聚合统计（去向登记 / 投递 / 简历 / 职位），不包含任何学生个人信息原文。" }}
      </p>
      <template #footer>
        <el-button @click="generateVisible = false">取消</el-button>
        <el-button type="primary" :loading="generating" @click="submitGenerate">开始生成</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
/**
 * AI 分析报告工作台 —— 管理端 / 教师端共用。
 *
 * 左侧为报告历史（范围徽章 + 状态 + 覆盖人数），右侧为报告详情：
 * 标题与生成者、口径内群像统计行（覆盖学生 / 已登记去向 / 就业 / 升学 / 投递 / Offer）、
 * Markdown 正文（样本与统计口径 / 当前进展 / 观察与解释 / 分组行动）。
 * 教师端接口路径与数据口径由 mode 切换，鉴权由后端保证。
 */
import { computed, onMounted, reactive, ref } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import { Close, FullScreen, Refresh, Search } from "@element-plus/icons-vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { reportApi, type ReportEngine, type ReportItem, type ReportKind, type ReportScope, type ReportStats, type ScopeOption, type ScopeOptions } from "@/api/reports.ts";
import { renderMarkdown } from "@/utils/markdown.ts";

const props = withDefaults(defineProps<{ mode?: "admin" | "teacher" }>(), { mode: "admin" });

const loading = ref(false);
const listLoading = ref(false);
const detailLoading = ref(false);
const generating = ref(false);
const focusMode = ref(false);

const reports = ref<ReportItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = 12;
const keyword = ref("");
const kindFilter = ref("");
const statusFilter = ref("");
const stats = ref<ReportStats>({ total: 0, done: 0, running: 0, failed: 0 });

const selectedId = ref("");
const detail = ref<ReportItem | null>(null);

const generateVisible = ref(false);
const form = reactive({
  kind: "employment" as ReportKind,
  scope: "platform" as ReportScope,
  scope_value: "",
  title: "",
  engine: "rule" as ReportEngine
});

let searchTimer: ReturnType<typeof setTimeout> | null = null;

const hero = computed(() =>
  props.mode === "teacher"
    ? {
        title: "AI 分析报告",
        subtitle: "选定年级或班级，基于本人指导学生的台账生成去向与投递分析"
      }
    : {
        title: "AI 分析报告",
        subtitle: "选定年级或班级，基于真实台账生成去向与投递分析，辅助就业决策"
      }
);

const statusTabs = [
  { key: "", label: "全部" },
  { key: "done", label: "已生成" },
  { key: "running", label: "生成中" },
  { key: "failed", label: "失败" },
] as const;

const renderedContent = computed(() => (detail.value ? renderMarkdown(detail.value.content) : ""));

/** 详情页统计行：口径内群像六项 */
const figures = computed(() => {
  const c = detail.value?.metrics?.cohort ?? {};
  return [
    { label: "覆盖学生", value: c.students ?? 0 },
    { label: "已登记去向", value: c.destinations ?? 0 },
    { label: "就业", value: c.employment ?? 0 },
    { label: "升学", value: c.further_study ?? 0 },
    { label: "投递", value: c.applications ?? 0 },
    { label: "已授 Offer", value: c.offers ?? 0 },
  ];
});

const kindText = (kind: string): string =>
  ({ employment: "就业进展", ability: "能力画像", market: "市场需求" })[kind] ?? kind;

const statusText = (status: string): string =>
  ({ pending: "排队中", running: "生成中", done: "已生成", failed: "生成失败" })[status] ?? status;

const scopeChip = (row: ReportItem): string => {
  if (row.scope === "platform") return props.mode === "teacher" ? "我的学生" : "全部年级";
  return row.scope_value || kindText(row.kind);
};

const scopePlaceholder = computed(() => {
  if (form.scope === "grade") return "选择年级";
  if (form.scope === "class") return "选择班级";
  return "选择专业";
});

/* ---- 统计范围下拉：从真实学籍台账取选项，避免手填口径 ---- */
const options = ref<ScopeOptions | null>(null);
const optionsLoading = ref(false);

const currentOptions = computed<ScopeOption[]>(() => {
  const o = options.value;
  if (!o) return [];
  if (form.scope === "grade") return o.grades;
  if (form.scope === "class") return o.classes;
  if (form.scope === "major") return o.majors;
  return [];
});

const cohortTotal = computed(() => options.value?.total_students ?? 0);

/** 当前选中范围的覆盖学生数（未选或全平台时为 null） */
const selectedStudents = computed<number | null>(() => {
  if (form.scope === "platform") return null;
  const hit = currentOptions.value.find((o) => o.value === form.scope_value);
  return hit ? hit.students : null;
});

const loadScopeOptions = async (): Promise<void> => {
  optionsLoading.value = true;
  try {
    options.value = await reportApi.scopeOptions(props.mode);
  } catch {
    options.value = null;
  } finally {
    optionsLoading.value = false;
  }
};

const onScopeChange = (): void => {
  form.scope_value = "";
  // 只有一个可选值时直接选中，减少一次点击
  if (form.scope !== "platform" && currentOptions.value.length === 1) {
    form.scope_value = currentOptions.value[0]!.value;
  }
};

const formatTime = (value: string | null): string => {
  if (!value) return "—";
  return value.replace("T", " ").slice(0, 16);
};

const fetchStats = async (): Promise<void> => {
  try {
    stats.value = await reportApi.stats(props.mode);
  } catch {
    // 统计失败保留上一次数字
  }
};

const fetchList = async (): Promise<void> => {
  listLoading.value = true;
  try {
    const data = await reportApi.list(props.mode, {
      keyword: keyword.value.trim() || undefined,
      kind: kindFilter.value || undefined,
      status: statusFilter.value || undefined,
      page: page.value,
      page_size: pageSize
    });
    reports.value = data.items;
    total.value = data.total;
    // 当前选中项被筛掉或删除后，回退到列表第一项；空列表清空详情
    if (!data.items.some((r) => r.id === selectedId.value)) {
      if (data.items.length) {
        await selectReport(data.items[0]!, false);
      } else {
        selectedId.value = "";
        detail.value = null;
      }
    }
  } finally {
    listLoading.value = false;
  }
};

const reload = async (): Promise<void> => {
  loading.value = true;
  await Promise.all([fetchList(), fetchStats()]);
  loading.value = false;
};

const switchTab = (key: string): void => {
  statusFilter.value = key;
  page.value = 1;
  void reload();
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

const selectReport = async (row: ReportItem, force = true): Promise<void> => {
  if (!force && row.id === selectedId.value) return;
  selectedId.value = row.id;
  if (row.status === "failed") {
    detail.value = row;
    return;
  }
  detailLoading.value = true;
  try {
    // 列表已带全文，直接复用；失败时回退列表项本身
    detail.value = await reportApi.get(props.mode, row.id).catch(() => row);
  } finally {
    detailLoading.value = false;
  }
};

const defaultTitle = (kind: ReportKind): string =>
  ({
    employment: "升学就业进展与行动建议",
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
  if (!options.value) void loadScopeOptions();
};

const submitGenerate = async (): Promise<void> => {
  if (!form.title.trim()) {
    ElMessage.warning("请填写报告标题");
    return;
  }
  if (form.scope !== "platform" && !form.scope_value) {
    ElMessage.warning("请选择具体的年级 / 班级 / 专业范围");
    return;
  }
  generating.value = true;
  try {
    const report = await reportApi.generate(props.mode, {
      title: form.title.trim(),
      kind: form.kind,
      scope: form.scope,
      scope_value: form.scope === "platform" ? undefined : form.scope_value,
      engine: form.engine
    });
    ElMessage.success("报告已生成");
    generateVisible.value = false;
    page.value = 1;
    await reload();
    selectedId.value = report.id;
    detail.value = report;
  } finally {
    generating.value = false;
  }
};

const copyAll = async (): Promise<void> => {
  if (!detail.value) return;
  try {
    await navigator.clipboard.writeText(`# ${detail.value.title}\n\n${detail.value.content}`);
    ElMessage.success("报告全文已复制");
  } catch {
    ElMessage.warning("浏览器拒绝了剪贴板权限，请手动选择正文复制");
  }
};

const removeReport = async (): Promise<void> => {
  const row = detail.value;
  if (!row) return;
  try {
    await ElMessageBox.confirm(`删除报告「${row.title}」后不可恢复，确定继续？`, "删除确认", {
      type: "error",
      confirmButtonText: "删除",
      cancelButtonText: "取消"
    });
  } catch {
    return;
  }
  await reportApi.remove(props.mode, row.id);
  ElMessage.success("已删除");
  selectedId.value = "";
  detail.value = null;
  focusMode.value = false;
  await reload();
};

onMounted(reload);
</script>

<style lang="scss" scoped>
/* 左历史 + 右详情，等高撑满页头之外的全部剩余高度 */
.report-grid {
  flex: 1; min-height: 0;
  display: grid; grid-template-columns: 300px minmax(0, 1fr); gap: 12px; align-items: stretch;

  &.is-focus { grid-template-columns: minmax(0, 1fr); }
}

.history-panel {
  display: flex; flex-direction: column; min-height: 0; padding: 10px; overflow-y: auto;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); }
}

.history-scope-note {
  margin: 2px 4px 8px; padding: 6px 9px; border-radius: 10px;
  font-size: 11.5px; line-height: 1.5; color: var(--el-text-color-secondary);
  background: color-mix(in srgb, var(--el-color-primary) 7%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-color-primary) 16%, transparent);
}

.history-empty { padding: 30px 0; text-align: center; font-size: 13px; color: var(--el-text-color-placeholder); }

.history-item {
  display: flex; flex-direction: column; gap: 6px; width: 100%; text-align: left; cursor: pointer;
  padding: 12px; margin-bottom: 4px; border: 1px solid transparent; border-radius: 14px;
  background: transparent; color: inherit;
  transition: background 0.18s ease, border-color 0.18s ease;
  &:hover { background: var(--el-fill-color-light); }
  &.active {
    background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
    border-color: color-mix(in srgb, var(--el-color-primary) 34%, transparent);
  }
}

.hi-top { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
.hi-title {
  font-size: 13.5px; font-weight: 600; letter-spacing: -0.01em; line-height: 1.4;
  color: var(--el-text-color-primary);
  display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden;
}
.history-item.failed .hi-title { color: var(--el-text-color-secondary); }
.hi-sub { font-size: 11.5px; color: var(--el-text-color-placeholder); font-variant-numeric: tabular-nums; }

.scope-chip {
  padding: 1px 7px; border-radius: 6px; font-size: 10.5px; font-weight: 600; font-style: normal;
  color: var(--el-text-color-secondary); background: var(--el-fill-color);
}
.state-chip {
  padding: 1px 7px; border-radius: 6px; font-size: 10.5px; font-weight: 700; font-style: normal;
  &.done { color: var(--el-color-success); background: var(--el-color-success-light-9); }
  &.running, &.pending { color: var(--el-color-warning); background: var(--el-color-warning-light-9); }
  &.failed { color: var(--el-color-danger); background: var(--el-color-danger-light-9); }
}

.history-pager { flex: 0 0 auto; display: flex; justify-content: center; padding-top: 6px; }

.detail-panel {
  display: flex; flex-direction: column; min-height: 0; padding: 16px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}

.detail-head {
  display: flex; align-items: flex-start; justify-content: space-between; gap: 12px;
  flex: 0 0 auto;
}

.dh-main { min-width: 0; }

.dh-title {
  margin: 0; font-size: 20px; font-weight: 600; letter-spacing: -0.02em;
  color: var(--el-text-color-primary); line-height: 1.35;
}

.dh-meta {
  display: flex; align-items: center; flex-wrap: wrap; gap: 8px; margin: 8px 0 0;
  font-size: 12px; color: var(--el-text-color-secondary);
}

.engine-chip {
  padding: 1px 7px; border-radius: 6px; font-size: 10.5px; font-weight: 600; font-style: normal;
  color: var(--el-text-color-secondary); background: var(--el-fill-color);
}

.dh-actions { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }

/* 口径统计行：六个小数字，tabular-nums */
.figure-strip {
  display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 8px;
  margin-top: 14px; flex: 0 0 auto;
}

.figure {
  padding: 10px 12px; border-radius: 14px;
  background: color-mix(in srgb, var(--el-fill-color-light) 62%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 26%, transparent);
  b {
    display: block; font-size: 18px; font-weight: 600; letter-spacing: -0.01em;
    font-variant-numeric: tabular-nums; color: var(--el-text-color-primary);
  }
  small { display: block; margin-top: 2px; font-size: 11.5px; color: var(--el-text-color-secondary); }
}

.report-body {
  margin-top: 14px; flex: 1; min-height: 0;
  overflow-y: auto; overscroll-behavior: contain;
  padding-right: 6px;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); }
}

.detail-empty {
  flex: 1; display: flex; align-items: center; justify-content: center;
  p { font-size: 13px; color: var(--el-text-color-placeholder); }
}

.dialog-tip { margin: 0; font-size: 12px; line-height: 1.6; color: var(--el-text-color-secondary); }
.scope-hint { margin: 6px 0 0; font-size: 12px; line-height: 1.5; color: var(--el-text-color-secondary);
  b { color: var(--el-color-primary); font-size: 13px; } }

/* Markdown 正文排版（renderMarkdown 输出的类名） */
.markdown-body { font-size: 13.5px; line-height: 1.75; color: var(--el-text-color-regular);
  :deep(.md-h) { margin: 18px 0 8px; font-weight: 700; color: var(--el-text-color-primary); }
  :deep(.md-h1) { font-size: 18px; }
  :deep(.md-h2) { font-size: 15px; }
  :deep(.md-h3) { font-size: 14px; }
  :deep(.md-p) { margin: 8px 0; }
  :deep(.md-list) { margin: 8px 0; padding-left: 20px; }
  :deep(.md-list li) { margin: 4px 0; }
  :deep(.md-quote) { margin: 10px 0; padding: 8px 12px; font-size: 12.5px; color: var(--el-text-color-secondary); background: var(--el-fill-color-light); border-left: 3px solid var(--el-color-primary-light-5); border-radius: 4px; }
  :deep(.md-table-wrap) { margin: 10px 0; overflow-x: auto; }
  :deep(.md-table) { width: 100%; border-collapse: collapse; font-size: 13px; }
  :deep(.md-table th) { padding: 8px 10px; text-align: left; font-weight: 600; color: var(--el-text-color-primary); background: var(--el-fill-color-light); border: 1px solid var(--el-border-color-lighter); }
  :deep(.md-table td) { padding: 8px 10px; border: 1px solid var(--el-border-color-lighter); }
  :deep(.md-code) { padding: 1px 5px; font-size: 12px; background: var(--el-fill-color); border-radius: 4px; }
}

@media (max-width: 1200px) {
  .report-grid { grid-template-columns: 1fr; min-height: auto; }
  .report-grid.is-focus { grid-template-columns: 1fr; }
  .history-panel { max-height: 320px; }
  .figure-strip { grid-template-columns: repeat(3, minmax(0, 1fr)); }
}
</style>
