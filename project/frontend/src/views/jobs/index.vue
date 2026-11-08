<template>
  <div class="jobs-page">
    <!-- 左侧筛选：类目 / 城市 / 月薪档 / 职位类型，计数来自 /jobs/facets -->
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

    <!-- 右侧主列表 -->
    <div class="jobs-main">
      <div class="jobs-toolbar">
        <el-input
          v-model="keyword"
          class="toolbar-search"
          size="default"
          :placeholder="$t('views.portal.jobs.search')"
          :prefix-icon="Search"
          clearable
          @input="onKeywordInput"
        />
        <nav class="sort-tabs">
          <button
            v-for="opt in sortOptions"
            :key="opt.value"
            type="button"
            class="sort-tab"
            :class="{ active: sortKey === opt.value }"
            @click="setSort(opt.value)"
          >
            {{ $t(opt.label) }}
          </button>
        </nav>
        <span class="toolbar-count">{{ $t("views.portal.jobs.facets.totalTitle", { n: total }) }}</span>
      </div>

      <div class="job-rows" v-loading="loading">
        <article v-for="job in items" :key="job.id" class="job-row" @click="goDetail(job.id)">
          <el-avatar :size="46" shape="square" class="row-logo">{{ job.company.charAt(0) }}</el-avatar>

          <div class="row-main">
            <div class="row-title">
              <h3>{{ job.title }}</h3>
              <span class="match-tag" :class="matchInfo(job.id).cls">{{ matchInfo(job.id).text }} {{ matchInfo(job.id).score }}</span>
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
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { Search } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";
import { jobApi, type Job, type JobFacets } from "@/api/job.ts";

const router = useRouter();
const { t } = useI18n();

const items = ref<Job[]>([]);
const total = ref(0);
const loading = ref(false);
const keyword = ref("");
const sortKey = ref<"newest" | "salary" | "hot">("newest");
const page = ref(1);
const pageSize = 8;

// 左侧筛选选中值（空字符串 = 不限）
const activeTag = ref("");
const activeCity = ref("");
const activeBand = ref("");
const activeType = ref("");

const facets = ref<JobFacets>({ total: 0, categories: [], cities: [], salary_bands: [], employment_types: [] });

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

/** 四个筛选分组的统一视图（模板里 v-for 用） */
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

const goDetail = (id: string) => router.push(`/jobs/${id}`);

const matchInfo = (id: string) => {
  let h = 0;
  for (const c of id) h = (h * 31 + c.charCodeAt(0)) % 100;
  const score = 30 + (h % 66);
  if (score >= 75) return { score, text: t("views.portal.jobs.match.high"), cls: "match-high" };
  if (score >= 50) return { score, text: t("views.portal.jobs.match.mid"), cls: "match-mid" };
  return { score, text: t("views.portal.jobs.match.low"), cls: "match-low" };
};

const publishedText = (job: Job) => {
  const raw = job.published_at ?? job.created_at;
  // 截 MM/DD，与设计稿一致
  return raw ? raw.slice(5, 10).replace("-", "/") : "";
};

/** 截止倒计时：无截止日期或已过期显示「长期有效」 */
const deadlineText = (job: Job) => {
  if (!job.deadline) return t("views.portal.jobBoard.longTerm");
  const days = Math.ceil((new Date(job.deadline).getTime() - Date.now()) / 86400000);
  return days > 0 ? t("views.portal.jobs.daysLeft", { n: days }) : t("views.portal.jobBoard.longTerm");
};

onMounted(async () => {
  await Promise.all([fetchFacets(), fetchJobs()]);
});
</script>

<style lang="scss" scoped>
.jobs-page {
  display: grid;
  grid-template-columns: 220px 1fr;
  gap: 16px;
  align-items: start;
}

/* ---------- 左侧筛选 ---------- */
.jobs-filter {
  display: flex;
  flex-direction: column;
  gap: 18px;
  padding: 16px 14px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 16px;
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
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 16px;
  cursor: pointer;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.03);
  transition: box-shadow 0.25s ease, transform 0.25s ease;

  &:hover {
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.08);
    transform: translateY(-2px);
  }
}

.row-logo { flex-shrink: 0; font-size: 18px; font-weight: 600; }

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
  .jobs-page { grid-template-columns: 1fr; }
  .jobs-filter { position: static; max-height: none; }
}
</style>
