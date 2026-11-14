<template>
  <div class="admin-shell">
    <AdminHero :title="$t('views.portal.interview.title')" :subtitle="$t('views.portal.interview.subtitle')">
      <template #stats>
        <AdminStat :value="interviews.length" :label="$t('views.portal.interview.tab.all')" />
        <AdminStat :value="countOf('scheduled')" :label="$t('views.portal.interview.tab.pending')" tone="warn" />
        <AdminStat :value="countOf('confirmed')" :label="$t('views.portal.interview.tab.confirmed')" tone="primary" />
        <AdminStat :value="offers.filter((o) => o.status === 'issued').length" :label="$t('views.portal.interview.offerPending')" tone="ok" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="tab in tabs"
              :key="tab.key"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': activeTab === tab.key }"
              @click="activeTab = tab.key"
            >
              {{ tab.label }}<span class="tab-count">{{ tab.count }}</span>
            </button>
          </div>
        </div>
      </template>
    </AdminHero>

    <div class="iv-layout">
      <!-- 左侧：待办提醒 + 面试安排 -->
      <section v-loading="loading" class="iv-main">
        <!-- 待办行动条：告诉学生现在必须处理什么 -->
        <article v-if="todoText" class="todo-strip" @click="activeTab = 'scheduled'">
          <el-icon><Bell /></el-icon>
          <span class="todo-text" v-html="todoText"></span>
          <span class="todo-go">马上处理 →</span>
        </article>

        <div v-if="!loading && interviews.length" class="iv-list">
          <article v-for="iv in filteredInterviews" :key="iv.id" class="iv-card">
            <div class="iv-card-head">
              <CompanyAvatar :company="iv.company" :logo="iv.company_logo" :size="42" :radius="11" />
              <div class="iv-card-title">
                <h3>{{ iv.company }} · {{ iv.job_title }}</h3>
                <p>
                  <template v-if="iv.scheduled_at">{{ fmtTime(iv.scheduled_at) }}<span v-if="countdown(iv.scheduled_at)" class="iv-countdown">{{ countdown(iv.scheduled_at) }}</span> · </template>
                  {{ iv.mode === "online" ? $t("views.portal.interview.online") : $t("views.portal.interview.onsite") }}{{ iv.location ? " · " + iv.location : "" }}
                </p>
              </div>
              <el-tag :type="statusType(iv.status)" effect="light">{{ statusLabel(iv.status) }}</el-tag>
            </div>
            <div v-if="iv.reschedule_note" class="iv-reschedule">
              <el-icon><Bell /></el-icon>
              <span>已提交改期申请：{{ iv.reschedule_note }}（等待老师确认，原时间仍保留）</span>
            </div>
            <div class="iv-card-foot">
              <span class="iv-round">{{ $t("views.portal.interview.roundN", { n: iv.round }) }}</span>
              <div class="iv-actions">
                <el-button
                  v-if="iv.status === 'scheduled' || iv.status === 'confirmed'"
                  size="small"
                  text
                  @click="openReschedule(iv)"
                >{{ iv.reschedule_note ? "修改改期说明" : "无法参加？申请改期" }}</el-button>
                <el-button v-if="iv.status === 'scheduled'" type="primary" size="small" :loading="acting === iv.id" @click="confirmInterview(iv)">{{ $t("views.portal.interview.confirm") }}</el-button>
              </div>
            </div>
          </article>
          <p v-if="!filteredInterviews.length" class="mini-empty">{{ $t("views.portal.interview.tabEmpty") }}</p>
        </div>
        <div v-else-if="!loading" class="iv-empty">
          <el-icon class="empty-icon"><ChatLineSquare /></el-icon>
          <p>{{ $t("views.portal.interview.empty") }}</p>
          <button type="button" class="ghost-btn" @click="router.push('/jobs')">{{ $t("views.portal.applications.goJobs") }}</button>
        </div>
      </section>

      <!-- 右侧：Offer 记录 -->
      <aside v-loading="loading" class="iv-side">
        <header><h3>{{ $t("views.portal.interview.offerRecord") }}</h3></header>
        <div v-if="offers.length" class="offer-list">
          <article v-for="of in sortedOffers" :key="of.id" class="offer-card">
            <div class="offer-head">
              <CompanyAvatar :company="of.company" :logo="of.company_logo" :size="38" :radius="10" />
              <div class="offer-meta">
                <h4>{{ of.company }}</h4>
                <p>{{ of.position || of.job_title }}<template v-if="of.salary"> · {{ of.salary }}</template></p>
              </div>
            </div>
            <div class="offer-info">
              <span v-if="of.expires_at && of.status === 'issued'" class="offer-deadline" :class="{ 'is-urgent': daysLeft(of.expires_at) <= 3 }">
                {{ $t("views.portal.interview.deadline") }}：{{ fmtTime(of.expires_at) }}（{{ daysLeft(of.expires_at) > 0 ? `还有 ${daysLeft(of.expires_at)} 天` : "已过期" }}）
              </span>
              <span v-else-if="of.expires_at">{{ $t("views.portal.interview.deadline") }}：{{ fmtTime(of.expires_at) }}</span>
            </div>
            <div v-if="of.status === 'issued'" class="offer-actions">
              <el-button type="success" size="small" :loading="acting === of.id" @click="handleOffer(of, 'accept')">{{ $t("views.portal.interview.accept") }}</el-button>
              <el-button size="small" :loading="acting === of.id" @click="handleOffer(of, 'reject')">{{ $t("views.portal.interview.reject") }}</el-button>
            </div>
            <div v-else class="offer-result">
              <el-tag :type="of.status === 'accepted' ? 'success' : 'info'" effect="plain" size="small">{{ offerLabel(of.status) }}</el-tag>
            </div>
          </article>
        </div>
        <p v-else-if="!loading" class="mini-empty">{{ $t("views.portal.interview.offerEmpty") }}</p>
      </aside>
    </div>

    <!-- 面试改期申请 -->
    <el-dialog v-model="rsDialog.visible" title="申请面试改期" width="480px" destroy-on-close>
      <p class="rs-target">{{ rsDialog.company }} · {{ rsDialog.jobTitle }}</p>
      <p class="rs-tip">说明原因后，就业指导老师会协调新时间；在老师确认前，原面试时间仍然有效。</p>
      <el-input
        v-model="rsDialog.note"
        type="textarea"
        :rows="4"
        maxlength="200"
        show-word-limit
        placeholder="例如：当天有课程考试 / 实习排班冲突，希望调整到本周五之后"
      />
      <template #footer>
        <el-button @click="rsDialog.visible = false">取消</el-button>
        <el-button type="primary" :loading="rsDialog.saving" @click="submitReschedule">提交申请</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { useRouter } from "vue-router";
import { ElMessage, ElMessageBox } from "element-plus";
import { ChatLineSquare, Bell } from "@element-plus/icons-vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import CompanyAvatar from "@/components/jobs/CompanyAvatar.vue";
import {
  confirmMyInterview,
  listMyInterviews,
  listMyOffers,
  rescheduleMyInterview,
  respondMyOffer,
  type MyInterview,
  type MyOffer
} from "@/api/mine/portal.ts";

const { t } = useI18n();
const router = useRouter();

const loading = ref(true);
const acting = ref("");
const interviews = ref<MyInterview[]>([]);
const offers = ref<MyOffer[]>([]);
const activeTab = ref("all");

const load = async () => {
  loading.value = true;
  try {
    const [ivs, ofs] = await Promise.all([listMyInterviews(100), listMyOffers(100)]);
    interviews.value = ivs;
    offers.value = ofs;
  } catch {
    interviews.value = [];
    offers.value = [];
  } finally {
    loading.value = false;
  }
};
onMounted(load);

const tabKeys = ["all", "scheduled", "confirmed", "completed", "cancelled"];
const tabs = computed(() => tabKeys.map((k) => ({
  key: k,
  label: t(`views.portal.interview.tab.${k === "scheduled" ? "pending" : k === "completed" ? "done" : k}`),
  count: k === "all" ? interviews.value.length : countOf(k)
})));

const countOf = (status: string) => interviews.value.filter((i) => i.status === status).length;
const filteredInterviews = computed(() =>
  activeTab.value === "all" ? interviews.value : interviews.value.filter((i) => i.status === activeTab.value)
);

const statusType = (s: string) =>
  s === "scheduled" ? "warning" : s === "confirmed" ? "primary" : s === "completed" ? "success" : "info";
const statusLabel = (s: string) => {
  const map: Record<string, string> = {
    scheduled: t("views.portal.interview.st.pending"),
    confirmed: t("views.portal.interview.st.confirmed"),
    completed: t("views.portal.interview.st.done"),
    cancelled: t("views.portal.interview.st.cancelled"),
    reschedule_requested: t("views.portal.interview.st.reschedule"),
    no_show: t("views.portal.interview.st.noShow")
  };
  return map[s] ?? s;
};
const offerLabel = (s: string) => {
  const map: Record<string, string> = {
    issued: t("views.portal.interview.tab.pending"),
    accepted: t("views.portal.interview.accepted"),
    rejected: t("views.portal.interview.rejected"),
    expired: t("views.portal.interview.st.expired")
  };
  return map[s] ?? s;
};

const fmtTime = (iso: string) => iso.slice(5, 16).replace("T", " ");

/** 距离目标日还有几天（同日算 0，明天算 1） */
const daysLeft = (iso: string) => {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return 999;
  const diff = d.getTime() - Date.now();
  return Math.max(0, Math.ceil(diff / 86_400_000));
};

/** 面试时间倒计时徽章：今天 / 明天 / 周几 */
const countdown = (iso: string) => {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "";
  const diffDays = daysLeft(iso);
  if (diffDays <= 0) return "【今天】";
  if (diffDays === 1) return "【明天】";
  if (diffDays <= 7) return `【还有 ${diffDays} 天】`;
  return "";
};

/** 待答复的 Offer 排最前，其次已接受，最后已拒/过期 */
const sortedOffers = computed(() => {
  const rank = (s: string) => (s === "issued" ? 0 : s === "accepted" ? 1 : 2);
  return [...offers.value].sort((a, b) => rank(a.status) - rank(b.status));
});

/** 待办行动条文案：有必须处理的事才显示 */
const todoText = computed(() => {
  const pendingIv = interviews.value.filter((i) => i.status === "scheduled").length;
  const pendingOf = offers.value.filter((o) => o.status === "issued");
  const parts: string[] = [];
  if (pendingIv) parts.push(`<strong>${pendingIv} 场面试</strong>等你确认参加`);
  if (pendingOf.length) {
    const nearest = pendingOf
      .map((o) => (o.expires_at ? daysLeft(o.expires_at) : 999))
      .reduce((a, b) => Math.min(a, b));
    parts.push(
      `<strong>${pendingOf.length} 份 Offer</strong>等你答复${nearest < 999 ? `，最近一份 ${nearest <= 0 ? "今天" : `${nearest} 天内`}截止` : ""}`
    );
  }
  return parts.join("；");
});

/** 改期申请弹窗 */
const rsDialog = ref({
  visible: false,
  saving: false,
  id: "",
  company: "",
  jobTitle: "",
  note: ""
});

const openReschedule = (iv: MyInterview) => {
  rsDialog.value = {
    visible: true,
    saving: false,
    id: iv.id,
    company: iv.company,
    jobTitle: iv.job_title,
    note: iv.reschedule_note ?? ""
  };
};

const submitReschedule = async () => {
  const note = rsDialog.value.note.trim();
  if (!note) {
    ElMessage.warning("请填写改期原因，方便老师协调");
    return;
  }
  rsDialog.value.saving = true;
  try {
    await rescheduleMyInterview(rsDialog.value.id, note);
    ElMessage.success("改期申请已提交，老师会尽快联系你");
    rsDialog.value.visible = false;
    await load();
  } catch {
    // 请求层已统一提示
  } finally {
    rsDialog.value.saving = false;
  }
};

const confirmInterview = async (iv: MyInterview) => {
  acting.value = iv.id;
  try {
    await confirmMyInterview(iv.id);
    iv.status = "confirmed";
    ElMessage.success(t("views.portal.interview.confirmedMsg", { c: iv.company }));
  } catch {
    /* 拦截器已提示 */
  } finally {
    acting.value = "";
  }
};

const handleOffer = async (of: MyOffer, action: "accept" | "reject") => {
  const tip = action === "accept"
    ? t("views.portal.interview.acceptConfirm", { c: of.company })
    : t("views.portal.interview.rejectConfirm", { c: of.company });
  try {
    await ElMessageBox.confirm(tip, t("views.portal.interview.title"), { type: "warning" });
  } catch {
    return;
  }
  acting.value = of.id;
  try {
    await respondMyOffer(of.id, action);
    of.status = action === "accept" ? "accepted" : "rejected";
    ElMessage.success(action === "accept" ? t("views.portal.interview.acceptMsg", { c: of.company }) : t("views.portal.interview.rejectMsg", { c: of.company }));
  } catch {
    /* 拦截器已提示 */
  } finally {
    acting.value = "";
  }
};
</script>

<style lang="scss" scoped>
.iv-layout { display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 12px; flex: 1; min-height: 0; }

/* 左右两栏各自撑满并独立滚动，底部自然对齐 */
.iv-main { display: flex; flex-direction: column; gap: 12px; min-width: 0; min-height: 0; overflow: hidden; }

.iv-list {
  display: flex; flex-direction: column; gap: 10px;
  flex: 1; min-height: 0; overflow-y: auto; padding-right: 4px;
  /* 固定滚动条留白：无论列表是否溢出，卡片宽度恒定，顶部 todo 条才能与卡片左右边缘对齐 */
  scrollbar-gutter: stable;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { background: var(--el-border-color); border-radius: 999px; }
}

/* todo 条不在滚动列表内，宽度会比列表里的卡片宽（列表内容被滚动条+内边距内收），
   显得「左右突出」；对齐同样的内收量（滚动条 gutter 6px + 内边距 4px） */
.todo-strip {
  margin-right: 10px;
  flex-shrink: 0;
  display: flex; align-items: center; gap: 10px;
  padding: 12px 16px; border-radius: 14px; cursor: pointer;
  background: color-mix(in srgb, var(--el-color-warning) 12%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-color-warning) 35%, transparent);
  color: var(--el-text-color-primary); font-size: 13px;
  .el-icon { color: var(--el-color-warning); font-size: 17px; flex-shrink: 0; }
  .todo-text { flex: 1; min-width: 0; :deep(strong) { color: var(--el-color-warning); } }
  .todo-go { flex-shrink: 0; font-size: 12px; color: var(--el-color-warning); font-weight: 600; }
  &:hover { background: color-mix(in srgb, var(--el-color-warning) 18%, transparent); }
}

.iv-countdown { margin-left: 6px; padding: 1px 6px; border-radius: 6px; font-size: 11px; color: var(--el-color-danger); background: color-mix(in srgb, var(--el-color-danger) 9%, transparent); }
.iv-card {
  display: flex; flex-direction: column;
  min-height: 118px;
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 18px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  .iv-card-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; .iv-card-title { flex: 1; min-width: 0; h3 { margin: 0; font-size: 15px; font-weight: 600; } p { margin: 4px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } } }
  .iv-reschedule {
    display: flex; align-items: flex-start; gap: 6px; margin: 8px 0 0; padding: 7px 10px;
    border-radius: 10px; font-size: 12px; line-height: 1.5;
    color: var(--el-color-warning-dark-2);
    background: color-mix(in srgb, var(--el-color-warning) 10%, transparent);
    .el-icon { flex: none; margin-top: 2px; }
  }
  .iv-card-foot { display: flex; align-items: center; justify-content: space-between; margin-top: auto; padding-top: 10px; .iv-round { font-size: 12px; color: var(--el-text-color-secondary); } }
}

.iv-empty {
  padding: 60px 20px; text-align: center; border: 1px dashed var(--el-border-color); border-radius: 18px;
  background: var(--el-fill-color-blank);
  .empty-icon { font-size: 40px; color: var(--el-text-color-placeholder); }
  p { margin: 12px 0 16px; font-size: 13px; color: var(--el-text-color-secondary); }
}

.mini-empty { margin: 0; padding: 16px 0; text-align: center; font-size: 12.5px; color: var(--el-text-color-secondary); }

/* 改期申请弹窗 */
.rs-target { margin: 0; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.rs-tip { margin: 6px 0 12px; font-size: 12.5px; line-height: 1.6; color: var(--el-text-color-secondary); }

.iv-side {
  display: flex; flex-direction: column;
  min-height: 0; overflow: hidden;
  padding: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  header h3 { margin: 0 0 12px; font-size: 14px; font-weight: 600; letter-spacing: -0.01em; }
}
.offer-list {
  display: flex; flex-direction: column; gap: 10px;
  flex: 1; min-height: 0; overflow-y: auto; padding-right: 4px;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { background: var(--el-border-color); border-radius: 999px; }
}
.offer-card {
  display: flex; flex-direction: column;
  min-height: 132px;
  padding: 12px; border-radius: 14px; background: color-mix(in srgb, var(--el-fill-color-light) 55%, transparent); border: 1px solid color-mix(in srgb, var(--el-border-color) 35%, transparent);
  .offer-head { display: flex; align-items: center; gap: 10px; .offer-meta { min-width: 0; h4 { margin: 0; font-size: 14px; font-weight: 600; } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } } }
  .offer-info { margin: 8px 0; font-size: 12px; color: var(--el-text-color-secondary); .offer-deadline.is-urgent { color: var(--el-color-danger); font-weight: 600; } }
  .offer-info { margin-bottom: 0; }
  .offer-actions { display: flex; gap: 8px; margin-top: auto; padding-top: 8px; }
  .offer-result { display: flex; margin-top: auto; padding-top: 8px; }
}

@media (max-width: 1100px) { .iv-layout { grid-template-columns: 1fr; } }
</style>
