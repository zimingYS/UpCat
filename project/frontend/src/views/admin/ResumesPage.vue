<template>
  <div class="admin-shell">
    <AdminHero
      title="简历审核"
      subtitle="审核学生提交的结构化简历，通过或批注退回；结论以站内通知实时触达学生。"
    >
      <template #actions>
        <el-button :loading="loading" @click="reload">
          <el-icon><Refresh /></el-icon>刷新
        </el-button>
      </template>

      <template #stats>
        <AdminStat :value="stats.pending" label="待审核" tone="warn" />
        <AdminStat :value="stats.approved" label="已通过" tone="ok" />
        <AdminStat :value="stats.needs_revision" label="需修改" tone="danger" />
        <AdminStat :value="queueTotal" label="当前筛选" tone="muted" />
      </template>
    </AdminHero>

    <div class="review-grid">
      <!-- 左：审核队列 -->
      <aside class="queue-panel">
        <div class="panel-head">
          <b>审核队列</b>
          <span class="queue-head-right">
            <small>共 {{ queueTotal }} 份</small>
            <select v-model.number="queuePageSize" class="queue-size" @change="onQueueSizeChange">
              <option :value="6">显示 6</option>
              <option :value="10">显示 10</option>
              <option :value="20">显示 20</option>
            </select>
          </span>
        </div>
        <div class="queue-tabs">
          <button
            v-for="tab in statusTabs"
            :key="tab.key"
            type="button"
            class="queue-tab"
            :class="{ active: statusFilter === tab.key }"
            @click="switchTab(tab.key)"
          >
            {{ tab.label }}
            <i v-if="tab.key" class="tab-count">{{ tabCount(tab.key) }}</i>
          </button>
        </div>
        <input
          v-model="keyword"
          type="text"
          class="queue-search"
          placeholder="搜索学生姓名 / 简历标题"
          @input="onSearchInput"
        />
        <div class="queue-list">
          <div v-if="!listLoading && !resumes.length" class="queue-empty">
            {{ statusFilter === "pending" ? "没有待审核的简历" : "没有符合条件的简历" }}
          </div>
          <button
            v-for="r in resumes"
            :key="r.id"
            type="button"
            class="queue-item"
            :class="{ active: selectedId === r.id }"
            @click="selectResume(r.id)"
          >
            <span class="avatar">
              <UserAvatar :name="initialOf(r.student_name)" :avatar-url="r.student_avatar_url || ''" :size="36" />
            </span>
            <span class="queue-item-main">
              <span class="queue-name">
                {{ r.student_name }}
                <i class="status-chip" :class="r.status">{{ statusLabel(r.status) }}</i>
              </span>
              <span class="queue-title">{{ r.title }}</span>
              <span class="queue-sub">
                {{ r.grade || "—" }} · {{ r.major || "—" }}
                · {{ r.content?.sections?.length ?? 0 }} 节 · 项目 {{ projectCount(r) }} 个
              </span>
            </span>
            <small class="queue-time">{{ dayText(r.updated_at) }}</small>
          </button>
        </div>
        <div v-if="queueTotal > queuePageSize" class="queue-pager">
          <el-pagination
            v-model:current-page="queuePage"
            :page-size="queuePageSize"
            :total="queueTotal"
            layout="prev, pager, next"
            small
            background
            @current-change="fetchList"
          />
        </div>
      </aside>

      <!-- 中：简历预览 -->
      <section class="preview-panel">
        <div class="preview-head">
          <div v-if="current">
            <p class="preview-name">
              <span class="preview-avatar">
                <UserAvatar :name="initialOf(current.student_name)" :avatar-url="current.student_avatar_url || ''" :size="40" />
              </span>
              {{ current.student_name }}
              <span class="preview-meta">
                · {{ current.grade || "—" }} · {{ current.major || "—" }}
              </span>
              <i class="status-chip" :class="current.status">{{ statusLabel(current.status) }}</i>
            </p>
            <p class="preview-sub">
              {{ current.title }} · 第 {{ current.version }} 版
              <template v-if="current.updated_at">· 提交于 {{ formatTime(current.updated_at) }}</template>
            </p>
          </div>
          <div v-else class="preview-placeholder">选择左侧简历预览</div>
          <div v-if="current" class="review-actions">
            <el-button
              v-if="current.status === 'pending'"
              type="success"
              :loading="reviewing"
              @click="review('approved')"
            >通过</el-button>
            <el-button
              v-if="current.status === 'pending'"
              type="warning"
              :loading="reviewing"
              @click="review('needs_revision')"
            >批注退回</el-button>
            <span v-else class="reviewed-hint">
              {{ lastReviewText }}
            </span>
          </div>
        </div>
        <div v-if="current" class="resume-sheet">
          <ResumePaper
            :name="current.student_name"
            :student-no="current.student_no || ''"
            :major="current.major || ''"
            :grade="current.grade || ''"
            :content="current.content"
          />
        </div>
        <div v-else class="preview-empty">
          <div class="preview-empty-inner">从左侧选择一份简历开始审核</div>
        </div>
      </section>

      <!-- 右：学生档案 -->
      <aside class="profile-panel">
        <div class="panel-head"><b>学生档案</b></div>
        <template v-if="current">
          <div class="profile-list">
            <div class="profile-row"><small>学号</small><b>{{ current.student_no || "—" }}</b></div>
            <div class="profile-row">
              <small>年级班级</small>
              <b>{{ current.grade || "—" }} · {{ current.class_name || "—" }}</b>
            </div>
            <div class="profile-row"><small>专业</small><b>{{ current.major || "—" }}</b></div>
            <div class="profile-row"><small>GPA</small><b>{{ current.gpa ?? "—" }}</b></div>
            <div class="profile-row">
              <small>目标方向</small>
              <b>
                <i v-if="current.goal_direction" class="mini-tag job">{{ current.goal_direction }}</i>
                <template v-else>—</template>
              </b>
            </div>
            <div class="profile-row">
              <small>测评类型</small>
              <b>{{ current.holland_code || "未测评" }}</b>
            </div>
          </div>
          <div class="skill-block">
            <small>技能标签</small>
            <div class="skill-tags">
              <template v-if="current.skill_tags.length">
                <span v-for="tag in current.skill_tags.slice(0, 8)" :key="tag" class="skill-tag">{{ tag }}</span>
                <span v-if="current.skill_tags.length > 8" class="skill-more">+{{ current.skill_tags.length - 8 }}</span>
              </template>
              <span v-else class="skill-none">未填写</span>
            </div>
          </div>
          <div v-if="current.review_comment" class="review-history">
            <small>最近审核意见（第 {{ current.review_round }} 轮）</small>
            <p>{{ current.review_comment }}</p>
            <p class="review-meta">
              {{ current.reviewer_name || "管理员" }} · {{ formatTime(current.reviewed_at || "") }}
            </p>
          </div>
        </template>
        <div v-else class="profile-empty">暂无选中简历</div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { Refresh } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import {
  resumeApi,
  type ResumeItem,
  type ResumeStats,
} from "@/api/admin/resumes.ts";
import ResumePaper from "@/components/resume/ResumePaper.vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import UserAvatar from "@/components/user/UserAvatar.vue";

const loading = ref(false);
const listLoading = ref(false);
const reviewing = ref(false);

const resumes = ref<ResumeItem[]>([]);
const stats = ref<ResumeStats>({
  total: 0,
  pending: 0,
  approved: 0,
  needs_revision: 0,
  draft: 0,
});

const statusFilter = ref<"" | "pending" | "approved" | "needs_revision">("");
const keyword = ref("");
const selectedId = ref("");
/** 队列分页：默认一屏 6 份，可调 10 / 20 */
const queuePage = ref(1);
const queuePageSize = ref(6);
const queueTotal = ref(0);
let searchTimer: number | undefined;

const statusTabs = [
  { key: "", label: "全部" },
  { key: "pending", label: "待审核" },
  { key: "approved", label: "已通过" },
  { key: "needs_revision", label: "需修改" },
] as const;

const tabCount = (key: string): number => {
  if (key === "pending") return stats.value.pending;
  if (key === "approved") return stats.value.approved;
  if (key === "needs_revision") return stats.value.needs_revision;
  return stats.value.total;
};

const current = computed(() => resumes.value.find((r) => r.id === selectedId.value) ?? null);

const lastReviewText = computed(() => {
  const r = current.value;
  if (!r) return "";
  if (r.status === "approved") return "已通过审核";
  if (r.status === "needs_revision") return "已退回修改";
  if (r.status === "draft") return "学生尚未提交审核";
  return "等待审核";
});

const fetchList = async (): Promise<void> => {
  listLoading.value = true;
  try {
    const [list, stat] = await Promise.all([
      resumeApi.list({
        keyword: keyword.value.trim() || undefined,
        status: statusFilter.value || undefined,
        page: queuePage.value,
        page_size: queuePageSize.value,
      }),
      resumeApi.stats(),
    ]);
    // 翻页/删除导致当前页越界时回退一页
    if (!list.items.length && queuePage.value > 1) {
      queuePage.value -= 1;
      listLoading.value = false;
      await fetchList();
      return;
    }
    resumes.value = list.items;
    queueTotal.value = list.total;
    stats.value = stat;
    if (list.items.length && !list.items.some((r) => r.id === selectedId.value)) {
      selectedId.value = list.items[0]?.id ?? "";
    }
  } catch {
    // 保留上一次数据
  } finally {
    listLoading.value = false;
  }
};

const switchTab = (key: "" | "pending" | "approved" | "needs_revision"): void => {
  statusFilter.value = key;
  queuePage.value = 1;
  void fetchList();
};

/** 修改每屏条数后回到第一页 */
const onQueueSizeChange = (): void => {
  queuePage.value = 1;
  void fetchList();
};

const onSearchInput = (): void => {
  window.clearTimeout(searchTimer);
  searchTimer = window.setTimeout(() => {
    queuePage.value = 1;
    void fetchList();
  }, 300);
};

const selectResume = (id: string): void => {
  selectedId.value = id;
};

const review = async (verdict: "approved" | "needs_revision"): Promise<void> => {
  const r = current.value;
  if (!r) return;
  try {
    const { value } = await ElMessageBox.prompt(
      verdict === "approved"
        ? `通过 ${r.student_name} 的《${r.title}》（可附通过评语）`
        : `退回 ${r.student_name} 的《${r.title}》，请填写修改批注`,
      verdict === "approved" ? "通过审核" : "批注退回",
      {
        confirmButtonText: verdict === "approved" ? "确认通过" : "确认退回",
        cancelButtonText: "取消",
        inputType: "textarea",
        inputPlaceholder:
          verdict === "approved" ? "评语可选（学生将收到站内通知）" : "修改意见必填（学生将收到站内通知）",
        inputValidator: (input: string) =>
          verdict === "approved" || (input?.trim().length ?? 0) > 0
            ? true
            : "退回时必须填写修改意见",
      },
    );
    reviewing.value = true;
    await resumeApi.review(r.id, verdict, (value ?? "").trim());
    ElMessage.success(verdict === "approved" ? "已通过，学生将收到站内通知" : "已退回，学生将收到站内通知");
    await fetchList();
  } catch {
    // 用户取消
  } finally {
    reviewing.value = false;
  }
};

const reload = async (): Promise<void> => {
  loading.value = true;
  await fetchList();
  loading.value = false;
};

// ---- 展示辅助 ----

const initialOf = (name: string): string => name.trim().charAt(0).toUpperCase() || "?";

const statusLabel = (status: string): string =>
  ({
    draft: "草稿",
    pending: "待审核",
    approved: "已通过",
    needs_revision: "需修改",
  })[status] ?? status;

const projectCount = (r: ResumeItem): number =>
  r.content?.sections?.find((s) => /项目|project/i.test(s.title))?.items.length ?? 0;

const dayText = (iso: string): string => {
  const d = new Date(iso);
  const today = new Date();
  const sameDay = d.toDateString() === today.toDateString();
  return sameDay
    ? "今天"
    : `${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
};

const formatTime = (iso: string): string => {
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) || !iso
    ? "—"
    : `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")} ${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
};

onMounted(reload);
</script>

<style scoped lang="scss">
/* 三栏等高，撑满页头之外的全部剩余高度 */
.review-grid {
  flex: 1; min-height: 0;
  display: grid; grid-template-columns: 300px minmax(0, 1fr) 248px; gap: 12px; align-items: stretch;
}

.queue-panel, .profile-panel {
  display: flex; flex-direction: column; min-height: 0;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px; padding: 14px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.profile-panel { overflow-y: auto; }
.queue-head-right { display: flex; align-items: center; gap: 8px; }
.queue-size {
  padding: 2px 6px; border-radius: 7px; font-size: 11.5px; outline: none; cursor: pointer;
  border: 1px solid var(--el-border-color); background: var(--el-fill-color-blank); color: var(--el-text-color-regular);
}
.panel-head { display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 10px;
  b { font-size: 15px; } small { color: var(--el-text-color-secondary); } }

.queue-tabs { display: flex; gap: 4px; flex-wrap: wrap; margin-bottom: 10px;
  padding: 3px; border-radius: 12px;
  background: color-mix(in srgb, var(--el-fill-color-light) 82%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 30%, transparent);
}
.queue-tab {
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
.queue-search {
  width: 100%; padding: 7px 12px; border-radius: 9px; font-size: 13px; outline: none;
  border: 1px solid var(--el-border-color); background: var(--el-fill-color-blank); color: var(--el-text-color-primary);
  &:focus { border-color: var(--el-color-primary); }
}

.queue-list {
  display: flex; flex-direction: column; margin-top: 8px;
  flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); }
}
.queue-pager { flex: 0 0 auto; display: flex; justify-content: center; padding-top: 8px; }
.queue-empty { padding: 30px 0; text-align: center; font-size: 13px; color: var(--el-text-color-placeholder); }
.queue-item {
  display: flex; align-items: center; gap: 10px; width: 100%; text-align: left; cursor: pointer;
  padding: 10px 8px; border: none; border-radius: 10px; background: transparent; color: inherit;
  &:hover { background: var(--el-fill-color-light); }
  &.active { background: var(--el-color-primary-light-9); }
}
.avatar {
  flex-shrink: 0; width: 36px; height: 36px; border-radius: 50%; display: inline-flex;
  align-items: center; justify-content: center; overflow: hidden;
}
.preview-avatar { display: inline-flex; vertical-align: middle; margin-right: 8px; }
.queue-item-main { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.queue-name { display: flex; align-items: center; gap: 6px; font-size: 13.5px; font-weight: 600; color: var(--el-text-color-primary); }
.queue-title { font-size: 11.5px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.queue-sub { font-size: 11px; color: var(--el-text-color-placeholder); }
.queue-time { flex-shrink: 0; font-size: 11px; color: var(--el-text-color-placeholder); }

.status-chip {
  padding: 1px 7px; border-radius: 6px; font-size: 10.5px; font-weight: 700; font-style: normal;
  &.pending { color: var(--el-color-warning); background: var(--el-color-warning-light-9); }
  &.approved { color: var(--el-color-success); background: var(--el-color-success-light-9); }
  &.needs_revision { color: var(--el-color-danger); background: var(--el-color-danger-light-9); }
  &.draft { color: var(--el-text-color-secondary); background: var(--el-fill-color); }
}

.preview-panel {
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px; padding: 16px 18px; min-height: 0;
  display: flex; flex-direction: column; overflow: hidden;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.preview-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; }
.preview-name { display: flex; align-items: center; gap: 8px; font-size: 16px; font-weight: 700; color: var(--el-text-color-primary); }
.preview-meta { font-size: 12.5px; font-weight: 500; color: var(--el-text-color-secondary); }
.preview-sub { margin-top: 3px; font-size: 12.5px; color: var(--el-text-color-secondary); }
.preview-placeholder, .preview-empty { flex: 1; display: flex; align-items: center; justify-content: center; color: var(--el-text-color-placeholder); font-size: 13px; min-height: 0; }
.review-actions { flex-shrink: 0; display: flex; align-items: center; gap: 8px; }
.reviewed-hint { font-size: 12.5px; color: var(--el-text-color-secondary); }

.resume-sheet {
  margin-top: 14px; background: var(--el-fill-color-blank); border: 1px solid var(--el-border-color-lighter);
  border-radius: 12px; padding: 12px 20px;
  flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); }
}

.profile-list { display: flex; flex-direction: column; gap: 8px; }
.profile-row { display: flex; flex-direction: column; gap: 2px;
  small { font-size: 11px; color: var(--el-text-color-secondary); }
  b { font-size: 13px; color: var(--el-text-color-primary); } }
.mini-tag { padding: 1px 7px; border-radius: 6px; font-size: 10.5px; font-weight: 700; font-style: normal;
  &.job { color: var(--el-color-primary); background: var(--el-color-primary-light-9); } }
.skill-block { margin-top: 14px; padding-top: 12px; border-top: 1px dashed var(--el-border-color);
  small { font-size: 11px; color: var(--el-text-color-secondary); } }
.skill-tags { display: flex; flex-wrap: wrap; gap: 5px; margin-top: 6px; }
.skill-tag { padding: 1px 8px; border-radius: 6px; font-size: 11px; background: var(--el-color-primary-light-9); color: var(--el-color-primary); }
.skill-more { font-size: 11px; color: var(--el-text-color-secondary); }
.skill-none { font-size: 12px; color: var(--el-text-color-placeholder); }
.review-history { margin-top: 14px; padding-top: 12px; border-top: 1px dashed var(--el-border-color);
  small { font-size: 11px; color: var(--el-text-color-secondary); }
  p { margin-top: 6px; font-size: 12.5px; color: var(--el-text-color-regular); line-height: 1.6; }
  .review-meta { font-size: 11px; color: var(--el-text-color-placeholder); } }
.profile-empty { padding: 40px 0; text-align: center; font-size: 12.5px; color: var(--el-text-color-placeholder); }

@media (max-width: 1200px) {
  .review-grid { grid-template-columns: 1fr; }
}
</style>
