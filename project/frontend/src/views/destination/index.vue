<template>
  <div class="admin-shell is-flow" v-loading="loading">
    <AdminHero title="我的去向" subtitle="毕业前把最终去向告诉学校：登记后由老师确认，计入学院就业统计">
      <template #actions>
        <el-button type="primary" :icon="Plus" @click="openOutcome()">
          {{ outcome ? $t("views.portal.destination.register") : $t("views.portal.destination.registerNow") }}
        </el-button>
      </template>
      <template #stats>
        <AdminStat :value="stats.targets" :label="$t('views.portal.destination.statTargets', { n: '' })" />
        <AdminStat :value="stats.locked" :label="$t('views.portal.destination.statLocked', { n: '' })" tone="ok" />
        <AdminStat :value="stats.pending" :label="$t('views.portal.destination.statPending', { n: '' })" tone="warn" />
      </template>
    </AdminHero>

    <!-- 三步说明：为什么登记、登记后发生什么 -->
    <section class="steps-strip">
      <div class="strip-step">
        <span class="no">1</span>
        <div class="txt"><strong>登记去向</strong><span>把最终结果填进来：升学录取 / 就业签约 / 继续求职</span></div>
      </div>
      <el-icon class="strip-arrow"><ArrowRight /></el-icon>
      <div class="strip-step">
        <span class="no">2</span>
        <div class="txt"><strong>老师确认</strong><span>辅导员或就业老师核实真实性后锁定</span></div>
      </div>
      <el-icon class="strip-arrow"><ArrowRight /></el-icon>
      <div class="strip-step">
        <span class="no">3</span>
        <div class="txt"><strong>计入统计</strong><span>确认后的去向进入学院就业质量报告</span></div>
      </div>
    </section>

    <!-- 当前登记 -->
    <section class="section-card outcome-card" :class="outcome ? outcome.status : 'none'">
      <header class="card-head">
        <h3>{{ $t("views.portal.destination.outcomeTitle") }}</h3>
        <span v-if="outcome" class="status-tag" :class="outcome.status">{{ statusLabel(outcome.status) }}</span>
      </header>

      <template v-if="outcome">
        <div class="outcome-main">
          <span class="kind-badge" :class="outcome.kind">{{ kindLabel(outcome.kind) }}</span>
          <strong class="outcome-title">{{ outcomeTitleText }}</strong>
          <span v-if="outcome.position" class="outcome-sub">{{ outcome.position }}</span>
        </div>
        <p v-if="outcome.status === 'rejected' && outcome.reject_reason" class="reject">
          <el-icon><WarnTriangleFilled /></el-icon>
          {{ $t("views.portal.destination.rejectReason") }}：{{ outcome.reject_reason }}
        </p>
        <div class="outcome-foot">
          <span class="muted">{{ $t("views.portal.destination.updatedAt", { t: fmtTime(outcome.updated_at) }) }}</span>
          <button type="button" class="mini-btn" @click="openOutcome(outcome.kind, undefined, outcome)">
            {{ $t("common.btn.edit") }}
          </button>
        </div>
      </template>

      <div v-else class="outcome-empty">
        <p>{{ $t("views.portal.destination.outcomeEmpty") }}</p>
        <button type="button" class="primary-btn" @click="openOutcome()">{{ $t("views.portal.destination.registerNow") }}</button>
      </div>
    </section>

    <div class="two-col">
      <!-- 升学去向 -->
      <section class="section-card">
        <header class="card-head">
          <h3>{{ $t("views.portal.destination.eduSection") }}</h3>
          <span class="tip">{{ $t("views.portal.destination.tip") }}</span>
        </header>
        <ul v-if="eduTargets.length" class="target-list">
          <li v-for="t in eduTargets" :key="t.id">
            <div class="t-main">
              <span class="kind-dot" :class="t.kind"></span>
              <strong>{{ t.institution_name || "—" }}</strong>
              <span class="t-major">{{ t.major_name || kindLabel(t.kind) }}</span>
            </div>
            <span v-if="t.locked" class="lock-tag"><el-icon><Lock /></el-icon>{{ $t("views.portal.destination.lockedTag") }}</span>
            <span v-else-if="registeredState(t) === 'confirmed'" class="done-tag">
              <el-icon><CircleCheck /></el-icon>已登记 · 老师已确认
            </span>
            <span v-else-if="registeredState(t) === 'pending'" class="pending-tag">
              <el-icon><Clock /></el-icon>已提交 · 待老师确认
            </span>
            <button v-else type="button" class="mini-btn" @click="openOutcome('further_study', t)">
              {{ $t("views.portal.destination.registerOutcome") }}
            </button>
          </li>
        </ul>
        <p v-else class="mini-empty">
          {{ $t("views.portal.destination.noTargets") }}
          <router-link class="go-plan" to="/plan">{{ $t("views.portal.destination.goPlan") }} →</router-link>
        </p>
      </section>

      <!-- 就业与其他 -->
      <section class="section-card">
        <header class="card-head">
          <h3>{{ $t("views.portal.destination.jobSection") }}</h3>
          <button type="button" class="mini-btn" @click="openOutcome('employment')">
            {{ $t("views.portal.destination.manualRegister") }}
          </button>
        </header>
        <ul v-if="jobTargets.length" class="target-list">
          <li v-for="t in jobTargets" :key="t.id">
            <div class="t-main">
              <span class="kind-dot job"></span>
              <strong>{{ t.institution_name || t.note || "—" }}</strong>
              <span class="t-major">{{ kindLabel(t.kind) }}</span>
            </div>
            <span v-if="t.locked" class="lock-tag"><el-icon><Lock /></el-icon>{{ $t("views.portal.destination.lockedTag") }}</span>
            <span v-else-if="registeredState(t) === 'confirmed'" class="done-tag">
              <el-icon><CircleCheck /></el-icon>已登记 · 老师已确认
            </span>
            <span v-else-if="registeredState(t) === 'pending'" class="pending-tag">
              <el-icon><Clock /></el-icon>已提交 · 待老师确认
            </span>
            <button v-else type="button" class="mini-btn" @click="openOutcome('employment', t)">
              {{ $t("views.portal.destination.registerOutcome") }}
            </button>
          </li>
        </ul>
        <p v-else class="mini-empty">{{ $t("views.portal.destination.noTargets") }}</p>
      </section>
    </div>

    <!-- 登记弹窗 -->
    <el-dialog v-model="dialogVisible" :title="$t('views.portal.destination.outcomeTitle')" width="440px" append-to-body>
      <el-form label-position="top">
        <el-form-item :label="$t('views.portal.destination.kindLabel')">
          <el-radio-group v-model="form.kind">
            <el-radio-button value="further_study">{{ $t("views.portal.destination.oFurtherStudy") }}</el-radio-button>
            <el-radio-button value="employment">{{ $t("views.portal.destination.oEmployment") }}</el-radio-button>
            <el-radio-button value="job_hunting">{{ $t("views.portal.destination.oJobHunting") }}</el-radio-button>
          </el-radio-group>
        </el-form-item>

        <el-form-item v-if="form.kind === 'further_study'" :label="$t('views.portal.destination.institutionLabel')">
          <el-select
            v-model="form.institution_id"
            class="full"
            filterable
            remote
            clearable
            :remote-method="searchSchool"
            :loading="schoolLoading"
            :placeholder="$t('views.portal.destination.schoolPh')"
          >
            <el-option v-for="s in schoolOptions" :key="s.id" :label="s.name" :value="s.id" />
          </el-select>
        </el-form-item>

        <template v-else-if="form.kind === 'employment'">
          <el-form-item :label="$t('views.portal.destination.companyLabel')">
            <el-input v-model="form.company" :placeholder="$t('views.portal.destination.companyPh')" maxlength="60" />
          </el-form-item>
          <el-form-item :label="$t('views.portal.destination.positionLabel')">
            <el-input v-model="form.position" :placeholder="$t('views.portal.destination.positionPh2')" maxlength="60" />
          </el-form-item>
        </template>
      </el-form>
      <template #footer>
        <el-button size="small" @click="dialogVisible = false">{{ $t("common.btn.cancel") }}</el-button>
        <el-button size="small" type="primary" :loading="saving" @click="submit">{{ $t("common.btn.save") }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Lock, Plus, WarnTriangleFilled, ArrowRight, CircleCheck, Clock } from "@element-plus/icons-vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { ElMessage } from "element-plus";
import { getMyDestinationApi, upsertDestinationApi, type CareerOutcome, type MyDestination } from "@/api/destination.ts";
import { getPlanTargetsApi, type StudyTarget } from "@/api/plan.ts";
import { institutionApi, type InstitutionSummary } from "@/api/school.ts";

const { t } = useI18n();

const loading = ref(false);
const saving = ref(false);
const outcome = ref<CareerOutcome | null>(null);
const targets = ref<StudyTarget[]>([]);
const stats = reactive({ targets: 0, locked: 0, pending: 0 });

const eduTargets = computed(() => targets.value.filter((x) => x.kind !== "job"));
const jobTargets = computed(() => targets.value.filter((x) => x.kind === "job"));

const kindLabel = (k: string) =>
  ({
    further_study: t("views.portal.destination.oFurtherStudy"),
    employment: t("views.portal.destination.oEmployment"),
    job_hunting: t("views.portal.destination.oJobHunting"),
    kaoyan: t("views.portal.plan.kindKaoyan"),
    baoyan: t("views.portal.plan.kindBaoyan"),
    liuxue: t("views.portal.plan.kindLiuxue"),
    job: t("views.portal.plan.kindJob")
  })[k] ?? k;

const statusLabel = (s: string) =>
  ({
    pending: t("views.portal.destination.pendingTag"),
    confirmed: t("views.portal.destination.confirmedTag"),
    rejected: t("views.portal.destination.rejectedTag")
  })[s] ?? s;

const outcomeTitleText = computed(() => {
  const o = outcome.value;
  if (!o) return "";
  if (o.kind === "further_study") return o.institution_name || "—";
  return o.company || "—";
});

const fmtTime = (iso: string) => (iso ? iso.slice(0, 16).replace("T", " ") : "");

/** 该目标是否已经登记为当前去向（按院校 / 公司匹配） */
const registeredKey = (t: StudyTarget) => {
  const o = outcome.value;
  if (!o) return false;
  if (o.kind === "further_study") return t.kind !== "job" && !!t.institution_id && t.institution_id === o.institution_id;
  if (o.kind === "employment") return t.kind === "job" && !!t.institution_name && t.institution_name === o.company;
  return false;
};

/**
 * 目标卡上的登记状态：
 * - confirmed：老师已确认，计入学院统计
 * - pending：已提交，等老师确认（此时仍可修改）
 * - null：未登记，或曾被退回（退回后允许重新登记）
 */
const registeredState = (t: StudyTarget): "confirmed" | "pending" | null => {
  if (!registeredKey(t)) return null;
  const st = outcome.value?.status;
  if (st === "confirmed") return "confirmed";
  if (st === "pending") return "pending";
  return null;
};

// ---- 弹窗 ----
const dialogVisible = ref(false);
const schoolLoading = ref(false);
const schoolOptions = ref<InstitutionSummary[]>([]);
const form = reactive<{ kind: string; institution_id: string; company: string; position: string }>({
  kind: "further_study",
  institution_id: "",
  company: "",
  position: ""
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

const openOutcome = (kind = "further_study", target?: StudyTarget, editing?: CareerOutcome) => {
  const init = editing ?? outcome.value;
  form.kind = kind || init?.kind || "further_study";
  form.institution_id = init?.institution_id ?? target?.institution_id ?? "";
  form.company = init?.company ?? (target?.institution_name ?? "");
  form.position = init?.position ?? "";
  schoolOptions.value = init?.institution_id
    ? [{ id: init.institution_id, name: init.institution_name ?? "" } as InstitutionSummary]
    : [];
  if (!schoolOptions.value.length) searchSchool("");
  dialogVisible.value = true;
};

const submit = async () => {
  if (form.kind === "further_study" && !form.institution_id) {
    ElMessage.warning(t("views.portal.destination.validate"));
    return;
  }
  if (form.kind === "employment" && (!form.company || !form.position)) {
    ElMessage.warning(t("views.portal.destination.validate"));
    return;
  }
  saving.value = true;
  try {
    const res = await upsertDestinationApi({
      kind: form.kind,
      institution_id: form.kind === "further_study" ? form.institution_id : undefined,
      company: form.kind === "employment" ? form.company : undefined,
      position: form.kind === "employment" ? form.position : undefined
    });
    outcome.value = res;
    ElMessage.success(outcome.value ? t("views.portal.destination.updated") : t("views.portal.destination.submittedMsg2"));
    dialogVisible.value = false;
    await load();
  } catch {
    /* 拦截器已提示 */
  } finally {
    saving.value = false;
  }
};

const load = async () => {
  try {
    const res: MyDestination = await getMyDestinationApi();
    outcome.value = res.outcome;
    stats.targets = res.stats.targets;
    stats.locked = res.stats.locked;
    stats.pending = res.stats.pending;
  } catch {
    outcome.value = null;
  }
  try {
    const list = await getPlanTargetsApi();
    targets.value = list.items;
    if (!stats.targets) stats.targets = list.items.length;
  } catch {
    targets.value = [];
  }
};

onMounted(async () => {
  loading.value = true;
  await load();
  loading.value = false;
});
</script>

<style lang="scss" scoped>

.primary-btn {
  display: inline-flex; align-items: center; gap: 6px; height: 32px; padding: 0 14px; border: none;
  border-radius: 10px; font-size: 13px; cursor: pointer; background: var(--el-color-primary); color: #fff;
  box-shadow: 0 2px 8px color-mix(in srgb, var(--el-color-primary) 28%, transparent); transition: all 0.18s ease;
  &:hover { filter: brightness(1.06); transform: translateY(-1px); }
}
.mini-btn {
  height: 26px; padding: 0 11px; border-radius: 8px; font-size: 12px; cursor: pointer;
  border: 1px solid var(--el-border-color-lighter); background: var(--el-fill-color-blank);
  color: var(--el-text-color-regular); transition: all 0.16s ease; white-space: nowrap;
  &:hover { color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent); }
}

.section-card {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  .card-head {
    display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-bottom: 12px;
    h3 { margin: 0; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
    .tip { font-size: 11.5px; color: var(--el-text-color-secondary); }
  }
}

.outcome-card {
  position: relative; overflow: hidden;
  &::before { content: ""; position: absolute; left: 0; top: 0; bottom: 0; width: 3px; background: var(--el-border-color); }
  &.pending::before { background: var(--el-color-warning); }
  &.confirmed::before { background: var(--el-color-success); }
  &.rejected::before { background: var(--el-color-danger); }
  &.none::before { background: var(--el-border-color-lighter); }
}
.status-tag {
  padding: 2px 10px; border-radius: 7px; font-size: 11.5px; font-weight: 600;
  &.pending { background: color-mix(in srgb, var(--el-color-warning) 15%, transparent); color: #c8871f; }
  &.confirmed { background: color-mix(in srgb, var(--el-color-success) 15%, transparent); color: #4d9a3a; }
  &.rejected { background: color-mix(in srgb, var(--el-color-danger) 14%, transparent); color: #d9534f; }
}
.outcome-main { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.outcome-title { font-size: 17px; font-weight: 650; letter-spacing: -0.2px; color: var(--el-text-color-primary); }
.outcome-sub { font-size: 13px; color: var(--el-text-color-secondary); }
.kind-badge {
  padding: 2px 9px; border-radius: 7px; font-size: 11px; font-weight: 600;
  &.further_study { background: color-mix(in srgb, #5b8ff9 16%, transparent); color: #3d6ee0; }
  &.employment { background: color-mix(in srgb, #38b2ac 16%, transparent); color: #2c8f8a; }
  &.job_hunting { background: color-mix(in srgb, #e6a23c 16%, transparent); color: #c8871f; }
}
.reject {
  display: flex; align-items: center; gap: 6px; margin: 10px 0 0; padding: 8px 12px; border-radius: 10px;
  font-size: 12.5px; background: color-mix(in srgb, var(--el-color-danger) 8%, transparent); color: var(--el-color-danger);
}
.outcome-foot { display: flex; align-items: center; justify-content: space-between; margin-top: 12px; }
.muted { font-size: 11.5px; color: var(--el-text-color-secondary); }
.outcome-empty {
  padding: 8px 0 4px;
  p { margin: 0 0 12px; font-size: 13px; color: var(--el-text-color-secondary); }
}

.two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; flex: 1; min-height: 0; }
.two-col .section-card { min-height: 0; }
.target-list {
  list-style: none; margin: 0; padding: 0;
  li {
    display: flex; align-items: center; gap: 10px; padding: 10px 0;
    border-bottom: 1px solid var(--el-border-color-lighter);
    &:last-child { border-bottom: none; padding-bottom: 0; }
  }
  .t-main { flex: 1; display: flex; align-items: center; gap: 8px; min-width: 0;
    strong { font-size: 13.5px; font-weight: 600; color: var(--el-text-color-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .t-major { font-size: 12px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  }
}
.kind-dot {
  width: 7px; height: 7px; border-radius: 50%; flex: none; background: #5b8ff9;
  &.baoyan { background: #9270ca; }
  &.liuxue { background: #38b2ac; }
  &.job { background: #e6a23c; }
}
.lock-tag {
  display: inline-flex; align-items: center; gap: 4px; font-size: 11.5px; white-space: nowrap;
  color: var(--el-color-success);
}
.done-tag {
  display: inline-flex; align-items: center; gap: 4px; font-size: 11.5px; white-space: nowrap;
  padding: 3px 10px; border-radius: 999px;
  color: var(--el-color-success);
  background: color-mix(in srgb, var(--el-color-success) 10%, transparent);
}
.pending-tag {
  display: inline-flex; align-items: center; gap: 4px; font-size: 11.5px; white-space: nowrap;
  padding: 3px 10px; border-radius: 999px;
  color: var(--el-color-warning);
  background: color-mix(in srgb, var(--el-color-warning) 12%, transparent);
}

/* 三步说明条 */
.steps-strip {
  display: flex; align-items: stretch; gap: 8px;
  padding: 14px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 18px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  .strip-step { flex: 1; display: flex; align-items: center; gap: 10px; min-width: 0;
    .no { width: 26px; height: 26px; border-radius: 50%; display: grid; place-items: center; flex-shrink: 0;
      background: color-mix(in srgb, var(--el-color-primary) 12%, transparent);
      color: var(--el-color-primary); font-size: 13px; font-weight: 700; }
    .txt { min-width: 0; strong { display: block; font-size: 13px; color: var(--el-text-color-primary); }
      span { display: block; margin-top: 2px; font-size: 11.5px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } }
  }
  .strip-arrow { align-self: center; color: var(--el-text-color-placeholder); flex-shrink: 0; }
}
.mini-empty { margin: 0; padding: 14px 0; font-size: 12.5px; color: var(--el-text-color-secondary); }
.go-plan { color: var(--el-color-primary); text-decoration: none; margin-left: 4px; &:hover { text-decoration: underline; } }
.full { width: 100%; }

@media (max-width: 900px) {
  .stat-row { grid-template-columns: repeat(3, 1fr); }
  .two-col { grid-template-columns: 1fr; }
}
</style>
