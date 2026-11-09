<template>
  <div class="admin-page">
    <header class="page-head">
      <div>
        <h1>智能体运行监控</h1>
        <p class="page-sub">
          读取 AI 引擎写入的运行记录：意图、节点链路、耗时与 token 消耗
        </p>
      </div>
      <el-button :loading="loading" @click="reload">
        <el-icon><Refresh /></el-icon>刷新
      </el-button>
    </header>

    <!-- 引擎未接入时明确说明数据来源，避免把 0 条误读成故障 -->
    <el-alert
      v-if="!stats.engine_configured"
      type="info"
      show-icon
      :closable="false"
      title="AI 引擎尚未接入"
      description="配置 AI_BASE_URL / AI_API_KEY 并启动 LangGraph 服务后，每次对话都会在这里生成一条运行记录。当前显示的是真实空数据，不是加载失败。"
    />

    <div class="stat-cards">
      <div class="stat-card">
        <span class="stat-num">{{ stats.total }}</span><span class="stat-label">总运行数</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.success }}</span><span class="stat-label">成功</span>
      </div>
      <div class="stat-card">
        <span class="stat-num stat-failed">{{ stats.failed }}</span><span class="stat-label">失败</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.avg_cost_ms }}<small>ms</small></span>
        <span class="stat-label">平均耗时</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.total_tokens }}</span><span class="stat-label">累计 Token</span>
      </div>
    </div>

    <div class="filter-bar">
      <el-select v-model="statusFilter" clearable placeholder="状态筛选" @change="reload">
        <el-option label="成功" value="success" />
        <el-option label="失败" value="failed" />
        <el-option label="运行中" value="running" />
      </el-select>
      <span class="filter-tip">共 {{ total }} 条运行记录</span>
    </div>

    <div v-loading="loading" class="monitor-layout">
      <aside class="run-list">
        <p v-if="!runs.length" class="list-empty">暂无运行记录</p>
        <button
          v-for="run in runs"
          :key="run.id"
          type="button"
          class="run-item"
          :class="{ active: current?.id === run.id }"
          @click="select(run)"
        >
          <div class="run-top">
            <span class="run-id">#{{ shortId(run.id) }}</span>
            <el-tag :type="statusTagType(run.status)" size="small" effect="light">
              {{ statusText(run.status) }}
            </el-tag>
          </div>
          <span class="run-intent">{{ run.intent || "未分类意图" }}</span>
          <div class="run-meta">
            <span>{{ run.user_name || "系统" }}</span>
            <span>{{ run.total_cost_ms }}ms</span>
            <span>{{ formatTime(run.created_at) }}</span>
          </div>
        </button>
      </aside>

      <div class="run-detail">
        <div v-if="!current" class="detail-empty">
          <el-empty
            :description="runs.length ? '从左侧选择一条运行记录' : '接入 AI 引擎后，运行记录会自动出现在这里'"
            :image-size="90"
          />
        </div>

        <template v-else>
          <div class="detail-card">
            <div class="detail-head">
              <div>
                <h2>运行 #{{ shortId(current.id) }}</h2>
                <p class="detail-sub">
                  意图：{{ current.intent || "未分类" }} · 图谱版本：{{ current.graph_version || "—" }}
                </p>
              </div>
              <el-tag :type="statusTagType(current.status)" effect="light">
                {{ statusText(current.status) }}
              </el-tag>
            </div>
            <div class="detail-meta">
              <span>发起人：{{ current.user_name || "—" }}</span>
              <span>耗时：{{ current.total_cost_ms }}ms</span>
              <span>Token：{{ current.total_tokens }}</span>
              <span>开始时间：{{ formatTime(current.created_at) }}</span>
            </div>
          </div>

          <div class="detail-card">
            <div class="card-title-row">
              <h3 class="card-title">执行拓扑</h3>
              <span class="card-tip">拖拽平移 · 滚轮缩放 · 节点可拖动</span>
            </div>
            <TraceGraph :nodes="traceNodes" :intent="current.intent || ''" :height="360" />
            <div class="node-path">
              <span class="path-label">节点路径</span>
              <code>{{ nodePath || "—" }}</code>
            </div>
          </div>

          <div class="detail-card">
            <h3 class="card-title">事件时间线（{{ current.events.length }} 条）</h3>
            <div v-if="current.events.length" class="node-flow">
              <div
                v-for="(event, index) in current.events"
                :key="index"
                class="node-item"
                :class="{ failed: event.status === 'failed' }"
              >
                <span class="node-index">{{ index + 1 }}</span>
                <div class="node-body">
                  <div class="node-head">
                    <span class="node-name">{{ event.node }}</span>
                    <span class="node-cost">{{ event.cost_ms }}ms</span>
                  </div>
                  <span v-if="event.detail" class="node-detail">{{ event.detail }}</span>
                </div>
              </div>
            </div>
            <p v-else class="detail-empty-text">
              该运行没有写入节点事件（node_stats 为空）。引擎侧会按执行顺序写入
              意图识别 → 知识检索 → 装配提示词 → 生成回答 的节点事件，
              写入后这里与上方拓扑会同步点亮。
            </p>
          </div>

          <div class="detail-card">
            <h3 class="card-title">原始 node_stats</h3>
            <pre class="raw-json">{{ prettyStats }}</pre>
          </div>
        </template>
      </div>
    </div>

    <div class="pager">
      <el-pagination
        v-model:current-page="page"
        :page-size="pageSize"
        :total="total"
        layout="total, prev, pager, next"
        background
        @current-change="onPageChange"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { Refresh } from "@element-plus/icons-vue";
import { agentRunApi, type AgentRunDetail, type AgentRunItem, type AgentRunStats } from "@/api/admin/monitor.ts";
import TraceGraph from "@/views/ai/components/TraceGraph.vue";
import type { TraceNode } from "@/api/ai.ts";

const loading = ref(false);
const runs = ref<AgentRunItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = 10;
const statusFilter = ref("");
const stats = ref<AgentRunStats>({
  total: 0,
  success: 0,
  failed: 0,
  running: 0,
  avg_cost_ms: 0,
  total_tokens: 0,
  intents: [],
  engine_configured: false
});
const current = ref<AgentRunDetail | null>(null);

const statusText = (status: string): string =>
  ({ running: "运行中", success: "成功", failed: "失败" })[status] ?? status;

const statusTagType = (status: string): "success" | "danger" | "warning" =>
  status === "success" ? "success" : status === "failed" ? "danger" : "warning";

const shortId = (id: string): string => id.slice(0, 8);

const formatTime = (value: string | null): string => {
  if (!value) return "—";
  return value.replace("T", " ").slice(0, 16);
};

/** 事件映射为拓扑节点（与实时轨迹同一套组件） */
const traceNodes = computed<TraceNode[]>(() =>
  (current.value?.events ?? []).map((event) => ({
    node: event.node,
    label: event.node,
    status: (event.status === "failed" ? "error" : event.status) as TraceNode["status"],
    elapsed_ms: event.cost_ms,
    detail: event.detail ? { reason: event.detail } : undefined
  }))
);

/** 节点路径：按事件出现顺序去重 */
const nodePath = computed<string>(() => {
  const seen: string[] = [];
  for (const event of current.value?.events ?? []) {
    if (!seen.includes(event.node)) seen.push(event.node);
  }
  return seen.join(" → ");
});

const prettyStats = computed(() => {
  if (!current.value) return "";
  try {
    return JSON.stringify(current.value.node_stats, null, 2);
  } catch {
    return String(current.value.node_stats);
  }
});

const fetchStats = async (): Promise<void> => {
  try {
    stats.value = await agentRunApi.stats();
  } catch {
    // 统计失败保留上一次数字
  }
};

const fetchList = async (): Promise<void> => {
  loading.value = true;
  try {
    const data = await agentRunApi.list({
      status: statusFilter.value || undefined,
      page: page.value,
      page_size: pageSize
    });
    runs.value = data.items;
    total.value = data.total;
    if (!current.value || !data.items.some((i) => i.id === current.value?.id)) {
      const first = data.items[0];
      if (first) await select(first);
      else current.value = null;
    }
  } finally {
    loading.value = false;
  }
};

const reload = async (): Promise<void> => {
  page.value = 1;
  await Promise.all([fetchList(), fetchStats()]);
};

const onPageChange = async (value: number): Promise<void> => {
  page.value = value;
  await fetchList();
};

const select = async (run: AgentRunItem): Promise<void> => {
  try {
    current.value = await agentRunApi.get(run.id);
  } catch {
    // 详情失败时退化为列表数据，至少能看到概要
    current.value = { ...run, events: [], node_stats: null };
  }
};

onMounted(async () => {
  await reload();
});
</script>

<style lang="scss" scoped>
.admin-page { display: flex; flex-direction: column; gap: 12px; }
.page-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; h1 { margin: 0; font-size: 22px; font-weight: 700; color: var(--el-text-color-primary); } .page-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.stat-cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 12px; }
.stat-card { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; box-shadow: 0 1px 3px rgba(0,0,0,0.03); .stat-num { display: block; font-size: 28px; font-weight: 700; color: var(--el-text-color-primary); small { margin-left: 2px; font-size: 13px; font-weight: 500; color: var(--el-text-color-secondary); } } .stat-failed { color: var(--el-color-danger); } .stat-label { display: block; margin-top: 4px; font-size: 13px; color: var(--el-text-color-secondary); } }
.filter-bar { display: flex; align-items: center; gap: 12px; padding: 12px 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; }
.filter-tip { margin-left: auto; font-size: 12px; color: var(--el-text-color-secondary); }
.monitor-layout { display: grid; grid-template-columns: 300px 1fr; gap: 12px; align-items: start; }
.run-list { display: flex; flex-direction: column; gap: 6px; padding: 10px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; max-height: 70vh; overflow-y: auto; }
.list-empty { margin: 8px 4px; font-size: 12px; color: var(--el-text-color-secondary); }
.run-item { display: flex; flex-direction: column; gap: 4px; padding: 10px 12px; text-align: left; background: transparent; border: 1px solid transparent; border-radius: 10px; cursor: pointer; transition: background 0.15s, border-color 0.15s; &:hover { background: var(--el-fill-color-light); } &.active { background: var(--el-color-primary-light-9); border-color: var(--el-color-primary-light-7); } }
.run-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.run-id { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; color: var(--el-color-primary); }
.run-intent { font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }
.run-meta { display: flex; justify-content: space-between; font-size: 11px; color: var(--el-text-color-secondary); }
.run-detail { display: flex; flex-direction: column; gap: 12px; }
.detail-card { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; }
.detail-empty { padding: 40px 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; }
.detail-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h2 { margin: 0; font-size: 17px; font-weight: 700; color: var(--el-text-color-primary); } }
.detail-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
.detail-meta { display: flex; flex-wrap: wrap; gap: 16px; margin-top: 12px; font-size: 12px; color: var(--el-text-color-secondary); }
.card-title { margin: 0 0 10px; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.card-title-row { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; .card-title { margin: 0 0 10px; } }
.card-tip { font-size: 11.5px; color: var(--el-text-color-secondary); }
.node-path { display: flex; align-items: center; gap: 10px; margin-top: 10px; padding: 9px 12px; background: var(--el-fill-color-lighter); border-radius: 10px; .path-label { flex: none; font-size: 12px; color: var(--el-text-color-secondary); } code { font-size: 12.5px; color: var(--el-text-color-regular); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; word-break: break-all; } }
.node-flow { display: flex; flex-direction: column; gap: 8px; }
.node-item { display: flex; gap: 10px; padding: 10px 12px; background: var(--el-fill-color-lighter); border-radius: 10px; border-left: 3px solid var(--el-color-success); &.failed { border-left-color: var(--el-color-danger); } }
.node-index { display: inline-flex; align-items: center; justify-content: center; width: 20px; height: 20px; flex: none; font-size: 11px; font-weight: 700; color: var(--el-text-color-secondary); background: var(--el-bg-color); border-radius: 50%; }
.node-body { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.node-head { display: flex; align-items: center; gap: 10px; }
.node-name { font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
.node-cost { font-size: 12px; color: var(--el-text-color-secondary); }
.node-detail { font-size: 12px; color: var(--el-text-color-regular); }
.detail-empty-text { margin: 0; font-size: 13px; line-height: 1.7; color: var(--el-text-color-secondary); }
.raw-json { margin: 0; padding: 12px; max-height: 240px; overflow: auto; font-size: 12px; line-height: 1.6; color: var(--el-text-color-regular); background: var(--el-fill-color-lighter); border-radius: 10px; }
.pager { display: flex; justify-content: flex-end; }
</style>
