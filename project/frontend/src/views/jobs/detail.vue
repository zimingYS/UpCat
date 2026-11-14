<template>
  <div class="admin-shell is-flow" v-loading="loading">
    <AdminHero
      v-if="job"
      :title="job.title"
      :subtitle="[job.company, job.location, job.employment_type].filter(Boolean).join(' · ')"
    >
      <template #actions>
        <el-button :icon="ArrowLeft" @click="goBack">{{ $t("views.portal.jobs.detail.back") }}</el-button>
        <el-button :type="isFav ? 'warning' : 'default'" plain @click="toggleFav">
          <el-icon><StarFilled v-if="isFav" /><Star v-else /></el-icon>
          {{ isFav ? $t("views.portal.jobs.detail.favorited") : $t("views.portal.jobs.detail.favorite") }}
        </el-button>
        <el-button type="primary" :icon="Promotion" @click="openApplyDialog">立即投递</el-button>
      </template>
    </AdminHero>

    <el-empty v-if="!loading && !job" :description="$t('views.portal.jobBoard.notFound')" />

    <div v-else-if="job" class="detail-layout">
      <main class="detail-main">
        <!-- 职位标题区 -->
        <section class="detail-card job-header">
          <div class="header-top">
            <img :src="companyLogo(job.company)" class="header-logo" alt="" />
            <div class="header-info">
              <div class="header-tags">
                <span v-if="job.employment_type" class="tag-chip">{{ job.employment_type }}</span>
                <span class="match-chip" :style="{ color: matchColor(match.level) }">
                  {{ matchLabelText }} {{ match.score }}{{ $t("views.portal.jobs.detail.scoreUnit") }}
                </span>
                <span
                  v-for="tag in job.tags"
                  :key="tag.id"
                  class="cat-chip"
                  :style="{ color: tag.color, borderColor: tag.color }"
                >{{ tag.name }}</span>
              </div>
            </div>
            <span class="header-salary">{{ job.salary_text }}</span>
          </div>
          <div class="header-meta">
            <span v-if="job.location">📍 {{ job.location }}</span>
            <span v-if="job.degree_required">🎓 {{ job.degree_required }}</span>
            <span>🏢 {{ job.company }}</span>
            <span>📅 {{ $t("views.portal.jobBoard.publishedAt") }} {{ formatDate(job.published_at || job.created_at) }}</span>
            <span v-if="job.deadline">⏰ {{ $t("views.portal.jobBoard.deadline") }} {{ job.deadline }}</span>
          </div>
        </section>

        <!-- 职位描述（结构化多板块） -->
        <section class="detail-card">
          <h2 class="section-title">{{ $t("views.portal.jobs.detail.desc") }}</h2>

          <!-- 团队与岗位 -->
          <div class="desc-block">
            <h3 class="desc-h">团队与岗位</h3>
            <p class="section-text">{{ descSections.team }}</p>
          </div>

          <!-- 工作内容 -->
          <div class="desc-block">
            <h3 class="desc-h">工作内容</h3>
            <ol class="desc-ol">
              <li v-for="(line, i) in descSections.duties" :key="i">{{ line }}</li>
            </ol>
          </div>

          <!-- 任职条件 -->
          <div class="desc-block">
            <h3 class="desc-h">任职条件</h3>
            <p class="section-text">{{ descSections.requirements }}</p>
            <p class="section-text muted" v-if="descSections.intern">实习{{ descSections.intern }}</p>
          </div>

          <!-- 技能要求 -->
          <div class="desc-block">
            <h3 class="desc-h">技能标签</h3>
            <div class="skill-list">
              <span v-for="s in job.skills" :key="s" class="skill-chip">{{ s }}</span>
              <span v-if="!job.skills.length" class="muted">{{ $t("views.portal.jobBoard.noSkills") }}</span>
            </div>
          </div>

          <!-- 招聘流程与准备 -->
          <div class="desc-block">
            <h3 class="desc-h">招聘流程与准备</h3>
            <ol class="desc-ol">
              <li v-for="(line, i) in descSections.process" :key="i">{{ line }}</li>
            </ol>
          </div>

          <!-- 协作与成长 -->
          <div class="desc-block">
            <h3 class="desc-h">协作与成长</h3>
            <p class="section-text">{{ descSections.growth }}</p>
          </div>
        </section>
      </main>

      <aside class="detail-aside">
        <!-- AI 匹配度卡片 -->
        <section class="detail-card match-card">
          <h3 class="aside-title">{{ $t("views.portal.jobs.detail.matchTitle") }}</h3>
          <div class="match-score">
            <span class="score-num" :style="{ color: matchColor(match.level) }">{{ match.score }}</span>
            <span class="score-unit">{{ $t("views.portal.jobs.detail.scoreUnit") }}</span>
          </div>
          <div class="match-bar">
            <div class="match-fill" :style="{ width: `${match.score}%`, background: matchColor(match.level) }"></div>
          </div>
          <p class="match-desc">{{ matchDescText }}</p>
          <div v-if="match.reasons.length" class="match-reasons">
            <p v-for="(r, i) in match.reasons" :key="i">· {{ r }}</p>
          </div>
          <div v-if="match.hitSkills.length" class="match-skills">
            <h4>{{ $t("views.portal.jobs.detail.mySkills") }}</h4>
            <div class="skill-list">
              <span v-for="s in match.hitSkills" :key="s" class="skill-chip hit">{{ s }}</span>
            </div>
          </div>
        </section>

        <!-- 公司卡片 -->
        <section class="detail-card company-card">
          <img :src="companyLogo(job.company)" class="company-logo" alt="" />
          <div class="company-info">
            <h3>{{ job.company }}</h3>
            <p class="company-stat">{{ companyJobCount }} {{ $t("views.portal.jobs.statOpen") }}</p>
          </div>
        </section>

        <!-- 该公司其他在招职位 -->
        <section v-if="otherJobs.length" class="detail-card">
          <h3 class="aside-title">{{ $t("views.portal.jobs.detail.otherJobs") }}</h3>
          <article
            v-for="oj in otherJobs"
            :key="oj.id"
            class="other-job"
            @click="goOther(oj.id)"
          >
            <div class="other-main">
              <span class="other-title">{{ oj.title }}</span>
              <span class="other-meta">
                <span v-if="oj.location">📍 {{ oj.location }}</span>
                <span v-if="oj.employment_type">· {{ oj.employment_type }}</span>
              </span>
            </div>
            <span class="other-salary">{{ oj.salary_text }}</span>
          </article>
        </section>

        <!-- 职位信息摘要 -->
        <section class="detail-card">
          <h3 class="aside-title">{{ $t("views.portal.jobBoard.summary") }}</h3>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.salary") }}</span>
            <span class="info-val salary">{{ job.salary_text }}</span>
          </div>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.degree") }}</span>
            <span class="info-val">{{ job.degree_required || $t("views.portal.jobBoard.any") }}</span>
          </div>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.type") }}</span>
            <span class="info-val">{{ job.employment_type || "—" }}</span>
          </div>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.location") }}</span>
            <span class="info-val">{{ job.location || "—" }}</span>
          </div>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.deadline") }}</span>
            <span class="info-val">{{ job.deadline || $t("views.portal.jobBoard.longTerm") }}</span>
          </div>
        </section>
      </aside>
    </div>

    <!-- 投递职位弹窗 -->
    <el-dialog v-model="applyDialog" width="560px" :show-close="true" class="apply-dialog" align-center>
      <template #header>
        <div class="apply-header">
          <h3>投递职位</h3>
          <p class="apply-job-info" v-if="job">
            {{ job.title }} · {{ job.company }} · {{ job.location || "—" }}
          </p>
        </div>
      </template>

      <div class="apply-body">
        <p class="apply-subtitle">选择投递简历</p>
        <div v-if="!myResumes.length" class="apply-empty">
          <span>暂无可用简历，请先到简历页创建。</span>
        </div>
        <div v-else class="resume-list">
          <label
            v-for="r in myResumes"
            :key="r.id"
            class="resume-item"
            :class="{ selected: selectedResumeId === r.id }"
          >
            <input type="radio" v-model="selectedResumeId" :value="r.id" />
            <div class="resume-content">
              <div class="resume-name-row">
                <span class="resume-name">{{ r.title }}</span>
                <span v-if="r.is_primary" class="resume-tag default">默认</span>
                <span class="resume-tag" :class="r.source">{{ r.source === "online" ? "在线" : "上传" }}</span>
                <span class="resume-tag" :class="resumeStatusClass(r.status)">{{ resumeStatusLabel(r.status) }}</span>
              </div>
              <p class="resume-summary">
                第 {{ r.version }} 版 · 更新于 {{ formatDate(r.updated_at) }}
              </p>
            </div>
          </label>
        </div>
      </div>

      <template #footer>
        <button class="apply-cancel" @click="applyDialog = false">取消</button>
        <button class="apply-confirm" :disabled="!selectedResumeId || applying" @click="submitApply">
          {{ applying ? "投递中…" : "确认投递" }}
        </button>
      </template>
    </el-dialog>

    <!-- 投递成功弹窗 -->
    <el-dialog v-model="successDialog" width="440px" :show-close="true" class="success-dialog" align-center>
      <div class="success-body">
        <span class="success-bar" aria-hidden="true" />
        <h3 class="success-title">投递成功</h3>
        <p class="success-desc">
          已向「{{ appliedJobLabel }}」提交简历，后续被查看、初筛与面试进展可在投递进度中跟踪。
        </p>
        <div class="success-actions">
          <button class="success-btn-secondary" @click="closeSuccess">继续浏览</button>
          <button class="success-btn-primary" @click="viewProgress">查看投递进度</button>
        </div>
      </div>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { ArrowLeft, Promotion, Star, StarFilled } from "@element-plus/icons-vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import { useI18n } from "vue-i18n";
import { ElNotification } from "element-plus";
import { jobApi, type Job } from "@/api/job.ts";
import { jobFlowApi } from "@/api/admin/jobFlow.ts";
import { myResumeApi, type MyResume } from "@/api/mine/resumes.ts";
import { buildSeqMap, getJobIdBySeq, companyLogo, calcMatch, matchColor, type MatchResult } from "./utils.ts";

const route = useRoute();
const router = useRouter();
const { t } = useI18n();

const FAV_KEY = "job_favorites";

const job = ref<Job | null>(null);
const loading = ref(false);
const isFav = ref(false);
const otherJobs = ref<Job[]>([]);

// ---------- 投递弹窗 ----------
const applyDialog = ref(false);
const selectedResumeId = ref("");
const applying = ref(false);
/** 学生的真实简历（/me/resumes），替代此前的 mock 数据 */
const myResumes = ref<MyResume[]>([]);

const resumeStatusLabel = (status: string): string =>
  ({ draft: "草稿", pending: "待审核", approved: "已通过", needs_revision: "需修改" })[status] ?? status;
const resumeStatusClass = (status: string): string => status.replace("_", "-");
const formatDate = (iso: string | null | undefined): string => {
  if (!iso) return "—";
  const d = new Date(iso);
  return Number.isNaN(d.getTime())
    ? iso
    : `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
};

const loadMyResumes = async (): Promise<void> => {
  try {
    myResumes.value = await myResumeApi.list();
  } catch {
    myResumes.value = [];
  }
};

const openApplyDialog = async () => {
  if (!myResumes.value.length) await loadMyResumes();
  selectedResumeId.value =
    myResumes.value.find((r) => r.is_primary)?.id ??
    myResumes.value.find((r) => r.status === "approved")?.id ??
    myResumes.value[0]?.id ??
    "";
  applyDialog.value = true;
};

// 投递成功弹窗
const successDialog = ref(false);
const appliedJobLabel = ref("");

const submitApply = async () => {
  if (!selectedResumeId.value || !job.value) return;
  applying.value = true;
  try {
    await jobFlowApi.apply({ job_id: job.value.id, resume_id: selectedResumeId.value });
    applying.value = false;
    applyDialog.value = false;
    appliedJobLabel.value = `${job.value.company}·${job.value.title}`;
    successDialog.value = true;
    ElNotification({
      title: "投递成功",
      message: `已向「${appliedJobLabel.value}」投递简历，请留意后续进展通知`,
      type: "success",
      duration: 5000,
      position: "bottom-right",
    });
  } catch {
    applying.value = false;
  }
};

const closeSuccess = () => { successDialog.value = false; };
const viewProgress = () => {
  successDialog.value = false;
  // 跳学生端「投递进度」页（/portal 路由不存在，会被兜底重定向回首页）
  void router.push("/applications");
};

const match = computed<MatchResult>(() =>
  job.value
    ? calcMatch(job.value)
    : { score: 0, level: "low", hitSkills: [], reasons: [] }
);

const matchLabelText = computed(() => {
  const lv = match.value.level;
  return lv === "high" ? t("views.portal.jobs.match.high")
    : lv === "mid" ? t("views.portal.jobs.match.mid") : t("views.portal.jobs.match.low");
});

const matchDescText = computed(() =>
  match.value.level === "high"
    ? t("views.portal.jobs.detail.matchHigh")
    : match.value.level === "mid"
      ? t("views.portal.jobs.match.mid")
      : t("views.portal.jobs.match.low")
);

// ---------- 结构化职位描述（参考招聘启事格式，根据职位信息生成） ----------
const descSections = computed(() => {
  const j = job.value;
  if (!j) return { team: "", duties: [] as string[], requirements: "", intern: "", process: [] as string[], growth: "" };
  const isIntern = j.employment_type === "实习";
  const skillText = j.skills.length ? j.skills.join("、") : "相关技术栈";
  const city = j.location || "工作所在地";
  const company = j.company;
  const title = j.title;
  const degree = j.degree_required || "不限";

  const team = `${company}${title}岗位，服务于${company}核心业务方向，工作地点为${city}。团队重视可验证的工作成果、清楚的沟通和持续学习。${j.description ? " " + j.description : ""}`;

  const duties = [
    `结合${skillText}等技术栈，承担${title}相关核心任务，保障功能正确与交付质量。`,
    `与产品、设计、研发同学对齐任务边界，拆解交付计划，并在过程中及时反馈风险。`,
    `为关键决策保留说明、测试或数据证据，交付后完成一次复盘，将可复用做法整理为文档。`,
    `参加导师评审，结合反馈迭代方案，避免只完成表面功能而忽略真实使用场景。`,
  ];

  const requirements = `${skillText}；说明如何减少误报而非单纯增加重试。我们更关注对基础概念和实际任务的理解，不要求以项目数量代替深度。学历要求：${degree}。`;

  const intern = isIntern ? "每周建议到岗三天及以上，持续三个月左右；具体出勤应结合课程安排，与导师沟通后书面确认。" : "";

  const process = [
    "投递已检查并审核的简历，突出与岗位匹配的一段经历。",
    "通过初筛后，按照通知参加专业面试或试讲，准备作品、代码或工作底稿。",
    "安排综合沟通与结果反馈，收到书面录用通知后核对主体、职责、地点和回复期限。",
  ];

  const growth = `入组后由导师协助熟悉业务和工具，先完成一个能够独立验证的小任务，再逐步承担模块。每周进行任务反馈，每月复盘技能进展。工作中保护用户、学生和企业信息，不使用未授权材料。`;

  return { team, duties, requirements, intern, process, growth };
});

const companyJobCount = computed(() => otherJobs.value.length + 1);

const listPath = computed(() => {
  if (route.path.startsWith("/teacher")) return "/teacher/jobs";
  if (route.path.startsWith("/admin")) return "/admin/jobs";
  return "/jobs";
});

const goBack = () => {
  const from = (window.history.state as { back?: string } | null)?.back;
  if (typeof from === "string" && from && from !== route.fullPath && !from.startsWith("/jobs/")) router.back();
  else void router.push(listPath.value);
};

/** 路由参数可能是序号（01）或 UUID，解析为真实 UUID */
const resolveJobId = async (raw: string): Promise<string | null> => {
  const mapped = getJobIdBySeq(raw);
  if (mapped) return mapped;
  if (raw.length >= 32) return raw;
  try {
    const res = await jobApi.list({ page: 1, page_size: 100, sort: "newest" });
    buildSeqMap(res.items);
    return getJobIdBySeq(raw) ?? null;
  } catch {
    return null;
  }
};

const loadFav = () => {
  if (!job.value) return;
  try {
    const raw = localStorage.getItem(FAV_KEY);
    const set = new Set<string>(raw ? (JSON.parse(raw) as string[]) : []);
    isFav.value = set.has(job.value.id);
  } catch {
    isFav.value = false;
  }
};

const toggleFav = () => {
  if (!job.value) return;
  try {
    const raw = localStorage.getItem(FAV_KEY);
    const set = new Set<string>(raw ? (JSON.parse(raw) as string[]) : []);
    if (set.has(job.value.id)) set.delete(job.value.id);
    else set.add(job.value.id);
    localStorage.setItem(FAV_KEY, JSON.stringify([...set]));
    isFav.value = set.has(job.value.id);
  } catch {
    /* ignore */
  }
};

const fetchOtherJobs = async (company: string, excludeId: string) => {
  try {
    const res = await jobApi.list({ keyword: company, page: 1, page_size: 20 });
    otherJobs.value = res.items.filter(j => j.company === company && j.id !== excludeId).slice(0, 5);
  } catch {
    otherJobs.value = [];
  }
};

const loadDetail = async (rawId: string) => {
  if (!rawId) return;
  loading.value = true;
  job.value = null;
  try {
    const id = await resolveJobId(rawId);
    if (!id) return;
    job.value = await jobApi.detail(id);
    loadFav();
    if (job.value) {
      void fetchOtherJobs(job.value.company, job.value.id);
    }
  } catch (e) {
    console.error("职位详情加载失败", e);
  } finally {
    loading.value = false;
  }
};

const goOther = (id: string) => {
  void router.push(`/jobs/${id}`);
};

onMounted(() => {
  void loadDetail(String(route.params.id ?? ""));
});

watch(() => route.params.id, (newId, oldId) => {
  if (newId && String(newId) !== String(oldId)) void loadDetail(String(newId));
});
</script>

<style lang="scss" scoped>
.job-detail-page { display: flex; flex-direction: column; gap: 14px; }

.detail-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.toolbar-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.back-btn, .fav-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 14px;
  border: 1px solid var(--el-border-color-light);
  border-radius: 10px;
  background: var(--el-bg-color);
  color: var(--el-text-color-regular);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
  transition: border-color 0.15s, color 0.15s, background 0.15s;

  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
}

.fav-btn.active {
  color: var(--el-color-primary);
  border-color: var(--el-color-primary);
  background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
}

.apply-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 18px;
  border: 0;
  border-radius: 10px;
  background: var(--el-color-primary);
  color: #fff;
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: opacity 0.15s, transform 0.15s;

  &:hover { opacity: 0.9; transform: translateY(-1px); }
  &:active { transform: translateY(0); }
}

.detail-layout {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 320px;
  gap: 14px;
}

.detail-main, .detail-aside {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.detail-card {
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}

/* ---------- 职位标题区 ---------- */
.job-header {
  background: linear-gradient(135deg, color-mix(in srgb, var(--el-color-primary) 7%, color-mix(in srgb, var(--el-bg-color) 76%, transparent)) 0%, color-mix(in srgb, var(--el-bg-color) 76%, transparent) 70%);
}

.header-top {
  display: flex;
  align-items: flex-start;
  gap: 14px;
}

.header-logo {
  width: 56px;
  height: 56px;
  border-radius: 14px;
  object-fit: cover;
  flex-shrink: 0;
}

.header-info {
  flex: 1;
  min-width: 0;

  h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 700;
    color: var(--el-text-color-primary);
  }
}

.header-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}

.tag-chip {
  padding: 1px 10px;
  border-radius: 10px;
  font-size: 12px;
  line-height: 20px;
  background: var(--el-fill-color);
  color: var(--el-text-color-regular);
}

.match-chip {
  padding: 1px 10px;
  border-radius: 10px;
  font-size: 12px;
  font-weight: 600;
  line-height: 20px;
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
}

.cat-chip {
  padding: 0 8px;
  border: 1px solid;
  border-radius: 10px;
  font-size: 12px;
  line-height: 20px;
}

.header-salary {
  flex-shrink: 0;
  font-size: 20px;
  font-weight: 700;
  color: var(--el-color-danger);
}

.header-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  margin-top: 14px;
  font-size: 13px;
  color: var(--el-text-color-secondary);
}

/* ---------- 通用段落 ---------- */
.section-title {
  margin: 0 0 10px;
  font-size: 16px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.section-text {
  margin: 0;
  font-size: 13px;
  line-height: 1.8;
  color: var(--el-text-color-regular);
}

.pre { white-space: pre-wrap; }

/* ---------- 结构化描述区块 ---------- */
.desc-block {
  margin-top: 14px;
  padding-top: 14px;
  border-top: 1px solid var(--el-border-color-lighter);

  &:first-of-type {
    margin-top: 0;
    padding-top: 0;
    border-top: 0;
  }
}

.desc-h {
  margin: 0 0 8px;
  font-size: 14px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.desc-ol {
  margin: 0;
  padding-left: 22px;
  font-size: 13px;
  line-height: 1.8;
  color: var(--el-text-color-regular);

  li { margin-bottom: 4px; }
}

.section-text.muted { color: var(--el-text-color-secondary); }

.skill-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.skill-chip {
  padding: 2px 8px;
  border-radius: 6px;
  font-size: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
  color: var(--el-text-color-regular);

  &.hit {
    background: color-mix(in srgb, var(--el-color-success) 12%, transparent);
    color: var(--el-color-success);
    font-weight: 600;
  }
}

.muted { font-size: 12px; color: var(--el-text-color-secondary); }

/* ---------- 右侧匹配度卡片 ---------- */
.aside-title {
  margin: 0 0 10px;
  font-size: 14px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.match-card { text-align: center; }

.match-score {
  display: flex;
  align-items: baseline;
  justify-content: center;
  gap: 2px;
  margin: 4px 0 10px;

  .score-num { font-size: 40px; font-weight: 700; line-height: 1; }
  .score-unit { font-size: 14px; color: var(--el-text-color-secondary); }
}

.match-bar {
  width: 100%;
  height: 8px;
  border-radius: 4px;
  background: var(--el-fill-color-light);
  overflow: hidden;
}

.match-fill {
  height: 100%;
  border-radius: 4px;
  transition: width 0.4s ease;
}

.match-desc {
  margin: 12px 0 0;
  font-size: 13px;
  color: var(--el-text-color-regular);
}

.match-reasons {
  margin-top: 10px;
  text-align: left;

  p {
    margin: 4px 0;
    font-size: 12px;
    line-height: 1.6;
    color: var(--el-text-color-secondary);
  }
}

.match-skills {
  margin-top: 14px;
  text-align: left;

  h4 {
    margin: 0 0 8px;
    font-size: 13px;
    font-weight: 600;
    color: var(--el-text-color-primary);
  }
}

/* ---------- 公司卡片 ---------- */
.company-card {
  display: flex;
  align-items: center;
  gap: 12px;
}

.company-logo {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  object-fit: cover;
  flex-shrink: 0;
}

.company-info {
  h3 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    color: var(--el-text-color-primary);
  }
  .company-stat {
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--el-text-color-secondary);
  }
}

/* ---------- 其他职位 ---------- */
.other-job {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 10px 0;
  border-bottom: 1px solid var(--el-border-color-lighter);
  cursor: pointer;
  transition: color 0.15s;

  &:last-child { border-bottom: 0; }
  &:hover .other-title { color: var(--el-color-primary); }

  .other-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .other-title {
    font-size: 13px;
    font-weight: 500;
    color: var(--el-text-color-regular);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .other-meta {
    font-size: 11.5px;
    color: var(--el-text-color-secondary);
    display: flex;
    gap: 4px;
  }
  .other-salary {
    flex-shrink: 0;
    font-size: 13px;
    font-weight: 600;
    color: var(--el-color-danger);
  }
}

/* ---------- 信息摘要 ---------- */
.info-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 0;
  font-size: 13px;
  color: var(--el-text-color-secondary);

  .info-val { color: var(--el-text-color-primary); font-weight: 500; }
  .salary { color: var(--el-color-danger); font-weight: 700; }
}

@media (max-width: 900px) {
  .detail-layout { grid-template-columns: 1fr; }
}

/* ---------- 投递弹窗 ---------- */
.apply-header {
  h3 { margin: 0; font-size: 17px; font-weight: 600; color: var(--el-text-color-primary); }
  .apply-job-info {
    margin: 4px 0 0;
    font-size: 13px;
    color: var(--el-text-color-secondary);
  }
}

.apply-body { padding: 0 4px; }

.apply-subtitle {
  margin: 0 0 12px;
  font-size: 14px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.apply-empty {
  text-align: center;
  padding: 32px 0;
  color: var(--el-text-color-secondary);
  font-size: 13px;
}

.resume-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 360px;
  overflow-y: auto;
}

.resume-item {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 12px 14px;
  border: 1px solid var(--el-border-color-light);
  border-radius: 12px;
  cursor: pointer;
  transition: border-color 0.15s, background 0.15s;

  &:hover { border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent); }
  &.selected {
    border-color: var(--el-color-primary);
    background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  }

  input[type="radio"] {
    margin-top: 3px;
    accent-color: var(--el-color-primary);
  }
}

.resume-content { flex: 1; min-width: 0; }

.resume-name-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 5px;
}

.resume-name {
  font-size: 13.5px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.resume-tag {
  display: inline-block;
  padding: 0 7px;
  border-radius: 5px;
  font-size: 11px;
  line-height: 18px;
  font-weight: 500;

  &.default { color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); }
  &.online { color: var(--el-color-success); background: color-mix(in srgb, var(--el-color-success) 10%, transparent); }
  &.upload { color: var(--el-color-warning); background: color-mix(in srgb, var(--el-color-warning) 10%, transparent); }
  &.approved { color: var(--el-color-success); background: color-mix(in srgb, var(--el-color-success) 10%, transparent); }
  &.pending { color: var(--el-text-color-secondary); background: var(--el-fill-color-light); }
  &.needs-revision { color: var(--el-color-danger); background: color-mix(in srgb, var(--el-color-danger) 10%, transparent); }
}

.resume-summary {
  margin: 4px 0 0;
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

.apply-cancel, .apply-confirm {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 8px 20px;
  border-radius: 10px;
  font: inherit;
  font-size: 13px;
  cursor: pointer;
  transition: opacity 0.15s, transform 0.15s;
}

.apply-cancel {
  border: 1px solid var(--el-border-color);
  background: var(--el-bg-color);
  color: var(--el-text-color-regular);
  &:hover { border-color: var(--el-text-color-secondary); }
}

.apply-confirm {
  border: 0;
  background: var(--el-color-primary);
  color: #fff;
  font-weight: 600;
  &:hover:not(:disabled) { opacity: 0.9; transform: translateY(-1px); }
  &:disabled { opacity: 0.5; cursor: default; }
}

/* ---------- 投递成功弹窗 ---------- */
.success-body {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding: 8px 16px 4px;
}

.success-bar {
  width: 36px;
  height: 3px;
  border-radius: 2px;
  background: var(--el-color-primary);
  margin-bottom: 16px;
}

.success-title {
  margin: 0 0 10px;
  font-size: 19px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.success-desc {
  margin: 0 0 24px;
  font-size: 13.5px;
  line-height: 1.7;
  color: var(--el-text-color-secondary);
}

.success-actions {
  display: flex;
  gap: 12px;
}

.success-btn-secondary, .success-btn-primary {
  display: inline-flex;
  align-items: center;
  padding: 9px 22px;
  border-radius: 10px;
  font: inherit;
  font-size: 13px;
  cursor: pointer;
  transition: opacity 0.15s, transform 0.15s;
}

.success-btn-secondary {
  border: 1px solid var(--el-border-color);
  background: var(--el-bg-color);
  color: var(--el-text-color-regular);
  &:hover { border-color: var(--el-text-color-secondary); transform: translateY(-1px); }
}

.success-btn-primary {
  border: 0;
  background: var(--el-color-primary);
  color: #fff;
  font-weight: 600;
  &:hover { opacity: 0.9; transform: translateY(-1px); }
}
</style>
