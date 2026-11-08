<template>
  <div class="schools-list-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.schools.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.schools.subtitle") }}</p>
      </div>
      <div class="head-stats">
        <span>{{ $t("views.portal.schools.totalLabel", { n: total }) }}</span>
        <span class="sep">|</span>
        <span>{{ $t("views.portal.schools.favorited", { n: favCount }) }}</span>
      </div>
    </header>

    <!-- 筛选栏 -->
    <div class="filter-bar">
      <div class="level-tabs">
        <button
          v-for="lv in levels"
          :key="lv.key"
          type="button"
          class="level-tab"
          :class="{ active: activeLevel === lv.key }"
          @click="setLevel(lv.key)"
        >
          {{ lv.label }}
          <small v-if="lv.count != null" class="lv-count">{{ lv.count }}</small>
        </button>
      </div>
      <div class="filter-controls">
        <el-select
          v-model="regionFilter"
          size="small"
          style="width: 110px"
          :placeholder="$t('views.portal.schools.filter.region')"
          clearable
          @change="reload"
        >
          <el-option :label="$t('views.portal.schools.filter.allRegion')" value="" />
          <el-option v-for="r in regions" :key="r" :label="r" :value="r" />
        </el-select>
        <div class="type-tabs">
          <button
            v-for="tp in types"
            :key="tp.key"
            type="button"
            class="type-tab"
            :class="{ active: activeType === tp.key }"
            @click="setType(tp.key)"
          >
            {{ tp.label }}
          </button>
        </div>
        <button
          v-if="isStudent"
          type="button"
          class="fav-toggle"
          :class="{ on: onlyFav }"
          @click="toggleOnlyFav"
        >
          <el-icon><Star /></el-icon>{{ $t("views.portal.schools.filter.myFav") }}
        </button>
        <el-input
          v-model="searchKey"
          size="small"
          style="width: 200px"
          :placeholder="$t('views.portal.schools.search')"
          :prefix-icon="Search"
          clearable
          @input="onSearchInput"
        />
      </div>
    </div>

    <!-- 推荐院校 -->
    <section class="recommend-section">
      <div class="recommend-head">
        <div>
          <h3>{{ $t("views.portal.schools.recommend") }}</h3>
          <small class="recommend-sub">{{ $t("views.portal.schools.recommendSub") }}</small>
        </div>
        <span class="recommend-tip">{{ $t("views.portal.schools.recommendTip") }}</span>
      </div>
      <div class="recommend-tabs">
        <button
          v-for="tg in recommendTabs"
          :key="tg.key"
          type="button"
          class="rec-tab"
          :class="[tg.key, { active: activeRecTag === tg.key }]"
          @click="activeRecTag = tg.key"
        >
          {{ tg.label }} <small>{{ tg.count }}</small>
        </button>
      </div>
      <div v-if="recommends.length === 0" class="rec-empty">暂无该档位推荐院校</div>
      <div v-else class="recommend-row">
        <article
          v-for="r in recommends"
          :key="r.id"
          class="recommend-card"
          :class="[r.tag]"
          @click="goDetail(r.id)"
        >
          <div class="recommend-card-head">
            <el-avatar :size="36" shape="square">{{ r.name.slice(0, 1) }}</el-avatar>
            <div class="recommend-card-meta">
              <div class="recommend-name-row">
                <span class="recommend-name">{{ r.name }}</span>
                <el-tag size="small" type="info" effect="plain">{{ levelLabel(r.level) }}</el-tag>
              </div>
              <span class="recommend-loc"><el-icon><Location /></el-icon>{{ locText(r) }}</span>
            </div>
          </div>
          <div class="recommend-data">
            <span class="data-line">
              <template v-if="r.min_rank">{{ $t("views.portal.schools.recLine", { n: r.min_rank }) }}</template>
              <template v-else>{{ $t("views.portal.schools.noLine") }}</template>
            </span>
            <span class="data-tag" :class="r.tag">{{ tagLabel(r.tag) }}</span>
          </div>
        </article>
      </div>
    </section>

    <!-- 加载 / 错误 / 空态 -->
    <div v-if="loading" class="state-tip" v-loading="true" element-loading-text="加载院校中…" />
    <div v-else-if="error" class="state-tip error">
      院校列表加载失败
      <el-button size="small" type="primary" link @click="fetchList">重试</el-button>
    </div>
    <el-empty v-else-if="schools.length === 0" :description="onlyFav ? '还没有收藏的院校' : '没有符合条件的院校'" />

    <!-- 院校卡片网格 -->
    <section v-else class="school-grid">
      <article v-for="s in schools" :key="s.id" class="school-card" @click="goDetail(s.id)">
        <div class="school-card-head">
          <el-avatar :size="44" shape="square">{{ s.name.slice(0, 1) }}</el-avatar>
          <div class="school-card-meta">
            <h3>{{ s.name }}</h3>
            <div class="school-card-tags">
              <el-tag size="small" type="info" effect="plain">{{ levelLabel(s.level) }}</el-tag>
              <el-tag
                v-for="tg in s.tags"
                :key="tg.id"
                size="small"
                effect="dark"
                class="track-tag"
                :style="{ background: tg.color, borderColor: tg.color, color: '#fff' }"
              >{{ tg.name }}</el-tag>
            </div>
          </div>
          <button
            v-if="isStudent"
            type="button"
            class="fav-btn"
            :class="{ on: s.favorited }"
            @click.stop="toggleFav(s)"
          >
            <el-icon><Star /></el-icon>
          </button>
        </div>
        <p class="school-card-location"><el-icon><Location /></el-icon>{{ [s.province, s.city].filter(Boolean).join(" · ") || "—" }}</p>
        <a
          v-if="s.website"
          class="school-site"
          :href="s.website"
          target="_blank"
          rel="noopener"
          @click.stop
        >{{ prettyHost(s.website) }}</a>
        <p class="school-card-intro">{{ s.intro || "暂无简介" }}</p>
        <div class="school-card-foot">
          <span class="school-line">
            <template v-if="s.min_rank">{{ $t("views.portal.schools.minLine", { n: s.min_rank, year: s.min_rank_year ?? "—" }) }}</template>
            <template v-else>{{ $t("views.portal.schools.noLine") }}</template>
          </span>
          <div class="school-card-actions">
            <button
              v-if="isStudent"
              type="button"
              class="fav-text"
              :class="{ on: s.favorited }"
              @click.stop="toggleFav(s)"
            >
              {{ s.favorited ? $t("views.schools.favorited") : $t("views.schools.favorite") }}
            </button>
            <span class="school-arrow">{{ $t("views.portal.schools.detail") }} →</span>
          </div>
        </div>
      </article>
    </section>

    <!-- 分页 -->
    <div v-if="total > pageSize" class="pager">
      <el-pagination
        layout="prev, pager, next"
        :total="total"
        :page-size="pageSize"
        :current-page="page"
        @current-change="onPageChange"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRoute, useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import { Search, Star, Location } from "@element-plus/icons-vue";
import { institutionApi, type InstitutionSummary } from "@/api/school.ts";
import { tagApi } from "@/api/tag.ts";
import useUserStore from "@/stores/modules/user.ts";

const router = useRouter();
const route = useRoute();
const { t } = useI18n();
const userStore = useUserStore();

const isStudent = computed(() => (userStore.roles || []).includes("student"));

type RecTag = "reach" | "stable" | "safe";

const schools = ref<InstitutionSummary[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = 12;
const loading = ref(false);
const error = ref(false);

const searchKey = ref("");
const activeLevel = ref("all");
const activeType = ref("all");
const regionFilter = ref("");
const onlyFav = ref(false);
const activeRecTag = ref<RecTag>("stable");

const regions = ["北京", "上海", "杭州", "南京", "武汉", "成都", "西安", "广州"];

/** 类型页签与层级页签由后端标签字典驱动（管理端可维护），加载失败时退化为仅「全部」 */
const tagTabs = ref<{ key: string; label: string }[]>([]);
const levelTags = ref<{ slug: string; name: string }[]>([]);
const fetchTagTabs = async () => {
  try {
    const [instTags, lvTags] = await Promise.all([
      tagApi.list(false, "institution_tag"),
      tagApi.list(false, "level")
    ]);
    tagTabs.value = instTags.map((tg) => ({ key: tg.slug, label: tg.name }));
    levelTags.value = lvTags.map((tg) => ({ slug: tg.slug, name: tg.name }));
  } catch (e) {
    console.error("标签加载失败", e);
    tagTabs.value = [];
    levelTags.value = [];
  }
};

const levels = computed(() => [
  { key: "all", label: t("views.portal.schools.level.all"), count: null as number | null },
  ...levelTags.value.map((lv) => ({ key: lv.slug, label: lv.name, count: countByLevel(lv.slug) }))
]);

const types = computed(() => [
  { key: "all", label: t("views.portal.schools.type.all") },
  ...tagTabs.value
]);

/** 官网只展示主机名，避免卡片出现长 URL */
const prettyHost = (url: string) => url.replace(/^https?:\/\//, "").replace(/\/$/, "");

const levelLabel = (level: string) => {
  if (level === "985" || level === "211") return level;
  if (level === "double_first_class") return t("views.portal.schools.level.doubleFirst");
  if (level === "vocational") return "专科";
  if (level === "overseas") return t("views.portal.schools.level.overseas");
  return t("views.portal.schools.level.nonDouble");
};

const tagLabel = (tag: RecTag | null) =>
  tag === "reach" ? t("views.portal.schools.reach") : tag === "stable" ? t("views.portal.schools.stable") : tag === "safe" ? t("views.portal.schools.safe") : "";

const locText = (r: InstitutionSummary) => [r.province, r.city].filter(Boolean).join(" · ") || "—";

/** 当前页按层级计数（粗略，基于已加载数据） */
function countByLevel(level: string): number | null {
  if (schools.value.length === 0) return null;
  return schools.value.filter((s) => s.level === level).length;
}

/** 推荐档位：按 min_rank 升序三分（位次越靠前越难考 → 冲） */
function classifyTag(minRank: number | null, p33: number, p67: number): RecTag | null {
  if (minRank == null) return null;
  if (minRank <= p33) return "reach";
  if (minRank <= p67) return "stable";
  return "safe";
}

const rankStats = computed(() => {
  const ranks = schools.value.map((s) => s.min_rank).filter((r): r is number => r != null);
  if (ranks.length === 0) return { p33: 0, p67: 0, has: false };
  const sorted = [...ranks].sort((a, b) => a - b);
  const at = (q: number): number => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))] ?? 0;
  return { p33: at(0.33), p67: at(0.67), has: true };
});

/** 给每所院校打推荐档位标签 */
const taggedSchools = computed(() =>
  schools.value.map((s) => ({
    ...s,
    tag: rankStats.value.has ? classifyTag(s.min_rank, rankStats.value.p33, rankStats.value.p67) : null
  }))
);

const recommendTabs = computed(() => [
  { key: "reach" as RecTag, label: t("views.portal.schools.reach"), count: taggedSchools.value.filter((s) => s.tag === "reach").length },
  { key: "stable" as RecTag, label: t("views.portal.schools.stable"), count: taggedSchools.value.filter((s) => s.tag === "stable").length },
  { key: "safe" as RecTag, label: t("views.portal.schools.safe"), count: taggedSchools.value.filter((s) => s.tag === "safe").length }
]);

/** 推荐区：当前选中档位的前 4 所（按 min_rank 升序，位次靠前优先） */
const recommends = computed(() =>
  taggedSchools.value
    .filter((s) => s.tag === activeRecTag.value)
    .sort((a, b) => (a.min_rank ?? Infinity) - (b.min_rank ?? Infinity))
    .slice(0, 4)
);

const favCount = computed(() => schools.value.filter((s) => s.favorited).length);

let requestSeq = 0;

const fetchList = async () => {
  const seq = ++requestSeq;
  loading.value = true;
  error.value = false;
  try {
    if (onlyFav.value) {
      const res = await institutionApi.list({
        keyword: searchKey.value || undefined,
        province: regionFilter.value || undefined,
        level: activeLevel.value === "all" ? undefined : activeLevel.value,
        tag: activeType.value === "all" ? undefined : activeType.value,
        favorite: true,
        page: page.value,
        page_size: pageSize
      });
      if (seq !== requestSeq) return;
      schools.value = res.items;
      total.value = res.total;
    } else {
      const res = await institutionApi.list({
        keyword: searchKey.value || undefined,
        province: regionFilter.value || undefined,
        level: activeLevel.value === "all" ? undefined : activeLevel.value,
        tag: activeType.value === "all" ? undefined : activeType.value,
        page: page.value,
        page_size: pageSize
      });
      if (seq !== requestSeq) return;
      schools.value = res.items;
      total.value = res.total;
    }
  } catch (e) {
    if (seq !== requestSeq) return;
    console.error("院校列表加载失败", e);
    error.value = true;
  } finally {
    if (seq === requestSeq) loading.value = false;
  }
};

const reload = () => {
  page.value = 1;
  fetchList();
};

let searchTimer: ReturnType<typeof setTimeout> | undefined;
const onSearchInput = () => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(reload, 400);
};

const setLevel = (key: string) => {
  activeLevel.value = key;
  reload();
};

const setType = (key: string) => {
  activeType.value = key;
  reload();
};

const toggleOnlyFav = () => {
  onlyFav.value = !onlyFav.value;
  reload();
};

const onPageChange = (p: number) => {
  page.value = p;
  fetchList();
};

const toggleFav = async (s: InstitutionSummary) => {
  try {
    const res = await institutionApi.toggleFavorite(s.id);
    s.favorited = res.favorited;
  } catch (e) {
    console.error("收藏操作失败", e);
  }
};

/** 按当前所在端拼详情路径：教师端复用本页时不跳出 /teacher 布局 */
const endpoint = () => (route.path.startsWith("/teacher") ? "/teacher" : route.path.startsWith("/admin") ? "/admin" : "");
const goDetail = (id: string) => router.push(`${endpoint()}/schools/${id}`);

onMounted(() => {
  fetchTagTabs();
  fetchList();
});
</script>

<style lang="scss" scoped>
.schools-list-page { display: flex; flex-direction: column; gap: 14px; }

.board-head {
  display: flex; align-items: flex-start; justify-content: space-between; gap: 12px;
  h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); }
  .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); max-width: 560px; }
  .head-stats { display: flex; align-items: center; gap: 8px; font-size: 13px; color: var(--el-text-color-secondary); flex-shrink: 0;
    .sep { color: var(--el-border-color); }
  }
}

.filter-bar {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  padding: 10px 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px;
  flex-wrap: wrap;
}
.level-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.level-tab {
  display: inline-flex; align-items: center; gap: 4px;
  padding: 4px 12px; border: 0; border-radius: 8px; background: transparent;
  color: var(--el-text-color-regular); font: inherit; font-size: 13px; cursor: pointer;
  transition: background 0.18s, color 0.18s;
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); }
  &.active { background: var(--el-color-primary); color: #fff; }
  .lv-count { font-size: 11px; opacity: 0.75; }
}
.filter-controls { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.type-tabs { display: inline-flex; gap: 4px; padding: 2px; background: color-mix(in srgb, var(--el-bg-color-page) 80%, var(--el-border-color-light)); border-radius: 8px; }
.type-tab {
  padding: 3px 10px; border: 0; border-radius: 6px; background: transparent;
  color: var(--el-text-color-regular); font: inherit; font-size: 12px; cursor: pointer;
  transition: background 0.18s, color 0.18s;
  &.active { background: var(--el-color-primary); color: #fff; }
}
.fav-toggle {
  display: inline-flex; align-items: center; gap: 4px; height: 28px; padding: 0 10px;
  border: 1px solid var(--el-border-color-light); border-radius: 8px; background: transparent;
  color: var(--el-text-color-regular); font: inherit; font-size: 12px; cursor: pointer;
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
  &.on { border-color: var(--el-color-primary); color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); }
}

.state-tip { min-height: 160px; display: flex; align-items: center; justify-content: center; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; color: var(--el-text-color-secondary); font-size: 14px; &.error { gap: 8px; } }

.recommend-section {
  padding: 14px 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px;
}
.recommend-head {
  display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; margin-bottom: 10px;
  h3 { margin: 0; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
  .recommend-sub { display: block; margin-top: 4px; font-size: 12px; color: var(--el-text-color-secondary); max-width: 540px; }
  .recommend-tip { font-size: 12px; color: var(--el-color-primary); flex-shrink: 0; padding-top: 4px; }
}
.recommend-tabs { display: flex; gap: 8px; margin-bottom: 10px; }
.rec-tab {
  display: inline-flex; align-items: center; gap: 4px;
  padding: 4px 14px; border: 1px solid var(--el-border-color-light); border-radius: 999px;
  background: transparent; color: var(--el-text-color-regular); font: inherit; font-size: 13px; cursor: pointer;
  transition: all 0.18s;
  small { font-size: 11px; opacity: 0.8; }
  &.reach.active { border-color: #f56c6c; color: #f56c6c; background: color-mix(in srgb, #f56c6c 10%, transparent); }
  &.stable.active { border-color: #e6a23c; color: #e6a23c; background: color-mix(in srgb, #e6a23c 10%, transparent); }
  &.safe.active { border-color: #67c23a; color: #67c23a; background: color-mix(in srgb, #67c23a 10%, transparent); }
}
.rec-empty { padding: 20px; text-align: center; font-size: 13px; color: var(--el-text-color-secondary); }
.recommend-row { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 12px; }
.recommend-card {
  padding: 12px 14px; border: 1px solid var(--el-border-color-light); border-radius: 12px; cursor: pointer;
  transition: box-shadow 0.2s, transform 0.2s;
  &:hover { box-shadow: 0 4px 14px rgba(0, 0, 0, 0.07); transform: translateY(-1px); }
}
.recommend-card-head { display: flex; align-items: center; gap: 10px; margin-bottom: 8px; }
.recommend-card-meta { flex: 1; min-width: 0; }
.recommend-name-row { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.recommend-name { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.recommend-loc { display: inline-flex; align-items: center; gap: 3px; margin-top: 3px; font-size: 12px; color: var(--el-text-color-secondary); }
.recommend-data { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.data-line { font-size: 12px; color: var(--el-text-color-regular); }
.data-tag {
  padding: 2px 8px; border-radius: 6px; font-size: 11px; font-weight: 600;
  &.reach { background: color-mix(in srgb, #f56c6c 16%, transparent); color: #f56c6c; }
  &.stable { background: color-mix(in srgb, #e6a23c 16%, transparent); color: #e6a23c; }
  &.safe { background: color-mix(in srgb, #67c23a 16%, transparent); color: #67c23a; }
}

.pager { display: flex; justify-content: center; }

.school-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(320px, 1fr)); gap: 14px; }
.school-card {
  display: flex; flex-direction: column; gap: 8px; padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; cursor: pointer; transition: box-shadow 0.2s, transform 0.2s;
  &:hover { box-shadow: 0 6px 20px rgba(0, 0, 0, 0.08); transform: translateY(-2px); }
}
.school-card-head { display: flex; align-items: center; gap: 10px; .school-card-meta { flex: 1; min-width: 0; h3 { margin: 0; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); } .school-card-tags { display: flex; gap: 4px; margin-top: 4px; } } }
.fav-btn { flex-shrink: 0; width: 32px; height: 32px; display: flex; align-items: center; justify-content: center; border: 1px solid var(--el-border-color-light); border-radius: 8px; background: transparent; color: var(--el-text-color-secondary); cursor: pointer; font-size: 16px; &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); } &.on { color: var(--el-color-primary); border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); } }
.school-card-location { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); display: flex; align-items: center; gap: 4px; }
.school-site { display: inline-block; margin-top: 2px; font-size: 12px; color: var(--el-color-primary); text-decoration: none; &:hover { text-decoration: underline; } }
.track-tag { font-weight: 500; }
.school-card-intro { margin: 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
.school-card-foot { display: flex; align-items: center; justify-content: space-between; margin-top: 4px; gap: 8px;
  .school-line { font-size: 13px; font-weight: 600; color: var(--el-color-primary); }
  .school-card-actions { display: flex; align-items: center; gap: 10px; }
}
.fav-text {
  border: 0; background: transparent; font: inherit; font-size: 12px; cursor: pointer;
  color: var(--el-text-color-secondary); padding: 0;
  &:hover { color: var(--el-color-primary); }
  &.on { color: var(--el-color-primary); font-weight: 600; }
}
.school-arrow { font-size: 12px; color: var(--el-text-color-secondary); }

@media (max-width: 900px) {
  .recommend-row { grid-template-columns: 1fr; }
  .filter-bar { flex-direction: column; align-items: stretch; }
}
</style>
