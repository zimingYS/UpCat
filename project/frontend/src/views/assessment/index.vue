<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('views.portal.assessment.title')" :subtitle="$t('views.portal.assessment.subtitle')">
      <template #actions>
        <el-button type="primary" @click="retake">{{ $t("views.portal.assessment.retake") }}</el-button>
      </template>
      <template #stats>
        <AdminStat v-for="p in profile.slice(0, 4)" :key="p.key" :value="p.value" :label="p.name" :tone="p.value >= 43 ? 'primary' : 'muted'" />
      </template>
    </AdminHero>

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
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";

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

.profile-list { display: flex; flex-direction: column; gap: 12px; }
.profile-item { display: flex; align-items: center; gap: 10px; .profile-name { width: 80px; font-size: 13px; color: var(--el-text-color-primary); } .el-progress { flex: 1; } .profile-val { width: 28px; text-align: right; font-size: 13px; font-weight: 600; color: var(--el-color-primary); } }

.rec-list { display: flex; flex-wrap: wrap; gap: 8px; }
.rec-chip { padding: 6px 14px; border: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent); border-radius: 999px; background: color-mix(in srgb, var(--el-fill-color-light) 55%, transparent); color: var(--el-text-color-primary); font: inherit; font-size: 13px; cursor: pointer; &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); } }

@media (max-width: 1100px) { .as-layout { grid-template-columns: 1fr; } }
</style>