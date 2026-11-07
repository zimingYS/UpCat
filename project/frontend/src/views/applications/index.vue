<template>
  <div class="app-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.applications.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.applications.subtitle") }}</p>
      </div>
    </header>

    <div class="app-layout">
      <!-- 主区：状态 tabs + 投递列表 -->
      <section class="app-main">
        <div class="app-tabs">
          <button v-for="tab in tabs" :key="tab.key" type="button" class="app-tab" :class="{ active: activeTab === tab.key }" @click="activeTab = tab.key">
            {{ tab.label }} <span class="app-count">{{ tab.count }}</span>
          </button>
        </div>
        <div class="app-list">
          <article v-for="a in filteredApps" :key="a.id" class="app-card">
            <div class="app-card-head">
              <el-avatar :size="36" shape="square">{{ a.company.charAt(0) }}</el-avatar>
              <div class="app-card-meta">
                <h3>{{ a.position }} · {{ a.company }}</h3>
                <p>{{ a.city }} · {{ a.salary }} · {{ a.time }}</p>
              </div>
              <el-tag :type="statusType(a.status)" effect="light" size="small">{{ statusLabel(a.status) }}</el-tag>
            </div>
            <div class="app-card-foot">
              <span class="app-match">{{ $t("views.portal.applications.match") }} {{ a.match }}</span>
              <span class="app-update">{{ $t("views.portal.applications.latest") }}：{{ a.update }}</span>
            </div>
          </article>
        </div>
      </section>

      <!-- 右侧：状态分布 + 时间线 -->
      <aside class="app-side">
        <article class="side-section">
          <header><h3>{{ $t("views.portal.applications.dist") }}</h3></header>
          <ChartCard :option="distOption" height="180px" />
        </article>
        <article class="side-section">
          <header><h3>{{ $t("views.portal.applications.timeline") }}</h3></header>
          <div class="tl-list">
            <div v-for="(tl, idx) in recentTimeline" :key="idx" class="tl-item">
              <span class="tl-dot"></span>
              <div class="tl-body">
                <span class="tl-title">{{ tl.title }}</span>
                <span class="tl-time">{{ tl.time }}</span>
              </div>
            </div>
          </div>
        </article>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useI18n } from "vue-i18n";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";

const { t } = useI18n();

interface AppItem { id: string; company: string; position: string; city: string; salary: string; time: string; status: string; match: number; update: string; }

const activeTab = ref("all");

const apps = ref<AppItem[]>([
  { id: "a1", company: "字节跳动", position: "Java后端开发工程师", city: "北京", salary: "20-40K", time: "10-21", status: "interview", match: 78, update: "10-24 HR 面通知" },
  { id: "a2", company: "网易", position: "测试开发工程师", city: "武汉", salary: "3-8K", time: "10-20", status: "interview", match: 87, update: "10-25 技术一面" },
  { id: "a3", company: "百度", position: "大模型应用工程师", city: "北京", salary: "22-45K", time: "10-18", status: "viewed", match: 82, update: "10-22 简历被查看" },
  { id: "a4", company: "腾讯", position: "算法研究工程师", city: "深圳", salary: "25-50K", time: "10-16", status: "rejected", match: 59, update: "10-20 不合适" },
  { id: "a5", company: "美团", position: "数据分析师", city: "上海", salary: "15-25K", time: "10-15", status: "screening", match: 48, update: "10-18 初筛通过" },
  { id: "a6", company: "蚂蚁集团", position: "前端开发工程师", city: "杭州", salary: "18-35K", time: "10-14", status: "submitted", match: 42, update: "10-14 已投递" },
  { id: "a7", company: "小米", position: "运维开发工程师", city: "武汉", salary: "12-22K", time: "10-12", status: "submitted", match: 65, update: "10-12 已投递" },
  { id: "a8", company: "京东", position: "产品经理", city: "北京", salary: "15-30K", time: "10-10", status: "viewed", match: 31, update: "10-15 简历被查看" }
]);

const statusKeys = ["all", "submitted", "viewed", "screening", "interview", "rejected"];
const statusType = (s: string) => s === "submitted" ? "info" : s === "viewed" ? "" : s === "screening" ? "warning" : s === "interview" ? "primary" : "danger";
const statusLabel = (s: string) => t(`views.portal.applications.st.${s}`);

const tabs = computed(() => statusKeys.map(k => ({
  key: k,
  label: t(`views.portal.applications.tab.${k}`),
  count: k === "all" ? apps.value.length : apps.value.filter(a => a.status === k).length
})));

const filteredApps = computed(() => activeTab.value === "all" ? apps.value : apps.value.filter(a => a.status === activeTab.value));

const distOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "item" },
  legend: { bottom: 0, left: "center", itemWidth: 10, itemHeight: 10, textStyle: { fontSize: 11 } },
  series: [{
    type: "pie", radius: ["40%", "65%"], center: ["50%", "42%"],
    label: { show: false },
    data: [
      { value: apps.value.filter(a => a.status === "submitted").length, name: t("views.portal.applications.st.submitted") },
      { value: apps.value.filter(a => a.status === "viewed").length, name: t("views.portal.applications.st.viewed") },
      { value: apps.value.filter(a => a.status === "screening").length, name: t("views.portal.applications.st.screening") },
      { value: apps.value.filter(a => a.status === "interview").length, name: t("views.portal.applications.st.interview") },
      { value: apps.value.filter(a => a.status === "rejected").length, name: t("views.portal.applications.st.rejected") }
    ]
  }]
}));

const recentTimeline = ref([
  { title: t("views.portal.applications.tl1"), time: "10-24" },
  { title: t("views.portal.applications.tl2"), time: "10-22" },
  { title: t("views.portal.applications.tl3"), time: "10-20" },
  { title: t("views.portal.applications.tl4"), time: "10-18" }
]);
</script>

<style lang="scss" scoped>
.app-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }

.app-layout { display: grid; grid-template-columns: 1fr 300px; gap: 14px; align-items: start; }

.app-main { display: flex; flex-direction: column; gap: 10px; }
.app-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.app-tab { padding: 4px 12px; border: 0; border-radius: 8px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); color: var(--el-text-color-regular); font: inherit; font-size: 13px; cursor: pointer; .app-count { opacity: 0.6; margin-left: 2px; } &.active { background: var(--el-color-primary); color: #fff; border-color: var(--el-color-primary); } }

.app-list { display: flex; flex-direction: column; gap: 8px; }
.app-card { padding: 12px 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; .app-card-head { display: flex; align-items: center; gap: 10px; .app-card-meta { flex: 1; min-width: 0; h3 { margin: 0; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } } } .app-card-foot { display: flex; justify-content: space-between; margin-top: 8px; .app-match { font-size: 13px; font-weight: 600; color: var(--el-color-primary); } .app-update { font-size: 12px; color: var(--el-text-color-secondary); } } }

.app-side { display: flex; flex-direction: column; gap: 14px; }
.side-section { padding: 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; header h3 { margin: 0 0 10px; font-size: 15px; font-weight: 600; } }

.tl-list { display: flex; flex-direction: column; gap: 10px; }
.tl-item { display: flex; align-items: center; gap: 8px; .tl-dot { width: 8px; height: 8px; border-radius: 50%; background: var(--el-color-primary); flex-shrink: 0; } .tl-body { .tl-title { font-size: 13px; color: var(--el-text-color-primary); } .tl-time { font-size: 12px; color: var(--el-text-color-secondary); margin-left: 6px; } } }

@media (max-width: 900px) { .app-layout { grid-template-columns: 1fr; } }
</style>