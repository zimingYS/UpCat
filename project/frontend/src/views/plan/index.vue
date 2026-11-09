<template>
  <div class="plan-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.plan.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.plan.subtitle") }}</p>
      </div>
      <div class="head-actions">
        <button type="button" class="ghost-btn" @click="openCheckin">
          <el-icon><Calendar /></el-icon>{{ $t("views.portal.plan.checkinToday") }}
        </button>
        <button type="button" class="ghost-btn" :disabled="generating" @click="generate()">
          <el-icon><MagicStick /></el-icon>{{ plan ? $t("views.portal.plan.regen") : $t("views.portal.plan.genNow") }}
        </button>
        <button type="button" class="primary-btn" @click="openTarget()">
          <el-icon><Plus /></el-icon>{{ $t("views.portal.plan.addTarget") }}
        </button>
      </div>
    </header>

    <!-- 目标卡片 -->
    <div v-loading="loading" class="target-grid">
      <article v-for="tg in targets" :key="tg.id" class="target-card" :class="{ locked: tg.locked }">
        <div class="target-head">
          <span class="kind-badge" :class="tg.kind">{{ kindLabel(tg.kind) }}</span>
          <span class="target-school">{{ tg.institution_name || "—" }}</span>
        </div>
        <p class="target-major">{{ tg.major_name || $t("views.portal.plan.noteLabel") }}</p>
        <p v-if="tg.note" class="target-note">{{ tg.note }}</p>
        <p v-if="tg.locked" class="target-locked">
          <el-icon><Lock /></el-icon>{{ $t("views.portal.plan.lockedTip") }}
        </p>
        <div class="target-foot">
          <el-select
            :model-value="tg.status"
            size="small"
            class="status-select"
            :disabled="savingId === tg.id"
            @change="(v: string) => changeStatus(tg, v)"
          >
            <el-option v-for="s in STATUSES" :key="s" :label="statusLabel(s)" :value="s" />
          </el-select>
          <div class="target-tools">
            <button type="button" class="icon-btn" :title="$t('views.portal.plan.generate')" @click="generate(tg)">
              <el-icon><MagicStick /></el-icon>
            </button>
            <button type="button" class="icon-btn" :title="$t('views.portal.plan.edit')" @click="openTarget(tg)">
              <el-icon><EditPen /></el-icon>
            </button>
            <button type="button" class="icon-btn danger" :title="$t('common.btn.delete')" @click="removeTarget(tg)">
              <el-icon><Delete /></el-icon>
            </button>
          </div>
        </div>
      </article>
      <div v-if="!loading && !targets.length" class="target-empty">{{ $t("views.portal.plan.emptyTargets") }}</div>
    </div>

    <div class="plan-layout">
      <!-- AI 备考方案 -->
      <section class="plan-main">
        <article class="plan-section">
          <header>
            <h3>{{ $t("views.portal.plan.aiScheme") }}</h3>
            <span class="plan-tip">{{ plan ? versionText : $t("views.portal.plan.aiTip") }}</span>
          </header>

          <div v-if="generating" class="plan-loading">
            <span class="spin"></span>{{ $t("views.portal.plan.generating") }}
          </div>

          <div v-else-if="!plan" class="plan-empty">
            <p>{{ $t("views.portal.plan.noPlan") }}</p>
            <button type="button" class="primary-btn" @click="generate()">
              <el-icon><MagicStick /></el-icon>{{ $t("views.portal.plan.genNow") }}
            </button>
          </div>

          <template v-else>
            <h4 class="plan-title">{{ plan.title }}</h4>
            <div class="timeline">
              <div v-for="(ph, i) in plan.phases" :key="i" class="tl-item">
                <div class="tl-dot" :class="{ done: i === 0 }"></div>
                <div class="tl-body">
                  <div class="tl-head">
                    <span class="tl-phase">{{ ph.title }}</span>
                    <span v-if="ph.weeks" class="tl-time">{{ ph.weeks }}</span>
                  </div>
                  <p v-if="ph.focus" class="tl-desc">{{ ph.focus }}</p>
                  <ul v-if="ph.tasks?.length" class="tl-tasks">
                    <li v-for="(tk, j) in ph.tasks" :key="j">{{ tk }}</li>
                  </ul>
                </div>
              </div>
            </div>
            <div v-if="plan.advice?.length" class="advice">
              <h4>{{ $t("views.portal.plan.adviceTitle") }}</h4>
              <ul>
                <li v-for="(a, i) in plan.advice" :key="i">{{ a }}</li>
              </ul>
            </div>
          </template>
        </article>
      </section>

      <!-- 打卡 + 成绩 + 记录 -->
      <aside class="plan-side">
        <article class="plan-section">
          <header>
            <h3>{{ $t("views.portal.plan.checkin") }}</h3>
            <span class="plan-tip">{{ $t("views.portal.plan.checkinTip", { n: streak }) }}</span>
          </header>
          <div class="checkin-grid">
            <div
              v-for="d in calendar"
              :key="d.date"
              class="checkin-cell"
              :class="{ done: d.done, today: d.today }"
              :title="d.date"
            >{{ d.day }}</div>
          </div>
          <button type="button" class="ghost-btn wide" @click="openCheckin">
            <el-icon><Calendar /></el-icon>{{ $t("views.portal.plan.checkinToday") }}
          </button>
        </article>

        <article class="plan-section">
          <header><h3>{{ $t("views.portal.plan.scoreTrend") }}</h3></header>
          <ChartCard v-if="hasScore" :option="scoreOption" height="170px" />
          <p v-else class="mini-empty">{{ $t("views.portal.plan.noScore") }}</p>
        </article>

        <article class="plan-section">
          <header><h3>{{ $t("views.portal.plan.recentCheckins") }}</h3></header>
          <ul v-if="checkins.length" class="ck-list">
            <li v-for="c in checkins.slice(0, 6)" :key="c.id">
              <span class="ck-date">{{ c.log_date.slice(5) }}</span>
              <span class="ck-key">{{ c.task_key }}</span>
              <span class="ck-min">{{ c.minutes }}{{ $t("views.portal.plan.minUnit") }}</span>
            </li>
          </ul>
          <p v-else class="mini-empty">{{ $t("views.portal.plan.noCheckin") }}</p>
        </article>
      </aside>
    </div>

    <!-- 目标弹窗 -->
    <el-dialog v-model="dialogVisible" :title="editing ? $t('views.portal.plan.updateTargetTitle') : $t('views.portal.plan.addTargetTitle')" width="440px" append-to-body>
      <el-form label-position="top" class="target-form">
        <el-form-item :label="$t('views.portal.plan.kindLabel')">
          <el-select v-model="form.kind" :disabled="!!editing" class="full">
            <el-option v-for="k in KINDS" :key="k" :label="kindLabel(k)" :value="k" />
          </el-select>
        </el-form-item>
        <el-form-item :label="$t('views.portal.plan.schoolLabel')">
          <el-select
            v-model="form.institution_id"
            class="full"
            filterable
            remote
            clearable
            :remote-method="searchSchool"
            :loading="schoolLoading"
            :placeholder="$t('views.portal.plan.schoolPh')"
            @change="onSchoolChange"
          >
            <el-option v-for="s in schoolOptions" :key="s.id" :label="s.name" :value="s.id" />
          </el-select>
        </el-form-item>
        <el-form-item :label="$t('views.portal.plan.majorLabel')">
          <el-select v-model="form.major_id" class="full" clearable :placeholder="$t('views.portal.plan.majorPh')">
            <el-option v-for="m in majorOptions" :key="m.id" :label="m.name" :value="m.id" />
          </el-select>
        </el-form-item>
        <el-form-item :label="$t('views.portal.plan.noteLabel')">
          <el-input v-model="form.note" type="textarea" :rows="2" maxlength="200" show-word-limit :placeholder="$t('views.portal.plan.notePh')" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button size="small" @click="dialogVisible = false">{{ $t("common.btn.cancel") }}</el-button>
        <el-button size="small" type="primary" :loading="saving" @click="submitTarget">{{ $t("common.btn.save") }}</el-button>
      </template>
    </el-dialog>

    <!-- 打卡弹窗 -->
    <el-dialog v-model="checkinVisible" :title="$t('views.portal.plan.checkinToday')" width="380px" append-to-body>
      <el-form label-position="top">
        <el-form-item :label="$t('views.portal.plan.minutesLabel')">
          <el-input-number v-model="ck.minutes" :min="1" :max="1440" :step="30" controls-position="right" class="full" />
        </el-form-item>
        <el-form-item :label="$t('views.portal.plan.mockScoreLabel')">
          <el-input-number v-model="ck.mock_score" :min="0" :max="500" :step="5" controls-position="right" class="full" />
        </el-form-item>
        <el-form-item :label="$t('views.portal.plan.noteLabel')">
          <el-input v-model="ck.note" maxlength="100" :placeholder="$t('views.portal.plan.notePh')" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button size="small" @click="checkinVisible = false">{{ $t("common.btn.cancel") }}</el-button>
        <el-button size="small" type="primary" :loading="saving" @click="submitCheckin">{{ $t("common.btn.save") }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Calendar, Delete, EditPen, Lock, MagicStick, Plus } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";
import {
  createPlanTargetApi,
  deletePlanTargetApi,
  getCurrentPlanApi,
  getPlanTargetsApi,
  upsertCheckinApi,
  updatePlanTargetApi,
  generatePlanApi,
  type PlanCheckin,
  type StudyPlan,
  type StudyTarget
} from "@/api/plan.ts";
import { institutionApi, type InstitutionDetail, type InstitutionSummary, type MajorSummary } from "@/api/school.ts";

const { t } = useI18n();

const KINDS = ["kaoyan", "baoyan", "liuxue", "job"] as const;
const STATUSES = ["considering", "preparing", "submitted", "abandoned"] as const;

const loading = ref(false);
const saving = ref(false);
const savingId = ref("");
const generating = ref(false);

const targets = ref<StudyTarget[]>([]);
const plan = ref<StudyPlan | null>(null);
const checkins = ref<PlanCheckin[]>([]);
const checkinDays = ref<string[]>([]);

const kindLabel = (k: string) =>
  ({
    kaoyan: t("views.portal.plan.kindKaoyan"),
    baoyan: t("views.portal.plan.kindBaoyan"),
    liuxue: t("views.portal.plan.kindLiuxue"),
    job: t("views.portal.plan.kindJob")
  })[k] ?? k;

const statusLabel = (s: string) =>
  ({
    considering: t("views.portal.plan.stConsidering"),
    preparing: t("views.portal.plan.stPreparing"),
    submitted: t("views.portal.plan.stSubmitted"),
    abandoned: t("views.portal.plan.stAbandoned")
  })[s] ?? s;

const versionText = computed(() =>
  plan.value
    ? t("views.portal.plan.version", {
        v: plan.value.version,
        by: plan.value.generated_by === "ai" ? "AI" : t("views.portal.plan.manual")
      })
    : ""
);

/** 最近 21 天（含今天）打卡日历 */
const calendar = computed(() => {
  const set = new Set(checkinDays.value);
  const out: { date: string; day: number; done: boolean; today: boolean }[] = [];
  const now = new Date();
  for (let i = 20; i >= 0; i -= 1) {
    const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() - i);
    const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    out.push({ date: key, day: d.getDate(), done: set.has(key), today: i === 0 });
  }
  return out;
});

/** 连续打卡天数（从今天或昨天往前数） */
const streak = computed(() => {
  const set = new Set(checkinDays.value);
  const fmt = (d: Date) =>
    `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  const now = new Date();
  let cursor = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  if (!set.has(fmt(cursor))) {
    cursor = new Date(cursor.getTime() - 86400000);
    if (!set.has(fmt(cursor))) return 0;
  }
  let n = 0;
  while (set.has(fmt(cursor))) {
    n += 1;
    cursor = new Date(cursor.getTime() - 86400000);
  }
  return n;
});

const scored = computed(() =>
  checkins.value
    .filter((c) => c.mock_score !== null)
    .slice()
    .sort((a, b) => a.log_date.localeCompare(b.log_date))
);
const hasScore = computed(() => scored.value.length >= 1);

const scoreOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  grid: { left: 36, right: 14, top: 16, bottom: 26 },
  xAxis: {
    type: "category",
    boundaryGap: false,
    data: scored.value.map((c) => c.log_date.slice(5))
  },
  yAxis: { type: "value", scale: true },
  series: [
    {
      type: "line",
      smooth: true,
      symbolSize: 6,
      areaStyle: { opacity: 0.15 },
      data: scored.value.map((c) => c.mock_score)
    }
  ]
}));

// ---------------- 目标 ----------------

const dialogVisible = ref(false);
const editing = ref<StudyTarget | null>(null);
const schoolLoading = ref(false);
const schoolOptions = ref<InstitutionSummary[]>([]);
const majorOptions = ref<MajorSummary[]>([]);
const form = reactive<{ kind: string; institution_id: string; major_id: string; note: string }>({
  kind: "kaoyan",
  institution_id: "",
  major_id: "",
  note: ""
});

const searchSchool = async (keyword: string) => {
  schoolLoading.value = true;
  try {
    const res = await institutionApi.list({ keyword: keyword || undefined, page: 1, page_size: 20 });
    schoolOptions.value = res.items;
  } catch {
    schoolOptions.value = [];
  } finally {
    schoolLoading.value = false;
  }
};

const onSchoolChange = async (id: string) => {
  form.major_id = "";
  majorOptions.value = [];
  if (!id) return;
  try {
    const detail: InstitutionDetail = await institutionApi.detail(id);
    majorOptions.value = detail.majors;
  } catch {
    majorOptions.value = [];
  }
};

const openTarget = (tg?: StudyTarget) => {
  editing.value = tg ?? null;
  form.kind = tg?.kind ?? "kaoyan";
  form.institution_id = tg?.institution_id ?? "";
  form.major_id = tg?.major_id ?? "";
  form.note = tg?.note ?? "";
  majorOptions.value = [];
  schoolOptions.value = tg?.institution_id
    ? [{ id: tg.institution_id, name: tg.institution_name ?? "" } as InstitutionSummary]
    : [];
  if (tg?.institution_id) onSchoolChange(tg.institution_id);
  if (!tg) searchSchool("");
  dialogVisible.value = true;
};

const submitTarget = async () => {
  if (!form.kind) return;
  saving.value = true;
  try {
    if (editing.value) {
      const updated = await updatePlanTargetApi(editing.value.id, { note: form.note });
      const idx = targets.value.findIndex((x) => x.id === updated.id);
      if (idx >= 0) targets.value[idx] = updated;
      ElMessage.success(t("views.portal.plan.saved"));
    } else {
      await createPlanTargetApi({
        kind: form.kind,
        institution_id: form.institution_id || undefined,
        major_id: form.major_id || undefined,
        note: form.note || undefined
      });
      ElMessage.success(t("views.portal.plan.added"));
      await loadTargets();
    }
    dialogVisible.value = false;
  } catch {
    /* request 拦截器已提示 */
  } finally {
    saving.value = false;
  }
};

const changeStatus = async (tg: StudyTarget, status: string) => {
  savingId.value = tg.id;
  try {
    const updated = await updatePlanTargetApi(tg.id, { status });
    const idx = targets.value.findIndex((x) => x.id === updated.id);
    if (idx >= 0) targets.value[idx] = updated;
    ElMessage.success(t("views.portal.plan.statusUpdated"));
  } catch {
    /* ignore */
  } finally {
    savingId.value = "";
  }
};

const removeTarget = async (tg: StudyTarget) => {
  try {
    await ElMessageBox.confirm(t("views.portal.plan.confirmDelete"), t("common.msg.confirmTitle"), {
      type: "warning",
      confirmButtonText: t("common.btn.ok"),
      cancelButtonText: t("common.btn.cancel")
    });
  } catch {
    return;
  }
  try {
    await deletePlanTargetApi(tg.id);
    targets.value = targets.value.filter((x) => x.id !== tg.id);
    ElMessage.success(t("views.portal.plan.deleted"));
  } catch {
    /* ignore */
  }
};

// ---------------- 规划 ----------------

const generate = async (tg?: StudyTarget) => {
  if (generating.value) return;
  generating.value = true;
  try {
    const res = await generatePlanApi(tg?.id);
    plan.value = res;
    ElMessage.success(t("views.portal.plan.generated"));
  } catch {
    /* ignore */
  } finally {
    generating.value = false;
  }
};

// ---------------- 打卡 ----------------

const checkinVisible = ref(false);
const ck = reactive<{ minutes: number; mock_score: number | undefined; note: string }>({
  minutes: 120,
  mock_score: undefined,
  note: ""
});

const today = () => {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
};

const openCheckin = () => {
  ck.minutes = 120;
  ck.mock_score = undefined;
  ck.note = "";
  checkinVisible.value = true;
};

const submitCheckin = async () => {
  saving.value = true;
  try {
    await upsertCheckinApi({
      log_date: today(),
      task_key: plan.value?.phases?.[0]?.title || t("views.portal.plan.checkin"),
      minutes: ck.minutes,
      mock_score: ck.mock_score ?? undefined,
      note: ck.note || undefined
    });
    ElMessage.success(t("views.portal.plan.checkinSaved"));
    checkinVisible.value = false;
    await loadPlan();
  } catch {
    /* ignore */
  } finally {
    saving.value = false;
  }
};

// ---------------- 载入 ----------------

const loadTargets = async () => {
  try {
    const res = await getPlanTargetsApi();
    targets.value = res.items;
  } catch {
    targets.value = [];
  }
};

const loadPlan = async () => {
  try {
    const res = await getCurrentPlanApi(30);
    plan.value = res.plan ?? null;
    checkins.value = res.checkins ?? [];
    checkinDays.value = res.checkin_days ?? [];
  } catch {
    plan.value = null;
  }
};

onMounted(async () => {
  loading.value = true;
  await Promise.all([loadTargets(), loadPlan()]);
  loading.value = false;
});
</script>

<style lang="scss" scoped>
.plan-page { display: flex; flex-direction: column; gap: 14px; }

.board-head {
  display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; flex-wrap: wrap;
  h1 { font-size: 22px; font-weight: 700; margin: 0; letter-spacing: -0.3px; color: var(--el-text-color-primary); }
  .board-sub { margin: 5px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
}
.head-actions { display: flex; gap: 8px; flex-wrap: wrap; }

.primary-btn, .ghost-btn {
  display: inline-flex; align-items: center; gap: 6px; height: 32px; padding: 0 14px;
  border-radius: 10px; font-size: 13px; cursor: pointer; transition: all 0.18s ease; border: 1px solid transparent;
}
.primary-btn {
  background: var(--el-color-primary); color: #fff; box-shadow: 0 2px 8px color-mix(in srgb, var(--el-color-primary) 28%, transparent);
  &:hover { filter: brightness(1.06); transform: translateY(-1px); }
}
.ghost-btn {
  background: var(--el-fill-color-light); color: var(--el-text-color-regular); border-color: var(--el-border-color-lighter);
  &:hover { background: var(--el-fill-color); color: var(--el-color-primary); }
  &:disabled { opacity: 0.55; cursor: not-allowed; }
  &.wide { width: 100%; justify-content: center; margin-top: 12px; }
}

.target-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px; min-height: 60px; }
.target-card {
  display: flex; flex-direction: column; padding: 16px; border-radius: 16px; background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter); box-shadow: 0 1px 2px rgba(0, 0, 0, 0.03);
  transition: box-shadow 0.2s ease, transform 0.2s ease;
  &:hover { box-shadow: 0 6px 22px rgba(0, 0, 0, 0.07); transform: translateY(-2px); }
  &.locked { border-color: color-mix(in srgb, var(--el-color-success) 40%, var(--el-border-color-lighter)); }
  .target-head { display: flex; align-items: center; gap: 8px; }
  .target-school { font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .target-major { margin: 8px 0 4px; font-size: 13px; color: var(--el-text-color-regular); }
  .target-note { margin: 0 0 6px; font-size: 12px; line-height: 1.6; color: var(--el-text-color-secondary); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .target-locked { display: flex; align-items: center; gap: 4px; margin: 0 0 8px; font-size: 11px; color: var(--el-color-success); }
  .target-foot { margin-top: auto; padding-top: 10px; display: flex; align-items: center; justify-content: space-between; gap: 8px; }
}
.kind-badge {
  padding: 2px 9px; border-radius: 7px; font-size: 11px; font-weight: 600; flex: none;
  &.kaoyan { background: color-mix(in srgb, #5b8ff9 16%, transparent); color: #3d6ee0; }
  &.baoyan { background: color-mix(in srgb, #9270ca 16%, transparent); color: #7c53b8; }
  &.liuxue { background: color-mix(in srgb, #38b2ac 16%, transparent); color: #2c8f8a; }
  &.job { background: color-mix(in srgb, #e6a23c 16%, transparent); color: #c8871f; }
}
.status-select { width: 100px; }
.target-tools { display: flex; gap: 4px; }
.icon-btn {
  width: 28px; height: 28px; display: inline-flex; align-items: center; justify-content: center;
  border: none; border-radius: 8px; background: transparent; color: var(--el-text-color-secondary); cursor: pointer; transition: all 0.16s ease;
  &:hover { background: var(--el-fill-color-light); color: var(--el-color-primary); }
  &.danger:hover { background: color-mix(in srgb, var(--el-color-danger) 12%, transparent); color: var(--el-color-danger); }
}
.target-empty {
  grid-column: 1 / -1; padding: 26px; text-align: center; font-size: 13px; color: var(--el-text-color-secondary);
  border: 1px dashed var(--el-border-color); border-radius: 16px; background: var(--el-fill-color-blank);
}

.plan-layout { display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 14px; align-items: start; }
.plan-section {
  padding: 16px 18px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-lighter);
  border-radius: 16px; margin-bottom: 14px; box-shadow: 0 1px 2px rgba(0, 0, 0, 0.03);
  header { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; margin-bottom: 12px;
    h3 { margin: 0; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
    .plan-tip { font-size: 12px; color: var(--el-text-color-secondary); }
  }
}
.plan-loading { display: flex; align-items: center; gap: 8px; padding: 30px 0; font-size: 13px; color: var(--el-text-color-secondary); }
.spin {
  width: 14px; height: 14px; border-radius: 50%; border: 2px solid var(--el-border-color);
  border-top-color: var(--el-color-primary); animation: spin 0.8s linear infinite;
}
@keyframes spin { to { transform: rotate(360deg); } }
.plan-empty {
  padding: 22px; text-align: center; border-radius: 12px; background: var(--el-fill-color-blank);
  border: 1px dashed var(--el-border-color);
  p { margin: 0 0 12px; font-size: 13px; line-height: 1.7; color: var(--el-text-color-secondary); }
}
.plan-title { margin: 0 0 14px; font-size: 17px; font-weight: 650; letter-spacing: -0.2px; color: var(--el-text-color-primary); }

.timeline { position: relative; padding-left: 22px; }
.tl-item {
  position: relative; padding-bottom: 18px;
  &::before { content: ""; position: absolute; left: -16px; top: 10px; bottom: -4px; width: 1.5px; background: var(--el-border-color-lighter); }
  &:last-child { padding-bottom: 0; &::before { display: none; } }
}
.tl-dot {
  position: absolute; left: -22px; top: 5px; width: 11px; height: 11px; border-radius: 50%;
  background: var(--el-bg-color); border: 2px solid var(--el-border-color);
  &.done { background: var(--el-color-primary); border-color: var(--el-color-primary); box-shadow: 0 0 0 3px color-mix(in srgb, var(--el-color-primary) 16%, transparent); }
}
.tl-head { display: flex; align-items: baseline; gap: 8px; }
.tl-phase { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.tl-time { font-size: 12px; color: var(--el-text-color-secondary); }
.tl-desc { margin: 5px 0 6px; font-size: 13px; line-height: 1.65; color: var(--el-text-color-regular); }
.tl-tasks {
  margin: 0; padding-left: 16px; font-size: 12.5px; line-height: 1.9; color: var(--el-text-color-secondary);
  li::marker { color: var(--el-color-primary); }
}
.advice {
  margin-top: 16px; padding: 12px 14px; border-radius: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  h4 { margin: 0 0 6px; font-size: 13px; font-weight: 600; color: var(--el-color-primary); }
  ul { margin: 0; padding-left: 16px; font-size: 12.5px; line-height: 1.85; color: var(--el-text-color-regular); }
}

.checkin-grid { display: grid; grid-template-columns: repeat(7, 1fr); gap: 5px; }
.checkin-cell {
  aspect-ratio: 1; display: flex; align-items: center; justify-content: center; border-radius: 8px;
  font-size: 11px; background: var(--el-fill-color-light); color: var(--el-text-color-secondary); transition: all 0.16s ease;
  &.done { background: var(--el-color-primary); color: #fff; }
  &.today { outline: 1.5px solid var(--el-color-primary); outline-offset: 1px; }
}
.mini-empty { margin: 0; padding: 16px 0; text-align: center; font-size: 12.5px; color: var(--el-text-color-secondary); }
.ck-list {
  list-style: none; margin: 0; padding: 0;
  li {
    display: flex; align-items: center; gap: 10px; padding: 7px 0; font-size: 12.5px;
    border-bottom: 1px solid var(--el-border-color-lighter);
    &:last-child { border-bottom: none; }
    .ck-date { color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
    .ck-key { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--el-text-color-regular); }
    .ck-min { color: var(--el-color-primary); font-variant-numeric: tabular-nums; }
  }
}

.full { width: 100%; }
.target-form :deep(.el-form-item) { margin-bottom: 14px; }
.target-form :deep(.el-form-item__label) { font-size: 12.5px; color: var(--el-text-color-secondary); padding-bottom: 4px; }

@media (max-width: 1100px) {
  .target-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .plan-layout { grid-template-columns: 1fr; }
}
@media (max-width: 720px) {
  .target-grid { grid-template-columns: 1fr; }
}
</style>
