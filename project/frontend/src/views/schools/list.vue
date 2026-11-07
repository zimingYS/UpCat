<template>
  <div class="schools-list-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.schools.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.schools.subtitle") }}</p>
      </div>
      <div class="flex flex-items-center gap-8px">
        <span class="fav-count">{{ $t("views.portal.schools.favorited", { n: favCount }) }}</span>
      </div>
    </header>

    <!-- 筛选栏 -->
    <div class="filter-bar">
      <div class="level-tabs">
        <button v-for="lv in levels" :key="lv.key" type="button" class="level-tab" :class="{ active: activeLevel === lv.key }" @click="activeLevel = lv.key">
          {{ lv.label }}
        </button>
      </div>
      <div class="flex flex-items-center gap-8px">
        <el-select v-model="regionFilter" size="small" style="width: 110px" :placeholder="$t('views.portal.schools.filter.region')">
          <el-option :label="$t('views.portal.schools.filter.allRegion')" value="" />
          <el-option v-for="r in regions" :key="r" :label="r" :value="r" />
        </el-select>
        <el-input v-model="searchKey" size="small" style="width: 200px" :placeholder="$t('views.portal.schools.search')" :prefix-icon="Search" clearable />
      </div>
    </div>

    <!-- 推荐院校 -->
    <section class="recommend-section">
      <h3>{{ $t("views.portal.schools.recommend") }}</h3>
      <div class="recommend-row">
        <article v-for="r in recommends" :key="r.id" class="recommend-card" :class="r.tag" @click="goDetail(r.id)">
          <div class="recommend-head">
            <span class="recommend-name">{{ r.name }}</span>
            <span class="recommend-badge" :class="r.tag">{{ $t(`views.portal.schools.${r.tag}`) }}</span>
          </div>
          <p class="recommend-desc">{{ r.desc }}</p>
        </article>
      </div>
    </section>

    <!-- 院校卡片网格 -->
    <section class="school-grid">
      <article v-for="s in filteredSchools" :key="s.id" class="school-card" @click="goDetail(s.id)">
        <div class="school-card-head">
          <el-avatar :size="44" shape="square">{{ s.short }}</el-avatar>
          <div class="school-card-meta">
            <h3>{{ s.name }}</h3>
            <div class="school-card-tags">
              <el-tag v-for="t in s.tags" :key="t" size="small" type="info" effect="plain">{{ t }}</el-tag>
            </div>
          </div>
          <button type="button" class="fav-btn" :class="{ on: s.fav }" @click.stop="toggleFav(s)">
            <el-icon><Star /></el-icon>
          </button>
        </div>
        <p class="school-card-location"><el-icon><Location /></el-icon>{{ s.region }}</p>
        <p class="school-card-intro">{{ s.intro }}</p>
        <div class="school-card-foot">
          <span class="school-line">{{ $t("views.portal.schools.minLine", { n: s.minLine, year: s.minYear }) }}</span>
          <span class="school-arrow">{{ $t("views.portal.schools.detail") }} →</span>
        </div>
      </article>
    </section>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import { Search, Star, Location } from "@element-plus/icons-vue";

const router = useRouter();
const { t } = useI18n();

interface School {
  id: string; name: string; short: string; tags: string[]; region: string;
  level: string; minLine: number; minYear: number; intro: string; fav: boolean;
}

const searchKey = ref("");
const activeLevel = ref("all");
const regionFilter = ref("");

const regions = ["北京", "上海", "杭州", "南京", "武汉", "成都", "西安", "广州"];

const schools = ref<School[]>([
  { id: "bupt", name: "北京邮电大学", short: "北邮", tags: ["211"], region: "北京", level: "211", minLine: 337, minYear: 2025, intro: "信息科技特色鲜明，通信与计算机学科业内认可度极高，大厂校招重点院校。", fav: true },
  { id: "thu", name: "清华大学", short: "清华", tags: ["985", "双一流"], region: "北京", level: "985", minLine: 349, minYear: 2025, intro: "国内顶尖综合研究型大学，计算机科学与技术学科评估 A+，科研资源丰富。", fav: true },
  { id: "pku", name: "北京大学", short: "北大", tags: ["985", "双一流"], region: "北京", level: "985", minLine: 352, minYear: 2025, intro: "文理见长的综合性顶尖大学，信息科学技术学院实力雄厚。", fav: false },
  { id: "xidian", name: "西安电子科技大学", short: "西电", tags: ["211"], region: "西安", level: "211", minLine: 337, minYear: 2025, intro: "电子信息领域王牌院校，雷达与信号处理全国领先，大厂就业率高。", fav: true },
  { id: "uestc", name: "电子科技大学", short: "成电", tags: ["985", "双一流"], region: "成都", level: "985", minLine: 340, minYear: 2025, intro: "电子信息类专精院校，电子科学与技术学科评估 A+，成都就业优势明显。", fav: false },
  { id: "sjtu", name: "上海交通大学", short: "上交", tags: ["985", "双一流"], region: "上海", level: "985", minLine: 345, minYear: 2025, intro: "工科见长的顶尖综合大学，计算机系与人工智能研究院实力强劲。", fav: false },
  { id: "fudan", name: "复旦大学", short: "复旦", tags: ["985", "双一流"], region: "上海", level: "985", minLine: 343, minYear: 2025, intro: "文理医工综合发展的顶尖大学，计算机科学技术学院科研实力突出。", fav: false },
  { id: "zju", name: "浙江大学", short: "浙大", tags: ["985", "双一流"], region: "杭州", level: "985", minLine: 344, minYear: 2025, intro: "综合实力稳居前三，计算机学院规模大、方向全，杭州互联网就业地利优势。", fav: false },
  { id: "nju", name: "南京大学", short: "南大", tags: ["985", "双一流"], region: "南京", level: "985", minLine: 341, minYear: 2025, intro: "基础学科见长的顶尖大学，计算机系与软件学院并重，人工智能方向特色鲜明。", fav: false },
  { id: "hust", name: "华中科技大学", short: "华科", tags: ["985", "双一流"], region: "武汉", level: "985", minLine: 338, minYear: 2025, intro: "工科见长的综合大学，计算机学院与光电学院实力强，武汉光谷就业地利。", fav: false },
  { id: "whu", name: "武汉大学", short: "武大", tags: ["985", "双一流"], region: "武汉", level: "985", minLine: 336, minYear: 2025, intro: "综合学科见长的顶尖大学，计算机学院与测绘遥感学科交叉特色明显。", fav: false },
  { id: "sysu", name: "中山大学", short: "中大", tags: ["985", "双一流"], region: "广州", level: "985", minLine: 335, minYear: 2025, intro: "华南地区综合实力最强，计算机学院与超级计算学院并重，深圳校区地利。", fav: false }
]);

const levels = computed(() => [
  { key: "all", label: t("views.portal.schools.level.all") },
  { key: "985", label: t("views.portal.schools.level.l985") },
  { key: "211", label: t("views.portal.schools.level.l211") },
  { key: "other", label: t("views.portal.schools.level.other") }
]);

const recommends = computed(() => [
  { id: "thu", name: "清华大学", tag: "reach", desc: t("views.portal.schools.recReach", { n: 349 }) },
  { id: "bupt", name: "北京邮电大学", tag: "stable", desc: t("views.portal.schools.recStable", { n: 337 }) },
  { id: "xidian", name: "西安电子科技大学", tag: "safe", desc: t("views.portal.schools.recSafe", { n: 337 }) }
]);

const filteredSchools = computed(() => {
  let list = schools.value.slice();
  if (activeLevel.value !== "all") list = list.filter(s => s.level === activeLevel.value);
  if (regionFilter.value) list = list.filter(s => s.region === regionFilter.value);
  if (searchKey.value) { const k = searchKey.value.toLowerCase(); list = list.filter(s => s.name.toLowerCase().includes(k) || s.short.toLowerCase().includes(k)); }
  return list;
});

const favCount = computed(() => schools.value.filter(s => s.fav).length);

const toggleFav = (s: School) => { s.fav = !s.fav; };
const goDetail = (id: string) => router.push(`/schools/${id}`);
</script>

<style lang="scss" scoped>
.schools-list-page { display: flex; flex-direction: column; gap: 14px; }

.board-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } .fav-count { font-size: 13px; color: var(--el-text-color-secondary); } }

.filter-bar { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; flex-wrap: wrap; }
.level-tabs { display: flex; gap: 6px; }
.level-tab { padding: 4px 12px; border: 0; border-radius: 8px; background: transparent; color: var(--el-text-color-regular); font: inherit; font-size: 13px; cursor: pointer; transition: background 0.18s, color 0.18s; &:hover { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); } &.active { background: var(--el-color-primary); color: #fff; } }

.recommend-section {
  h3 { margin: 0 0 8px; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
}
.recommend-row { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; }
.recommend-card {
  padding: 14px 16px; border: 1px solid var(--el-border-color-light); border-radius: 12px; cursor: pointer; transition: box-shadow 0.2s;
  &:hover { box-shadow: 0 4px 14px rgba(0, 0, 0, 0.07); }
  .recommend-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; .recommend-name { font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); } }
  .recommend-desc { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-regular); }
  .recommend-badge { padding: 2px 8px; border-radius: 6px; font-size: 12px; font-weight: 600; &.reach { background: color-mix(in srgb, #f56c6c 16%, transparent); color: #f56c6c; } &.stable { background: color-mix(in srgb, #e6a23c 16%, transparent); color: #e6a23c; } &.safe { background: color-mix(in srgb, #67c23a 16%, transparent); color: #67c23a; } }
}

.school-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(320px, 1fr)); gap: 14px; }
.school-card {
  display: flex; flex-direction: column; gap: 8px; padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; cursor: pointer; transition: box-shadow 0.2s, transform 0.2s;
  &:hover { box-shadow: 0 6px 20px rgba(0, 0, 0, 0.08); transform: translateY(-2px); }
}
.school-card-head { display: flex; align-items: center; gap: 10px; .school-card-meta { flex: 1; min-width: 0; h3 { margin: 0; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); } .school-card-tags { display: flex; gap: 4px; margin-top: 4px; } } }
.fav-btn { flex-shrink: 0; width: 32px; height: 32px; display: flex; align-items: center; justify-content: center; border: 1px solid var(--el-border-color-light); border-radius: 8px; background: transparent; color: var(--el-text-color-secondary); cursor: pointer; font-size: 16px; &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); } &.on { color: var(--el-color-primary); border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); } }
.school-card-location { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); display: flex; align-items: center; gap: 4px; }
.school-card-intro { margin: 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
.school-card-foot { display: flex; align-items: center; justify-content: space-between; margin-top: 4px; .school-line { font-size: 13px; font-weight: 600; color: var(--el-color-primary); } .school-arrow { font-size: 12px; color: var(--el-text-color-secondary); } }

@media (max-width: 900px) { .recommend-row { grid-template-columns: 1fr; } }
</style>