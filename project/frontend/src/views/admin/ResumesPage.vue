<template>
  <div class="admin-page">
    <header class="page-head">
      <div>
        <h1>简历审核</h1>
        <p class="page-sub">审核学生提交的简历：通过后进入投递推荐池，退回需写明修改意见</p>
      </div>
      <el-button :loading="loading" @click="reload">刷新</el-button>
    </header>

    <div class="stat-cards">
      <div class="stat-card">
        <span class="stat-num">{{ stats.total }}</span><span class="stat-label">简历总数</span>
      </div>
      <div class="stat-card">
        <span class="stat-num stat-pending">{{ stats.pending }}</span><span class="stat-label">待审核</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.approved }}</span><span class="stat-label">已通过</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.needs_revision }}</span><span class="stat-label">需修改</span>
      </div>
    </div>

    <div class="filter-bar">
      <el-input
        v-model="keyword"
        placeholder="搜索学生 / 学号 / 简历标题"
        :prefix-icon="Search"
        clearable
        class="filter-search"
        @input="onSearchInput"
        @clear="onSearchClear"
        @keyup.enter="reload"
      />
      <el-select v-model="statusFilter" clearable placeholder="状态筛选" @change="reload">
        <el-option label="待审核" value="pending" />
        <el-option label="已通过" value="approved" />
        <el-option label="需修改" value="needs_revision" />
        <el-option label="草稿" value="draft" />
      </el-select>
      <span class="filter-tip">共 {{ total }} 份</span>
    </div>

    <div v-loading="loading" class="resume-layout">
      <!-- 左侧：待审优先的简历列表 -->
      <aside class="resume-list">
        <p v-if="!resumes.length" class="list-empty">当前筛选下没有简历</p>
        <button
          v-for="item in resumes"
          :key="item.id"
          type="button"
          class="resume-item"
          :class="{ active: current?.id === item.id }"
          @click="select(item)"
        >
          <div class="item-top">
            <span class="item-name">{{ item.student_name }}</span>
            <el-tag :type="statusTagType(item.status)" size="small" effect="light">
              {{ statusText(item.status) }}
            </el-tag>
          </div>
          <span class="item-title">{{ item.title }}</span>
          <div class="item-meta">
            <span>{{ item.student_no || "未填学号" }}</span>
            <span>{{ formatTime(item.updated_at) }}</span>
          </div>
        </button>
      </aside>

      <!-- 右侧：详情 + 审核 -->
      <div class="resume-detail">
        <div v-if="!current" class="detail-empty">
          <el-empty description="从左侧选择一份简历查看详情" :image-size="90" />
        </div>

        <template v-else>
          <div class="detail-card">
            <div class="detail-head">
              <div>
                <h2>{{ current.title }}</h2>
                <p class="detail-sub">
                  {{ current.student_name }}
                  <span v-if="current.student_no">· 学号 {{ current.student_no }}</span>
                  <span v-if="current.major">· {{ current.major }}</span>
                  <span v-if="current.grade">· {{ current.grade }}</span>
                </p>
              </div>
              <el-tag :type="statusTagType(current.status)" effect="light">
                {{ statusText(current.status) }}
              </el-tag>
            </div>
            <div class="detail-meta">
              <span>来源：{{ current.source === "upload" ? "上传解析" : "在线填写" }}</span>
              <span>版本：v{{ current.version }}</span>
              <span>{{ current.is_primary ? "主简历" : "备用简历" }}</span>
              <span>更新时间：{{ formatTime(current.updated_at) }}</span>
            </div>
          </div>

          <div class="detail-card">
            <h3 class="card-title">简历正文</h3>
            <div v-if="sections.length" class="section-list">
              <section v-for="(section, idx) in sections" :key="idx" class="section-block">
                <h4 class="section-title">{{ section.title }}</h4>
                <ul class="section-items">
                  <li v-for="(line, i) in section.items" :key="i" style="white-space: pre-wrap;">{{ formatItem(line) }}</li>
                </ul>
              </section>
            </div>
            <p v-else class="detail-empty-text">该简历没有结构化正文（可能是上传文件未解析）。</p>
          </div>

          <div class="detail-card">
            <h3 class="card-title">审核记录</h3>
            <p v-if="!reviews.length" class="detail-empty-text">暂无审核记录。</p>
            <el-timeline v-else>
              <el-timeline-item
                v-for="entry in reviews"
                :key="entry.round"
                :timestamp="formatTime(entry.created_at)"
                placement="top"
                :type="entry.verdict === 'approved' ? 'success' : 'warning'"
              >
                <div class="review-line">
                  <strong>第 {{ entry.round }} 轮 · {{ verdictText(entry.verdict) }}</strong>
                  <span class="reviewer">{{ entry.reviewer_name }}</span>
                </div>
                <p class="review-comment">{{ entry.comment || "（未填写意见）" }}</p>
              </el-timeline-item>
            </el-timeline>
          </div>

          <!-- 审核操作：仅 pending 可审 -->
          <div class="detail-card audit-card">
            <h3 class="card-title">审核操作</h3>
            <template v-if="current.status === 'pending'">
              <el-input
                v-model="comment"
                type="textarea"
                :rows="3"
                maxlength="500"
                show-word-limit
                placeholder="填写审核意见：退回时必须说明需要修改的具体问题"
              />
              <div class="audit-actions">
                <el-button type="success" :loading="auditing" @click="submitReview('approved')">
                  通过
                </el-button>
                <el-button type="danger" plain :loading="auditing" @click="submitReview('needs_revision')">
                  退回修改
                </el-button>
              </div>
            </template>
            <p v-else class="detail-empty-text">
              当前状态为「{{ statusText(current.status) }}」，不可再次审核。
              <span v-if="current.review_comment">最近意见：{{ current.review_comment }}</span>
            </p>
          </div>
        </template>
      </div>
    </div>

    <div class="pager">
      <el-pagination
        v-model:current-page="page"
        :page-size="pageSize"
        :total="total"
        layout="total, prev, pager, next"
        background
        @current-change="onPageChange"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { ElMessage } from "element-plus";
import { Search } from "@element-plus/icons-vue";
import { resumeApi, type ResumeItem, type ResumeSection, type ResumeStats, type ReviewEntry } from "@/api/admin/resumes.ts";

const loading = ref(false);
const auditing = ref(false);
const resumes = ref<ResumeItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = 10;
const keyword = ref("");
const statusFilter = ref("");
const stats = ref<ResumeStats>({ total: 0, pending: 0, approved: 0, needs_revision: 0, draft: 0 });
const current = ref<ResumeItem | null>(null);
const reviews = ref<ReviewEntry[]>([]);
const comment = ref("");

let searchTimer: ReturnType<typeof setTimeout> | null = null;

const sections = computed<ResumeSection[]>(() => current.value?.content?.sections ?? []);

const formatItem = (item: unknown): string => {
  if (typeof item === "string") return item;
  if (item && typeof item === "object") {
    const o = item as Record<string, unknown>;
    if (o.school) return `${o.school ?? ""} ${o.major ?? ""} · ${o.degree ?? ""}（${o.range ?? ""}）· GPA ${o.gpa ?? ""}`;
    if (o.org) return `${o.org ?? ""} · ${o.role ?? ""}（${o.range ?? ""}）\n${o.desc ?? ""}`;
    if (o.name) {
      const stack = Array.isArray(o.stack) ? o.stack.join(" / ") : "";
      return `${o.name ?? ""} · ${o.role ?? ""}（${o.range ?? ""}）\n${o.desc ?? ""}${stack ? "\n技术栈：" + stack : ""}`;
    }
    try { return JSON.stringify(o); } catch { return String(o); }
  }
  return String(item);
};

const statusText = (status: string): string =>
  ({ draft: "草稿", pending: "待审核", approved: "已通过", needs_revision: "需修改" })[status] ?? status;

const statusTagType = (status: string): "success" | "warning" | "danger" | "info" =>
  status === "approved" ? "success" : status === "pending" ? "warning" : status === "needs_revision" ? "danger" : "info";

const verdictText = (verdict: string): string =>
  verdict === "approved" ? "通过" : verdict === "needs_revision" ? "退回修改" : verdict;

const formatTime = (value: string | null): string => {
  if (!value) return "—";
  return value.replace("T", " ").slice(0, 16);
};

const fetchStats = async (): Promise<void> => {
  try {
    stats.value = await resumeApi.stats();
  } catch {
    // 统计失败保留上一次数字
  }
};

const fetchList = async (): Promise<void> => {
  loading.value = true;
  try {
    const data = await resumeApi.list({
      keyword: keyword.value.trim() || undefined,
      status: statusFilter.value || undefined,
      page: page.value,
      page_size: pageSize
    });
    resumes.value = data.items;
    total.value = data.total;
    // 选中项不在新列表里时，自动切到第一条，避免详情停留在已过滤掉的简历
    if (!current.value || !data.items.some((i) => i.id === current.value?.id)) {
      const first = data.items[0] ?? null;
      if (first) await select(first);
      else {
        current.value = null;
        reviews.value = [];
      }
    }
  } finally {
    loading.value = false;
  }
};

const reload = async (): Promise<void> => {
  page.value = 1;
  await Promise.all([fetchList(), fetchStats()]);
};

const onPageChange = async (value: number): Promise<void> => {
  page.value = value;
  await fetchList();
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

const select = async (item: ResumeItem): Promise<void> => {
  current.value = item;
  comment.value = "";
  try {
    reviews.value = await resumeApi.reviews(item.id);
  } catch {
    reviews.value = [];
  }
};

const submitReview = async (verdict: "approved" | "needs_revision"): Promise<void> => {
  if (!current.value) return;
  if (verdict === "needs_revision" && !comment.value.trim()) {
    ElMessage.warning("退回简历时必须填写修改意见");
    return;
  }
  auditing.value = true;
  try {
    const updated = await resumeApi.review(current.value.id, verdict, comment.value.trim());
    ElMessage.success(verdict === "approved" ? "已通过" : "已退回，等待学生修改");
    // 用审核接口返回的最新记录刷新详情与列表，避免再发一次详情请求
    current.value = updated;
    reviews.value = await resumeApi.reviews(updated.id);
    comment.value = "";
    await Promise.all([fetchList(), fetchStats()]);
  } finally {
    auditing.value = false;
  }
};

onMounted(async () => {
  await reload();
});
</script>

<style lang="scss" scoped>
.admin-page { display: flex; flex-direction: column; gap: 12px; }
.page-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; h1 { margin: 0; font-size: 22px; font-weight: 700; color: var(--el-text-color-primary); } .page-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.stat-cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 12px; }
.stat-card { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; box-shadow: 0 1px 3px rgba(0,0,0,0.03); .stat-num { display: block; font-size: 28px; font-weight: 700; color: var(--el-text-color-primary); } .stat-pending { color: var(--el-color-warning); } .stat-label { display: block; margin-top: 4px; font-size: 13px; color: var(--el-text-color-secondary); } }
.filter-bar { display: flex; align-items: center; gap: 12px; padding: 12px 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; .filter-search { width: 280px; } }
.filter-tip { margin-left: auto; font-size: 12px; color: var(--el-text-color-secondary); }
.resume-layout { display: grid; grid-template-columns: 300px 1fr; gap: 12px; align-items: start; }
.resume-list { display: flex; flex-direction: column; gap: 6px; padding: 10px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; max-height: 74vh; overflow-y: auto; }
.list-empty { margin: 8px 4px; font-size: 12px; color: var(--el-text-color-secondary); }
.resume-item { display: flex; flex-direction: column; gap: 4px; padding: 10px 12px; text-align: left; background: transparent; border: 1px solid transparent; border-radius: 10px; cursor: pointer; transition: background 0.15s, border-color 0.15s; &:hover { background: var(--el-fill-color-light); } &.active { background: var(--el-color-primary-light-9); border-color: var(--el-color-primary-light-7); } }
.item-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.item-name { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.item-title { font-size: 12px; color: var(--el-text-color-regular); }
.item-meta { display: flex; justify-content: space-between; font-size: 11px; color: var(--el-text-color-secondary); }
.resume-detail { display: flex; flex-direction: column; gap: 12px; }
.detail-card { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; }
.detail-empty { padding: 40px 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; }
.detail-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h2 { margin: 0; font-size: 17px; font-weight: 700; color: var(--el-text-color-primary); } }
.detail-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
.detail-meta { display: flex; flex-wrap: wrap; gap: 16px; margin-top: 12px; font-size: 12px; color: var(--el-text-color-secondary); }
.card-title { margin: 0 0 10px; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.section-block { margin-bottom: 14px; }
.section-title { margin: 0 0 6px; font-size: 13px; font-weight: 600; color: var(--el-color-primary); }
.section-items { margin: 0; padding-left: 18px; font-size: 13px; line-height: 1.8; color: var(--el-text-color-regular); }
.detail-empty-text { margin: 0; font-size: 13px; color: var(--el-text-color-secondary); }
.review-line { display: flex; align-items: center; gap: 10px; font-size: 13px; }
.reviewer { font-size: 12px; color: var(--el-text-color-secondary); }
.review-comment { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-regular); }
.audit-actions { display: flex; gap: 10px; margin-top: 12px; }
.pager { display: flex; justify-content: flex-end; }
</style>
