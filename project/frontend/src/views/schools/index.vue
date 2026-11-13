<template>
  <div class="schools">
    <!-- 顶部院校信息头 -->
    <header class="school-head">
      <div class="head-main">
        <el-avatar :size="56" shape="square" :src="detail?.logo_url || undefined" class="logo">{{ short }}</el-avatar>
        <div class="head-info">
          <div class="head-title">
            <h1>{{ detail?.name ?? "加载中…" }}</h1>
            <el-tag v-if="detail" size="small" round effect="plain">{{ levelLabel(detail.level) }}</el-tag>
            <el-tag
              v-for="tg in detail?.tags ?? []"
              :key="tg.id"
              size="small"
              round
              effect="dark"
              :style="{ background: tg.color, borderColor: tg.color, color: '#fff' }"
            >{{ tg.name }}</el-tag>
          </div>
          <div class="head-meta" v-if="detail">
            <span><el-icon><Location /></el-icon>{{ [detail.province, detail.city].filter(Boolean).join(" · ") || "—" }}</span>
            <a v-if="detail.website" class="site-link" :href="detail.website" target="_blank" rel="noopener">
              <el-icon><Link /></el-icon>官网
            </a>
            <span>{{ $t("views.schools.majors", { n: detail.majors.length }) }}</span>
            <span>{{ $t("views.schools.scores", { n: rows.length }) }}</span>
            <span v-if="bestRank" class="min-line">{{ $t("views.schools.minLine", { n: bestRank.rank, year: bestRank.year }) }}</span>
          </div>
        </div>
      </div>
      <div class="head-actions">
        <button type="button" class="ghost" @click="goBack">
          <el-icon><ArrowLeft /></el-icon>{{ $t("views.schools.back") }}
        </button>
        <button
          v-if="isStudent"
          type="button"
          class="fav"
          :class="{ on: favorited }"
          @click="toggleFav"
        >
          <el-icon><Star /></el-icon>{{ favorited ? $t("views.schools.favorited") : $t("views.schools.favorite") }}
        </button>
      </div>
    </header>

    <!-- 左右分栏 -->
    <div class="school-body">
      <section class="col-left">
        <article class="card intro">
          <h2>{{ $t("views.schools.intro") }}</h2>
          <p>{{ detail?.intro || "暂无简介" }}</p>
        </article>
        <article class="card majors">
          <h2>{{ $t("views.schools.majorList") }}</h2>
          <small class="tip">{{ $t("views.schools.majorTip") }}</small>
          <el-empty v-if="detail && detail.majors.length === 0" description="暂无专业数据" :image-size="60" />
          <button
            v-for="m in detail?.majors ?? []"
            :key="m.id"
            type="button"
            class="major"
            :class="{ on: m.id === activeMajor }"
            @click="selectMajor(m.id)"
          >
            <div class="major-head">
              <b>{{ m.name }}</b>
              <span class="major-tags">
                <el-tag v-if="m.degree_type" size="small" round effect="plain" type="success">{{ m.degree_type }}</el-tag>
                <el-tag v-if="m.category" size="small" round effect="plain">{{ m.category }}</el-tag>
              </span>
            </div>
            <p>{{ m.intro || "暂无专业介绍" }}</p>
            <small class="major-meta">
              <template v-if="m.latest_min_rank">
                {{ $t("views.schools.majorLine", { n: m.latest_min_rank, year: m.latest_year ?? "—" }) }}
              </template>
              <template v-else>暂无录取位次数据</template>
            </small>
          </button>
        </article>
      </section>

      <section class="col-right">
        <article class="card scores">
          <h2>{{ $t("views.schools.scoreHistory") }}</h2>
          <small class="sub">{{ $t("views.schools.scoreSub", { major: activeMajorName, range: scoreRange }) }}</small>
          <div class="chart">
            <ChartCard :option="lineOption" height="160px" />
          </div>
          <el-table :data="rowsForTable" stripe class="score-table">
            <el-table-column :label="$t('views.schools.year')" prop="year" width="60" />
            <el-table-column :label="$t('views.schools.type')" width="62">
              <template #default="{ row }">
                <el-tag size="small" round effect="plain" :type="row.tagType">{{ row.type }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column
              :label="allOverseas ? $t('views.schools.avgScore') : $t('views.schools.line')"
              prop="score"
              min-width="82"
            />
            <el-table-column :label="$t('views.schools.rank')" prop="rank" min-width="82" />
            <el-table-column :label="$t('views.schools.admit')" prop="admit" width="62" />
            <el-table-column :label="$t('views.schools.apply')" prop="apply" width="62" />
            <el-table-column :label="$t('views.schools.ratio')" prop="ratio" width="76" />
            <el-table-column
              :label="$t('views.schools.remark')"
              prop="remark"
              min-width="110"
              show-overflow-tooltip
            />
          </el-table>
        </article>
      </section>
    </div>

    <!-- 悬浮操作 -->
    <button type="button" class="float-target" @click="setTarget">
      <el-icon><Promotion /></el-icon>{{ $t("views.schools.setTarget", { major: activeMajorName }) }}
    </button>
    <button type="button" class="float-service" :title="$t('views.schools.service')" @click="contact">
      <el-icon><ChatDotRound /></el-icon>
    </button>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useI18n } from "vue-i18n";
import { ArrowLeft, ChatDotRound, Link, Location, Promotion, Star } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";
import { institutionApi, type AdmissionRecord, type InstitutionDetail } from "@/api/school.ts";
import useUserStore from "@/stores/modules/user.ts";

const router = useRouter();
const route = useRoute();
const { t } = useI18n();
const userStore = useUserStore();

const isStudent = computed(() => (userStore.roles || []).includes("student"));
const schoolId = computed(() => route.params.id as string);

/** 本端院校列表：按 URL 前缀判断，教师端详情返回时不落到学生端 */
const listPath = computed(() => (route.path.startsWith("/teacher") ? "/teacher/schools" : "/schools"));

const goBack = () => {
  const from = (window.history.state as { back?: string } | null)?.back;
  if (typeof from === "string" && from && from !== route.fullPath) router.back();
  else void router.push(listPath.value);
};

const levelLabel = (level: string) => {
  if (level === "985" || level === "211") return level;
  if (level === "double_first_class") return "双一流";
  if (level === "vocational") return "专科";
  if (level === "overseas") return "海外";
  return "本科";
};

const detail = ref<InstitutionDetail | null>(null);
const rows = ref<AdmissionRecord[]>([]);
const favorited = ref(false);
const activeMajor = ref("");
const loading = ref(false);

const short = computed(() => (detail.value?.name ?? "校").slice(0, 1));

/** 拉取详情 + 默认选中第一个专业 */
const fetchDetail = async () => {
  loading.value = true;
  try {
    const res = await institutionApi.detail(schoolId.value);
    detail.value = res;
    favorited.value = res.favorited;
    activeMajor.value = res.majors[0]?.id ?? "";
  } catch (e) {
    console.error("院校详情加载失败", e);
    ElMessage.error("院校详情加载失败");
  } finally {
    loading.value = false;
  }
};

/** 切换专业时拉取该专业历年录取数据 */
const fetchAdmissions = async () => {
  if (!activeMajor.value) {
    rows.value = [];
    return;
  }
  try {
    rows.value = await institutionApi.admissions(activeMajor.value);
  } catch (e) {
    console.error("录取数据加载失败", e);
    rows.value = [];
  }
};

const selectMajor = (id: string) => {
  activeMajor.value = id;
};

watch(schoolId, fetchDetail, { immediate: true });
watch(activeMajor, fetchAdmissions);

/** 全校最好位次（取各专业最好值） */
const bestRank = computed(() => {
  if (!detail.value) return null;
  const ranked = detail.value.majors.filter((m) => m.latest_min_rank != null);
  if (ranked.length === 0) return null;
  const best = ranked.reduce((a, b) => ((a.latest_min_rank ?? Infinity) <= (b.latest_min_rank ?? Infinity) ? a : b));
  return { rank: best.latest_min_rank as number, year: best.latest_year };
});

const activeMajorName = computed(
  () => detail.value?.majors.find((m) => m.id === activeMajor.value)?.name ?? ""
);
const scoreRange = computed(() => {
  if (rows.value.length === 0) return "—";
  const years = rows.value.map((r) => r.year);
  return `${Math.min(...years)}-${Math.max(...years)}`;
});

/** 升学类型标签：考研 / 保研 / 留学 */
const EXAM_TYPE_LABELS: Record<string, { label: string; tag: "primary" | "success" | "warning" }> = {
  kaoyan: { label: "考研", tag: "primary" },
  baoyan: { label: "保研", tag: "success" },
  liuxue: { label: "留学", tag: "warning" }
};
const examType = (t: string) => EXAM_TYPE_LABELS[t] ?? { label: t, tag: "info" as const };

const rowsForTable = computed(() =>
  rows.value.map((r) => {
    const admitted = r.admitted_count ?? r.plan_count ?? null;
    return {
      year: r.year,
      type: examType(r.exam_type).label,
      tagType: examType(r.exam_type).tag,
      score:
        r.min_score != null ? `${r.min_score} ~ ${r.max_score ?? "—"}` : "—",
      rank:
        r.min_rank != null ? `${r.min_rank} ~ ${r.max_rank ?? "—"}` : "—",
      admit: admitted ?? "—",
      apply: r.applied_count ?? "—",
      ratio:
        admitted && r.applied_count && admitted > 0
          ? `${(r.applied_count / admitted).toFixed(1)} : 1`
          : "—",
      remark: r.note || "—"
    };
  })
);

/** 全部记录都是留学申请制时，分数列改称「录取均分」、位次列必然为空 */
const allOverseas = computed(
  () => rows.value.length > 0 && rows.value.every((r) => r.exam_type === "liuxue")
);

const lineOption = computed<echarts.EChartsOption>(() => {
  // 图表优先画复试线（与管理端口径一致）；记录都没有分数时退回画位次
  const hasScore = rows.value.some((r) => r.min_score != null);
  const data = rows.value.map((v) =>
    hasScore ? (v.min_score ?? v.min_rank ?? 0) : (v.min_rank ?? 0)
  );
  return {
    tooltip: { trigger: "axis" },
    grid: { left: 56, right: 16, top: 16, bottom: 28 },
    yAxis: {
      type: "value",
      scale: true,
      name: hasScore ? (allOverseas.value ? "录取均分" : "复试线") : "最低位次"
    },
    xAxis: { type: "category", boundaryGap: false, data: rowsForTable.value.map((r) => String(r.year)) },
    series: [{
      type: "line",
      smooth: true,
      symbolSize: 6,
      data,
      label: { show: true, position: "top", formatter: "{c}" }
    }]
  };
});

const toggleFav = async () => {
  if (!detail.value) return;
  try {
    const res = await institutionApi.toggleFavorite(detail.value.id);
    favorited.value = res.favorited;
  } catch (e) {
    console.error("收藏操作失败", e);
  }
};

const setTarget = () => {
  ElMessage({ type: "success", message: t("views.schools.targetSet", { major: activeMajorName.value }) });
};
const contact = () => {
  ElMessage({ type: "info", message: t("views.schools.serviceHint") });
};
</script>


<style lang="scss" scoped>
.schools {
  position: relative;
  min-height: calc(100vh - 88px);
  color: var(--el-text-color-primary);
}

/* 顶部信息头 */
.school-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.head-main { display: flex; align-items: center; gap: 16px; }
.logo { flex: none; border-radius: 12px; }
.head-title { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.head-title h1 { margin: 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }
.head-meta { display: flex; flex-wrap: wrap; gap: 14px; margin-top: 6px; font-size: 13px; color: var(--el-text-color-secondary); }
.head-meta span { display: inline-flex; align-items: center; gap: 4px; }
.head-meta .min-line { color: var(--el-color-primary); font-weight: 600; }
.head-meta .site-link { display: inline-flex; align-items: center; gap: 4px; color: var(--el-color-primary); text-decoration: none; &:hover { text-decoration: underline; } }
.head-actions { display: flex; gap: 10px; flex: none; }
.ghost, .fav {
  display: inline-flex; align-items: center; gap: 6px; height: 36px; padding: 0 14px;
  border: 1px solid var(--el-border-color); border-radius: 10px; background: transparent;
  color: inherit; font: inherit; font-size: 13px; cursor: pointer;
}
.ghost:hover, .fav:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
.fav.on { border-color: var(--el-color-primary); color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); }

/* 左右分栏 */
.school-body {
  display: grid;
  grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr);
  gap: 16px;
  margin-top: 16px;
}
.card {
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
  padding: 18px 20px;
}
.card h2 { margin: 0 0 10px; font-size: 16px; font-weight: 600; letter-spacing: -0.01em; }
.card .tip { display: block; margin: -6px 0 12px; color: var(--el-text-color-secondary); font-size: 12px; }
.card .sub { display: block; margin: -6px 0 12px; color: var(--el-text-color-secondary); font-size: 13px; }
.intro p { margin: 0; color: var(--el-text-color-regular); font-size: 14px; line-height: 1.7; }

/* 专业卡片 */
.majors { margin-top: 16px; }
.major {
  display: block; width: 100%; margin-top: 10px; padding: 12px 14px;
  border: 1px solid var(--el-border-color-lighter); border-radius: 12px;
  background: var(--el-bg-color); color: inherit; font: inherit; text-align: left; cursor: pointer;
  transition: border-color 0.15s, background 0.15s;
}
.major:hover { border-color: var(--el-color-primary); }
.major.on { border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, var(--el-bg-color)); }
.major-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.major-head b { font-size: 15px; font-weight: 600; }
.major-tags { display: inline-flex; align-items: center; gap: 6px; flex: none; }
.major p { margin: 6px 0 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); }
.major-meta { display: block; margin-top: 8px; font-size: 12px; color: var(--el-text-color-secondary); }
.score-table { margin-top: 10px; border-radius: 10px; }

/* 折线图 */
.chart { margin: 4px 0 16px; }

/* 悬浮按钮 */
.float-target {
  position: fixed; right: 32px; bottom: 32px; z-index: 10;
  display: inline-flex; align-items: center; gap: 8px; height: 44px; padding: 0 20px;
  border: 0; border-radius: 999px; background: var(--el-color-primary); color: #fff;
  font: inherit; font-size: 14px; font-weight: 600; cursor: pointer;
  box-shadow: 0 6px 18px color-mix(in srgb, var(--el-color-primary) 40%, transparent);
}
.float-target:hover { filter: brightness(1.08); }
.float-service {
  position: fixed; right: 32px; bottom: 92px; z-index: 10;
  display: inline-flex; align-items: center; justify-content: center; width: 44px; height: 44px;
  border: 1px solid var(--el-border-color); border-radius: 50%; background: var(--el-bg-color);
  color: var(--el-text-color-regular); font-size: 18px; cursor: pointer;
}
.float-service:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }

/* 焦点可见 */
.ghost:focus-visible, .fav:focus-visible, .major:focus-visible, .float-target:focus-visible, .float-service:focus-visible {
  outline: 2px solid var(--el-color-primary); outline-offset: 2px;
}

/* 响应式 */
@media (max-width: 960px) {
  .school-head { flex-direction: column; align-items: flex-start; }
  .school-body { grid-template-columns: 1fr; }
}
@media (prefers-reduced-motion: reduce) {
  .major, .float-target, .float-service { transition: none; }
}
</style>
