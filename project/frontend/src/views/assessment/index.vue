<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('views.portal.assessment.title')" :subtitle="$t('views.portal.assessment.subtitle')">
      <template #actions>
        <el-button v-if="result && !quizVisible" type="primary" @click="startQuiz">{{ $t("views.portal.assessment.retake") }}</el-button>
      </template>
      <template #stats>
        <AdminStat v-for="p in profile.slice(0, 4)" :key="p.key" :value="p.value" :label="p.name" :tone="p.value >= 43 ? 'primary' : 'muted'" />
      </template>
    </AdminHero>

    <!-- 未测评：引导 + 小测验 -->
    <div v-if="!result || quizVisible" v-loading="loading" class="quiz-wrap">
      <article class="as-section quiz-card">
        <header>
          <h3>{{ $t("views.portal.assessment.quizTitle") }}</h3>
          <span class="as-tip">
            {{ $t("views.portal.assessment.quizTip") }}
            ·
            <button type="button" class="scale-link" @click="scaleVisible = true">
              {{ $t("views.portal.assessment.scaleInfo") }}
            </button>
          </span>
        </header>
        <p class="quiz-lead">{{ $t("views.portal.assessment.quizLead") }}</p>
        <div class="quiz-list">
          <div v-for="(q, i) in questions" :key="q.item_key" class="quiz-item">
            <span class="quiz-q">{{ i + 1 }}. {{ questionText(q) }}</span>
            <el-radio-group v-model="answers[q.item_key]" class="quiz-scale">
              <el-radio-button v-for="opt in [0, 1, 2, 3, 4]" :key="opt" :value="opt">
                {{ $t(`views.portal.assessment.scale.${opt}`) }}
              </el-radio-button>
            </el-radio-group>
          </div>
        </div>
        <div class="quiz-foot">
          <span class="quiz-progress">{{ $t("views.portal.assessment.quizProgress", { n: answered, total: questions.length }) }}</span>
          <div class="quiz-btns">
            <el-button v-if="quizVisible && result" size="small" @click="quizVisible = false">{{ $t("common.btn.cancel") }}</el-button>
            <el-button type="primary" size="small" :disabled="answered < questions.length" :loading="submitting" @click="submitQuiz">
              {{ $t("views.portal.assessment.quizSubmit") }}
            </el-button>
          </div>
        </div>
      </article>
    </div>

    <!-- 测评结果 -->
    <div v-else class="as-result">
      <!-- AI 深度解读：把六维分数翻译成岗位匹配度与可执行动作 -->
      <article class="as-section ai-report">
        <header>
          <h3>{{ $t("views.portal.assessment.aiReport") }}</h3>
          <span class="as-tip">{{ $t("views.portal.assessment.aiReportTip") }}</span>
        </header>

        <div v-if="aiLoading" class="ar-loading">
          <span class="ar-spinner"></span>
          <span>{{ $t("views.portal.assessment.aiGenerating") }}</span>
        </div>

        <template v-else-if="report">
          <p class="ar-profile">{{ report.profile }}</p>
          <div class="ar-grid">
            <div class="ar-col">
              <h4>{{ $t("views.portal.assessment.aiStrengths") }}</h4>
              <div v-for="item in report.strengths" :key="item.name" class="ar-strength">
                <strong>{{ item.name }}</strong>
                <span>{{ item.evidence }}</span>
              </div>
              <template v-if="report.risks.length">
                <h4>{{ $t("views.portal.assessment.aiRisks") }}</h4>
                <p v-for="(risk, i) in report.risks" :key="i" class="ar-risk">{{ risk }}</p>
              </template>
            </div>

            <div class="ar-col">
              <h4>{{ $t("views.portal.assessment.aiRoles") }}</h4>
              <div v-for="role in report.fit_roles" :key="role.title" class="ar-role">
                <div class="ar-role-head">
                  <span>{{ role.title }}</span>
                  <b>{{ role.match }}<i>%</i></b>
                </div>
                <div class="ar-bar"><i :style="{ width: role.match + '%' }"></i></div>
                <p>{{ role.reason }}</p>
              </div>
            </div>

            <div class="ar-col">
              <h4>{{ $t("views.portal.assessment.aiMajors") }}</h4>
              <div v-for="major in report.fit_majors" :key="major.name" class="ar-major">
                <strong>{{ major.name }}</strong>
                <span>{{ major.reason }}</span>
              </div>
              <h4>{{ $t("views.portal.assessment.aiInterview") }}</h4>
              <ul class="ar-list">
                <li v-for="(angle, i) in report.interview_angles" :key="i">{{ angle }}</li>
              </ul>
            </div>
          </div>

          <div class="ar-dev">
            <h4>{{ $t("views.portal.assessment.aiDevelop") }}</h4>
            <ol class="ar-list">
              <li v-for="(action, i) in report.development" :key="i">{{ action }}</li>
            </ol>
          </div>
          <button type="button" class="ar-regen" @click="genReport">
            {{ $t("views.portal.assessment.aiRegenerate") }}
          </button>
        </template>

        <div v-else class="ar-empty">
          <p>{{ $t("views.portal.assessment.aiReportEmpty") }}</p>
          <el-button type="primary" :loading="aiLoading" @click="genReport">
            {{ $t("views.portal.assessment.aiGenerate") }}
          </el-button>
        </div>
      </article>

      <div class="as-layout">
        <!-- 左侧：解读 + 雷达图 + 兴趣画像 -->
        <section class="as-main">
        <article class="as-section intro-card">
          <header><h3>这份结果怎么读</h3><span class="as-tip">霍兰德兴趣测评 · RIASEC 六维</span></header>
          <p class="intro-lead">{{ introText }}</p>
          <div class="intro-steps">
            <div class="intro-step"><span class="step-no">1</span><span>看右侧「推荐职业」，对应你的优势组合</span></div>
            <div class="intro-step"><span class="step-no">2</span><span>去「职位广场」按这些方向投递，或在「升学规划」设为目标</span></div>
            <div class="intro-step"><span class="step-no">3</span><span>测评结果会同步给就业指导老师，老师会据此给出建议</span></div>
          </div>
        </article>
        <article class="as-section">
          <header><h3>{{ $t("views.portal.assessment.radar") }}</h3><span class="as-tip">{{ $t("views.portal.assessment.radarTip") }}</span></header>
          <ChartCard :option="radarOption" height="280px" />
        </article>
        <article class="as-section">
          <header><h3>{{ $t("views.portal.assessment.profile") }}</h3><span class="as-tip">{{ $t("views.portal.assessment.codeTip", { c: result!.code }) }}</span></header>
          <div class="profile-list">
            <div v-for="p in profile" :key="p.key" class="profile-item">
              <span class="profile-name">{{ p.name }}</span>
              <el-progress :percentage="p.value" :stroke-width="8" :show-text="false" />
              <span class="profile-val">{{ p.value }}</span>
            </div>
          </div>
        </article>
      </section>

      <!-- 右侧：推荐适配 -->
      <aside class="as-side">
        <article class="as-section">
          <header><h3>{{ $t("views.portal.assessment.recJob") }}</h3></header>
          <div class="rec-list">
            <button v-for="j in recJobs" :key="j" type="button" class="rec-chip" @click="router.push('/jobs')">{{ j }}</button>
          </div>
        </article>
        <article class="as-section">
          <header><h3>{{ $t("views.portal.assessment.recMajor") }}</h3></header>
          <div class="rec-list">
            <button v-for="m in recMajors" :key="m" type="button" class="rec-chip" @click="router.push('/schools')">{{ m }}</button>
          </div>
        </article>
        <article class="as-section">
          <header><h3>{{ $t("views.portal.assessment.recDir") }}</h3></header>
          <div class="rec-list">
            <button v-for="d in recDirs" :key="d" type="button" class="rec-chip" @click="router.push('/plan')">{{ d }}</button>
          </div>
        </article>
        </aside>
      </div>
    </div>

    <!-- 量表说明：题目出处与计分规则（数据来自 /me/holland/scale，非前端写死） -->
    <el-dialog v-model="scaleVisible" :title="$t('views.portal.assessment.scaleInfo')" width="640px" class="scale-dialog">
      <div v-loading="scaleLoading" class="scale-body">
        <template v-if="scale">
          <h4>{{ scale.name }}</h4>
          <p class="scale-meta">{{ scale.version }} · {{ scale.basis }}</p>
          <p class="scale-rule">{{ scale.scoring_rule }}</p>
          <div v-for="dim in DIMS" :key="dim" class="scale-dim">
            <h5>{{ $t(`views.portal.assessment.${dim}`) }}</h5>
            <ol class="scale-items">
              <li v-for="item in scale.items.filter((it) => it.dimension === dim)" :key="item.item_key">
                {{ item.wording }}
              </li>
            </ol>
          </div>
        </template>
        <p v-else-if="!scaleLoading" class="scale-empty">{{ $t("views.portal.assessment.scaleEmpty") }}</p>
      </div>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
import { useRouter } from "vue-router";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import {
  generateMyHollandReport,
  getMyHolland,
  getMyHollandScale,
  submitMyHolland,
  type HollandAiReport,
  type HollandAnswers,
  type HollandResult,
  type HollandScale,
  type HollandScaleItem
} from "@/api/mine/portal.ts";

const { t, te } = useI18n();
const router = useRouter();

const DIMS = ["R", "I", "A", "S", "E", "C"] as const;
type Dim = (typeof DIMS)[number];

const loading = ref(true);
const submitting = ref(false);
const result = ref<HollandResult | null>(null);
const quizVisible = ref(false);
const answers = reactive<Record<string, number>>({});
const aiLoading = ref(false);

/** 量表（题目 + 计分规则）来自后端 /me/holland/scale，不在前端写死 */
const scale = ref<HollandScale | null>(null);
const scaleVisible = ref(false);
const scaleLoading = ref(false);

const questions = computed<HollandScaleItem[]>(() => scale.value?.items ?? []);

/** 题面优先取 i18n 译文（键 q.<item_key>），缺译回落量表中文基准 */
const questionText = (q: HollandScaleItem) => {
  const key = `views.portal.assessment.q.${q.item_key}`;
  return te(key) ? t(key) : q.wording;
};

const answered = computed(() => questions.value.filter((q) => answers[q.item_key] !== undefined).length);

const loadScale = async () => {
  scaleLoading.value = true;
  try {
    scale.value = await getMyHollandScale();
  } catch {
    scale.value = null;
  } finally {
    scaleLoading.value = false;
  }
};

const load = async () => {
  loading.value = true;
  try {
    const [maybe] = await Promise.all([getMyHolland(), loadScale()]);
    result.value = maybe;
  } catch {
    result.value = null;
  } finally {
    loading.value = false;
  }
};
onMounted(load);

const startQuiz = () => {
  questions.value.forEach((q) => delete answers[q.item_key]);
  quizVisible.value = true;
};

const submitQuiz = async () => {
  submitting.value = true;
  try {
    // 只提交原始作答；六维分数与兴趣代码由服务端按量表权威计算
    const submit: HollandAnswers = {};
    questions.value.forEach((q) => {
      const v = answers[q.item_key];
      if (v !== undefined) submit[q.item_key] = v;
    });
    result.value = await submitMyHolland({ answers: submit });
    quizVisible.value = false;
    ElMessage.success(t("views.portal.assessment.saved"));
  } catch {
    /* 拦截器已提示 */
  } finally {
    submitting.value = false;
  }
};

/** 六维画像（有结果时来自数据库，0~100） */
const profile = computed(() => {
  const scores = (result.value?.scores ?? {}) as Record<string, number>;
  return DIMS.map((key) => ({
    key,
    name: t(`views.portal.assessment.${key}`),
    value: Math.max(0, Math.min(100, Math.round(scores[key] ?? 0)))
  }));
});

/** 兴趣代码前两维对应的推荐（按维度给建议，不再是写死的一套） */
const topDims = computed(() => [...profile.value].sort((a, b) => b.value - a.value).slice(0, 2).map((p) => p.key));

/** 结果解读：把兴趣代码翻译成大白话 */
const DIM_DESC: Record<Dim, string> = {
  R: "喜欢动手操作，习惯用工具和技能解决具体问题",
  I: "喜欢观察分析、钻研原理，擅长独立思考",
  A: "喜欢创作与表达，追求新颖和美感",
  S: "喜欢与人打交道，乐于帮助和教导他人",
  E: "喜欢组织与说服，享受推动事情落地",
  C: "喜欢条理与规则，擅长把事情安排得井井有条"
};
const dimName = (d: string) => t(`views.portal.assessment.${d}`);
const introText = computed(() => {
  const dims = topDims.value;
  const a = dims[0];
  const b = dims[1];
  if (!a || !b) return "";
  const others = profile.value.filter((p) => !dims.includes(p.key)).sort((x, y) => y.value - x.value);
  const top = others[0];
  const gap = top ? profile.value[0]!.value - top.value : 0;
  const lead = gap >= 12
    ? `你的兴趣画像偏「${dimName(a)} + ${dimName(b)}」`
    : `你的六维兴趣比较均衡，相对更突出的是「${dimName(a)}」与「${dimName(b)}」`;
  return `${lead}——${DIM_DESC[a]}，同时也${DIM_DESC[b]}。这类组合在下面的推荐方向里上手更快，也更容易做出成绩。`;
});
const recJobs = computed(() => topDims.value.flatMap((d) => [t(`views.portal.assessment.job.${d}1`), t(`views.portal.assessment.job.${d}2`)]));
const recMajors = computed(() => topDims.value.map((d) => t(`views.portal.assessment.major.${d}`)));
const recDirs = computed(() => topDims.value.map((d) => t(`views.portal.assessment.dir.${d}`)));

/** AI 深度解读（随测评记录一起返回） */
const report = computed<HollandAiReport | null>(() => result.value?.ai_report ?? null);

const genReport = async () => {
  if (aiLoading.value) return;
  aiLoading.value = true;
  try {
    const updated = await generateMyHollandReport();
    result.value = updated;
    ElMessage.success("深度解读已生成");
  } catch {
    /* 拦截器已提示（未配置模型时给出服务不可用） */
  } finally {
    aiLoading.value = false;
  }
};

const radarOption = computed<echarts.EChartsOption>(() => ({
  tooltip: {},
  radar: {
    indicator: DIMS.map((d) => ({ name: t(`views.portal.assessment.${d}`), max: 100 })),
    radius: 90
  },
  series: [{ type: "radar", areaStyle: { opacity: 0.2 }, data: [{ value: profile.value.map((p) => p.value) }] }]
}));
</script>

<style lang="scss" scoped>
.as-layout { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 12px; flex: 1; min-height: 0; }
.as-main, .as-side { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
.as-section {
  flex: 1 1 auto;
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  margin-bottom: 12px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  header { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 12px; h3 { margin: 0; font-size: 15px; font-weight: 600; letter-spacing: -0.01em; } .as-tip { font-size: 12px; color: var(--el-text-color-secondary); } }
}
.as-main > .as-section:last-child, .as-side > .as-section:last-child { margin-bottom: 0; }

// ---------------- 小测验 ----------------
.quiz-wrap { flex: 1; min-height: 0; }
.quiz-card { margin-bottom: 0; }
.quiz-lead { margin: 0 0 14px; font-size: 12.5px; line-height: 1.7; color: var(--el-text-color-secondary); }
.quiz-list { display: flex; flex-direction: column; gap: 14px; }
.quiz-item {
  display: flex; align-items: center; justify-content: space-between; gap: 14px;
  padding: 10px 14px; border-radius: 12px; background: var(--el-fill-color-light);
  .quiz-q { flex: 1; font-size: 13px; line-height: 1.6; color: var(--el-text-color-primary); }
}
.quiz-scale { flex-shrink: 0; }
.scale-link {
  padding: 0; border: none; background: none; cursor: pointer;
  font: inherit; font-size: 12px; color: var(--el-color-primary);
  &:hover { text-decoration: underline; }
}
.quiz-foot { display: flex; align-items: center; justify-content: space-between; margin-top: 16px; .quiz-progress { font-size: 12px; color: var(--el-text-color-secondary); } }

/* 量表说明 */
.scale-body {
  min-height: 120px;
  h4 { margin: 0 0 6px; font-size: 15px; font-weight: 600; }
  .scale-meta { margin: 0 0 8px; font-size: 12px; color: var(--el-text-color-secondary); }
  .scale-rule {
    margin: 0 0 14px; padding: 8px 12px; border-radius: 10px; font-size: 12px; line-height: 1.7;
    background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
    color: var(--el-text-color-primary);
  }
  .scale-dim {
    margin-bottom: 12px;
    h5 { margin: 0 0 6px; font-size: 12.5px; font-weight: 600; color: var(--el-color-primary); }
  }
  .scale-items {
    margin: 0; padding-left: 18px;
    li { font-size: 12.5px; line-height: 1.8; color: var(--el-text-color-primary); }
  }
  .scale-empty { margin: 24px 0; text-align: center; font-size: 12.5px; color: var(--el-text-color-secondary); }
}

.profile-list { display: flex; flex-direction: column; gap: 12px; }
.profile-item { display: flex; align-items: center; gap: 10px; .profile-name { width: 80px; font-size: 13px; color: var(--el-text-color-primary); } .el-progress { flex: 1; } .profile-val { width: 28px; text-align: right; font-size: 13px; font-weight: 600; color: var(--el-color-primary); } }

.rec-list { display: flex; flex-wrap: wrap; gap: 8px; }
.rec-chip { padding: 6px 14px; border: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent); border-radius: 999px; background: color-mix(in srgb, var(--el-fill-color-light) 55%, transparent); color: var(--el-text-color-primary); font: inherit; font-size: 13px; cursor: pointer; &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); } }

@media (max-width: 1100px) { .as-layout { grid-template-columns: 1fr; } }

/* 结果解读卡 */
.intro-card {
  border-left: 3px solid var(--el-color-primary);
  .intro-lead { margin: 0 0 14px; font-size: 13.5px; line-height: 1.8; color: var(--el-text-color-primary); }
}
.intro-steps { display: flex; flex-direction: column; gap: 8px; }
.intro-step {
  display: flex; align-items: center; gap: 10px; font-size: 12.5px; color: var(--el-text-color-secondary);
  .step-no {
    width: 20px; height: 20px; border-radius: 50%; display: grid; place-items: center; flex-shrink: 0;
    background: color-mix(in srgb, var(--el-color-primary) 12%, transparent);
    color: var(--el-color-primary); font-size: 11px; font-weight: 700;
  }
}

/* ---------------- AI 深度解读 ---------------- */
.as-result { display: flex; flex-direction: column; gap: 12px; flex: 1; min-height: 0; }
.ai-report {
  border-left: 3px solid var(--el-color-primary);
  flex: 0 0 auto;
}
.ar-profile { margin: 0 0 14px; font-size: 13.5px; line-height: 1.85; color: var(--el-text-color-primary); }
.ar-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 18px; }
.ar-col {
  min-width: 0;
  h4 { margin: 0 0 8px; font-size: 12px; font-weight: 600; letter-spacing: 0.02em; color: var(--el-text-color-secondary); text-transform: none; }
  h4 + h4, .ar-major + h4, .ar-role + h4 { margin-top: 14px; }
}
.ar-strength {
  margin-bottom: 10px;
  strong { display: block; font-size: 12.5px; color: var(--el-text-color-primary); }
  span { display: block; margin-top: 2px; font-size: 11.5px; line-height: 1.65; color: var(--el-text-color-secondary); }
}
.ar-role {
  margin-bottom: 12px;
  p { margin: 4px 0 0; font-size: 11.5px; line-height: 1.6; color: var(--el-text-color-secondary); }
}
.ar-role-head {
  display: flex; align-items: baseline; justify-content: space-between; gap: 8px;
  font-size: 12.5px; font-weight: 600; color: var(--el-text-color-primary);
  b { color: var(--el-color-primary); font-variant-numeric: tabular-nums; i { font-size: 10px; font-style: normal; margin-left: 1px; } }
}
.ar-bar {
  height: 6px; margin: 5px 0 0; border-radius: 999px; overflow: hidden;
  background: var(--el-fill-color);
  i { display: block; height: 100%; border-radius: 999px; background: linear-gradient(90deg, var(--el-color-primary), color-mix(in srgb, var(--el-color-primary) 55%, #fff)); }
}
.ar-major {
  margin-bottom: 10px;
  strong { display: block; font-size: 12.5px; color: var(--el-text-color-primary); }
  span { display: block; margin-top: 2px; font-size: 11.5px; line-height: 1.65; color: var(--el-text-color-secondary); }
}
.ar-list {
  margin: 4px 0 0; padding-left: 17px;
  li { font-size: 12px; line-height: 1.75; color: var(--el-text-color-secondary); }
}
.ar-risk {
  margin: 0 0 6px; padding: 7px 10px; border-radius: 10px; font-size: 11.5px; line-height: 1.65;
  color: var(--el-color-warning);
  background: color-mix(in srgb, var(--el-color-warning) 10%, transparent);
}
.ar-dev { margin-top: 16px; padding-top: 12px; border-top: 1px dashed var(--el-border-color); }
.ar-regen {
  margin-top: 10px; padding: 0; border: none; background: none; cursor: pointer;
  font: inherit; font-size: 12px; color: var(--el-color-primary);
  &:hover { text-decoration: underline; }
}
.ar-empty {
  padding: 10px 0 4px; text-align: center;
  p { max-width: 660px; margin: 0 auto 14px; font-size: 12.5px; line-height: 1.85; color: var(--el-text-color-secondary); }
}
.ar-loading {
  display: flex; align-items: center; gap: 10px; padding: 16px 0;
  font-size: 12.5px; color: var(--el-text-color-secondary);
}
.ar-spinner {
  width: 16px; height: 16px; border-radius: 50%;
  border: 2px solid var(--el-border-color); border-top-color: var(--el-color-primary);
  animation: ar-spin 0.8s linear infinite;
}
@keyframes ar-spin { to { transform: rotate(360deg); } }

@media (max-width: 1100px) { .ar-grid { grid-template-columns: 1fr; } }

</style>
