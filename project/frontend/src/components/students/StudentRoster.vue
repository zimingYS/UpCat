<template>
  <div class="admin-shell" :class="`roster-mode-${mode}`">
    <AdminHero :title="heroTitle" :subtitle="heroSubtitle">
      <template #actions>
        <el-button v-if="isAdmin" @click="openClassAssign">
          <el-icon><UserFilled /></el-icon>按班级分配
        </el-button>
        <el-button :loading="loading" @click="reload">
          <el-icon><Refresh /></el-icon>刷新
        </el-button>
      </template>

      <template #stats>
        <AdminStat :value="summary.total" label="学生" />
        <AdminStat :value="summary.classes" label="班级" />
        <AdminStat :value="summary.dest_pending" label="待确认" tone="warn" />
        <AdminStat :value="summary.dest_confirmed" label="已确认" tone="ok" />
        <AdminStat :value="summary.dest_unregistered" label="未登记" tone="muted" />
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
              @click="view = tab.key"
            >
              {{ tab.label }}
            </button>
          </div>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-button v-if="view === 'destinations'" :loading="loading" @click="fetchDest">
            <el-icon><Refresh /></el-icon>刷新
          </el-button>
        </div>
      </template>
    </AdminHero>

    <!-- 名单视图：左列表 + 右详情 -->
    <div v-if="view === 'roster'" class="roster-grid">
      <!-- 左：学生名单 -->
      <aside class="roster-panel">
        <div class="panel-head">
          <b>学生名单</b>
          <small>共 {{ listTotal }} 人</small>
        </div>
        <input
          v-model="search"
          type="text"
          class="roster-search"
          placeholder="搜索姓名 / 学号"
          @input="onSearchInput"
        />
        <div class="roster-filters">
          <select v-model="gradeFilter" class="roster-select" @change="refreshCurrentView">
            <option value="">年级</option>
            <option v-for="g in grades" :key="g" :value="g">{{ g }}</option>
          </select>
          <select v-model="classFilter" class="roster-select" @change="refreshCurrentView">
            <option value="">班级</option>
            <option v-for="c in classes" :key="c" :value="c">{{ c }}</option>
          </select>
        </div>
        <div class="dest-tabs">
          <button
            v-for="tab in destTabs"
            :key="tab.key"
            type="button"
            class="dest-tab"
            :class="{ active: destFilter === tab.key }"
            @click="switchDestTab(tab.key)"
          >
            {{ tab.label }} <i class="tab-count">{{ tabCount(tab.key) }}</i>
          </button>
        </div>

        <div class="roster-list">
          <div v-if="!listLoading && !students.length" class="roster-empty">没有符合条件的学生</div>
          <button
            v-for="s in students"
            :key="s.user_id"
            type="button"
            class="roster-item"
            :class="{ active: selectedId === s.user_id }"
            @click="selectStudent(s.user_id)"
          >
            <span class="avatar" :class="{ confirmed: s.dest_status === 'confirmed' }">
              <UserAvatar :name="initialOf(s.display_name || s.username)" :avatar-url="s.avatar_url || ''" :size="38" />
            </span>
            <span class="roster-item-main">
              <span class="roster-name">
                {{ s.display_name || s.username }}
                <i class="mini-tag" :class="destKindClass(s.dest_kind)">{{ destKindLabel(s.dest_kind) }}</i>
              </span>
              <span class="roster-sub">{{ s.grade || "—"}} · {{ s.major || "未填专业" }}</span>
              <span v-if="s.dest_summary" class="roster-dest">
                {{ s.dest_kind === "further_study" ? "升学" : "就业" }} · {{ s.dest_summary }}
              </span>
              <span v-else class="roster-dest none">去向未登记</span>
            </span>
            <i v-if="s.dest_status === 'confirmed'" class="status-dot confirmed" title="已确认" />
            <i v-else-if="s.dest_status === 'pending'" class="status-dot pending" title="待确认" />
          </button>
        </div>
        <p v-if="students.length > ROSTER_PAGE_SIZE" class="roster-scroll-tip">
          列表可下滑查看其余 {{ students.length - ROSTER_PAGE_SIZE }} 人
        </p>
      </aside>

      <!-- 右：学生详情 -->
      <section class="detail-panel">
        <div v-if="detailLoading" class="detail-loading">加载中…</div>
        <div v-else-if="!detail" class="detail-loading">左侧选择一名学生查看档案与去向</div>
        <template v-else>
          <div class="detail-head">
            <span class="avatar large" :class="{ confirmed: detail.destination?.status === 'confirmed' }">
              <UserAvatar :name="initialOf(detail.display_name || detail.username)" :avatar-url="detail.avatar_url || ''" :size="54" />
            </span>
            <div class="detail-title">
              <p class="detail-name">
                {{ detail.display_name || detail.username }}
                <span class="detail-at">@{{ detail.username }}</span>
                <i
                  v-if="detail.destination"
                  class="mini-tag"
                  :class="destKindClass(detail.destination.kind)"
                >{{ destKindLabel(detail.destination.kind) }}</i>
                <i
                  v-if="detail.destination?.status === 'confirmed'"
                  class="mini-tag confirmed"
                >已确认</i>
              </p>
              <p class="detail-sub">
                {{ detail.grade || "—" }} · {{ detail.class_name || "—" }} · {{ detail.major || "—" }}
              </p>
            </div>
            <el-button v-if="isAdmin" class="msg-btn" plain @click="openAssign">
              {{ detail.advisor_id ? "改派老师" : "分配老师" }}
            </el-button>
            <el-button class="msg-btn" type="primary" @click="sendMessage">发消息</el-button>
          </div>

          <div class="profile-grid">
            <div class="profile-cell"><small>学号</small><b>{{ detail.student_no || "—" }}</b></div>
            <div class="profile-cell"><small>GPA</small><b>{{ detail.gpa ?? "—" }}</b></div>
            <div class="profile-cell">
              <small>指导老师</small>
              <b>
                {{ detail.advisor_name || "未分配" }}
                <button v-if="isAdmin" type="button" class="link-btn assign-link" @click="openAssign">
                  {{ detail.advisor_id ? "改派" : "分配" }}
                </button>
              </b>
            </div>
            <div class="profile-cell"><small>目标方向</small><b>{{ detail.goal_direction || "—" }}</b></div>
            <div class="profile-cell">
              <small>测评码</small>
              <b>{{ detail.holland_code || "未测评" }}</b>
            </div>
            <div class="profile-cell">
              <small>联系方式</small>
              <b>{{ detail.phone || detail.email || "—" }}</b>
            </div>
            <div class="profile-cell">
              <small>去向记录</small>
              <b>{{ detail.destination ? "1 条" : "0 条" }}</b>
            </div>
          </div>

          <div class="detail-section">
            <div class="section-row">
              <b>升学目标与录取</b>
              <small>{{ detail.targets.length }} 个目标</small>
            </div>
            <div v-if="!detail.targets.length" class="section-empty">尚未填报升学目标</div>
            <div v-for="(t, idx) in detail.targets" :key="idx" class="target-item">
              <div>
                <p class="target-name">
                  {{ t.institution_name || "未指定院校" }}
                  <i class="mini-tag" :class="targetKindClass(t.kind)">{{ targetKindLabel(t.kind) }}</i>
                </p>
                <p class="target-note">
                  {{ targetKindLabel(t.kind) }} · {{ t.note || "未填写备注" }}
                </p>
              </div>
              <span class="target-status" :class="t.status">{{ targetStatusLabel(t.status) }}</span>
            </div>
          </div>

          <div class="detail-section">
            <div class="section-row">
              <b>去向记录</b>
              <small>确认后计入去向统计</small>
            </div>
            <div v-if="!detail.destination" class="section-empty">该学生尚未登记去向</div>
            <div v-else class="outcome-item">
              <div class="outcome-main">
                <p class="outcome-name">
                  {{ detail.destination.company || detail.destination.institution_name || "—" }}
                  <i
                    class="mini-tag"
                    :class="destKindClass(detail.destination.kind)"
                  >{{ destKindLabel(detail.destination.kind) }}</i>
                  <i v-if="detail.destination.status === 'confirmed'" class="mini-tag confirmed">Offer 已确认</i>
                  <i v-else-if="detail.destination.status === 'pending'" class="mini-tag pending">待确认</i>
                  <i v-else class="mini-tag rejected">已退回</i>
                </p>
                <p class="outcome-sub">
                  {{ detail.destination.position || detail.destination.institution_name || "—" }}
                  <template v-if="detail.destination.status === 'confirmed' && detail.destination.confirmed_at">
                    · 确认于 {{ formatTime(detail.destination.confirmed_at) }}
                  </template>
                </p>
                <p v-if="detail.destination.reject_reason" class="outcome-reject">
                  退回原因：{{ detail.destination.reject_reason }}
                </p>
              </div>
              <div class="outcome-actions">
                <el-button
                  v-if="isTeacher && detail.destination.status === 'pending'"
                  size="small"
                  type="primary"
                  @click="reviewDestination('confirm')"
                >确认</el-button>
                <el-button
                  v-if="isTeacher && detail.destination.status === 'pending'"
                  size="small"
                  @click="reviewDestination('reject')"
                >退回</el-button>
                <span
                  class="target-status"
                  :class="detail.destination.status === 'confirmed' ? 'confirmed' : detail.destination.status"
                >{{ destStatusLabel(detail.destination.status) }}</span>
              </div>
            </div>
          </div>
        </template>
      </section>
    </div>

    <!-- 去向总表：分页表格视图 -->
    <div v-else class="table-card">
      <div class="table-head">
        <b>去向总表</b>
        <small>{{ destTotal }} 名学生 · 待确认 {{ summary.dest_pending }} · 已确认 {{ summary.dest_confirmed }}</small>
      </div>
      <el-table v-loading="destLoading" :data="destRows" size="default" height="100%" class="dest-table">
        <el-table-column label="学生" min-width="160">
          <template #default="{ row }">
            <div class="cell-user">
              <span class="avatar small">
                <UserAvatar :name="initialOf(row.display_name || row.username)" :avatar-url="row.avatar_url || ''" :size="30" />
              </span>
              <div>
                <p class="cell-name">{{ row.display_name || row.username }}</p>
                <p class="cell-sub">{{ row.student_no || row.username }}</p>
              </div>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="班级" prop="class_name" min-width="120">
          <template #default="{ row }">{{ row.class_name || "—" }}</template>
        </el-table-column>
        <el-table-column label="专业" prop="major" min-width="120">
          <template #default="{ row }">{{ row.major || "—" }}</template>
        </el-table-column>
        <el-table-column label="去向" min-width="160">
          <template #default="{ row }">
            <span v-if="row.dest_summary">
              {{ row.dest_kind === "further_study" ? "升学" : "就业" }} · {{ row.dest_summary }}
            </span>
            <span v-else class="none">未登记</span>
          </template>
        </el-table-column>
        <el-table-column label="状态" width="110">
          <template #default="{ row }">
            <span
              class="dest-badge"
              :class="row.dest_status || 'none'"
            >{{ destStatusLabel(row.dest_status) }}</span>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="110">
          <template #default="{ row }">
            <button type="button" class="link-btn" @click="gotoRoster(row.user_id)">查看详情</button>
          </template>
        </el-table-column>
      </el-table>
      <div class="dest-pager">
        <el-pagination
          v-model:current-page="destPage"
          v-model:page-size="destPageSize"
          :total="destTotal"
          :page-sizes="[10, 20, 50]"
          layout="total, sizes, prev, pager, next"
          background
          small
          @current-change="fetchDest"
          @size-change="onDestSizeChange"
        />
      </div>
    </div>

    <!-- 分配指导老师（仅管理端） -->
    <el-dialog v-model="assignVisible" title="分配指导老师" width="420px" append-to-body>
      <p class="assign-tip">{{ assignTargetName }}</p>
      <el-select v-model="assignValue" class="assign-select" placeholder="选择指导老师" clearable>
        <el-option
          v-for="t in teachers"
          :key="t.id"
          :value="t.id"
          :label="`${t.display_name || t.username}（${t.student_count} 人）`"
        />
      </el-select>
      <template #footer>
        <el-button @click="assignVisible = false">取消</el-button>
        <el-button type="primary" :loading="assigning" @click="submitAssign">保存</el-button>
      </template>
    </el-dialog>

    <!-- 按班级分配（仅管理端）：一个班一个老师，学生端与教师端口径随之对齐 -->
    <el-dialog v-model="classVisible" title="按班级分配指导老师" width="640px" append-to-body>
      <p class="assign-tip">同一班级的学生统一归一位老师，教师端「我的学生」与班级一一对应。</p>
      <div class="class-assign" v-loading="classLoading">
        <div class="class-list">
          <button
            v-for="row in classRows"
            :key="row.key"
            type="button"
            class="class-item"
            :class="{ active: classForm.grade === row.grade && classForm.class_name === row.class_name }"
            @click="pickClass(row)"
          >
            <span class="class-name">{{ row.class_name }}</span>
            <span class="class-meta">{{ row.grade }} · {{ row.count }} 人 · {{ row.advisorName || "未分配" }}</span>
          </button>
          <div v-if="!classLoading && !classRows.length" class="class-empty">暂无班级数据</div>
        </div>
        <div class="class-form">
          <p class="class-form-title">
            {{ classForm.class_name ? `${classForm.grade} · ${classForm.class_name}` : "先选择左侧班级" }}
          </p>
          <el-select v-model="classForm.advisor_id" class="assign-select" placeholder="选择指导老师" clearable>
            <el-option
              v-for="t in teachers"
              :key="t.id"
              :value="t.id"
              :label="`${t.display_name || t.username}（${t.student_count} 人）`"
            />
          </el-select>
          <p class="assign-tip">清空后保存 = 解除该班全部学生的老师绑定。</p>
        </div>
      </div>
      <template #footer>
        <el-button @click="classVisible = false">取消</el-button>
        <el-button type="primary" :loading="classSaving" :disabled="!classForm.class_name" @click="submitClassAssign">
          保存
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { Refresh, UserFilled } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import {
  studentApi,
  teacherStudentApi,
  type StudentDetail,
  type StudentItem,
  type StudentListQuery,
  type StudentSummary,
  type TeacherOption,
} from "@/api/admin/users.ts";
import { reviewDestinationApi } from "@/api/destination.ts";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import UserAvatar from "@/components/user/UserAvatar.vue";

const props = withDefaults(defineProps<{ mode?: "admin" | "teacher" }>(), {
  mode: "admin",
});

const isAdmin = computed(() => props.mode === "admin");
const isTeacher = computed(() => props.mode === "teacher");
/** 管理端看全站，教师端只看本人名下学生 */
const mode = computed(() => props.mode);

const heroTitle = computed(() => (isAdmin.value ? "学生名单与去向" : "我的学生"));
const heroSubtitle = computed(() =>
  isAdmin.value
    ? "跟进每位学生的升学录取与就业去向，登记确认后计入去向统计；支持站内信直接触达学生。"
    : "您带的班级会整体显示在这里：可查看学籍与去向、审核去向登记，也能直接给学生发站内信；班级归属由管理员按班分配。"
);

/** 名单/详情数据源：管理端全站，教师端仅本人名下 */
const rosterApi = {
  list: (params: StudentListQuery) =>
    isAdmin.value ? studentApi.list(params) : teacherStudentApi.list(params),
  detail: (id: string) =>
    isAdmin.value ? studentApi.detail(id) : teacherStudentApi.detail(id),
  notify: (id: string, data: { title: string; content: string }) =>
    isAdmin.value ? studentApi.notify(id, data) : teacherStudentApi.notify(id, data),
};

const viewTabs = [
  { key: "roster", label: "学生名单" },
  { key: "destinations", label: "去向总表" },
] as const;
const view = ref<"roster" | "destinations">("roster");

const loading = ref(false);
const listLoading = ref(false);
const detailLoading = ref(false);

/** 名单视口一次最多显示的学生数（超出后列表内部滚动） */
const ROSTER_PAGE_SIZE = 6;

const students = ref<StudentItem[]>([]);
const listTotal = ref(0);
/** 去向总表分页数据（独立请求，避免与名单共用一份数组） */
const destRows = ref<StudentItem[]>([]);
const destTotal = ref(0);
const destPage = ref(1);
const destPageSize = ref(10);
const destLoading = ref(false);
const grades = ref<string[]>([]);
const classes = ref<string[]>([]);
const summary = ref<StudentSummary>({
  total: 0,
  active: 0,
  with_gpa: 0,
  avg_gpa: 0,
  dest_pending: 0,
  dest_confirmed: 0,
  dest_unregistered: 0,
  classes: 0,
});

const search = ref("");
const gradeFilter = ref("");
const classFilter = ref("");
const destFilter = ref<"" | "pending" | "confirmed" | "none">("");
const selectedId = ref("");
const detail = ref<StudentDetail | null>(null);
let searchTimer: number | undefined;

const destTabs = [
  { key: "", label: "全部" },
  { key: "pending", label: "待确认" },
  { key: "confirmed", label: "已确认" },
  { key: "none", label: "未登记" },
] as const;

const tabCount = (key: string): number => {
  const s = summary.value;
  if (key === "") return s.total;
  if (key === "pending") return s.dest_pending;
  if (key === "confirmed") return s.dest_confirmed;
  return s.dest_unregistered;
};

const baseQuery = () => ({
  search: search.value.trim() || undefined,
  grade: gradeFilter.value || undefined,
  class_name: classFilter.value || undefined,
  dest_status: destFilter.value || undefined,
});

const fetchList = async (): Promise<void> => {
  listLoading.value = true;
  try {
    const res = await rosterApi.list({
      ...baseQuery(),
      page: 1,
      page_size: 100,
    });
    students.value = res.items;
    listTotal.value = res.total;
    grades.value = res.grades;
    classes.value = res.classes;
    summary.value = res.summary;
    // 默认选中第一个学生
    if (res.items.length && !res.items.some((s) => s.user_id === selectedId.value)) {
      if (res.items[0]) selectStudent(res.items[0].user_id);
    }
  } catch {
    // 保留上一次数据
  } finally {
    listLoading.value = false;
  }
};

/** 去向总表：后端分页，翻页只取当前页 */
const fetchDest = async (): Promise<void> => {
  destLoading.value = true;
  try {
    const res = await rosterApi.list({
      ...baseQuery(),
      page: destPage.value,
      page_size: destPageSize.value,
    });
    destRows.value = res.items;
    destTotal.value = res.total;
    grades.value = res.grades;
    classes.value = res.classes;
    summary.value = res.summary;
  } catch {
    // 保留上一次数据
  } finally {
    destLoading.value = false;
  }
};

/** 当前视图刷新：名单视图拉全量、去向视图按当前页拉分页数据 */
const refreshCurrentView = (): void => {
  if (view.value === "destinations") {
    destPage.value = 1;
    void fetchDest();
  } else {
    void fetchList();
  }
};

const onDestSizeChange = (): void => {
  destPage.value = 1;
  void fetchDest();
};

const onSearchInput = (): void => {
  window.clearTimeout(searchTimer);
  searchTimer = window.setTimeout(refreshCurrentView, 300);
};

const switchDestTab = (key: "" | "pending" | "confirmed" | "none"): void => {
  destFilter.value = key;
  if (view.value === "destinations") {
    destPage.value = 1;
    void fetchDest();
  } else {
    void fetchList();
  }
};

/** 只拉详情（不改变选中项）：分配/审核后刷新用 */
const loadDetailFor = async (userId: string): Promise<void> => {
  detailLoading.value = true;
  try {
    detail.value = await rosterApi.detail(userId);
  } catch {
    detail.value = null;
  } finally {
    detailLoading.value = false;
  }
};

const selectStudent = async (userId: string): Promise<void> => {
  selectedId.value = userId;
  await loadDetailFor(userId);
};

const gotoRoster = (userId: string): void => {
  view.value = "roster";
  selectStudent(userId);
};

const reload = async (): Promise<void> => {
  loading.value = true;
  await fetchList();
  loading.value = false;
};

/* ---- 分配指导老师（管理端） ---- */
const assignVisible = ref(false);
const assigning = ref(false);
const assignValue = ref<string>("");
const teachers = ref<TeacherOption[]>([]);

const assignTargetName = computed(() => {
  if (!detail.value) return "";
  const name = detail.value.display_name || detail.value.username;
  return `为「${name}」选择指导老师`;
});

const openAssign = async (): Promise<void> => {
  if (!detail.value) return;
  assignValue.value = detail.value.advisor_id ?? "";
  assignVisible.value = true;
  try {
    teachers.value = await studentApi.teachers();
  } catch {
    teachers.value = [];
  }
};

const submitAssign = async (): Promise<void> => {
  if (!detail.value) return;
  assigning.value = true;
  try {
    await studentApi.assignAdvisor(detail.value.user_id, assignValue.value || null);
    ElMessage.success(assignValue.value ? "已分配指导老师" : "已解除指导老师");
    assignVisible.value = false;
    await loadDetailFor(detail.value.user_id);
    await fetchList();
  } catch {
    /* 拦截器已提示 */
  } finally {
    assigning.value = false;
  }
};

/** 教师端审核去向（确认 / 退回） */
const reviewDestination = async (action: "confirm" | "reject"): Promise<void> => {
  if (!detail.value) return;
  let reason: string | undefined;
  if (action === "reject") {
    try {
      const { value } = await ElMessageBox.prompt("请填写退回原因", "退回去向登记", {
        confirmButtonText: "退回",
        cancelButtonText: "取消",
        inputPlaceholder: "例如：录用证明不完整",
        inputPattern: /^[\s\S]{1,200}$/,
        inputErrorMessage: "请填写 1~200 字的原因",
      });
      reason = value.trim();
    } catch {
      return;
    }
  }
  try {
    await reviewDestinationApi(detail.value.user_id, action, reason);
    ElMessage.success(action === "confirm" ? "已确认去向" : "已退回");
    await loadDetailFor(detail.value.user_id);
    await fetchList();
  } catch {
    /* 拦截器已提示 */
  }
};

const sendMessage = async (): Promise<void> => {
  if (!detail.value) return;
  const name = detail.value.display_name || detail.value.username;
  const from = isAdmin.value ? "管理员" : "指导老师";
  try {
    const { value } = await ElMessageBox.prompt(`给 ${name} 发送站内信`, "发消息", {
      confirmButtonText: "发送",
      cancelButtonText: "取消",
      inputPlaceholder: "输入消息内容（不超过 500 字）",
      inputPattern: /^[\s\S]{1,500}$/,
      inputErrorMessage: "内容不能为空且不超过 500 字",
    });
    await rosterApi.notify(detail.value.user_id, {
      title: `${from}消息`,
      content: value.trim(),
    });
    ElMessage.success("站内信已发送");
  } catch {
    // 用户取消
  }
};

/* ---- 按班级分配指导老师（仅管理端）---- */
const classVisible = ref(false);
const classSaving = ref(false);
const classForm = ref({ grade: "", class_name: "", advisor_id: "" });
const classRows = ref<Array<{ key: string; grade: string; class_name: string; count: number; advisorName: string }>>([]);
const classLoading = ref(false);

/** 班级 → 当前班主任（用名单一次拉全量再聚合，学生规模小、口径直观） */
const openClassAssign = async (): Promise<void> => {
  classVisible.value = true;
  classLoading.value = true;
  try {
    const res = await studentApi.list({ page: 1, page_size: 500 });
    const map = new Map<string, { grade: string; class_name: string; count: number; advisorName: string }>();
    for (const s of res.items) {
      const grade = s.grade || "未填年级";
      const className = s.class_name || "未分班";
      const key = `${grade}|${className}`;
      const hit = map.get(key);
      if (hit) {
        hit.count += 1;
        if (!hit.advisorName && s.advisor_name) hit.advisorName = s.advisor_name;
      } else {
        map.set(key, { grade, class_name: className, count: 1, advisorName: s.advisor_name || "" });
      }
    }
    classRows.value = [...map.entries()]
      .map(([key, v]) => ({ key, ...v }))
      .sort((a, b) => a.key.localeCompare(b.key, "zh-Hans-CN"));
    classForm.value = { grade: "", class_name: "", advisor_id: "" };
    if (!teachers.value.length) teachers.value = await studentApi.teachers();
  } catch {
    classRows.value = [];
  } finally {
    classLoading.value = false;
  }
};

const pickClass = (row: { grade: string; class_name: string; advisorName: string }): void => {
  const hit = teachers.value.find((t) => (t.display_name || t.username) === row.advisorName);
  classForm.value = {
    grade: row.grade,
    class_name: row.class_name,
    advisor_id: hit?.id ?? "",
  };
};

const submitClassAssign = async (): Promise<void> => {
  if (!classForm.value.grade || !classForm.value.class_name) {
    ElMessage.warning("请先选择班级");
    return;
  }
  classSaving.value = true;
  try {
    const res = await studentApi.assignClassAdvisor({
      grade: classForm.value.grade,
      class_name: classForm.value.class_name,
      advisor_id: classForm.value.advisor_id || null,
    });
    ElMessage.success(
      res.updated > 0
        ? classForm.value.advisor_id
          ? `已为该班 ${res.updated} 名学生分配老师`
          : `已解除该班 ${res.updated} 名学生的老师`
        : "该班级下暂无学生"
    );
    classVisible.value = false;
    await reload();
  } catch {
    /* 拦截器已提示 */
  } finally {
    classSaving.value = false;
  }
};

// 去向总表随筛选实时刷新（视图切换时按当前筛选拉第一页）
watch(view, (val) => {
  if (val === "destinations") {
    destPage.value = 1;
    void fetchDest();
  }
});

// ---- 展示辅助 ----

const initialOf = (name: string): string => name.trim().charAt(0).toUpperCase() || "?";

const destKindLabel = (kind: string | null | undefined): string =>
  ({ employment: "就业", further_study: "升学", job_hunting: "求职中" })[kind ?? ""] ?? "—";

const destKindClass = (kind: string | null | undefined): string =>
  ({ employment: "job", further_study: "study", job_hunting: "hunting" })[kind ?? ""] ?? "none";

const destStatusLabel = (status: string | null | undefined): string =>
  ({ pending: "待确认", confirmed: "已确认", rejected: "已退回" })[status ?? ""] ?? "未登记";

const targetKindLabel = (kind: string): string =>
  ({ kaoyan: "考研", baoyan: "保研", liuxue: "留学", job: "求职" })[kind] ?? kind;

const targetKindClass = (kind: string): string =>
  ({ kaoyan: "job", baoyan: "study", liuxue: "study", job: "job" })[kind] ?? "none";

const targetStatusLabel = (status: string): string =>
  ({ considering: "观望中", preparing: "备考中", submitted: "已报考", abandoned: "已放弃" })[status] ?? status;

const formatTime = (iso: string): string => {
  const d = new Date(iso);
  return Number.isNaN(d.getTime())
    ? iso
    : `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
};

onMounted(reload);
</script>

<style scoped lang="scss">
.roster-grid {
  flex: 1; min-height: 0;
  display: grid; grid-template-columns: 320px minmax(0, 1fr); gap: 12px; align-items: stretch;
}

.roster-panel {
  display: flex; flex-direction: column; min-height: 0;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px; padding: 14px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.panel-head { display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 10px;
  b { font-size: 15px; } small { color: var(--el-text-color-secondary); } }
.roster-search {
  width: 100%; padding: 7px 12px; border-radius: 9px; font-size: 13px; outline: none;
  border: 1px solid var(--el-border-color); background: var(--el-fill-color-blank); color: var(--el-text-color-primary);
  &:focus { border-color: var(--el-color-primary); }
}
.roster-filters { display: flex; gap: 8px; margin-top: 8px; }
.roster-select {
  flex: 1; padding: 6px 8px; border-radius: 8px; font-size: 12.5px; outline: none;
  border: 1px solid var(--el-border-color); background: var(--el-fill-color-blank); color: var(--el-text-color-primary);
}
.dest-tabs { display: flex; gap: 6px; margin: 10px 0 4px; flex-wrap: wrap; }
.dest-tab {
  padding: 5px 12px; border-radius: 999px; font-size: 12px; font-weight: 600; cursor: pointer;
  border: 1px solid var(--el-border-color-lighter); background: transparent; color: var(--el-text-color-regular);
  .tab-count { font-style: normal; margin-left: 2px; color: var(--el-text-color-secondary); }
  &.active { border-color: var(--el-color-primary); background: var(--el-color-primary-light-9); color: var(--el-color-primary);
    .tab-count { color: var(--el-color-primary); } }
}

.roster-list {
  display: flex; flex-direction: column; margin-top: 6px;
  /* 视口最多显示 6 行（6 × 74px），其余学生下滑查看 */
  flex: 1; min-height: 0; max-height: 444px; overflow-y: auto; overscroll-behavior: contain;
  padding-right: 2px;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); }
}
.roster-scroll-tip {
  margin: 8px 2px 0; font-size: 11.5px; color: var(--el-text-color-placeholder); text-align: center;
}
.roster-empty { padding: 30px 0; text-align: center; font-size: 13px; color: var(--el-text-color-placeholder); }
.roster-item {
  display: flex; align-items: center; gap: 10px; width: 100%; text-align: left; cursor: pointer;
  flex: 0 0 auto; min-height: 74px;
  padding: 10px 8px; border: none; border-radius: 10px; background: transparent; color: inherit;
  &:hover { background: var(--el-fill-color-light); }
  &.active { background: var(--el-color-primary-light-9); }
}
/* 头像容器：真图由 UserAvatar 渲染，这里只负责尺寸与「已确认」描边 */
.avatar {
  flex-shrink: 0; width: 38px; height: 38px; border-radius: 50%; display: inline-flex;
  align-items: center; justify-content: center; overflow: hidden;
  &.confirmed { box-shadow: 0 0 0 2px color-mix(in srgb, var(--el-color-success) 55%, transparent); }
  &.large { width: 54px; height: 54px; }
  &.small { width: 30px; height: 30px; }
}
.assign-link { margin-left: 6px; font-size: 12px; }
.assign-tip { margin: 0 0 12px; font-size: 13px; color: var(--el-text-color-secondary); }
.assign-select { width: 100%; }
.class-assign { display: grid; grid-template-columns: 300px minmax(0, 1fr); gap: 14px; min-height: 260px; }
.class-list {
  display: flex; flex-direction: column; gap: 6px; max-height: 340px; overflow-y: auto; padding-right: 4px;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); }
}
.class-item {
  display: flex; flex-direction: column; gap: 2px; padding: 9px 12px; text-align: left;
  border: 1px solid var(--el-border-color-lighter); border-radius: 10px; background: transparent;
  color: inherit; font: inherit; cursor: pointer; transition: border-color 0.15s, background 0.15s;
  &:hover { border-color: var(--el-color-primary); }
  &.active { border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); }
  .class-name { font-size: 13.5px; font-weight: 600; }
  .class-meta { font-size: 12px; color: var(--el-text-color-secondary); }
}
.class-empty { padding: 20px; text-align: center; font-size: 12px; color: var(--el-text-color-secondary); }
.class-form { display: flex; flex-direction: column; gap: 8px; }
.class-form-title { margin: 0 0 4px; font-size: 14px; font-weight: 600; }
.outcome-actions { display: flex; align-items: center; gap: 8px; }
.roster-item-main { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.roster-name { font-size: 13.5px; font-weight: 600; color: var(--el-text-color-primary); }
.roster-sub { font-size: 11.5px; color: var(--el-text-color-secondary); }
.roster-dest { font-size: 11.5px; color: var(--el-color-primary);
  &.none { color: var(--el-text-color-placeholder); } }
.status-dot { flex-shrink: 0; width: 8px; height: 8px; border-radius: 50%;
  &.confirmed { background: var(--el-color-success); }
  &.pending { background: var(--el-color-warning); } }

.mini-tag {
  padding: 1px 7px; border-radius: 6px; font-size: 10.5px; font-weight: 700; font-style: normal;
  &.job { color: var(--el-color-primary); background: var(--el-color-primary-light-9); }
  &.study { color: #7c3aed; background: var(--el-color-primary-light-9); }
  &.hunting { color: var(--el-color-warning); background: var(--el-color-warning-light-9); }
  &.confirmed { color: var(--el-color-success); background: var(--el-color-success-light-9); }
  &.pending { color: var(--el-color-warning); background: var(--el-color-warning-light-9); }
  &.rejected { color: var(--el-color-danger); background: var(--el-color-danger-light-9); }
}

.detail-panel {
  display: flex; flex-direction: column; min-height: 0;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px; padding: 18px 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  overflow-y: auto; overscroll-behavior: contain;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); }
}
.detail-loading { padding: 80px 0; text-align: center; color: var(--el-text-color-placeholder); font-size: 13px; }
.detail-head { display: flex; align-items: center; gap: 12px; }
.detail-title { flex: 1; min-width: 0; }
.detail-name { display: flex; align-items: center; gap: 8px; font-size: 17px; font-weight: 700; color: var(--el-text-color-primary); }
.detail-at { font-size: 12.5px; font-weight: 500; color: var(--el-text-color-secondary); }
.detail-sub { margin-top: 3px; font-size: 12.5px; color: var(--el-text-color-secondary); }
.msg-btn { flex-shrink: 0; }

.profile-grid {
  display: grid; grid-template-columns: repeat(6, 1fr); gap: 10px; margin-top: 16px;
  padding: 12px 14px; border-radius: 12px; background: var(--el-fill-color-lighter);
}
.profile-cell { display: flex; flex-direction: column; gap: 3px; min-width: 0;
  small { font-size: 11px; color: var(--el-text-color-secondary); }
  b { font-size: 13.5px; color: var(--el-text-color-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } }

.detail-section { margin-top: 18px; }
.section-row { display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 8px;
  b { font-size: 14.5px; color: var(--el-text-color-primary); }
  small { font-size: 12px; color: var(--el-text-color-secondary); } }
.section-empty { padding: 16px; border-radius: 10px; background: var(--el-fill-color-lighter);
  font-size: 12.5px; color: var(--el-text-color-placeholder); }

.target-item, .outcome-item {
  display: flex; justify-content: space-between; align-items: center; gap: 12px;
  padding: 11px 14px; border-radius: 10px; background: var(--el-fill-color-lighter); margin-bottom: 8px;
}
.target-name { display: flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.target-note { margin-top: 3px; font-size: 12px; color: var(--el-text-color-secondary); }
.target-status { flex-shrink: 0; font-size: 12px; font-weight: 700;
  &.preparing, &.confirmed { color: var(--el-color-success); }
  &.pending { color: var(--el-color-warning); }
  &.rejected { color: var(--el-color-danger); }
  &.submitted { color: var(--el-color-primary); }
  &.considering { color: var(--el-text-color-secondary); } }
.outcome-name { display: flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 700; color: var(--el-text-color-primary); flex-wrap: wrap; }
.outcome-sub { margin-top: 3px; font-size: 12.5px; color: var(--el-text-color-secondary); }
.outcome-reject { margin-top: 3px; font-size: 12px; color: var(--el-color-danger); }

.table-card {
  flex: 1; min-height: 0; display: flex; flex-direction: column;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px; padding: 14px 16px 10px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.dest-table { flex: 1; min-height: 0; }
.table-head { display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 10px;
  b { font-size: 15px; } small { font-size: 12px; color: var(--el-text-color-secondary); } }
.dest-pager { display: flex; justify-content: flex-end; margin-top: 10px; }
.cell-user { display: flex; align-items: center; gap: 10px; }
.cell-name { font-size: 13.5px; font-weight: 600; color: var(--el-text-color-primary); }
.cell-sub { font-size: 11.5px; color: var(--el-text-color-secondary); }
.none { color: var(--el-text-color-placeholder); }
.dest-badge { font-size: 12px; font-weight: 700;
  &.confirmed { color: var(--el-color-success); }
  &.pending { color: var(--el-color-warning); }
  &.rejected { color: var(--el-color-danger); }
  &.none { color: var(--el-text-color-placeholder); font-weight: 500; } }
.link-btn {
  border: none; background: transparent; color: var(--el-color-primary); font-size: 13px; cursor: pointer;
  &:hover { text-decoration: underline; }
}

@media (max-width: 1100px) {
  .roster-grid { grid-template-columns: 1fr; }
  .profile-grid { grid-template-columns: repeat(3, 1fr); }
}
</style>
