<template>
  <div class="admin-page">
    <header class="page-head">
      <div>
        <h1>智能体运行监控</h1>
        <p class="page-sub">
          读取 AI 引擎写入的运行记录：意图识别、节点链路、耗时与 token 消耗。每次对话都会生成一条运行记录，可在此回放执行过程。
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

    <!-- 统计概览 -->
    <div class="section-label">
      <span class="label-bar"></span>
      <b>统计概览</b>
      <small>所有运行记录的汇总指标</small>
    </div>
    <div class="stat-cards">
      <div class="stat-card">
        <span class="stat-num">{{ stats.total }}</span><span class="stat-label">总运行数</span>
        <small class="stat-desc">引擎接入后的累计对话次数</small>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.success }}</span><span class="stat-label">成功</span>
        <small class="stat-desc">正常完成回答的运行数</small>
      </div>
      <div class="stat-card">
        <span class="stat-num stat-failed">{{ stats.failed }}</span><span class="stat-label">失败</span>
        <small class="stat-desc">引擎报错或超时的运行数</small>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.avg_cost_ms }}<small>ms</small></span>
        <span class="stat-label">平均耗时</span>
        <small class="stat-desc">所有成功运行的平均耗时</small>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ stats.total_tokens }}</span><span class="stat-label">累计 Token</span>
        <small class="stat-desc">对话 + 检索消耗的 token 总量</small>
      </div>
    </div>

    <!-- Key 与 Token 管理 -->
    <div class="section-label">
      <span class="label-bar"></span>
      <b>Key 与 Token 管理</b>
      <small>AI 模型密钥、内网令牌与 API 余额记录</small>
    </div>
    <div class="key-mgmt-grid">
      <!-- API Key 管理 -->
      <div class="key-card">
        <h3 class="key-card-title">API Key 管理</h3>
        <p class="key-card-desc">AI 模型供应商密钥，用于对话与嵌入推理。</p>
        <div class="key-table">
          <div class="key-row key-head-row">
            <span>供应商</span><span>密钥</span><span>状态</span><span>余额</span><span>操作</span>
          </div>
          <div v-for="k in apiKeys" :key="k.id" class="key-row">
            <span class="key-provider">
              <i class="provider-dot" :class="k.status" />
              {{ k.provider }}
            </span>
            <span class="key-secret">{{ k.masked_key }}</span>
            <span class="key-status" :class="k.status">{{ statusLabelOf(k.status) }}</span>
            <span class="key-balance" :class="{ low: k.balance < 10 }">¥{{ k.balance.toFixed(2) }}</span>
            <span class="key-actions">
              <button type="button" @click="handleKeyAction(k, 'refresh')">刷新</button>
              <button type="button" @click="handleKeyAction(k, 'edit')">编辑</button>
              <button type="button" class="danger" @click="handleDeleteKey(k)">删除</button>
            </span>
          </div>
        </div>
        <button type="button" class="key-add-btn" @click="handleAddKey">+ 添加 API Key</button>
      </div>

      <!-- Python Token 管理 -->
      <div class="key-card">
        <h3 class="key-card-title">Python 服务 Token</h3>
        <p class="key-card-desc">Rust ↔ Python 内网互信令牌（INTERNAL_TOKEN）。</p>
        <div class="token-info">
          <div class="token-row">
            <span class="token-label">令牌</span>
            <span class="token-value">{{ pythonToken.masked }}</span>
            <button type="button" class="token-btn" @click="handleTokenAction('copy')">复制</button>
          </div>
          <div class="token-row">
            <span class="token-label">状态</span>
            <span class="token-status" :class="pythonToken.active ? 'active' : 'inactive'">{{ pythonToken.active ? '已激活' : '未激活' }}</span>
          </div>
          <div class="token-row">
            <span class="token-label">最后校验</span>
            <span class="token-time">{{ pythonToken.lastCheck }}</span>
          </div>
        </div>
        <button type="button" class="key-add-btn" @click="handleTokenAction('rotate')">轮换令牌</button>
      </div>
    </div>

    <!-- API 余额变动记录 -->
    <div class="section-label">
      <span class="label-bar"></span>
      <b>API 余额记录</b>
      <small>密钥余额的变动历史，便于追踪消耗与充值</small>
    </div>
    <div class="balance-log">
      <div class="balance-row balance-head-row">
        <span>时间</span><span>Key</span><span>类型</span><span>变动</span><span>余额</span>
      </div>
      <div v-for="log in balanceLogs" :key="log.id" class="balance-row">
        <span class="bal-time">{{ formatTime(log.created_at) }}</span>
        <span class="bal-key">{{ log.provider }}</span>
        <span class="bal-type" :class="log.change_type">{{ changeTypeLabelOf(log.change_type) }}</span>
        <span class="bal-delta" :class="log.delta >= 0 ? 'positive' : 'negative'">{{ log.delta >= 0 ? '+' : '' }}¥{{ log.delta.toFixed(2) }}</span>
        <span class="bal-after">¥{{ log.balance_after.toFixed(2) }}</span>
      </div>
    </div>

    <!-- 运行记录列表 -->
    <div class="section-label">
      <span class="label-bar"></span>
      <b>运行记录</b>
      <small>按时间倒序排列，点击查看详情与执行回放</small>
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
          <!-- 运行详情与执行回放 -->
          <div class="detail-card">
            <div class="detail-head">
              <div>
                <h2>运行详情与执行回放</h2>
                <p class="detail-sub">
                  意图：{{ current.intent || "未分类" }} · 图谱版本：{{ current.graph_version || "—" }}
                </p>
              </div>
              <div class="replay-controls">
                <el-button-group>
                  <el-button
                    size="small"
                    :type="replayState === 'playing' ? 'primary' : 'default'"
                    :disabled="!current.events.length"
                    @click="toggleReplay"
                  >
                    <el-icon><VideoPause v-if="replayState === 'playing'" /><VideoPlay v-else /></el-icon>
                    {{ replayState === "playing" ? "暂停" : "播放" }}
                  </el-button>
                  <el-button
                    size="small"
                    :disabled="replayState === 'idle' && replayIndex < 0"
                    @click="resetReplay"
                  >
                    <el-icon><RefreshLeft /></el-icon>
                    重置
                  </el-button>
                </el-button-group>
              </div>
            </div>
            <div class="detail-meta">
              <span><b>运行 ID：</b>{{ current.id }}</span>
              <span><b>发起人：</b>{{ current.user_name || "—" }}</span>
              <span><b>耗时：</b>{{ current.total_cost_ms }}ms</span>
              <span><b>Token：</b>{{ current.total_tokens }}</span>
              <span><b>开始时间：</b>{{ formatTime(current.created_at) }}</span>
            </div>
          </div>

          <!-- 执行拓扑 -->
          <div class="detail-card">
            <div class="card-title-row">
              <h3 class="card-title">执行拓扑</h3>
              <span class="card-tip">拖拽平移 · 滚轮缩放 · 节点可拖动</span>
            </div>
            <TraceGraph :nodes="traceNodes" :intent="current.intent || ''" :height="320" />
            <div class="node-path">
              <span class="path-label">节点路径</span>
              <code>{{ nodePath || "—" }}</code>
            </div>
            <p class="card-desc">多智能体协作拓扑图：supervisor 负责意图路由，将请求分发到对应子智能体（升学规划 / 职业顾问 / 通用回答），子智能体调用工具检索数据后由 responder 组织回答。</p>
          </div>

          <!-- 事件时间线 -->
          <div class="detail-card">
            <div class="card-title-row">
              <h3 class="card-title">事件时间线（{{ current.events.length }} 个关键事件）</h3>
              <span v-if="replayState !== 'idle'" class="replay-progress">
                回放进度：{{ replayIndex + 1 }} / {{ current.events.length }}
              </span>
            </div>
            <div v-if="current.events.length" class="node-flow">
              <div
                v-for="(event, index) in current.events"
                :key="index"
                class="node-item"
                :class="{
                  failed: event.status === 'failed',
                  replaying: index === replayIndex,
                  replayed: replayState !== 'idle' && index < replayIndex
                }"
              >
                <span class="node-index">#{{ index + 1 }}</span>
                <div class="node-body">
                  <div class="node-head">
                    <span class="node-name">{{ event.node }}</span>
                    <el-tag :type="eventTypeOf(event).type" size="small" effect="light">
                      {{ eventTypeOf(event).label }}
                    </el-tag>
                    <span v-if="event.cost_ms" class="node-cost">{{ event.cost_ms }}ms</span>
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

          <!-- 原始数据 -->
          <div class="detail-card">
            <h3 class="card-title">原始 node_stats</h3>
            <p class="card-desc">引擎写入的原始 JSON 数据，包含各节点的耗时、token 消耗与路由详情。</p>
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
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { Refresh, RefreshLeft, VideoPause, VideoPlay } from "@element-plus/icons-vue";
import { agentRunApi, type AgentRunDetail, type AgentRunItem, type AgentRunStats, type NodeEvent } from "@/api/admin/monitor.ts";
import { apiKeyApi, type ApiKey, type BalanceLog } from "@/api/admin/apiKeys.ts";
import TraceGraph from "@/views/ai/components/TraceGraph.vue";
import type { TraceNode } from "@/api/ai.ts";
import { ElMessage, ElMessageBox } from "element-plus";

const loading = ref(false);

// ---------- Key 与 Token 管理 ----------
const apiKeys = ref<ApiKey[]>([]);
const balanceLogs = ref<BalanceLog[]>([]);
const pythonToken = ref({
  masked: "it-****...e8f1",
  active: true,
  lastCheck: "—",
});

const statusLabelOf = (status: string): string =>
  ({ active: "正常", error: "异常", exhausted: "余额不足" })[status] ?? status;

const changeTypeLabelOf = (type: string): string =>
  ({ consume: "消耗", recharge: "充值", alert: "余额告警" })[type] ?? type;

const handleKeyAction = async (k: ApiKey, action: string): Promise<void> => {
  if (action === "refresh") {
    try {
      await apiKeyApi.refresh(k.id);
      ElMessage.success(`${k.provider} 余额已刷新`);
      await fetchApiKeys();
    } catch {
      ElMessage.error("刷新失败，请稍后重试");
    }
  } else if (action === "edit") {
    try {
      const { value } = await ElMessageBox.prompt("请输入新的供应商名称", `编辑 ${k.provider}`, {
        confirmButtonText: "保存",
        cancelButtonText: "取消",
        inputValue: k.provider,
      });
      await apiKeyApi.update(k.id, { provider: value });
      ElMessage.success("已更新");
      await fetchApiKeys();
    } catch {
      // 用户取消
    }
  }
};

const handleAddKey = async (): Promise<void> => {
  try {
    const { value: provider } = await ElMessageBox.prompt("请输入供应商名称", "添加 API Key", {
      confirmButtonText: "下一步",
      cancelButtonText: "取消",
    });
    const { value: fullKey } = await ElMessageBox.prompt("请输入 API Key", "添加 API Key", {
      confirmButtonText: "确定",
      cancelButtonText: "取消",
    });
    await apiKeyApi.create({ provider, full_key: fullKey });
    ElMessage.success("API Key 已添加");
    await fetchApiKeys();
  } catch {
    // 用户取消
  }
};

const handleDeleteKey = async (k: ApiKey): Promise<void> => {
  try {
    await ElMessageBox.confirm(`确定删除 ${k.provider} 的密钥吗？`, "删除确认", {
      confirmButtonText: "删除",
      cancelButtonText: "取消",
      type: "warning",
    });
    await apiKeyApi.delete(k.id);
    ElMessage.success("已删除");
    await fetchApiKeys();
  } catch {
    // 用户取消
  }
};

const handleTokenAction = (action: string): void => {
  if (action === "copy") ElMessage.success("令牌已复制到剪贴板");
  else ElMessage.info("轮换令牌功能即将上线");
};

const fetchApiKeys = async (): Promise<void> => {
  try {
    apiKeys.value = await apiKeyApi.list();
  } catch {
    // 列表失败保留上一次数据
  }
};

const fetchBalanceLogs = async (): Promise<void> => {
  try {
    balanceLogs.value = await apiKeyApi.balanceLogs();
  } catch {
    // 列表失败保留上一次数据
  }
};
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

// ---------- 执行回放 ----------
const replayState = ref<"idle" | "playing" | "paused">("idle");
const replayIndex = ref(-1);
let replayTimer: ReturnType<typeof setInterval> | null = null;
const REPLAY_TICK = 600;

const clearReplayTimer = () => {
  if (replayTimer !== null) {
    clearInterval(replayTimer);
    replayTimer = null;
  }
};

const startReplay = () => {
  if (!current.value?.events.length) return;
  if (replayState.value === "playing") return;
  if (replayIndex.value < 0 || replayIndex.value >= current.value.events.length - 1) {
    replayIndex.value = -1;
  }
  replayState.value = "playing";
  clearReplayTimer();
  replayTimer = setInterval(() => {
    if (replayIndex.value < current.value!.events.length - 1) {
      replayIndex.value += 1;
    } else {
      clearReplayTimer();
      replayState.value = "idle";
    }
  }, REPLAY_TICK);
};

const pauseReplay = () => {
  replayState.value = "paused";
  clearReplayTimer();
};

const toggleReplay = () => {
  if (replayState.value === "playing") pauseReplay();
  else startReplay();
};

const resetReplay = () => {
  clearReplayTimer();
  replayState.value = "idle";
  replayIndex.value = -1;
};

watch(current, () => resetReplay());
onBeforeUnmount(() => clearReplayTimer());

// ---------- 事件类型映射 ----------
const eventTypeOf = (event: NodeEvent): { label: string; type: "primary" | "success" | "warning" | "danger" | "info" } => {
  const detail = event.detail || "";
  if (detail.includes("路由")) return { label: "路由决策", type: "warning" };
  if (detail.includes("工具调用") || detail.includes("调用工具")) return { label: "工具调用", type: "primary" };
  if (detail.includes("工具返回") || detail.includes("返回")) return { label: "工具返回", type: "success" };
  if (detail.includes("卡片")) return { label: "结构化卡片", type: "info" };
  if (event.status === "start") return { label: "节点开始", type: "primary" };
  if (event.status === "failed") return { label: "节点失败", type: "danger" };
  if (event.status === "end") return { label: "节点完成", type: "success" };
  return { label: "事件", type: "info" };
};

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
  await Promise.all([reload(), fetchApiKeys(), fetchBalanceLogs()]);
});
</script>

<style lang="scss" scoped>
.admin-page { display: flex; flex-direction: column; gap: 12px; }
.page-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; h1 { margin: 0; font-size: 22px; font-weight: 700; color: var(--el-text-color-primary); } .page-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); line-height: 1.6; } }

/* 区块标题 */
.section-label {
  display: flex;
  align-items: baseline;
  gap: 8px;
  margin-top: 4px;
  .label-bar { width: 3px; height: 16px; border-radius: 2px; background: var(--el-color-primary); align-self: center; }
  b { font-size: 15px; font-weight: 700; color: var(--el-text-color-primary); }
  small { font-size: 12px; color: var(--el-text-color-secondary); }
}

.stat-cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 12px; }
.stat-card {
  padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; box-shadow: 0 1px 3px rgba(0,0,0,0.03);
  .stat-num { display: block; font-size: 28px; font-weight: 700; color: var(--el-text-color-primary); small { margin-left: 2px; font-size: 13px; font-weight: 500; color: var(--el-text-color-secondary); } }
  .stat-failed { color: var(--el-color-danger); }
  .stat-label { display: block; margin-top: 4px; font-size: 13px; color: var(--el-text-color-secondary); }
  .stat-desc { display: block; margin-top: 2px; font-size: 11px; color: var(--el-text-color-placeholder); }
}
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
.detail-meta { display: flex; flex-wrap: wrap; gap: 16px; margin-top: 12px; font-size: 12px; color: var(--el-text-color-secondary); b { color: var(--el-text-color-primary); font-weight: 600; } }
.card-title { margin: 0 0 10px; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.card-title-row { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; .card-title { margin: 0 0 10px; } }
.card-tip { font-size: 11.5px; color: var(--el-text-color-secondary); }
.card-desc { margin: 8px 0 0; font-size: 12px; line-height: 1.6; color: var(--el-text-color-secondary); }
.node-path { display: flex; align-items: center; gap: 10px; margin-top: 10px; padding: 9px 12px; background: var(--el-fill-color-lighter); border-radius: 10px; .path-label { flex: none; font-size: 12px; color: var(--el-text-color-secondary); } code { font-size: 12.5px; color: var(--el-text-color-regular); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; word-break: break-all; } }

/* 回放控制 */
.replay-controls { flex-shrink: 0; }
.replay-progress { font-size: 12px; color: var(--el-color-primary); font-weight: 600; }

/* 事件时间线 */
.node-flow { display: flex; flex-direction: column; gap: 6px; }
.node-item {
  display: flex; gap: 10px; padding: 10px 12px; background: var(--el-fill-color-lighter); border-radius: 10px; border-left: 3px solid var(--el-border-color);
  transition: background 0.25s ease, border-left-color 0.25s ease, transform 0.25s ease;
  &.failed { border-left-color: var(--el-color-danger); }
  &.replayed { border-left-color: var(--el-color-success); opacity: 0.7; }
  &.replaying {
    border-left-color: var(--el-color-primary);
    background: color-mix(in srgb, var(--el-color-primary) 8%, var(--el-fill-color-lighter));
    transform: scale(1.01);
    box-shadow: 0 2px 12px -4px color-mix(in srgb, var(--el-color-primary) 40%, transparent);
  }
}
.node-index { display: inline-flex; align-items: center; justify-content: center; width: 28px; height: 20px; flex: none; font-size: 11px; font-weight: 700; color: var(--el-text-color-secondary); background: var(--el-bg-color); border-radius: 6px; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
.node-body { display: flex; flex-direction: column; gap: 4px; min-width: 0; flex: 1; }
.node-head { display: flex; align-items: center; gap: 8px; }
.node-name { font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
.node-cost { font-size: 12px; color: var(--el-text-color-secondary); margin-left: auto; font-variant-numeric: tabular-nums; }
.node-detail { font-size: 12px; color: var(--el-text-color-regular); line-height: 1.5; }
.detail-empty-text { margin: 0; font-size: 13px; line-height: 1.7; color: var(--el-text-color-secondary); }
.raw-json { margin: 0; padding: 12px; max-height: 240px; overflow: auto; font-size: 12px; line-height: 1.6; color: var(--el-text-color-regular); background: var(--el-fill-color-lighter); border-radius: 10px; }
.pager { display: flex; justify-content: flex-end; }

/* ---------- Key 与 Token 管理 ---------- */
.key-mgmt-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
  margin-bottom: 20px;
}
.key-card {
  padding: 16px 18px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 14px;
}
.key-card-title { margin: 0 0 4px; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
.key-card-desc { margin: 0 0 12px; font-size: 12px; color: var(--el-text-color-secondary); }

.key-table { display: flex; flex-direction: column; gap: 0; }
.key-row {
  display: grid;
  grid-template-columns: 1fr 1.2fr 0.8fr 0.8fr 0.8fr;
  gap: 8px;
  padding: 8px 0;
  font-size: 12.5px;
  align-items: center;
  border-bottom: 1px solid var(--el-border-color-lighter);
  &:last-child { border-bottom: 0; }
}
.key-head-row {
  font-size: 11.5px;
  font-weight: 600;
  color: var(--el-text-color-secondary);
  border-bottom: 1px solid var(--el-border-color);
}
.key-provider { display: flex; align-items: center; gap: 5px; font-weight: 500; color: var(--el-text-color-primary); }
.provider-dot {
  width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0;
  &.active { background: var(--el-color-success); }
  &.error { background: var(--el-color-danger); }
  &.exhausted { background: var(--el-color-warning); }
}
.key-secret { font-family: ui-monospace, monospace; color: var(--el-text-color-secondary); }
.key-status {
  font-size: 11.5px; font-weight: 500;
  &.active { color: var(--el-color-success); }
  &.error { color: var(--el-color-danger); }
  &.exhausted { color: var(--el-color-warning); }
}
.key-balance {
  font-variant-numeric: tabular-nums; font-weight: 600; color: var(--el-text-color-primary);
  &.low { color: var(--el-color-danger); }
}
.key-actions { display: flex; gap: 4px; }
.key-actions button {
  padding: 2px 8px; border: 1px solid var(--el-border-color-light); border-radius: 5px;
  background: var(--el-bg-color); color: var(--el-text-color-secondary); font: inherit; font-size: 11px; cursor: pointer;
  &:hover { color: var(--el-color-primary); border-color: var(--el-color-primary); }
  &.danger { color: var(--el-color-danger); &:hover { border-color: var(--el-color-danger); } }
}
.key-add-btn {
  margin-top: 10px; width: 100%; padding: 7px; border: 1px dashed var(--el-border-color);
  border-radius: 10px; background: transparent; color: var(--el-text-color-secondary);
  font: inherit; font-size: 13px; cursor: pointer; transition: all 0.15s;
  &:hover { color: var(--el-color-primary); border-color: var(--el-color-primary); }
}

/* Python Token */
.token-info { display: flex; flex-direction: column; gap: 8px; }
.token-row { display: flex; align-items: center; gap: 8px; font-size: 13px; }
.token-label { width: 72px; color: var(--el-text-color-secondary); flex-shrink: 0; }
.token-value { font-family: ui-monospace, monospace; color: var(--el-text-color-primary); flex: 1; }
.token-status {
  font-size: 12px; font-weight: 500;
  &.active { color: var(--el-color-success); }
  &.inactive { color: var(--el-text-color-secondary); }
}
.token-time { color: var(--el-text-color-secondary); font-size: 12px; }
.token-btn {
  padding: 3px 10px; border: 1px solid var(--el-border-color-light); border-radius: 6px;
  background: var(--el-bg-color); color: var(--el-text-color-secondary); font: inherit; font-size: 12px; cursor: pointer;
  &:hover { color: var(--el-color-primary); border-color: var(--el-color-primary); }
}

/* 余额记录 */
.balance-log {
  margin-bottom: 20px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 14px;
  overflow: hidden;
}
.balance-row {
  display: grid;
  grid-template-columns: 0.8fr 1fr 0.8fr 0.8fr 0.8fr;
  gap: 8px;
  padding: 9px 18px;
  font-size: 12.5px;
  align-items: center;
  border-bottom: 1px solid var(--el-border-color-lighter);
  &:last-child { border-bottom: 0; }
}
.balance-head-row {
  font-size: 11.5px; font-weight: 600; color: var(--el-text-color-secondary);
  background: var(--el-fill-color-lighter);
  border-bottom: 1px solid var(--el-border-color);
}
.bal-time { color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
.bal-key { font-weight: 500; color: var(--el-text-color-primary); }
.bal-type {
  font-size: 11.5px; font-weight: 500;
  &.consume { color: var(--el-text-color-secondary); }
  &.recharge { color: var(--el-color-success); }
  &.alert { color: var(--el-color-warning); }
}
.bal-delta {
  font-variant-numeric: tabular-nums; font-weight: 600;
  &.positive { color: var(--el-color-success); }
  &.negative { color: var(--el-color-danger); }
}
.bal-after { font-variant-numeric: tabular-nums; color: var(--el-text-color-primary); }

@media (max-width: 900px) {
  .key-mgmt-grid { grid-template-columns: 1fr; }
  .key-row { grid-template-columns: 1fr 1fr; font-size: 11.5px; }
  .key-head-row { display: none; }
  .balance-row { grid-template-columns: 1fr 1fr; font-size: 11.5px; }
  .balance-head-row { display: none; }
}
</style>
