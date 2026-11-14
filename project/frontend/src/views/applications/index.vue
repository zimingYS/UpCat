<template>
  <div class="admin-shell">
    <AdminHero :title="$t('views.portal.applications.title')" :subtitle="$t('views.portal.applications.subtitle')">
      <template #stats>
        <AdminStat :value="apps.length" :label="$t('views.portal.applications.tab.all')" />
        <AdminStat :value="countOf('submitted')" :label="$t('views.portal.applications.st.submitted')" tone="muted" />
        <AdminStat :value="countOf('interview')" :label="$t('views.portal.applications.st.interview')" tone="primary" />
        <AdminStat :value="countOf('offer') + countOf('accepted')" :label="$t('views.portal.applications.st.offer')" tone="ok" />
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
        <div class="admin-hero__toolbar-right">
          <span class="hero-count">{{ $t("views.portal.applications.total", { n: filteredApps.length }) }}</span>
        </div>
      </template>
    </AdminHero>

    <div class="app-layout">
      <!-- 主区：进度总览 + 投递列表 -->
      <section v-loading="loading" class="app-main">
        <!-- 求职进度流程条：一眼看出卡在哪一环 -->
        <article v-if="apps.length" class="flow-strip">
          <div class="flow-title">求职进度 · 现在进行到哪一步了？</div>
          <div class="flow-steps">
            <div v-for="(s, i) in flowSteps" :key="s.key" class="flow-step" :class="{ 'is-active': s.count > 0 }">
              <div class="flow-num" :class="s.tone">{{ s.count }}</div>
              <div class="flow-info">
                <strong>{{ s.label }}</strong>
                <span>{{ s.hint }}</span>
              </div>
              <el-icon v-if="i < flowSteps.length - 1" class="flow-arrow"><ArrowRight /></el-icon>
            </div>
          </div>
        </article>

        <div v-if="!loading && apps.length" class="app-list">
          <article v-for="a in filteredApps" :key="a.id" class="app-card" @click="router.push(`/jobs/${a.job_id}`)">
            <div class="app-card-head">
              <CompanyAvatar :company="a.company" :logo="a.company_logo" :size="38" :radius="10" />
              <div class="app-card-meta">
                <h3>{{ a.job_title }} · {{ a.company }}</h3>
                <p>{{ $t("views.portal.applications.appliedAt") }} {{ fmtTime(a.created_at) }}</p>
              </div>
              <el-tag :type="statusType(a.status)" effect="light" size="small">{{ statusLabel(a.status) }}</el-tag>
            </div>
            <div class="app-card-foot">
              <span class="app-remark" :title="a.cover_letter ?? ''">{{ a.last_remark || statusLabel(a.status) }}</span>
              <span class="app-foot-meta">
                <span class="app-update">{{ $t("views.portal.applications.updated") }} {{ fmtTime(a.updated_at) }}</span>
                <button
                  v-if="canWithdraw(a.status)"
                  type="button"
                  class="app-withdraw"
                  @click.stop="withdrawApp(a)"
                >撤回投递</button>
              </span>
            </div>
            <div class="app-next" :class="{ 'is-action': nextHint(a.status).action }" @click.stop="nextHint(a.status).go?.()">
              <el-icon><Compass /></el-icon>
              <span>{{ nextHint(a.status).text }}</span>
              <el-icon v-if="nextHint(a.status).action" class="next-go"><ArrowRight /></el-icon>
            </div>
          </article>
          <p v-if="!filteredApps.length" class="mini-empty">{{ $t("views.portal.applications.tabEmpty") }}</p>
        </div>
        <div v-else-if="!loading" class="app-empty">
          <el-icon class="empty-icon"><Suitcase /></el-icon>
          <p>{{ $t("views.portal.applications.empty") }}</p>
          <button type="button" class="ghost-btn" @click="router.push('/jobs')">
            {{ $t("views.portal.applications.goJobs") }}
          </button>
        </div>
      </section>

      <!-- 右侧：状态分布 + 时间线 -->
      <aside class="app-side">
        <article class="side-section">
          <header><h3>{{ $t("views.portal.applications.dist") }}</h3></header>
          <ChartCard v-if="apps.length" :option="distOption" height="180px" />
          <p v-else class="mini-empty">{{ $t("views.portal.applications.empty") }}</p>
        </article>
        <article class="side-section">
          <header><h3>{{ $t("views.portal.applications.timeline") }}</h3></header>
          <div v-if="recentTimeline.length" class="tl-list">
            <div v-for="(tl, idx) in recentTimeline" :key="idx" class="tl-item">
              <span class="tl-dot"></span>
              <div class="tl-body">
                <span class="tl-title">{{ tl.title }}</span>
                <span class="tl-time">{{ tl.time }}</span>
              </div>
            </div>
          </div>
          <p v-else class="mini-empty">{{ $t("views.portal.applications.empty") }}</p>
        </article>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { useRouter } from "vue-router";
import { ElMessage, ElMessageBox } from "element-plus";
import * as echarts from "echarts";
import { Suitcase, ArrowRight, Compass } from "@element-plus/icons-vue";
import ChartCard from "@/components/ChartCard.vue";
import CompanyAvatar from "@/components/jobs/CompanyAvatar.vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { listMyApplications, withdrawMyApplication, type MyApplication } from "@/api/mine/portal.ts";

const { t } = useI18n();
const router = useRouter();

const loading = ref(true);
const apps = ref<MyApplication[]>([]);
const activeTab = ref("all");

const load = async () => {
  loading.value = true;
  try {
    apps.value = await listMyApplications(100);
  } catch {
    apps.value = [];
  } finally {
    loading.value = false;
  }
};
onMounted(load);

const statusKeys = ["all", "submitted", "screening", "interview", "offer", "accepted", "rejected"];
const statusType = (s: string) =>
  s === "submitted" ? "info" : s === "screening" ? "warning" : s === "interview" ? "primary" : s === "offer" || s === "accepted" ? "success" : s === "withdrawn" ? "info" : "danger";
const statusLabel = (s: string) => t(`views.portal.applications.st.${s}`);

const tabs = computed(() => statusKeys.map(k => ({
  key: k,
  label: t(`views.portal.applications.tab.${k}`),
  count: k === "all" ? apps.value.length : apps.value.filter(a => a.status === k).length
})));

const filteredApps = computed(() => activeTab.value === "all" ? apps.value : apps.value.filter(a => a.status === activeTab.value));
const countOf = (status: string) => apps.value.filter(a => a.status === status).length;

const fmtTime = (iso: string) => iso.slice(5, 10).replace("-", "-");

/** 求职进度流程条：四环各有多少条在途 */
const flowSteps = computed(() => [
  {
    key: "applied",
    label: "已投递",
    count: countOf("submitted"),
    tone: "muted",
    hint: "等待企业筛选简历"
  },
  {
    key: "screening",
    label: "初筛中",
    count: countOf("screening"),
    tone: "muted",
    hint: "简历已过首轮，等面试安排"
  },
  {
    key: "interview",
    label: "面试中",
    count: countOf("interview"),
    tone: "primary",
    hint: "面试进行中，注意时间安排"
  },
  {
    key: "offer",
    label: "Offer",
    count: countOf("offer") + countOf("accepted"),
    tone: "ok",
    hint: countOf("accepted") > 0
      ? `待答复 ${countOf("offer")} · 已接受 ${countOf("accepted")}`
      : "收到意向，及时确认或婉拒"
  }
]);

/** 每种状态的「下一步」提示；action=true 表示可以点过去办理 */
const nextHint = (s: string): { text: string; action?: boolean; go?: () => void } => {
  switch (s) {
    case "submitted":
      return { text: "已进入企业筛选队列，一般 3-7 天出结果，期间保持电话畅通" };
    case "screening":
      return { text: "简历初筛通过，等 HR 安排面试；可以先到「面试与 Offer」看看有没有新安排", action: true, go: () => router.push("/interview") };
    case "interview":
      return { text: "面试进行中 —— 查看面试时间与确认入口", action: true, go: () => router.push("/interview") };
    case "offer":
      return { text: "Offer 已发出，记得在截止日期前答复", action: true, go: () => router.push("/interview") };
    case "accepted":
      return { text: "已接受 Offer —— 别忘了去「我的去向」登记毕业去向", action: true, go: () => router.push("/direction") };
    case "rejected":
      return { text: "本条流程已结束，职位广场还有更多机会" };
    default:
      return { text: "投递已撤回" };
  }
};

const distOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "item" },
  legend: { bottom: 0, left: "center", itemWidth: 10, itemHeight: 10, textStyle: { fontSize: 11 } },
  series: [{
    type: "pie", radius: ["40%", "65%"], center: ["50%", "42%"],
    label: { show: false },
    data: statusKeys
      .filter(k => k !== "all")
      .map(k => ({ value: countOf(k), name: statusLabel(k) }))
      .filter(d => d.value > 0)
  }]
}));

/** 时间线：按更新时间取最近 6 条投递动态 */
const recentTimeline = computed(() =>
  apps.value.slice(0, 6).map((a) => ({
    title: `${a.company} · ${a.job_title} — ${statusLabel(a.status)}`,
    time: fmtTime(a.updated_at)
  }))
);

/** 只有「已投递 / 初筛中」可撤回：进入面试后企业已投入排期，需线下沟通 */
const canWithdraw = (status: string) => status === "submitted" || status === "screening";

const withdrawApp = async (a: MyApplication) => {
  try {
    await ElMessageBox.confirm(
      `撤回后「${a.company} · ${a.job_title}」会记为已撤回（记录保留，教师端可追溯），该职位可重新投递。确认撤回？`,
      "撤回投递",
      { type: "warning", confirmButtonText: "确认撤回", cancelButtonText: "再想想" }
    );
  } catch {
    return;
  }
  try {
    await withdrawMyApplication(a.id);
    ElMessage.success("已撤回投递，可在职位广场重新投递");
    await load();
  } catch {
    // 请求层已统一提示（例如已进入面试不可撤回）
  }
};
</script>

<style lang="scss" scoped>
.hero-count { font-size: 12px; color: var(--el-text-color-secondary); }

.app-layout { display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 12px; flex: 1; min-height: 0; }
/* 右栏独立滚动：窗口高度固定，长内容不再把整页顶长 */
.app-side {
  display: flex; flex-direction: column; gap: 12px;
  min-height: 0; overflow-y: auto; padding-right: 4px;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { background: var(--el-border-color); border-radius: 999px; }
}

.app-main { display: flex; flex-direction: column; gap: 12px; min-width: 0; min-height: 0; overflow: hidden; }

/* 列表容器内滚动：只有条目超出才出现下拉条 */
.app-list {
  display: flex; flex-direction: column; gap: 10px;
  flex: 1; min-height: 0; overflow-y: auto; padding-right: 4px;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { background: var(--el-border-color); border-radius: 999px; }
}

/* 求职进度流程条 */
.flow-strip {
  flex-shrink: 0;
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 18px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  .flow-title { margin-bottom: 12px; font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }
}
.flow-steps { display: flex; align-items: center; gap: 6px; }
.flow-step {
  flex: 1; display: flex; align-items: center; gap: 10px; position: relative;
  padding: 10px 12px; border-radius: 12px; background: var(--el-fill-color-light);
  opacity: 0.55; transition: opacity 0.2s ease;
  &.is-active { opacity: 1; background: color-mix(in srgb, var(--el-color-primary) 7%, var(--el-fill-color-light)); }
  .flow-num {
    width: 34px; height: 34px; border-radius: 10px; display: grid; place-items: center;
    font-size: 15px; font-weight: 700; font-variant-numeric: tabular-nums;
    background: var(--el-fill-color); color: var(--el-text-color-regular);
    &.primary { background: var(--el-color-primary); color: #fff; }
    &.ok { background: var(--el-color-success); color: #fff; }
  }
  .flow-info { min-width: 0; strong { display: block; font-size: 13px; color: var(--el-text-color-primary); } span { display: block; margin-top: 2px; font-size: 11px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } }
  .flow-arrow { position: absolute; right: -9px; z-index: 1; color: var(--el-text-color-placeholder); background: var(--el-bg-color); border-radius: 50%; font-size: 14px; }
}

/* 卡片「下一步」提示行 */
.app-next {
  display: flex; align-items: center; gap: 6px; margin-top: auto; padding: 7px 10px;
  border-radius: 10px; background: var(--el-fill-color-light);
  font-size: 12px; color: var(--el-text-color-secondary);
  .el-icon { flex-shrink: 0; }
  &.is-action { cursor: pointer; color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 7%, transparent); .next-go { margin-left: auto; } &:hover { background: color-mix(in srgb, var(--el-color-primary) 13%, transparent); } }
}
.app-card {
  display: flex; flex-direction: column;
  min-height: 128px;
  padding: 14px 16px;
  cursor: pointer;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 18px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  transition: box-shadow 0.2s ease, transform 0.2s ease;
  &:hover { transform: translateY(-1px); box-shadow: 0 1px 2px rgba(16, 24, 40, 0.05), 0 22px 46px -26px rgba(16, 24, 40, 0.3); }
  .app-card-head { display: flex; align-items: center; gap: 10px; .app-card-meta { flex: 1; min-width: 0; h3 { margin: 0; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } } }
  .app-card-foot { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-top: 8px;
    .app-remark { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12.5px; color: var(--el-text-color-regular); }
    .app-foot-meta { display: flex; align-items: center; gap: 10px; flex: none; }
    .app-update { flex-shrink: 0; font-size: 12px; color: var(--el-text-color-secondary); }
    .app-withdraw {
      flex: none; padding: 0; border: none; background: transparent; font: inherit; font-size: 12px;
      color: var(--el-text-color-secondary); cursor: pointer; transition: color 0.15s;
      &:hover { color: var(--el-color-danger); text-decoration: underline; }
    }
  }
}

.app-empty {
  padding: 60px 20px; text-align: center; border: 1px dashed var(--el-border-color); border-radius: 18px;
  background: var(--el-fill-color-blank);
  .empty-icon { font-size: 40px; color: var(--el-text-color-placeholder); }
  p { margin: 12px 0 16px; font-size: 13px; color: var(--el-text-color-secondary); }
}

.mini-empty { margin: 0; padding: 16px 0; text-align: center; font-size: 12.5px; color: var(--el-text-color-secondary); }

.side-section {
  padding: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  header h3 { margin: 0 0 10px; font-size: 14px; font-weight: 600; letter-spacing: -0.01em; }
}

.tl-list { display: flex; flex-direction: column; gap: 10px; }
.tl-item { display: flex; align-items: center; gap: 8px; .tl-dot { width: 8px; height: 8px; border-radius: 50%; background: var(--el-color-primary); flex-shrink: 0; } .tl-body { min-width: 0; .tl-title { display: block; font-size: 13px; color: var(--el-text-color-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .tl-time { font-size: 12px; color: var(--el-text-color-secondary); } } }

@media (max-width: 1100px) { .app-layout { grid-template-columns: 1fr; } }
</style>
