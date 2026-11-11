<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('views.portal.jobs.certified')" :subtitle="$t('views.portal.jobs.certifiedSub')">
      <template #stats>
        <AdminStat :value="total" :label="$t('views.portal.jobs.statOpen')" />
        <AdminStat :value="cityCount" :label="$t('views.portal.jobs.statCities')" />
        <AdminStat :value="favCount" :label="$t('views.portal.jobs.statFav')" tone="warn" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="opt in sortOptions"
              :key="opt.value"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': sortKey === opt.value }"
              @click="setSort(opt.value)"
            >
              {{ $t(opt.label) }}
            </button>
          </div>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-input
            v-model="keyword"
            class="admin-field"
            style="width: 240px"
            :placeholder="$t('views.portal.jobs.search')"
            :prefix-icon="Search"
            clearable
            @input="onKeywordInput"
          />
          <span class="toolbar-count">{{ $t("views.portal.jobs.facets.totalTitle", { n: total }) }}</span>
        </div>
      </template>
    </AdminHero>

    <!-- 为你推荐：横向卡片 -->
    <section class="recommend-section">
      <div class="section-head">
        <h2>{{ $t("views.portal.jobs.recommend") }}</h2>
        <span class="recommend-tip">{{ $t("views.portal.jobs.recommendTip") }}</span>
      </div>
      <div class="recommend-scroll">
        <article
          v-for="job in recommendJobs"
          :key="job.id"
          class="recommend-card"
          @click="goDetail(job.id)"
        >
          <img :src="companyLogo(job.company)" class="recommend-logo" alt="" />
          <div class="recommend-info">
            <h3>{{ job.title }}</h3>
            <p class="recommend-company">{{ job.company }}</p>
            <p class="recommend-meta">
              <template v-if="job.location">{{ job.location }}</template>
              <template v-if="job.employment_type"> · {{ job.employment_type }}</template>
            </p>
          </div>
          <div class="recommend-bottom">
            <span class="recommend-salary">{{ job.salary_text }}</span>
            <span class="recommend-match" :style="{ color: matchColor(calcMatch(job).level) }">
              {{ calcMatch(job).score }}{{ $t("views.portal.jobs.detail.scoreUnit") }}
            </span>
          </div>
        </article>
        <div v-if="!recommendJobs.length && !loading" class="recommend-empty">
          {{ $t("views.portal.jobBoard.empty") }}
        </div>
      </div>
    </section>

    <!-- 主体：左侧筛选 + 右侧列表 -->
    <div class="jobs-body">
      <aside class="jobs-filter">
        <section v-for="group in filterGroups" :key="group.key" class="filter-group">
          <h4>{{ group.title }}</h4>
          <button
            type="button"
            class="filter-row"
            :class="{ active: group.value === '' }"
            @click="group.clear()"
          >
            <span>{{ group.allLabel }}</span>
            <em>{{ facets.total }}</em>
          </button>
          <button
            v-for="item in group.items"
            :key="item.key"
            type="button"
            class="filter-row"
            :class="{ active: group.value === item.key }"
            @click="group.pick(item.key)"
          >
            <span>{{ item.name }}</span>
            <em>{{ item.count }}</em>
          </button>
          <p v-if="!group.items.length" class="filter-empty">{{ $t("views.portal.jobBoard.empty") }}</p>
        </section>
      </aside>

      <div class="jobs-main">
        <div class="job-rows" v-loading="loading">
          <article v-for="job in items" :key="job.id" class="job-row" @click="goDetail(job.id)">
            <div class="row-logo-wrap">
              <img :src="companyLogo(job.company)" class="row-logo" alt="" />
              <span class="row-seq">{{ getSeqByJobId(job.id) }}</span>
            </div>

            <div class="row-main">
              <div class="row-title">
                <h3>{{ job.title }}</h3>
                <span class="match-tag" :class="matchInfo(job).cls">{{ matchInfo(job).text }} {{ matchInfo(job).score }}</span>
                <span
                  v-if="job.tags[0]"
                  class="row-cat"
                  :style="{ color: job.tags[0].color, borderColor: job.tags[0].color }"
                >{{ job.tags[0].name }}</span>
              </div>
              <p class="row-meta">
                {{ job.company }}
                <template v-if="job.location"> · {{ job.location }}</template>
                <template v-if="job.degree_required"> · {{ job.degree_required }}</template>
                <template v-if="job.employment_type"> · {{ job.employment_type }}</template>
              </p>
              <div v-if="job.skills.length" class="row-skills">
                <span v-for="s in job.skills.slice(0, 4)" :key="s" class="skill-chip">{{ s }}</span>
                <span v-if="job.skills.length > 4" class="skill-more">+{{ job.skills.length - 4 }}</span>
              </div>
            </div>

            <div class="row-right">
              <strong class="salary">{{ job.salary_text }}</strong>
              <span class="row-date">{{ publishedText(job) }}</span>
              <span class="row-deadline">{{ deadlineText(job) }}</span>
            </div>
          </article>

          <div v-if="!loading && !items.length" class="empty-block">
            <el-empty :description="$t('views.portal.jobBoard.empty')" />
          </div>
        </div>

        <div class="jobs-pager" v-if="total > pageSize">
          <el-pagination
            background
            layout="prev, pager, next"
            :total="total"
            :page-size="pageSize"
            :current-page="page"
            @current-change="onPageChange"
          />
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { Search } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";
import { jobApi, type Job, type JobFacets } from "@/api/job.ts";
import { buildSeqMap, getSeqByJobId, companyLogo, calcMatch, matchColor } from "./utils.ts";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";

const router = useRouter();
const { t } = useI18n();

const FAV_KEY = "job_favorites";

const items = ref<Job[]>([]);
const allJobs = ref<Job[]>([]);
const total = ref(0);
const loading = ref(false);
const keyword = ref("");
const sortKey = ref<"newest" | "salary" | "hot">("newest");
const page = ref(1);
const pageSize = 8;

const activeTag = ref("");
const activeCity = ref("");
const activeBand = ref("");
const activeType = ref("");

const facets = ref<JobFacets>({ total: 0, categories: [], cities: [], salary_bands: [], employment_types: [] });
const favIds = ref<Set<string>>(new Set());
const recommendJobs = ref<Job[]>([]);

const loadFav = () => {
  try {
    const raw = localStorage.getItem(FAV_KEY);
    favIds.value = new Set<string>(raw ? (JSON.parse(raw) as string[]) : []);
  } catch {
    favIds.value = new Set();
  }
};

const favCount = computed(() => favIds.value.size);
const cityCount = computed(() => facets.value.cities.length);

const sortOptions = [
  { value: "newest" as const, label: "views.portal.jobs.sort.newest" },
  { value: "salary" as const, label: "views.portal.jobs.sort.salary" },
  { value: "hot" as const, label: "views.portal.jobs.sort.hot" }
];

const pick = (setter: (key: string) => void) => (key: string) => {
  setter(key);
  reload();
};
const pickTag = pick((key) => (activeTag.value = key));
const pickCity = pick((key) => (activeCity.value = key));
const pickBand = pick((key) => (activeBand.value = key));
const pickType = pick((key) => (activeType.value = key));

const filterGroups = computed(() => [
  {
    key: "category",
    title: t("views.portal.jobs.facets.category"),
    value: activeTag.value,
    items: facets.value.categories,
    allLabel: t("views.portal.jobs.facets.allCategory"),
    pick: pickTag,
    clear: () => pickTag("")
  },
  {
    key: "city",
    title: t("views.portal.jobs.facets.city"),
    value: activeCity.value,
    items: facets.value.cities,
    allLabel: t("views.portal.jobs.facets.allCity"),
    pick: pickCity,
    clear: () => pickCity("")
  },
  {
    key: "salary",
    title: t("views.portal.jobs.facets.salary"),
    value: activeBand.value,
    items: facets.value.salary_bands,
    allLabel: t("views.portal.jobs.facets.salaryAny"),
    pick: pickBand,
    clear: () => pickBand("")
  },
  {
    key: "type",
    title: t("views.portal.jobs.facets.type"),
    value: activeType.value,
    items: facets.value.employment_types,
    allLabel: t("views.portal.jobs.facets.typeAny"),
    pick: pickType,
    clear: () => pickType("")
  }
]);

const fetchFacets = async () => {
  try {
    facets.value = await jobApi.facets();
  } catch (e) {
    console.error("筛选分面加载失败", e);
  }
};

const fetchJobs = async () => {
  loading.value = true;
  try {
    const res = await jobApi.list({
      keyword: keyword.value.trim() || undefined,
      tag: activeTag.value || undefined,
      city: activeCity.value || undefined,
      salary_band: activeBand.value || undefined,
      employment_type: activeType.value || undefined,
      sort: sortKey.value,
      page: page.value,
      page_size: pageSize
    });
    items.value = res.items;
    total.value = res.total;
  } catch (e) {
    console.error("职位加载失败", e);
  } finally {
    loading.value = false;
  }
};

/** 拉全列表构建序号映射 + 推荐池 */
const fetchAllJobs = async () => {
  try {
    const res = await jobApi.list({ page: 1, page_size: 100, sort: "newest" });
    allJobs.value = res.items;
    buildSeqMap(res.items);
    buildRecommend();
  } catch (e) {
    console.error("全列表加载失败", e);
  }
};

/** 按匹配度排序取前 10，随机打乱取 6 */
const buildRecommend = () => {
  const sorted = [...allJobs.value]
    .sort((a, b) => calcMatch(b).score - calcMatch(a).score)
    .slice(0, 10);
  for (let i = sorted.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [sorted[i], sorted[j]] = [sorted[j]!, sorted[i]!];
  }
  recommendJobs.value = sorted.slice(0, 6);
};

const reload = () => {
  page.value = 1;
  void fetchJobs();
};

const setSort = (value: "newest" | "salary" | "hot") => {
  if (sortKey.value === value) return;
  sortKey.value = value;
  reload();
};

const onPageChange = (next: number) => {
  page.value = next;
  void fetchJobs();
};

let keywordTimer: ReturnType<typeof setTimeout> | undefined;
const onKeywordInput = () => {
  if (keywordTimer) clearTimeout(keywordTimer);
  keywordTimer = setTimeout(reload, 300);
};

const goDetail = (id: string) => {
  const seq = getSeqByJobId(id);
  void router.push(`/jobs/${seq}`);
};

const matchInfo = (job: Job) => {
  const m = calcMatch(job);
  const text = m.level === "high"
    ? t("views.portal.jobs.match.high")
    : m.level === "mid" ? t("views.portal.jobs.match.mid") : t("views.portal.jobs.match.low");
  return { score: m.score, text, cls: `match-${m.level}` };
};

const publishedText = (job: Job) => {
  const raw = job.published_at ?? job.created_at;
  return raw ? raw.slice(5, 10).replace("-", "/") : "";
};

const deadlineText = (job: Job) => {
  if (!job.deadline) return t("views.portal.jobBoard.longTerm");
  const days = Math.ceil((new Date(job.deadline).getTime() - Date.now()) / 86400000);
  return days > 0 ? t("views.portal.jobs.daysLeft", { n: days }) : t("views.portal.jobBoard.longTerm");
};

onMounted(async () => {
  loadFav();
  await Promise.all([fetchFacets(), fetchJobs(), fetchAllJobs()]);
});
</script>

<style lang="scss" scoped>
.toolbar-count { font-size: 12px; color: var(--el-text-color-secondary); white-space: nowrap; }

/* ---------- 顶部横幅 ---------- */
.jobs-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 24px;
  padding: 24px 28px;
  border-radius: 20px;
  background: linear-gradient(135deg, color-mix(in srgb, var(--el-color-primary) 10%, var(--el-bg-color)) 0%, var(--el-bg-color) 60%);
  border: 1px solid var(--el-border-color-light);
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.04);
}

.banner-left {
  h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 700;
    color: var(--el-text-color-primary);
    letter-spacing: 0.5px;
  }
  p {
    margin: 6px 0 0;
    font-size: 13px;
    color: var(--el-text-color-secondary);
  }
}

.banner-stats {
  display: flex;
  align-items: center;
  gap: 20px;
}

.stat-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;

  strong {
    font-size: 24px;
    font-weight: 700;
    color: var(--el-color-primary);
    line-height: 1.2;
  }
  span {
    font-size: 12px;
    color: var(--el-text-color-secondary);
  }
}

.stat-divider {
  width: 1px;
  height: 32px;
  background: var(--el-border-color-light);
}

/* ---------- 为你推荐 ---------- */
.recommend-section {
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}

.section-head {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin-bottom: 14px;

  h2 {
    margin: 0;
    font-size: 17px;
    font-weight: 700;
    color: var(--el-text-color-primary);
  }
}

.recommend-tip {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

.recommend-scroll {
  display: flex;
  gap: 14px;
  overflow-x: auto;
  padding-bottom: 4px;
  scrollbar-width: thin;

  &::-webkit-scrollbar { height: 6px; }
  &::-webkit-scrollbar-thumb { background: var(--el-border-color); border-radius: 3px; }
}

.recommend-card {
  flex: 0 0 220px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 14px;
  border-radius: 14px;
  background: var(--el-fill-color-light);
  border: 1px solid transparent;
  cursor: pointer;
  transition: transform 0.2s ease, box-shadow 0.2s ease, border-color 0.2s ease;

  &:hover {
    transform: translateY(-3px);
    box-shadow: 0 8px 20px rgba(0, 0, 0, 0.08);
    border-color: color-mix(in srgb, var(--el-color-primary) 30%, transparent);
  }
}

.recommend-logo {
  width: 40px;
  height: 40px;
  border-radius: 10px;
  object-fit: cover;
}

.recommend-info {
  h3 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    color: var(--el-text-color-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .recommend-company {
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--el-text-color-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .recommend-meta {
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--el-text-color-placeholder);
  }
}

.recommend-bottom {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-top: auto;

  .recommend-salary {
    font-size: 14px;
    font-weight: 700;
    color: var(--el-color-danger);
  }
  .recommend-match {
    font-size: 13px;
    font-weight: 600;
  }
}

.recommend-empty {
  font-size: 13px;
  color: var(--el-text-color-secondary);
  padding: 12px 0;
}

/* ---------- 主体：筛选 + 列表 ---------- */
.jobs-body {
  display: grid;
  grid-template-columns: 230px minmax(0, 1fr);
  gap: 12px;
  align-items: start;
}

/* ---------- 左侧筛选 ---------- */
.jobs-filter {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 16px 14px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  position: sticky;
  top: 72px;
  max-height: calc(100vh - 96px);
  overflow-y: auto;
}

.filter-group {
  h4 {
    margin: 0 0 6px;
    font-size: 13px;
    font-weight: 600;
    color: var(--el-text-color-secondary);
  }
}

.filter-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  padding: 5px 10px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  font: inherit;
  font-size: 13px;
  color: var(--el-text-color-regular);
  cursor: pointer;
  text-align: left;
  transition: background 0.15s, color 0.15s;

  em {
    font-style: normal;
    font-size: 12px;
    color: var(--el-text-color-secondary);
  }

  &:hover { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); }

  &.active {
    background: color-mix(in srgb, var(--el-color-primary) 12%, transparent);
    color: var(--el-color-primary);
    font-weight: 600;
    em { color: var(--el-color-primary); }
  }
}

.filter-empty {
  margin: 4px 0 0;
  font-size: 12px;
  color: var(--el-text-color-placeholder);
}

/* ---------- 工具条 ---------- */
.jobs-main { display: flex; flex-direction: column; gap: 12px; min-width: 0; }

.jobs-toolbar {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 8px 14px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 14px;

  .toolbar-search { width: 260px; flex-shrink: 1; }
}

.sort-tabs { display: flex; gap: 4px; }

.sort-tab {
  padding: 5px 12px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  font: inherit;
  font-size: 13px;
  color: var(--el-text-color-regular);
  cursor: pointer;
  transition: background 0.15s, color 0.15s;

  &:hover { color: var(--el-color-primary); }
  &.active { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); color: var(--el-color-primary); font-weight: 600; }
}

.toolbar-count {
  margin-left: auto;
  font-size: 13px;
  color: var(--el-text-color-secondary);
  white-space: nowrap;
}

/* ---------- 职位行 ---------- */
.job-rows {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-height: 160px;
}

.job-row {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 18px;
  cursor: pointer;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  transition: box-shadow 0.25s ease, transform 0.25s ease;

  &:hover {
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.08);
    transform: translateY(-2px);
  }
}

.row-logo-wrap {
  position: relative;
  flex-shrink: 0;
}

.row-logo {
  width: 46px;
  height: 46px;
  border-radius: 12px;
  object-fit: cover;
}

.row-seq {
  position: absolute;
  bottom: -4px;
  right: -4px;
  min-width: 18px;
  height: 18px;
  padding: 0 4px;
  border-radius: 9px;
  background: var(--el-color-primary);
  color: #fff;
  font-size: 11px;
  font-weight: 600;
  line-height: 18px;
  text-align: center;
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.15);
}

.row-main { flex: 1; min-width: 0; }

.row-title {
  display: flex;
  align-items: center;
  gap: 8px;

  h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    color: var(--el-text-color-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
}

.row-cat {
  flex-shrink: 0;
  padding: 0 8px;
  border: 1px solid;
  border-radius: 10px;
  font-size: 12px;
  line-height: 20px;
}

.match-tag {
  flex-shrink: 0;
  padding: 1px 8px;
  border-radius: 10px;
  font-size: 12px;
  font-weight: 600;
  line-height: 18px;
  &.match-high { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); color: var(--el-color-primary); }
  &.match-mid { background: color-mix(in srgb, #e6a23c 15%, transparent); color: #b88200; }
  &.match-low { background: var(--el-fill-color-light); color: var(--el-text-color-secondary); }
}

.row-meta {
  margin: 4px 0 0;
  font-size: 13px;
  color: var(--el-text-color-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.row-skills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}

.skill-chip {
  padding: 2px 8px;
  border-radius: 6px;
  font-size: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
  color: var(--el-text-color-regular);
}

.skill-more { font-size: 12px; color: var(--el-text-color-secondary); line-height: 22px; }

.row-right {
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 4px;
  min-width: 88px;

  .salary { font-size: 15px; font-weight: 700; color: var(--el-color-primary); }
  .row-date { font-size: 12px; color: var(--el-text-color-secondary); }
  .row-deadline { font-size: 12px; color: var(--el-text-color-secondary); }
}

.empty-block { padding: 24px 0; }
.jobs-pager { display: flex; justify-content: center; margin-top: 4px; }

@media (max-width: 900px) {
  .jobs-body { grid-template-columns: 1fr; }
  .jobs-filter { position: static; max-height: none; }
  .jobs-banner { flex-direction: column; align-items: flex-start; gap: 16px; }
  .banner-stats { gap: 14px; }
}
</style>
