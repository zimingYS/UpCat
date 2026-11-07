<template>
  <div class="as-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.assessment.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.assessment.subtitle") }}</p>
      </div>
      <el-button type="primary" size="small" @click="retake">{{ $t("views.portal.assessment.retake") }}</el-button>
    </header>

    <div class="as-layout">
      <!-- 左侧：雷达图 + 兴趣画像 -->
      <section class="as-main">
        <article class="as-section">
          <header><h3>{{ $t("views.portal.assessment.radar") }}</h3><span class="as-tip">{{ $t("views.portal.assessment.radarTip") }}</span></header>
          <ChartCard :option="radarOption" height="280px" />
        </article>
        <article class="as-section">
          <header><h3>{{ $t("views.portal.assessment.profile") }}</h3></header>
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
            <button v-for="j in recJobs" :key="j" type="button" class="rec-chip">{{ j }}</button>
          </div>
        </article>
        <article class="as-section">
          <header><h3>{{ $t("views.portal.assessment.recMajor") }}</h3></header>
          <div class="rec-list">
            <button v-for="m in recMajors" :key="m" type="button" class="rec-chip">{{ m }}</button>
          </div>
        </article>
        <article class="as-section">
          <header><h3>{{ $t("views.portal.assessment.recDir") }}</h3></header>
          <div class="rec-list">
            <button v-for="d in recDirs" :key="d" type="button" class="rec-chip">{{ d }}</button>
          </div>
        </article>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";

const { t } = useI18n();

const profile = ref([
  { key: "I", name: t("views.portal.assessment.I"), value: 47 },
  { key: "R", name: t("views.portal.assessment.R"), value: 43 },
  { key: "C", name: t("views.portal.assessment.C"), value: 39 },
  { key: "A", name: t("views.portal.assessment.A"), value: 35 },
  { key: "S", name: t("views.portal.assessment.S"), value: 31 },
  { key: "E", name: t("views.portal.assessment.E"), value: 28 }
]);

const recJobs = ref([t("views.portal.assessment.job1"), t("views.portal.assessment.job2"), t("views.portal.assessment.job3"), t("views.portal.assessment.job4")]);
const recMajors = ref([t("views.portal.assessment.major1"), t("views.portal.assessment.major2"), t("views.portal.assessment.major3")]);
const recDirs = ref([t("views.portal.assessment.dir1"), t("views.portal.assessment.dir2"), t("views.portal.assessment.dir3")]);

const radarOption = computed<echarts.EChartsOption>(() => ({
  tooltip: {},
  radar: {
    indicator: [
      { name: t("views.portal.assessment.I"), max: 60 },
      { name: t("views.portal.assessment.R"), max: 60 },
      { name: t("views.portal.assessment.C"), max: 60 },
      { name: t("views.portal.assessment.A"), max: 60 },
      { name: t("views.portal.assessment.S"), max: 60 },
      { name: t("views.portal.assessment.E"), max: 60 }
    ],
    radius: 90
  },
  series: [{ type: "radar", areaStyle: { opacity: 0.2 }, data: [{ value: [47, 43, 39, 35, 31, 28] }] }]
}));

const retake = () => ElMessage.info(t("views.portal.assessment.retakeTip"));
</script>

<style lang="scss" scoped>
.as-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }

.as-layout { display: grid; grid-template-columns: 1fr 300px; gap: 14px; align-items: start; }
.as-section { padding: 14px 18px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; margin-bottom: 14px; header { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 10px; h3 { margin: 0; font-size: 15px; font-weight: 600; } .as-tip { font-size: 12px; color: var(--el-text-color-secondary); } } }

.profile-list { display: flex; flex-direction: column; gap: 12px; }
.profile-item { display: flex; align-items: center; gap: 10px; .profile-name { width: 80px; font-size: 13px; color: var(--el-text-color-primary); } .el-progress { flex: 1; } .profile-val { width: 28px; text-align: right; font-size: 13px; font-weight: 600; color: var(--el-color-primary); } }

.rec-list { display: flex; flex-wrap: wrap; gap: 8px; }
.rec-chip { padding: 6px 14px; border: 1px solid var(--el-border-color-light); border-radius: 20px; background: var(--el-bg-color); color: var(--el-text-color-primary); font: inherit; font-size: 13px; cursor: pointer; &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); } }

@media (max-width: 900px) { .as-layout { grid-template-columns: 1fr; } }
</style>