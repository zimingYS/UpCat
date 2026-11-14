<script setup lang="ts">
/**
 * 招聘流转看板 —— 教师端与管理端共用
 *
 * 同一套 UI 两种数据范围（`scope`）：
 * - `admin`   → `/admin/*`，全站投递与面试
 * - `teacher` → `/teacher/*`，仅本人发布职位的投递与面试（后端按登录人收窄）
 *
 * `view` 控制展示「投递处理」还是「面试与 Offer」，由外层页签驱动。
 */
import { computed, onMounted, reactive, ref, watch } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import CompanyAvatar from "@/components/jobs/CompanyAvatar.vue";
import {
  jobFlowApi,
  type ApplicationItem,
  type ApplicationStatus,
  type FlowScope,
  type FlowSummary,
  type InterviewItem,
  type OfferItem
} from "@/api/admin/jobFlow.ts";

const props = withDefaults(
  defineProps<{
    /** 数据范围：管理员全站 / 教师本人职位 */
    scope?: FlowScope;
    /** 展示哪一块 */
    view?: "applications" | "interview";
    /** 只看某个职位的投递（从职位详情「查看投递」进入时使用） */
    jobId?: string;
  }>(),
  { scope: "admin", view: "applications", jobId: "" }
);

/** 推进投递 / 处理改期后通知外层刷新统计 */
const emit = defineEmits<{ changed: []; clearJob: [] }>();

/** 统一的日期展示：列表里只要到分钟，避免宽表被时间戳挤爆 */
const formatTime = (iso: string | null): string => {
  if (!iso) return "—";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  const p = (n: number): string => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
};

// ---- 投递 ----
const applications = ref<ApplicationItem[]>([]);
const flow = ref<FlowSummary>({
  submitted: 0,
  screening: 0,
  interview: 0,
  offer: 0,
  accepted: 0,
  rejected: 0,
  withdrawn: 0
});
const keyword = ref("");
const statusFilter = ref<ApplicationStatus | "">("");
const page = ref(1);
const pageSize = ref(10);
const total = ref(0);
const loading = ref(false);
let searchTimer: number | undefined;

const fetchApplications = async (): Promise<void> => {
  loading.value = true;
  try {
    const [list, summary] = await Promise.all([
      jobFlowApi.listApplications(
        {
          job_id: props.jobId || undefined,
          keyword: keyword.value.trim() || undefined,
          status: statusFilter.value || undefined,
          page: page.value,
          page_size: pageSize.value
        },
        props.scope
      ),
      jobFlowApi.summary(props.scope)
    ]);
    if (!list.items.length && page.value > 1) {
      page.value -= 1;
      loading.value = false;
      await fetchApplications();
      return;
    }
    applications.value = list.items;
    total.value = list.total;
    flow.value = summary;
  } catch {
    // 请求层已统一提示，保留上一次数据
  } finally {
    loading.value = false;
  }
};

const onSearchInput = (): void => {
  window.clearTimeout(searchTimer);
  searchTimer = window.setTimeout(() => {
    page.value = 1;
    void fetchApplications();
  }, 300);
};

const onFilterChange = (): void => {
  page.value = 1;
  void fetchApplications();
};

const onSizeChange = (): void => {
  page.value = 1;
  void fetchApplications();
};

/** 可推进的下一状态；已撤回 / 已结束不再推进 */
const nextStatuses = (status: ApplicationStatus): string[] => {
  switch (status) {
    case "submitted":
      return ["screening", "rejected"];
    case "screening":
      return ["interview", "rejected"];
    case "interview":
      return ["offer", "rejected"];
    case "offer":
      return ["accepted", "rejected"];
    default:
      return [];
  }
};

const appStatusLabel = (status: string): string =>
  ({
    submitted: "待筛选",
    screening: "筛选中",
    interview: "面试中",
    offer: "已发 Offer",
    accepted: "已接受",
    rejected: "已结束",
    withdrawn: "已撤回"
  })[status] ?? status;

const advance = async (row: ApplicationItem, status: string): Promise<void> => {
  try {
    const { value } = await ElMessageBox.prompt(
      `将 ${row.student_name} 在「${row.job_title}」的投递推进为「${appStatusLabel(status)}」`,
      "推进投递",
      {
        confirmButtonText: "确认推进",
        cancelButtonText: "取消",
        inputType: "textarea",
        inputPlaceholder: "备注可选（学生将收到站内通知）"
      }
    );
    await jobFlowApi.updateApplicationStatus(
      row.id,
      { status: status as Exclude<ApplicationStatus, "submitted" | "withdrawn">, remark: value || undefined },
      props.scope
    );
    ElMessage.success("已推进并通知学生");
    await fetchApplications();
    emit("changed");
  } catch {
    // 取消或请求层已提示
  }
};

// ---- 面试与 Offer ----
const interviews = ref<InterviewItem[]>([]);
const offers = ref<OfferItem[]>([]);
const flowLoading = ref(false);

const fetchFlow = async (): Promise<void> => {
  flowLoading.value = true;
  try {
    const [iv, of] = await Promise.all([
      jobFlowApi.listInterviews(200, props.scope),
      jobFlowApi.listOffers(50, props.scope)
    ]);
    interviews.value = iv;
    offers.value = of;
  } catch {
    // 保留上一次数据
  } finally {
    flowLoading.value = false;
  }
};

const ivStatusLabel = (status: string): string =>
  ({
    scheduled: "已排期",
    confirmed: "已确认",
    reschedule_requested: "申请改期",
    completed: "已完成",
    cancelled: "已取消",
    no_show: "未出席"
  })[status] ?? status;

const offerStatusLabel = (status: string): string =>
  ({
    issued: "待答复",
    accepted: "已接受",
    rejected: "已婉拒",
    expired: "已过期"
  })[status] ?? status;

const reschedulePending = computed(
  () =>
    interviews.value.filter(
      (i) => !!i.reschedule_note && (i.status === "scheduled" || i.status === "confirmed")
    ).length
);

/** 待处理的改期申请排在最前，避免被长列表淹没 */
const sortedInterviews = computed(() =>
  [...interviews.value].sort((a, b) => {
    const aw = a.reschedule_note ? 1 : 0;
    const bw = b.reschedule_note ? 1 : 0;
    return bw - aw;
  })
);

// ---- 改期处理弹窗 ----
const rs = reactive({
  visible: false,
  saving: false,
  id: "",
  student: "",
  company: "",
  jobTitle: "",
  reason: "",
  currentAt: "" as string | Date,
  newTime: null as Date | null,
  reply: ""
});

const openResolve = (iv: InterviewItem): void => {
  rs.visible = true;
  rs.saving = false;
  rs.id = iv.id;
  rs.student = iv.student_name;
  rs.company = iv.company;
  rs.jobTitle = iv.job_title;
  rs.reason = iv.reschedule_note ?? "";
  rs.currentAt = iv.scheduled_at ?? "";
  // 默认给一个合理的候选时间：原时间 +1 天（无原时间则用当前 +3 天）
  const base = iv.scheduled_at ? new Date(iv.scheduled_at) : new Date();
  rs.newTime = new Date(base.getTime() + (iv.scheduled_at ? 86400000 : 3 * 86400000));
  rs.reply = "";
};

const submitResolve = async (action: "reschedule" | "keep"): Promise<void> => {
  if (action === "reschedule") {
    if (!rs.newTime) {
      ElMessage.warning("请选择新的面试时间");
      return;
    }
    if (new Date(rs.newTime).getTime() <= Date.now()) {
      ElMessage.warning("新的面试时间需晚于当前时间");
      return;
    }
  }
  rs.saving = true;
  try {
    await jobFlowApi.resolveReschedule(
      rs.id,
      {
        action,
        scheduled_at: action === "reschedule" ? new Date(rs.newTime as Date).toISOString() : null,
        note: rs.reply.trim() || null
      },
      props.scope
    );
    ElMessage.success(
      action === "reschedule" ? "已调整面试时间并通知学生" : "已确认维持原时间并通知学生"
    );
    rs.visible = false;
    await fetchFlow();
    emit("changed");
  } catch {
    // 请求层已统一提示
  } finally {
    rs.saving = false;
  }
};

// ---- 生命周期 ----
const load = (): void => {
  if (props.view === "applications") {
    void fetchApplications();
  } else {
    void fetchFlow();
  }
};

watch(() => [props.view, props.jobId], load);
onMounted(load);

defineExpose({ refresh: load });
</script>

<template>
  <!-- ========== 投递处理 ========== -->
  <div v-if="view === 'applications'" class="table-card">
    <div v-if="jobId" class="job-filter-chip">
      <span>仅显示所选职位的投递</span>
      <button type="button" @click="emit('clearJob')">查看全部投递</button>
    </div>
    <div class="flow-summary">
      <span>待筛选 <b>{{ flow.submitted }}</b></span>
      <span>筛选中 <b>{{ flow.screening }}</b></span>
      <span>面试中 <b>{{ flow.interview }}</b></span>
      <span>已发 Offer <b>{{ flow.offer }}</b></span>
      <span>已接受 <b>{{ flow.accepted }}</b></span>
      <span>已结束 <b>{{ flow.rejected }}</b></span>
      <span class="muted">已撤回 <b>{{ flow.withdrawn }}</b></span>
    </div>

    <div class="filter-row">
      <input
        v-model="keyword"
        type="text"
        class="filter-search"
        placeholder="搜索学生 / 职位 / 公司"
        @input="onSearchInput"
      />
      <select v-model="statusFilter" class="filter-select" @change="onFilterChange">
        <option value="">全部状态</option>
        <option value="submitted">待筛选</option>
        <option value="screening">筛选中</option>
        <option value="interview">面试中</option>
        <option value="offer">已发 Offer</option>
        <option value="accepted">已接受</option>
        <option value="rejected">已结束</option>
        <option value="withdrawn">已撤回</option>
      </select>
    </div>

    <el-table v-loading="loading" :data="applications" height="100%" class="app-table">
      <el-table-column label="学生" min-width="140">
        <template #default="{ row }">
          <p class="cell-name">{{ row.student_name }}</p>
          <p class="cell-sub">{{ row.student_no || row.major || "—" }}</p>
        </template>
      </el-table-column>
      <el-table-column label="投递职位" min-width="200">
        <template #default="{ row }">
          <p class="cell-name">{{ row.job_title }}</p>
          <p class="cell-sub">{{ row.company }}</p>
        </template>
      </el-table-column>
      <el-table-column label="简历" min-width="150">
        <template #default="{ row }">{{ row.resume_title || "无简历" }}</template>
      </el-table-column>
      <el-table-column label="状态" width="110">
        <template #default="{ row }">
          <span class="app-badge" :class="row.status">{{ appStatusLabel(row.status) }}</span>
        </template>
      </el-table-column>
      <el-table-column label="最近备注" min-width="180">
        <template #default="{ row }">
          <span :class="{ 'remark-muted': row.status === 'withdrawn' }">{{ row.last_remark || "—" }}</span>
        </template>
      </el-table-column>
      <el-table-column label="更新时间" width="120">
        <template #default="{ row }">{{ formatTime(row.updated_at) }}</template>
      </el-table-column>
      <el-table-column label="操作" width="210" fixed="right">
        <template #default="{ row }">
          <div v-if="nextStatuses(row.status).length" class="advance-group">
            <button
              v-for="s in nextStatuses(row.status)"
              :key="s"
              type="button"
              class="advance-btn"
              :class="s"
              @click="advance(row, s)"
            >
              {{ appStatusLabel(s) }}
            </button>
          </div>
          <span v-else class="op-none">
            {{ row.status === "withdrawn" ? "学生已撤回" : "流程已结束" }}
          </span>
        </template>
      </el-table-column>
    </el-table>

    <div class="list-pager">
      <el-pagination
        v-model:current-page="page"
        v-model:page-size="pageSize"
        :total="total"
        :page-sizes="[10, 20, 50]"
        layout="total, sizes, prev, pager, next"
        small
        background
        @current-change="fetchApplications"
        @size-change="onSizeChange"
      />
    </div>
  </div>

  <!-- ========== 面试与 Offer ========== -->
  <div v-else class="interview-grid">
    <div class="table-card" v-loading="flowLoading">
      <div class="panel-head">
        <span class="panel-title">面试安排</span>
        <span v-if="reschedulePending" class="pending-chip">
          待处理改期 {{ reschedulePending }} 条
        </span>
      </div>
      <div v-if="!interviews.length" class="rows-empty">暂无面试安排记录</div>
      <div v-for="iv in sortedInterviews" :key="iv.id" class="flow-item">
        <CompanyAvatar :company="iv.company" :logo="iv.company_logo" :size="38" :radius="10" />
        <div class="flow-item-main">
          <p class="cell-name">{{ iv.student_name }} · {{ iv.job_title }}</p>
          <p class="cell-sub">
            第 {{ iv.round }} 轮 · {{ iv.mode === "online" ? "线上" : "现场" }}
            <template v-if="iv.scheduled_at"> · {{ formatTime(iv.scheduled_at) }}</template>
            <template v-if="iv.location"> · {{ iv.location }}</template>
            <template v-if="iv.meeting_url"> · 会议链接已建</template>
          </p>
          <p v-if="iv.reschedule_note" class="iv-reschedule-note">
            学生申请改期：{{ iv.reschedule_note }}
          </p>
        </div>
        <div class="flow-item-side">
          <span class="iv-status" :class="{ requested: iv.reschedule_note }">
            {{ iv.reschedule_note ? "待改期" : ivStatusLabel(iv.status) }}
          </span>
          <el-button
            v-if="iv.reschedule_note"
            type="primary"
            size="small"
            plain
            @click="openResolve(iv)"
          >处理改期</el-button>
        </div>
      </div>
    </div>

    <div class="table-card" v-loading="flowLoading">
      <div class="panel-head">
        <span class="panel-title">Offer 记录</span>
        <span class="panel-hint">学生接受 / 婉拒后状态自动同步</span>
      </div>
      <div v-if="!offers.length" class="rows-empty">暂无 Offer 记录</div>
      <div v-for="o in offers" :key="o.id" class="flow-item">
        <CompanyAvatar :company="o.company" :logo="o.company_logo" :size="38" :radius="10" />
        <div class="flow-item-main">
          <p class="cell-name">{{ o.student_name }} · {{ o.job_title }}</p>
          <p class="cell-sub">
            {{ o.company }} · {{ o.position || "—" }} · {{ o.salary || "薪资面议" }}
            <template v-if="o.expires_at"> · 有效期至 {{ formatTime(o.expires_at) }}</template>
          </p>
        </div>
        <span class="iv-status" :class="o.status">{{ offerStatusLabel(o.status) }}</span>
      </div>
    </div>
  </div>

  <!-- 改期处理 -->
  <el-dialog v-model="rs.visible" title="处理面试改期申请" width="520px" destroy-on-close>
    <p class="rs-title">{{ rs.student }} · {{ rs.company }} · {{ rs.jobTitle }}</p>
    <div class="rs-block">
      <span class="rs-label">学生原因</span>
      <p class="rs-reason">{{ rs.reason || "—" }}</p>
    </div>
    <div class="rs-block">
      <span class="rs-label">原定时间</span>
      <p class="rs-reason">{{ rs.currentAt ? formatTime(rs.currentAt as string) : "未排期" }}</p>
    </div>
    <el-form label-width="88px" class="rs-form">
      <el-form-item label="新面试时间">
        <el-date-picker
          v-model="rs.newTime"
          type="datetime"
          placeholder="选择新的面试时间"
          format="YYYY-MM-DD HH:mm"
          style="width: 100%"
        />
      </el-form-item>
      <el-form-item label="回复说明">
        <el-input
          v-model="rs.reply"
          type="textarea"
          :rows="3"
          maxlength="200"
          show-word-limit
          placeholder="可选，例如：已协调到周五下午，请提前 10 分钟进入会议"
        />
      </el-form-item>
    </el-form>
    <template #footer>
      <el-button @click="rs.visible = false">取消</el-button>
      <el-button :loading="rs.saving" @click="submitResolve('keep')">维持原时间</el-button>
      <el-button type="primary" :loading="rs.saving" @click="submitResolve('reschedule')">
        调整到新时间
      </el-button>
    </template>
  </el-dialog>
</template>

<style scoped lang="scss">
.table-card {
  flex: 1; min-height: 0; display: flex; flex-direction: column;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px; padding: 14px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.app-table { flex: 1; min-height: 0; }

.job-filter-chip {
  flex: 0 0 auto; display: flex; align-items: center; gap: 10px; margin-bottom: 10px;
  padding: 6px 12px; border-radius: 10px; font-size: 12.5px;
  color: var(--el-color-primary-dark-2); background: var(--el-color-primary-light-9);
  button {
    margin-left: auto; padding: 0; border: none; background: transparent; cursor: pointer;
    font: inherit; font-size: 12.5px; color: var(--el-color-primary);
    &:hover { text-decoration: underline; }
  }
}

.flow-summary {
  flex: 0 0 auto; display: flex; gap: 18px; flex-wrap: wrap; margin-bottom: 12px;
  font-size: 13px; color: var(--el-text-color-secondary);
  b { color: var(--el-text-color-primary); font-weight: 700; }
  .muted { color: var(--el-text-color-placeholder); b { color: var(--el-text-color-secondary); } }
}

.filter-row { flex: 0 0 auto; display: flex; gap: 8px; margin-bottom: 10px; }
.filter-search {
  flex: 1; padding: 7px 12px; border-radius: 9px; font-size: 13px; outline: none;
  border: 1px solid var(--el-border-color); background: var(--el-fill-color-blank);
  color: var(--el-text-color-primary);
  &:focus { border-color: var(--el-color-primary); }
}
.filter-select {
  width: 130px; padding: 6px 8px; border-radius: 8px; font-size: 12.5px; outline: none;
  border: 1px solid var(--el-border-color); background: var(--el-fill-color-blank);
  color: var(--el-text-color-primary);
}

.list-pager { flex: 0 0 auto; display: flex; justify-content: center; padding-top: 8px; }
.rows-empty { padding: 40px 0; text-align: center; font-size: 13px; color: var(--el-text-color-placeholder); }

.cell-name { font-size: 13.5px; font-weight: 600; color: var(--el-text-color-primary); }
.cell-sub { margin-top: 2px; font-size: 11.5px; color: var(--el-text-color-secondary); }

.app-badge {
  font-size: 12px; font-weight: 700;
  &.submitted { color: var(--el-color-warning); }
  &.screening { color: var(--el-color-primary); }
  &.interview { color: #7c3aed; }
  &.offer, &.accepted { color: var(--el-color-success); }
  &.rejected { color: var(--el-color-danger); }
  &.withdrawn { color: var(--el-text-color-placeholder); }
}
.remark-muted { color: var(--el-text-color-placeholder); }

.advance-group { display: flex; gap: 6px; }
.advance-btn {
  padding: 3px 10px; border-radius: 7px; font-size: 11.5px; font-weight: 600; cursor: pointer;
  border: 1px solid var(--el-border-color); background: transparent; color: var(--el-text-color-regular);
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
  &.rejected:hover { border-color: var(--el-color-danger); color: var(--el-color-danger); }
  &.offer:hover, &.accepted:hover { border-color: var(--el-color-success); color: var(--el-color-success); }
}
.op-none { font-size: 12px; color: var(--el-text-color-placeholder); }

.interview-grid {
  flex: 1; min-height: 0;
  display: grid; grid-template-columns: 1fr 1fr; gap: 14px; align-items: stretch;
  .table-card { overflow-y: auto; }
}
.panel-head { display: flex; align-items: center; gap: 10px; margin-bottom: 10px; }
.panel-title { font-size: 15px; font-weight: 700; color: var(--el-text-color-primary); }
.panel-hint { font-size: 11.5px; color: var(--el-text-color-placeholder); }
.pending-chip {
  padding: 2px 9px; border-radius: 999px; font-size: 11.5px; font-weight: 700;
  color: var(--el-color-warning-dark-2); background: var(--el-color-warning-light-9);
}
.flow-item {
  display: flex; align-items: center; gap: 10px;
  padding: 10px 12px; border-radius: 10px; background: var(--el-fill-color-lighter); margin-bottom: 8px;
}
.flow-item-main { min-width: 0; flex: 1; }
.flow-item-side { flex: none; display: flex; flex-direction: column; align-items: flex-end; gap: 6px; }
.iv-reschedule-note {
  margin: 4px 0 0; font-size: 11.5px; line-height: 1.5;
  color: var(--el-color-warning-dark-2);
}
.iv-status {
  flex-shrink: 0; font-size: 12px; font-weight: 700; color: var(--el-text-color-regular);
  &.accepted { color: var(--el-color-success); }
  &.rejected, &.cancelled, &.no_show, &.expired { color: var(--el-color-danger); }
  &.issued { color: var(--el-color-warning); }
  &.requested { color: var(--el-color-warning-dark-2); background: var(--el-color-warning-light-9); padding: 2px 8px; border-radius: 999px; }
}

.rs-title { margin: 0 0 12px; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.rs-block { margin-bottom: 10px; }
.rs-label { display: block; font-size: 11.5px; color: var(--el-text-color-secondary); }
.rs-reason { margin: 2px 0 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-primary); }
.rs-form { margin-top: 6px; }
</style>
