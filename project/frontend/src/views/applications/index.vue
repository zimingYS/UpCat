<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('views.portal.applications.title')" :subtitle="$t('views.portal.applications.subtitle')">
      <template #stats>
        <AdminStat :value="apps.length" :label="$t('views.portal.applications.tab.all')" />
        <AdminStat :value="countOf('submitted')" :label="$t('views.portal.applications.st.submitted')" tone="muted" />
        <AdminStat :value="countOf('interview')" :label="$t('views.portal.applications.st.interview')" tone="primary" />
        <AdminStat :value="countOf('rejected')" :label="$t('views.portal.applications.st.rejected')" tone="danger" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="tab in tabs"
              :key="tab.key"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': activeTab === tab.key }"
              @click="activeTab = tab.key"
            >
              {{ tab.label }}<span class="tab-count">{{ tab.count }}</span>
            </button>
          </div>
        </div>
        <div class="admin-hero__toolbar-right">
          <span class="hero-count">共 {{ filteredApps.length }} 条</span>
        </div>
      </template>
    </AdminHero>

    <div class="app-layout">
      <!-- 主区：投递列表 -->
      <section class="app-main">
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
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";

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
const countOf = (status: string) => apps.value.filter(a => a.status === status).length;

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
.hero-count { font-size: 12px; color: var(--el-text-color-secondary); }

.app-layout { display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 12px; flex: 1; min-height: 0; }
/* 右栏随滚动吸附，消除长列表旁的大片空白 */
.app-side { display: flex; flex-direction: column; gap: 12px; align-self: start; position: sticky; top: 0; }

.app-main { display: flex; flex-direction: column; gap: 12px; min-width: 0; }

.app-list { display: flex; flex-direction: column; gap: 10px; }
.app-card {
  padding: 14px 16px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 18px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  transition: box-shadow 0.2s ease, transform 0.2s ease;
  &:hover { transform: translateY(-1px); box-shadow: 0 1px 2px rgba(16, 24, 40, 0.05), 0 22px 46px -26px rgba(16, 24, 40, 0.3); } .app-card-head { display: flex; align-items: center; gap: 10px; .app-card-meta { flex: 1; min-width: 0; h3 { margin: 0; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } } } .app-card-foot { display: flex; justify-content: space-between; margin-top: 8px; .app-match { font-size: 13px; font-weight: 600; color: var(--el-color-primary); } .app-update { font-size: 12px; color: var(--el-text-color-secondary); } } }

.side-section {
  padding: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  header h3 { margin: 0 0 10px; font-size: 14px; font-weight: 600; letter-spacing: -0.01em; }
}

.tl-list { display: flex; flex-direction: column; gap: 10px; }
.tl-item { display: flex; align-items: center; gap: 8px; .tl-dot { width: 8px; height: 8px; border-radius: 50%; background: var(--el-color-primary); flex-shrink: 0; } .tl-body { .tl-title { font-size: 13px; color: var(--el-text-color-primary); } .tl-time { font-size: 12px; color: var(--el-text-color-secondary); margin-left: 6px; } } }

@media (max-width: 1100px) { .app-layout { grid-template-columns: 1fr; } }
</style>