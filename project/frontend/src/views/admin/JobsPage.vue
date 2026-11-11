<template>
  <div class="admin-shell">
    <AdminHero
      title="招聘信息"
      subtitle="发布与维护面向学生的招聘职位，集中处理投递并跟进面试与 Offer 直至签约。"
    >
      <template #actions>
        <el-button v-if="view === 'manage'" type="primary" @click="openCreate">
          <el-icon><Plus /></el-icon>发布职位
        </el-button>
      </template>

      <template #stats>
        <AdminStat :value="stats.published" label="在招职位" tone="primary" />
        <AdminStat :value="stats.total_applications" label="累计投递" />
        <AdminStat :value="stats.total_views" label="累计浏览" />
        <AdminStat :value="stats.draft" label="草稿" tone="muted" />
        <AdminStat :value="stats.closed" label="已关闭" tone="muted" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="tab in viewTabs"
              :key="tab.key"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': view === tab.key }"
              @click="switchView(tab.key)"
            >
              {{ tab.label }}
            </button>
          </div>
        </div>
      </template>
    </AdminHero>

    <!-- ========== 职位管理 ========== -->
    <div v-if="view === 'manage'" class="manage-grid">
      <div class="list-card">
        <div class="status-tabs">
          <button
            v-for="tab in statusTabs"
            :key="tab.key"
            type="button"
            class="status-tab"
            :class="{ active: statusFilter === tab.key }"
            @click="switchStatus(tab.key)"
          >
            {{ tab.label }} <i class="tab-count">{{ tabCount(tab.key) }}</i>
          </button>
        </div>
        <div class="filter-row">
          <input
            v-model="keyword"
            type="text"
            class="filter-search"
            placeholder="搜索职位名称 / 公司名称"
            @input="onSearchInput"
          />
          <select v-model="typeFilter" class="filter-select" @change="onTypeFilterChange">
            <option value="">全部类型</option>
            <option v-for="t in typeOptions" :key="t" :value="t">{{ t }}</option>
          </select>
        </div>

        <div class="job-rows">
          <div v-if="!jobsLoading && !jobs.length" class="rows-empty">没有符合条件的职位</div>
          <button
            v-for="job in jobs"
            :key="job.id"
            type="button"
            class="job-row"
            :class="{ active: selectedId === job.id }"
            @click="selectedId = job.id"
          >
            <div class="job-row-main">
              <p class="job-row-title">
                {{ job.title }}
                <i class="mini-tag" :class="job.employment_type === '实习' ? 'warn' : 'primary'">
                  {{ job.employment_type || "全职" }}
                </i>
              </p>
              <p class="job-row-sub">{{ job.location || "—" }} · {{ job.publisher_name || "管理员" }} 发布</p>
            </div>
            <div class="job-row-meta">
              <span class="salary-text">{{ job.salary_text }}</span>
              <span class="apply-text">投递 {{ job.application_count }} / 浏览 {{ job.view_count }}</span>
              <span class="row-actions">
                <i class="action-link" @click.stop="openEdit(job)">编辑</i>
                <i
                  v-if="job.status === 'published'"
                  class="action-link"
                  @click.stop="closeJob(job)"
                >下架</i>
                <i
                  v-else-if="job.status === 'draft'"
                  class="action-link"
                  @click.stop="publishJob(job)"
                >上架</i>
                <i class="action-link danger" @click.stop="removeJob(job)">删除</i>
              </span>
            </div>
          </button>
        </div>
        <div v-if="jobsTotal > jobsPageSize" class="list-pager">
          <el-pagination
            v-model:current-page="jobsPage"
            :page-size="jobsPageSize"
            :total="jobsTotal"
            layout="prev, pager, next"
            small
            background
            @current-change="fetchJobs"
          />
        </div>
      </div>

      <!-- 右侧职位详情 -->
      <aside class="detail-card">
        <template v-if="selected">
          <div class="detail-head">
            <span class="company-logo">{{ selected.company.charAt(0) }}</span>
            <div class="detail-title">
              <p class="detail-name">{{ selected.title }}</p>
              <p class="detail-company">
                {{ selected.company }}
                <i class="mini-tag" :class="selected.status === 'published' ? 'ok' : 'muted'">
                  {{ statusLabel(selected.status) }}
                </i>
              </p>
            </div>
          </div>
          <div class="detail-facts">
            <div class="fact"><small>薪资</small><b>{{ selected.salary_text }}</b></div>
            <div class="fact"><small>类型</small><b>{{ selected.employment_type || "—" }}</b></div>
            <div class="fact"><small>城市 / 学历</small><b>{{ selected.location || "—" }} · {{ selected.degree_required || "不限" }}</b></div>
            <div class="fact"><small>截止时间</small><b>{{ selected.deadline || "—" }}</b></div>
            <div class="fact">
              <small>发布时间</small>
              <b>{{ formatTime(selected.published_at || selected.created_at) }}</b>
            </div>
            <div class="fact">
              <small>数据</small>
              <b>浏览 {{ selected.view_count }} · 投递 {{ selected.application_count }}</b>
            </div>
            <div class="fact"><small>发布人</small><b>{{ selected.publisher_name || "管理员" }}</b></div>
          </div>
          <div v-if="selected.tags.length" class="detail-tags">
            <span v-for="t in selected.tags" :key="t.id" class="skill-tag">{{ t.name }}</span>
          </div>
          <div v-if="selected.skills.length" class="detail-tags">
            <span v-for="s in selected.skills" :key="s" class="skill-tag plain">{{ s }}</span>
          </div>
          <div class="detail-desc">
            <b>职位描述</b>
            <pre class="desc-text">{{ selected.description || "—" }}</pre>
          </div>
          <div class="detail-actions">
            <el-button size="small" @click="openEdit(selected)">编辑</el-button>
            <el-button
              v-if="selected.status === 'published'"
              size="small"
              type="warning"
              @click="closeJob(selected)"
            >下架</el-button>
            <el-button
              v-else-if="selected.status === 'draft'"
              size="small"
              type="success"
              @click="publishJob(selected)"
            >上架</el-button>
            <el-button size="small" @click="goApplicants(selected)">查看投递</el-button>
          </div>
        </template>
        <div v-else class="detail-empty">左侧选择职位查看详情</div>
      </aside>
    </div>

    <!-- ========== 投递处理 ========== -->
    <div v-else-if="view === 'applications'" class="table-card">
      <div class="flow-summary">
        <span>待筛选 <b>{{ flow.submitted }}</b></span>
        <span>筛选中 <b>{{ flow.screening }}</b></span>
        <span>面试中 <b>{{ flow.interview }}</b></span>
        <span>已发 Offer <b>{{ flow.offer }}</b></span>
        <span>已接受 <b>{{ flow.accepted }}</b></span>
        <span>已拒绝 <b>{{ flow.rejected }}</b></span>
      </div>
      <div class="filter-row">
        <input
          v-model="appKeyword"
          type="text"
          class="filter-search"
          placeholder="搜索学生 / 职位 / 公司"
          @input="onAppSearchInput"
        />
        <select v-model="appStatusFilter" class="filter-select" @change="onAppFilterChange">
          <option value="">全部状态</option>
          <option value="submitted">待筛选</option>
          <option value="screening">筛选中</option>
          <option value="interview">面试中</option>
          <option value="offer">已发 Offer</option>
          <option value="accepted">已接受</option>
          <option value="rejected">已拒绝</option>
        </select>
      </div>
      <el-table v-loading="appLoading" :data="applications" size="default" height="100%" class="app-table">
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
        <el-table-column label="简历" min-width="160">
          <template #default="{ row }">{{ row.resume_title || "无简历" }}</template>
        </el-table-column>
        <el-table-column label="状态" width="110">
          <template #default="{ row }">
            <span class="app-badge" :class="row.status">{{ appStatusLabel(row.status) }}</span>
          </template>
        </el-table-column>
        <el-table-column label="最近备注" min-width="150">
          <template #default="{ row }">{{ row.last_remark || "—" }}</template>
        </el-table-column>
        <el-table-column label="更新时间" width="120">
          <template #default="{ row }">{{ formatTime(row.updated_at) }}</template>
        </el-table-column>
        <el-table-column label="操作" width="210" fixed="right">
          <template #default="{ row }">
            <div class="advance-group">
              <button
                v-for="s in nextStatuses(row.status)"
                :key="s"
                type="button"
                class="advance-btn"
                :class="s"
                @click="advance(row, s)"
              >{{ appStatusLabel(s) }}</button>
            </div>
          </template>
        </el-table-column>
      </el-table>
      <div class="list-pager">
        <el-pagination
          v-model:current-page="appPage"
          v-model:page-size="appPageSize"
          :total="appTotal"
          :page-sizes="[10, 20, 50]"
          layout="total, sizes, prev, pager, next"
          small
          background
          @current-change="fetchApplications"
          @size-change="onAppSizeChange"
        />
      </div>
    </div>

    <!-- ========== 面试与 Offer ========== -->
    <div v-else class="interview-grid">
      <div class="table-card">
        <div class="panel-title">面试安排</div>
        <div v-if="!interviews.length" class="rows-empty">暂无面试安排记录</div>
        <div v-for="iv in interviews" :key="iv.id" class="flow-item">
          <div>
            <p class="cell-name">{{ iv.student_name }} · {{ iv.job_title }}</p>
            <p class="cell-sub">
              第 {{ iv.round }} 轮 · {{ iv.mode === "online" ? "线上" : "现场" }}
              <template v-if="iv.scheduled_at"> · {{ formatTime(iv.scheduled_at) }}</template>
              <template v-if="iv.location"> · {{ iv.location }}</template>
              <template v-if="iv.meeting_url"> · 会议链接已建</template>
            </p>
          </div>
          <span class="iv-status">{{ ivStatusLabel(iv.status) }}</span>
        </div>
      </div>
      <div class="table-card">
        <div class="panel-title">Offer 记录</div>
        <div v-if="!offers.length" class="rows-empty">暂无 Offer 记录</div>
        <div v-for="o in offers" :key="o.id" class="flow-item">
          <div>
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

    <!-- 新建 / 编辑职位弹窗 -->
    <el-dialog
      v-model="jobDialog.visible"
      :title="jobDialog.mode === 'create' ? '发布职位' : `编辑 ${jobDialog.originalTitle}`"
      width="640px"
      destroy-on-close
    >
      <el-form label-width="90px">
        <el-form-item label="职位名称" required>
          <el-input v-model="jobDialog.title" maxlength="80" placeholder="如 Java后端开发工程师（日常实习）" />
        </el-form-item>
        <el-form-item label="公司名称" required>
          <el-input v-model="jobDialog.company" maxlength="60" placeholder="如 字节跳动" />
        </el-form-item>
        <el-form-item label="类型">
          <div class="form-inline">
            <el-select v-model="jobDialog.employment_type" style="width: 150px">
              <el-option label="全职" value="全职" />
              <el-option label="实习" value="实习" />
              <el-option label="兼职" value="兼职" />
            </el-select>
            <el-input v-model="jobDialog.location" maxlength="40" placeholder="城市（如 杭州）" style="flex: 1" />
          </div>
        </el-form-item>
        <el-form-item label="薪资">
          <div class="form-inline">
            <el-input-number v-model="jobDialog.salary_min" :min="0" :max="1000" style="width: 140px" />
            <span class="dash">–</span>
            <el-input-number v-model="jobDialog.salary_max" :min="0" :max="1000" style="width: 140px" />
            <span class="dash">K/月</span>
          </div>
        </el-form-item>
        <el-form-item label="学历要求">
          <el-select v-model="jobDialog.degree_required" style="width: 200px" clearable>
            <el-option label="不限" :value="null" />
            <el-option label="专科" value="专科" />
            <el-option label="本科" value="本科" />
            <el-option label="硕士" value="硕士" />
            <el-option label="博士" value="博士" />
          </el-select>
        </el-form-item>
        <el-form-item label="技能标签">
          <el-input v-model="jobDialog.skillsText" placeholder="逗号分隔，如 Python, PyTorch, Linux" />
        </el-form-item>
        <el-form-item label="截止日期">
          <el-date-picker v-model="jobDialog.deadline" type="date" value-format="YYYY-MM-DD" />
        </el-form-item>
        <el-form-item label="岗位分类">
          <el-select v-model="jobDialog.tag_ids" multiple collapse-tags collapse-tags-tooltip placeholder="可多选（来自标签管理）" style="width: 100%">
            <el-option v-for="t in tagOptions" :key="t.id" :label="t.name" :value="t.id" />
          </el-select>
        </el-form-item>
        <el-form-item label="职位描述" required>
          <el-input v-model="jobDialog.description" type="textarea" :rows="5" maxlength="5000" placeholder="工作内容与任职要求" />
        </el-form-item>
        <el-form-item v-if="jobDialog.mode === 'create'" label="发布">
          <el-switch v-model="jobDialog.publishNow" active-text="创建后立即上架" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="jobDialog.visible = false">取消</el-button>
        <el-button type="primary" :loading="jobDialog.saving" @click="saveJob">
          {{ jobDialog.mode === "create" ? (jobDialog.publishNow ? "发布" : "保存草稿") : "保存并生效" }}
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { Plus } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import {
  jobApi,
  type Job,
  type JobStats,
  type JobStatus,
} from "@/api/job.ts";
import {
  jobFlowApi,
  type ApplicationItem,
  type ApplicationStatus,
  type FlowSummary,
  type InterviewItem,
  type OfferItem,
} from "@/api/admin/jobFlow.ts";
import { tagApi, type Tag } from "@/api/tag.ts";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";

const viewTabs = [
  { key: "manage", label: "职位管理" },
  { key: "applications", label: "投递处理" },
  { key: "flow", label: "面试与 Offer" },
] as const;
const view = ref<"manage" | "applications" | "flow">("manage");

const jobsLoading = ref(false);

// ---- 职位管理 ----
const jobs = ref<Job[]>([]);
const jobsTotal = ref(0);
/** 职位列表分页：一屏 10 条，超出翻页 */
const jobsPage = ref(1);
const jobsPageSize = ref(10);
const stats = ref<JobStats>({
  total: 0,
  published: 0,
  draft: 0,
  closed: 0,
  expired: 0,
  total_applications: 0,
  total_views: 0,
});
const statusFilter = ref<"" | JobStatus | "expired">("");
const keyword = ref("");
const typeFilter = ref("");
const selectedId = ref("");
const typeOptions = ["全职", "实习", "兼职"];
let searchTimer: number | undefined;

const statusTabs = [
  { key: "", label: "全部" },
  { key: "published", label: "发布中" },
  { key: "draft", label: "草稿" },
  { key: "expired", label: "已截止" },
  { key: "closed", label: "已关闭" },
] as const;

const tabCount = (key: string): number => {
  const s = stats.value;
  if (key === "") return s.total;
  if (key === "published") return s.published;
  if (key === "draft") return s.draft;
  if (key === "expired") return s.expired;
  return s.closed;
};

const selected = computed(() => jobs.value.find((j) => j.id === selectedId.value) ?? null);

const fetchJobs = async (): Promise<void> => {
  jobsLoading.value = true;
  try {
    const [res, stat] = await Promise.all([
      jobApi.managedList("admin", {
        keyword: keyword.value.trim() || undefined,
        status: (statusFilter.value || "") as JobStatus | "",
        employment_type: typeFilter.value || undefined,
        page: jobsPage.value,
        page_size: jobsPageSize.value,
      }),
      jobApi.managedStats("admin"),
    ]);
    // 删除/筛到空页时回退一页
    if (!res.items.length && jobsPage.value > 1) {
      jobsPage.value -= 1;
      jobsLoading.value = false;
      await fetchJobs();
      return;
    }
    jobs.value = res.items;
    jobsTotal.value = res.total;
    stats.value = stat;
    if (res.items.length && !res.items.some((j) => j.id === selectedId.value)) {
      selectedId.value = res.items[0]?.id ?? "";
    }
  } catch {
    // 保留上一次数据
  } finally {
    jobsLoading.value = false;
  }
};

const switchStatus = (key: "" | JobStatus | "expired"): void => {
  statusFilter.value = key;
  jobsPage.value = 1;
  void fetchJobs();
};

const onTypeFilterChange = (): void => {
  jobsPage.value = 1;
  void fetchJobs();
};

const onSearchInput = (): void => {
  window.clearTimeout(searchTimer);
  searchTimer = window.setTimeout(() => {
    jobsPage.value = 1;
    void fetchJobs();
  }, 300);
};

const switchView = (key: "manage" | "applications" | "flow"): void => {
  view.value = key;
  if (key === "applications") fetchApplications();
  if (key === "flow") fetchFlow();
};

const publishJob = async (job: Job): Promise<void> => {
  await jobApi.publish("admin", job.id);
  ElMessage.success("职位已上架，学生端立即可见");
  await fetchJobs();
};

const closeJob = async (job: Job): Promise<void> => {
  await jobApi.close("admin", job.id);
  ElMessage.success("职位已下架");
  await fetchJobs();
};

const removeJob = async (job: Job): Promise<void> => {
  try {
    await ElMessageBox.confirm(`确定删除「${job.title}」（${job.company}）吗？`, "删除确认", {
      confirmButtonText: "删除",
      cancelButtonText: "取消",
      type: "warning",
    });
    await jobApi.remove("admin", job.id);
    ElMessage.success("职位已删除");
    await fetchJobs();
  } catch {
    // 用户取消
  }
};

const goApplicants = (_job: Job): void => {
  view.value = "applications";
  fetchApplications();
};

// ---- 新建 / 编辑弹窗 ----
const tagOptions = ref<Tag[]>([]);
const jobDialog = reactive({
  visible: false,
  mode: "create" as "create" | "edit",
  id: "",
  originalTitle: "",
  title: "",
  company: "",
  employment_type: "全职",
  location: "",
  salary_min: null as number | null,
  salary_max: null as number | null,
  degree_required: null as string | null,
  skillsText: "",
  deadline: null as string | null,
  tag_ids: [] as string[],
  description: "",
  publishNow: false,
  saving: false,
});

const openCreate = async (): Promise<void> => {
  Object.assign(jobDialog, {
    mode: "create",
    id: "",
    originalTitle: "",
    title: "",
    company: "",
    employment_type: "全职",
    location: "",
    salary_min: null,
    salary_max: null,
    degree_required: null,
    skillsText: "",
    deadline: null,
    tag_ids: [],
    description: "",
    publishNow: false,
    saving: false,
    visible: true,
  });
  await ensureTags();
};

const openEdit = async (job: Job): Promise<void> => {
  Object.assign(jobDialog, {
    mode: "edit",
    id: job.id,
    originalTitle: job.title,
    title: job.title,
    company: job.company,
    employment_type: job.employment_type || "全职",
    location: job.location || "",
    salary_min: job.salary_min,
    salary_max: job.salary_max,
    degree_required: job.degree_required,
    skillsText: job.skills.join(", "),
    deadline: job.deadline,
    tag_ids: job.tags.map((t) => t.id),
    description: job.description,
    publishNow: false,
    saving: false,
    visible: true,
  });
  await ensureTags();
};

const ensureTags = async (): Promise<void> => {
  if (!tagOptions.value.length) {
    try {
      tagOptions.value = await tagApi.list(false, "job_category");
    } catch {
      tagOptions.value = [];
    }
  }
};

const saveJob = async (): Promise<void> => {
  const title = jobDialog.title.trim();
  const company = jobDialog.company.trim();
  if (!title || !company) {
    ElMessage.warning("请填写职位名称与公司名称");
    return;
  }
  if (!jobDialog.description.trim()) {
    ElMessage.warning("请填写职位描述");
    return;
  }
  const payload = {
    title,
    company,
    employment_type: jobDialog.employment_type || null,
    location: jobDialog.location.trim() || null,
    salary_min: jobDialog.salary_min,
    salary_max: jobDialog.salary_max,
    degree_required: jobDialog.degree_required,
    skills: jobDialog.skillsText
      .split(/[,，]/)
      .map((s) => s.trim())
      .filter(Boolean),
    description: jobDialog.description.trim(),
    deadline: jobDialog.deadline || null,
    tag_ids: jobDialog.tag_ids,
  };
  jobDialog.saving = true;
  try {
    if (jobDialog.mode === "create") {
      await jobApi.create("admin", {
        ...payload,
        status: jobDialog.publishNow ? "published" : "draft",
      });
      ElMessage.success(jobDialog.publishNow ? "职位已发布并对学生可见" : "草稿已保存");
    } else {
      await jobApi.update("admin", jobDialog.id, payload);
      ElMessage.success("职位已更新");
    }
    jobDialog.visible = false;
    await fetchJobs();
  } catch {
    // 错误已由 request 拦截器提示
  } finally {
    jobDialog.saving = false;
  }
};

// ---- 投递处理 ----
const applications = ref<ApplicationItem[]>([]);
const flow = ref<FlowSummary>({
  submitted: 0,
  screening: 0,
  interview: 0,
  offer: 0,
  accepted: 0,
  rejected: 0,
});
const appKeyword = ref("");
const appStatusFilter = ref<ApplicationStatus | "">("");
const appPage = ref(1);
const appPageSize = ref(10);
const appTotal = ref(0);
const appLoading = ref(false);
let appSearchTimer: number | undefined;

const fetchApplications = async (): Promise<void> => {
  appLoading.value = true;
  try {
    const [list, summary] = await Promise.all([
      jobFlowApi.listApplications({
        keyword: appKeyword.value.trim() || undefined,
        status: appStatusFilter.value || undefined,
        page: appPage.value,
        page_size: appPageSize.value,
      }),
      jobFlowApi.summary(),
    ]);
    if (!list.items.length && appPage.value > 1) {
      appPage.value -= 1;
      appLoading.value = false;
      await fetchApplications();
      return;
    }
    applications.value = list.items;
    appTotal.value = list.total;
    flow.value = summary;
  } catch {
    // 保留上一次数据
  } finally {
    appLoading.value = false;
  }
};

/** 修改每页条数后回到第一页 */
const onAppSizeChange = (): void => {
  appPage.value = 1;
  void fetchApplications();
};

const onAppSearchInput = (): void => {
  window.clearTimeout(appSearchTimer);
  appSearchTimer = window.setTimeout(() => {
    appPage.value = 1;
    void fetchApplications();
  }, 300);
};

const onAppFilterChange = (): void => {
  appPage.value = 1;
  void fetchApplications();
};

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

const advance = async (row: ApplicationItem, status: string): Promise<void> => {
  try {
    const { value } = await ElMessageBox.prompt(
      `将 ${row.student_name} 在「${row.job_title}」的投递推进为「${appStatusLabel(status)}」`,
      "推进投递",
      {
        confirmButtonText: "确认推进",
        cancelButtonText: "取消",
        inputType: "textarea",
        inputPlaceholder: "备注可选（学生将收到站内通知）",
      },
    );
    await jobFlowApi.updateApplicationStatus(row.id, {
      status: status as "screening" | "interview" | "offer" | "accepted" | "rejected",
      remark: (value ?? "").trim() || undefined,
    });
    ElMessage.success("投递状态已更新并通知学生");
    await fetchApplications();
  } catch {
    // 用户取消
  }
};

// ---- 面试与 Offer ----
const interviews = ref<InterviewItem[]>([]);
const offers = ref<OfferItem[]>([]);

const fetchFlow = async (): Promise<void> => {
  try {
    const [iv, of] = await Promise.all([jobFlowApi.listInterviews(), jobFlowApi.listOffers()]);
    interviews.value = iv;
    offers.value = of;
  } catch {
    // 保留上一次数据
  }
};

// ---- 展示辅助 ----

const statusLabel = (status: JobStatus): string =>
  ({ draft: "草稿", published: "发布中", closed: "已关闭" })[status] ?? status;

const appStatusLabel = (status: string): string =>
  ({
    submitted: "待筛选",
    screening: "筛选中",
    interview: "面试中",
    offer: "已发 Offer",
    accepted: "已接受",
    rejected: "已拒绝",
    withdrawn: "已撤回",
  })[status] ?? status;

const ivStatusLabel = (status: string): string =>
  ({
    scheduled: "已排期",
    confirmed: "已确认",
    reschedule_requested: "申请改期",
    completed: "已完成",
    cancelled: "已取消",
    no_show: "未出席",
  })[status] ?? status;

const offerStatusLabel = (status: string): string =>
  ({ issued: "待响应", accepted: "已接受", rejected: "已拒绝", expired: "已过期" })[status] ?? status;

const formatTime = (iso: string | null): string => {
  if (!iso) return "—";
  const d = new Date(iso);
  return Number.isNaN(d.getTime())
    ? iso
    : `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
};

onMounted(() => fetchJobs());
</script>

<style scoped lang="scss">
.manage-grid {
  flex: 1; min-height: 0;
  display: grid; grid-template-columns: minmax(0, 1fr) 360px; gap: 14px; align-items: stretch;
}

@mixin apple-card {
  display: flex; flex-direction: column; min-height: 0;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px; padding: 14px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.list-card, .detail-card { @include apple-card; }
.detail-card { overflow-y: auto; }
.status-tabs { display: flex; gap: 4px; flex-wrap: wrap; margin-bottom: 10px;
  padding: 3px; border-radius: 12px;
  background: color-mix(in srgb, var(--el-fill-color-light) 82%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 30%, transparent);
  width: fit-content;
}
.status-tab {
  display: inline-flex; align-items: center; gap: 4px; height: 26px; padding: 0 10px;
  border: 0; border-radius: 8px; font-size: 12px; font-weight: 500; cursor: pointer;
  background: transparent; color: var(--el-text-color-regular);
  transition: background 0.18s ease, color 0.18s ease, box-shadow 0.18s ease;
  .tab-count { font-style: normal; font-size: 11px; color: var(--el-text-color-secondary); }
  &:hover { color: var(--el-color-primary); }
  &.active { color: var(--el-color-primary); background: color-mix(in srgb, var(--el-bg-color) 96%, transparent);
    box-shadow: 0 1px 2px rgba(16, 24, 40, 0.06), 0 4px 10px -6px rgba(16, 24, 40, 0.24);
    .tab-count { color: var(--el-color-primary); } }
}
.filter-row { display: flex; gap: 8px; margin-bottom: 10px; }
.filter-search {
  flex: 1; padding: 7px 12px; border-radius: 9px; font-size: 13px; outline: none;
  border: 1px solid var(--el-border-color); background: var(--el-fill-color-blank); color: var(--el-text-color-primary);
  &:focus { border-color: var(--el-color-primary); }
}
.filter-select {
  width: 130px; padding: 6px 8px; border-radius: 8px; font-size: 12.5px; outline: none;
  border: 1px solid var(--el-border-color); background: var(--el-fill-color-blank); color: var(--el-text-color-primary);
}

.job-rows {
  display: flex; flex-direction: column; flex: 1; min-height: 0;
  overflow-y: auto; overscroll-behavior: contain;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); }
}
.list-pager { flex: 0 0 auto; display: flex; justify-content: center; padding-top: 8px; }
.rows-empty { padding: 40px 0; text-align: center; font-size: 13px; color: var(--el-text-color-placeholder); }
.job-row {
  display: flex; justify-content: space-between; align-items: center; gap: 10px; width: 100%;
  text-align: left; cursor: pointer; padding: 11px 10px; border: none; border-radius: 10px;
  background: transparent; color: inherit;
  &:hover { background: var(--el-fill-color-light); }
  &.active { background: var(--el-color-primary-light-9); }
}
.job-row-main { min-width: 0; }
.job-row-title { display: flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.job-row-sub { margin-top: 3px; font-size: 11.5px; color: var(--el-text-color-secondary); }
.job-row-meta { display: flex; align-items: center; gap: 14px; flex-shrink: 0; }
.salary-text { font-size: 13px; font-weight: 700; color: var(--el-color-danger); }
.apply-text { font-size: 12px; color: var(--el-text-color-secondary); white-space: nowrap; }
.row-actions { display: flex; gap: 8px; }
.action-link { font-style: normal; font-size: 12px; color: var(--el-color-primary); cursor: pointer;
  &.danger { color: var(--el-color-danger); } }
.mini-tag { padding: 1px 7px; border-radius: 6px; font-size: 10.5px; font-weight: 700; font-style: normal;
  &.primary, &.ok { color: var(--el-color-primary); background: var(--el-color-primary-light-9); }
  &.warn { color: var(--el-color-warning); background: var(--el-color-warning-light-9); }
  &.muted { color: var(--el-text-color-secondary); background: var(--el-fill-color); } }

.detail-head { display: flex; align-items: center; gap: 12px; }
.company-logo {
  flex-shrink: 0; width: 44px; height: 44px; border-radius: 12px; display: inline-flex; align-items: center;
  justify-content: center; font-size: 19px; font-weight: 800; color: #fff; background: var(--el-color-primary);
}
.detail-title { min-width: 0; }
.detail-name { font-size: 16px; font-weight: 700; color: var(--el-text-color-primary); }
.detail-company { display: flex; align-items: center; gap: 8px; margin-top: 3px; font-size: 12.5px; color: var(--el-text-color-secondary); }

.detail-facts {
  display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-top: 14px;
  padding: 12px; border-radius: 12px; background: var(--el-fill-color-lighter);
}
.fact { display: flex; flex-direction: column; gap: 3px; min-width: 0;
  small { font-size: 11px; color: var(--el-text-color-secondary); }
  b { font-size: 13px; color: var(--el-text-color-primary); } }

.detail-tags { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
.skill-tag { padding: 1px 9px; border-radius: 6px; font-size: 11px; font-weight: 600;
  background: var(--el-color-primary-light-9); color: var(--el-color-primary);
  &.plain { background: var(--el-fill-color); color: var(--el-text-color-regular); font-weight: 500; } }

.detail-desc { margin-top: 14px;
  b { font-size: 13.5px; color: var(--el-text-color-primary); } }
.desc-text {
  margin-top: 8px; font-family: inherit; font-size: 12.5px; line-height: 1.7; white-space: pre-wrap;
  color: var(--el-text-color-regular);
}
.detail-actions { margin-top: 14px; display: flex; gap: 8px; }
.detail-empty { flex: 1; display: flex; align-items: center; justify-content: center; min-height: 0; text-align: center; font-size: 13px; color: var(--el-text-color-placeholder); }

.table-card {
  flex: 1; min-height: 0; display: flex; flex-direction: column;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px; padding: 14px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.app-table { flex: 1; min-height: 0; }
.flow-summary { flex: 0 0 auto; }
.flow-summary { display: flex; gap: 18px; flex-wrap: wrap; margin-bottom: 12px; font-size: 13px; color: var(--el-text-color-secondary);
  b { color: var(--el-text-color-primary); font-weight: 700; } }
.app-badge { font-size: 12px; font-weight: 700;
  &.submitted { color: var(--el-color-warning); }
  &.screening { color: var(--el-color-primary); }
  &.interview { color: #7c3aed; }
  &.offer { color: var(--el-color-success); }
  &.accepted { color: var(--el-color-success); }
  &.rejected { color: var(--el-color-danger); }
  &.withdrawn { color: var(--el-text-color-placeholder); } }
.advance-group { display: flex; gap: 6px; }
.advance-btn {
  padding: 3px 10px; border-radius: 7px; font-size: 11.5px; font-weight: 600; cursor: pointer;
  border: 1px solid var(--el-border-color); background: transparent; color: var(--el-text-color-regular);
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
  &.rejected:hover { border-color: var(--el-color-danger); color: var(--el-color-danger); }
  &.offer:hover, &.accepted:hover { border-color: var(--el-color-success); color: var(--el-color-success); }
}
.cell-name { font-size: 13.5px; font-weight: 600; color: var(--el-text-color-primary); }
.cell-sub { margin-top: 2px; font-size: 11.5px; color: var(--el-text-color-secondary); }

.interview-grid {
  flex: 1; min-height: 0;
  display: grid; grid-template-columns: 1fr 1fr; gap: 14px; align-items: stretch;
}
.interview-grid .table-card { overflow-y: auto;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); } }
.panel-title { font-size: 15px; font-weight: 700; color: var(--el-text-color-primary); margin-bottom: 10px; }
.flow-item {
  display: flex; justify-content: space-between; align-items: center; gap: 10px;
  padding: 10px 12px; border-radius: 10px; background: var(--el-fill-color-lighter); margin-bottom: 8px;
}
.iv-status { flex-shrink: 0; font-size: 12px; font-weight: 700; color: var(--el-text-color-regular);
  &.accepted { color: var(--el-color-success); }
  &.rejected, &.cancelled, &.no_show { color: var(--el-color-danger); } }

.form-inline { display: flex; align-items: center; gap: 8px; width: 100%; }
.dash { color: var(--el-text-color-secondary); }

@media (max-width: 1100px) {

  .manage-grid, .interview-grid { grid-template-columns: 1fr; }
  .job-rows { max-height: 480px; }
  .app-table { min-height: 420px; }
  .interview-grid .table-card { max-height: 480px; }
}
</style>
