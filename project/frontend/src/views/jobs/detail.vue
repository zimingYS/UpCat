<template>
  <div class="job-detail-page" v-loading="loading">
    <!-- 顶部工具栏 -->
    <div class="detail-toolbar">
      <button class="back-btn" @click="goBack">
        <el-icon><ArrowLeft /></el-icon>
        <span>{{ $t("views.portal.jobs.detail.back") }}</span>
      </button>
      <button
        v-if="job"
        class="fav-btn"
        :class="{ active: isFav }"
        @click="toggleFav"
      >
        <el-icon><StarFilled v-if="isFav" /><Star v-else /></el-icon>
        <span>{{ isFav ? $t("views.portal.jobs.detail.favorited") : $t("views.portal.jobs.detail.favorite") }}</span>
      </button>
    </div>

    <el-empty v-if="!loading && !job" :description="$t('views.portal.jobBoard.notFound')" />

    <div v-else-if="job" class="detail-layout">
      <main class="detail-main">
        <!-- 职位标题区 -->
        <section class="detail-card job-header">
          <div class="header-top">
            <img :src="companyLogo(job.company)" class="header-logo" alt="" />
            <div class="header-info">
              <h1>{{ job.title }}</h1>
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

        <!-- 职位描述 -->
        <section class="detail-card">
          <h2 class="section-title">{{ $t("views.portal.jobs.detail.desc") }}</h2>
          <p class="section-text pre">{{ job.description || $t("views.portal.jobBoard.noDesc") }}</p>
        </section>

        <!-- 技能要求 -->
        <section class="detail-card">
          <h2 class="section-title">{{ $t("views.portal.jobBoard.skills") }}</h2>
          <div class="skill-list">
            <span v-for="s in job.skills" :key="s" class="skill-chip">{{ s }}</span>
            <span v-if="!job.skills.length" class="muted">{{ $t("views.portal.jobBoard.noSkills") }}</span>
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
            <span class="other-title">{{ oj.title }}</span>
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
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { ArrowLeft, Star, StarFilled } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";
import { jobApi, type Job } from "@/api/job.ts";
import { buildSeqMap, getJobIdBySeq, getSeqByJobId, companyLogo, calcMatch, matchColor, type MatchResult } from "./utils.ts";

const route = useRoute();
const router = useRouter();
const { t } = useI18n();

const FAV_KEY = "job_favorites";

const job = ref<Job | null>(null);
const loading = ref(false);
const isFav = ref(false);
const otherJobs = ref<Job[]>([]);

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

const companyJobCount = computed(() => otherJobs.value.length + 1);

const formatDate = (iso: string | null) => (iso ? iso.slice(0, 10) : "—");

const listPath = computed(() => {
  if (route.path.startsWith("/teacher")) return "/teacher/jobs";
  if (route.path.startsWith("/admin")) return "/admin/jobs";
  return "/jobs";
});

const goBack = () => {
  const from = (window.history.state as { back?: string } | null)?.back;
  if (typeof from === "string" && from && from !== route.fullPath) router.back();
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
  const seq = getSeqByJobId(id);
  void router.push(`/jobs/${seq}`);
};

onMounted(() => {
  void loadDetail(String(route.params.id ?? ""));
});

watch(() => route.params.id, (newId) => {
  if (newId && String(newId) !== route.params.id) void loadDetail(String(newId));
});
</script>

<style lang="scss" scoped>
.job-detail-page { display: flex; flex-direction: column; gap: 14px; }

.detail-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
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
  padding: 18px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 16px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.03);
}

/* ---------- 职位标题区 ---------- */
.job-header {
  background: linear-gradient(135deg, color-mix(in srgb, var(--el-color-primary) 6%, var(--el-bg-color)) 0%, var(--el-bg-color) 70%);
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
  padding: 8px 0;
  border-bottom: 1px solid var(--el-border-color-lighter);
  cursor: pointer;
  transition: color 0.15s;

  &:last-child { border-bottom: 0; }
  &:hover .other-title { color: var(--el-color-primary); }

  .other-title {
    font-size: 13px;
    color: var(--el-text-color-regular);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
</style>
