<template>
  <div class="monitor-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.admin.monitor.title") }}</h1>
        <p class="board-sub">{{ $t("views.admin.monitor.subtitle") }}</p>
      </div>
      <el-button size="small" @click="refresh">
        <el-icon><Refresh /></el-icon>{{ $t("views.admin.monitor.refresh") }}
      </el-button>
    </header>

    <div class="monitor-layout">
      <!-- 左侧：运行记录列表 -->
      <aside class="run-list">
        <div class="list-head">
          <h2>{{ $t("views.admin.monitor.runList") }}</h2>
          <span class="text-12px text-[--el-text-color-secondary]">{{ runs.length }} {{ $t("views.admin.monitor.records") }}</span>
        </div>
        <div class="run-items">
          <button
            v-for="run in runs"
            :key="run.id"
            type="button"
            class="run-item"
            :class="{ active: selectedRun?.id === run.id }"
            @click="selectedRun = run"
          >
            <div class="run-top">
              <span class="run-id">{{ run.id }}</span>
              <el-tag size="small" :type="run.status === '成功' ? 'success' : run.status === '失败' ? 'danger' : 'warning'" effect="light">{{ run.status }}</el-tag>
            </div>
            <span class="run-query">{{ run.query }}</span>
            <div class="run-meta">
              <span>{{ run.agent }}</span>
              <span>{{ run.duration }}</span>
              <span>{{ run.time }}</span>
            </div>
          </button>
        </div>
      </aside>

      <!-- 右侧：拓扑图 + 事件时间线 -->
      <div class="run-detail">
        <!-- 拓扑图 -->
        <div class="detail-card">
          <div class="card-head-row">
            <h2>{{ $t("views.admin.monitor.topology") }}</h2>
            <span class="text-12px text-[--el-text-color-secondary]">{{ $t("views.admin.monitor.nodePath") }}: supervisor → admission_planner → responder</span>
          </div>
          <ChartCard :option="topologyOption" height="240px" />
        </div>

        <!-- 运行详情 -->
        <div class="detail-card">
          <h2>{{ $t("views.admin.monitor.detail") }}</h2>
          <div class="detail-rows">
            <div class="detail-row"><span class="detail-label">{{ $t("views.admin.monitor.runId") }}</span><span class="detail-value">{{ selectedRun?.id || '—' }}</span></div>
            <div class="detail-row"><span class="detail-label">{{ $t("views.admin.monitor.input") }}</span><span class="detail-value">{{ selectedRun?.query || '—' }}</span></div>
            <div class="detail-row"><span class="detail-label">{{ $t("views.admin.monitor.result") }}</span><span class="detail-value">{{ selectedRun?.status || '—' }} · {{ selectedRun?.duration || '—' }}</span></div>
          </div>
        </div>

        <!-- 事件时间线 -->
        <div class="detail-card">
          <h2>{{ $t("views.admin.monitor.timeline") }}</h2>
          <p class="card-tip">{{ $t("views.admin.monitor.timelineTip", { n: events.length }) }}</p>
          <div class="timeline">
            <div v-for="evt in events" :key="evt.id" class="timeline-item">
              <span class="tl-index">#{{ evt.id }}</span>
              <span class="tl-node">{{ evt.node }}</span>
              <span class="tl-action">{{ evt.action }}</span>
              <span class="tl-detail">{{ evt.detail }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import * as echarts from "echarts";
import { Refresh } from "@element-plus/icons-vue";
import ChartCard from "@/components/ChartCard.vue";

interface RunRecord {
  id: string;
  status: "成功" | "失败" | "运行中";
  query: string;
  agent: string;
  duration: string;
  time: string;
}

const runs = ref<RunRecord[]>([
  { id: "b3a69483", status: "运行中", query: "帮我看看我适合投哪些在招岗位", agent: "multi_agent", duration: "—", time: "10-24 01:22" },
  { id: "f8187f4e", status: "成功", query: "帮我分析能冲哪些 211 院校的计算机专业", agent: "multi_agent", duration: "128.6s", time: "10-24 01:19" },
  { id: "149c258d", status: "成功", query: "请使用本地知识库说明上传PDF简历解析失败后的检查...", agent: "multi_agent", duration: "73.0s", time: "10-24 00:56" },
  { id: "demo0024", status: "失败", query: "查询后端岗位并说明简历准备重点", agent: "multi_agent", duration: "14.5s", time: "10-18 14:53" },
  { id: "demo0023", status: "成功", query: "对比计算机方向的院校与准备重点", agent: "multi_agent", duration: "14.3s", time: "10-19 15:53" },
  { id: "demo0022", status: "成功", query: "查询后端岗位并说明简历准备重点", agent: "multi_agent", duration: "14.1s", time: "10-20 16:53" },
  { id: "demo0021", status: "成功", query: "对比计算机方向的院校与准备重点", agent: "multi_agent", duration: "13.9s", time: "10-21 17:53" }
]);

const selectedRun = ref<RunRecord | null>(runs.value[1] ?? null);

/** 多智能体拓扑图 */
const topologyOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "item" },
  series: [{
    type: "graph",
    layout: "force",
    roam: true,
    label: { show: true, fontSize: 11 },
    force: { repulsion: 120, edgeLength: 80 },
    data: [
      { name: "supervisor", symbolSize: 50, itemStyle: { color: "#409eff" } },
      { name: "路由", symbolSize: 30, itemStyle: { color: "#67c23a" } },
      { name: "admission_planner", symbolSize: 42, itemStyle: { color: "#e6a23c" } },
      { name: "career_advisor", symbolSize: 42, itemStyle: { color: "#e6a23c" } },
      { name: "general", symbolSize: 36, itemStyle: { color: "#909399" } },
      { name: "responder", symbolSize: 42, itemStyle: { color: "#409eff" } }
    ],
    links: [
      { source: "supervisor", target: "路由" },
      { source: "路由", target: "admission_planner" },
      { source: "路由", target: "career_advisor" },
      { source: "路由", target: "general" },
      { source: "admission_planner", target: "responder" },
      { source: "career_advisor", target: "responder" },
      { source: "general", target: "responder" }
    ],
    lineStyle: { color: "#aaa", curveness: 0.1 }
  }]
}));

const events = ref([
  { id: 2, node: "supervisor", action: "节点开始", detail: "节点 supervisor 开始执行" },
  { id: 37, node: "supervisor", action: "路由决策", detail: "路由到: 升学规划范畴" },
  { id: 38, node: "supervisor", action: "节点完成", detail: "执行完成, 23.88s" },
  { id: 39, node: "admission_planner", action: "节点开始", detail: "节点 admission_planner 开始执行" },
  { id: 68, node: "admission_planner", action: "工具调用", detail: "调用工具" },
  { id: 69, node: "admission_planner", action: "工具返回", detail: "工具返回, 0.11s" },
  { id: 109, node: "admission_planner", action: "工具调用", detail: "调用工具" },
  { id: 118, node: "admission_planner", action: "工具返回", detail: "工具返回, 0.08s" },
  { id: 156, node: "admission_planner", action: "节点完成", detail: "执行完成, 89.2s" },
  { id: 157, node: "responder", action: "节点开始", detail: "节点 responder 开始执行" },
  { id: 274, node: "responder", action: "生成回答", detail: "生成回答 1.2k 字" },
  { id: 275, node: "responder", action: "节点完成", detail: "执行完成, 12.4s" },
  { id: 276, node: "supervisor", action: "流程完成", detail: "总耗时 128.6s" }
]);

const refresh = () => { runs.value = [...runs.value]; };
</script>

<style lang="scss" scoped>
.monitor-page { color: var(--el-text-color-primary); }

.board-head {
  display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; margin-bottom: 16px;
}
.board-head h1 { margin: 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }
.board-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }

.monitor-layout { display: grid; grid-template-columns: 320px 1fr; gap: 16px; }

.run-list {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.list-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 10px; }
.list-head h2 { margin: 0; font-size: 16px; font-weight: 600; }
.run-items { display: flex; flex-direction: column; gap: 6px; max-height: 600px; overflow-y: auto; }
.run-item {
  display: flex; flex-direction: column; gap: 4px; padding: 10px 12px;
  border: 0; border-radius: 10px; background: color-mix(in srgb, var(--el-bg-color-page) 60%, transparent);
  color: var(--el-text-color-regular); font: inherit; text-align: left; cursor: pointer;
  transition: all 0.18s ease;
}
.run-item:hover { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); }
.run-item.active { background: color-mix(in srgb, var(--el-color-primary) 16%, var(--el-bg-color)); }
.run-top { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
.run-id { font-size: 12px; font-weight: 600; color: var(--el-color-primary); }
.run-query { font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.run-meta { display: flex; gap: 8px; font-size: 11px; color: var(--el-text-color-secondary); }

.run-detail { display: flex; flex-direction: column; gap: 16px; }
.detail-card {
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.card-head-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 8px; }
.detail-card h2 { margin: 0 0 8px; font-size: 16px; font-weight: 600; }
.card-tip { margin: 0 0 10px; font-size: 12px; color: var(--el-text-color-secondary); }

.detail-rows { display: flex; flex-direction: column; gap: 8px; }
.detail-row { display: flex; gap: 12px; padding: 8px 0; border-bottom: 1px solid color-mix(in srgb, var(--el-border-color) 40%, transparent); }
.detail-row:last-child { border-bottom: 0; }
.detail-label { width: 80px; font-size: 12px; color: var(--el-text-color-secondary); flex-shrink: 0; }
.detail-value { font-size: 13px; }

.timeline { display: flex; flex-direction: column; gap: 6px; }
.timeline-item {
  display: flex; align-items: center; gap: 8px; padding: 6px 10px; border-radius: 8px;
  background: color-mix(in srgb, var(--el-bg-color-page) 50%, transparent); font-size: 12px;
}
.tl-index { font-weight: 600; color: var(--el-color-primary); width: 36px; flex-shrink: 0; }
.tl-node { color: var(--el-text-color-secondary); width: 130px; flex-shrink: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.tl-action { font-weight: 500; width: 80px; flex-shrink: 0; }
.tl-detail { color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

@media (max-width: 960px) { .monitor-layout { grid-template-columns: 1fr; } }
</style>