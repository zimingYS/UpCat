<template>
  <div class="admin-page">
    <header class="page-head">
      <div>
        <h1>平台设置</h1>
        <p class="page-sub">服务健康探针、Redis 缓存管理与运行时信息</p>
      </div>
      <el-button :loading="loading" @click="refreshAll">
        <el-icon><Refresh /></el-icon>全部刷新
      </el-button>
    </header>

    <div class="settings-layout">
      <nav class="sub-menu">
        <button
          v-for="tab in tabs"
          :key="tab.key"
          type="button"
          class="sub-tab"
          :class="{ active: activeTab === tab.key }"
          @click="activeTab = tab.key"
        >
          <span class="sub-tab-title">{{ tab.title }}</span>
          <span class="sub-tab-desc">{{ tab.desc }}</span>
        </button>
      </nav>

      <div class="sub-content">
        <!-- 服务状态 -->
        <section v-if="activeTab === 'service'" class="panel">
          <div class="panel-head">
            <div>
              <h2>服务状态</h2>
              <p class="panel-tip">
                五个探针并发探测，各自独立超时；任一依赖异常只标记 degraded，不会让本页报错。
              </p>
            </div>
            <el-tag :type="health?.status === 'ok' ? 'success' : 'warning'" effect="dark">
              {{ health?.status === "ok" ? "运行正常" : "存在降级项" }}
            </el-tag>
          </div>

          <div v-loading="healthLoading" class="probe-list">
            <div v-for="probe in probes" :key="probe.name" class="probe-row">
              <div class="probe-info">
                <span class="probe-name">{{ probeLabel(probe.name) }}</span>
                <span class="probe-detail">{{ probe.detail }}</span>
              </div>
              <div class="probe-status">
                <span v-if="probe.latency_ms !== null" class="probe-latency">{{ probe.latency_ms }}ms</span>
                <el-tag :type="probeTagType(probe.status)" size="small" effect="light">
                  {{ probeText(probe.status) }}
                </el-tag>
              </div>
            </div>
            <p v-if="!probes.length" class="empty-text">暂无探针数据，点击「全部刷新」重试。</p>
          </div>
          <p v-if="health" class="checked-at">最近检查：{{ formatTime(health.checked_at) }}</p>
        </section>

        <!-- 缓存管理 -->
        <section v-else-if="activeTab === 'cache'" class="panel">
          <div class="panel-head">
            <div>
              <h2>Redis 热点缓存</h2>
              <p class="panel-tip">
                仅展示本应用前缀 <code>upcat:</code> 的键；清理动作不会影响同一实例上的其他业务。
              </p>
            </div>
            <div class="panel-actions">
              <el-button size="small" :loading="cacheLoading" @click="loadCache">刷新</el-button>
              <el-button
                size="small"
                type="danger"
                plain
                :disabled="!cache || !cache.items.length"
                @click="purge('upcat:*', '全部缓存')"
              >
                清空全部缓存
              </el-button>
            </div>
          </div>

          <el-alert
            v-if="cache && !cache.cache_available"
            type="info"
            show-icon
            :closable="false"
            title="缓存未启用"
            description="未配置 REDIS_URL 或连接失败，业务已自动降级为直连数据库，功能不受影响。"
          />

          <div v-loading="cacheLoading" class="cache-body">
            <div class="cache-groups">
              <div v-for="group in cache?.groups ?? []" :key="group.group" class="group-card">
                <div class="group-info">
                  <span class="group-name">upcat:{{ group.group }}:*</span>
                  <span class="group-meta">{{ group.count }} 个键 · {{ formatBytes(group.bytes) }}</span>
                </div>
                <el-button link type="danger" size="small" @click="purge(`upcat:${group.group}:*`, group.group)">
                  清理
                </el-button>
              </div>
              <p v-if="!cache?.groups?.length" class="empty-text">当前没有缓存键（访问大盘或职位广场后会生成）。</p>
            </div>

            <el-table v-if="cache?.items?.length" :data="cache.items" size="small" stripe>
              <el-table-column prop="key" label="键" min-width="260" />
              <el-table-column label="剩余 TTL" width="110">
                <template #default="{ row }">{{ row.ttl < 0 ? "永久" : `${row.ttl}s` }}</template>
              </el-table-column>
              <el-table-column label="体积" width="100">
                <template #default="{ row }">{{ formatBytes(row.bytes) }}</template>
              </el-table-column>
            </el-table>
            <p v-if="cache?.items?.length" class="cache-total">
              合计 {{ cache.items.length }} 个键 · {{ formatBytes(cache.total_bytes) }}
            </p>
          </div>
        </section>

        <!-- 系统信息 -->
        <section v-else class="panel">
          <div class="panel-head">
            <div>
              <h2>系统信息</h2>
              <p class="panel-tip">版本、依赖与运行时状态，全部取自后端实时查询。</p>
            </div>
            <el-button size="small" :loading="infoLoading" @click="loadInfo">刷新</el-button>
          </div>

          <div v-loading="infoLoading" class="info-grid">
            <article v-for="item in infoItems" :key="item.label" class="info-card">
              <span class="info-label">{{ item.label }}</span>
              <span class="info-value" :class="{ mono: item.mono }">{{ item.value }}</span>
            </article>
          </div>
        </section>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import { Refresh } from "@element-plus/icons-vue";
import {
  opsApi,
  type AdminHealth,
  type CacheKeysResponse,
  type ProbeItem,
  type SystemInfo
} from "@/api/admin/ops.ts";

interface TabItem {
  key: "service" | "cache" | "info";
  title: string;
  desc: string;
}

const tabs: TabItem[] = [
  { key: "service", title: "服务状态", desc: "各依赖健康与延迟" },
  { key: "cache", title: "缓存管理", desc: "热点键与清理" },
  { key: "info", title: "系统信息", desc: "版本与运行时" }
];

const activeTab = ref<TabItem["key"]>("service");
const loading = ref(false);
const healthLoading = ref(false);
const cacheLoading = ref(false);
const infoLoading = ref(false);

const health = ref<AdminHealth | null>(null);
const cache = ref<CacheKeysResponse | null>(null);
const info = ref<SystemInfo | null>(null);

const probes = computed<ProbeItem[]>(() => health.value?.probes ?? []);

const probeLabel = (name: string): string =>
  ({
    rust_api: "Rust API",
    postgresql: "PostgreSQL",
    redis: "Redis",
    embedding: "向量服务（Embedding）",
    ai_service: "AI 服务（Python）",
    ai_engine: "模型上游（DeepSeek）"
  })[name] ?? name;

const probeText = (status: string): string =>
  ({ ok: "正常", degraded: "降级", down: "异常", disabled: "未启用" })[status] ?? status;

const probeTagType = (status: string): "success" | "warning" | "danger" | "info" =>
  status === "ok" ? "success" : status === "down" ? "danger" : status === "degraded" ? "warning" : "info";

const formatTime = (value: string | null): string => {
  if (!value) return "—";
  return value.replace("T", " ").slice(0, 19);
};

const formatBytes = (bytes: number): string => {
  if (!bytes) return "0 B";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(2)} MB`;
};

const formatUptime = (seconds: number): string => {
  if (seconds < 60) return `${seconds} 秒`;
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${minutes} 分 ${seconds % 60} 秒`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours} 小时 ${minutes % 60} 分`;
  return `${Math.floor(hours / 24)} 天 ${hours % 24} 小时`;
};

const infoItems = computed(() => {
  const data = info.value;
  if (!data) return [];
  return [
    { label: "服务", value: data.service, mono: true },
    { label: "版本", value: `v${data.version}`, mono: true },
    { label: "环境", value: data.env, mono: true },
    { label: "运行时长", value: formatUptime(data.uptime_seconds), mono: false },
    { label: "启动时间", value: formatTime(data.started_at), mono: false },
    { label: "进程 ID", value: String(data.pid), mono: true },
    { label: "PostgreSQL", value: data.database_version ?? "未连接", mono: true },
    { label: "Redis", value: data.redis_version ?? (data.cache_enabled ? "已配置" : "未启用"), mono: true },
    { label: "缓存 TTL", value: data.cache_enabled ? `${data.cache_ttl_seconds}s` : "未启用", mono: false },
    { label: "实时连接", value: `${data.ws_subscribers} 个 WebSocket`, mono: false },
    { label: "AI 引擎", value: data.ai_configured ? "已配置" : "未配置（走关键词兜底）", mono: false },
    { label: "Embedding 模型", value: data.ai_embedding_model || "—", mono: true },
    { label: "Chat 模型", value: data.ai_chat_model || "—", mono: true },
    { label: "入库 Worker", value: data.ingestion_worker_enabled ? "已启动" : "未启动", mono: false }
  ];
});

const loadHealth = async (): Promise<void> => {
  healthLoading.value = true;
  try {
    health.value = await opsApi.health();
  } finally {
    healthLoading.value = false;
  }
};

const loadCache = async (): Promise<void> => {
  cacheLoading.value = true;
  try {
    cache.value = await opsApi.cacheKeys({ pattern: "upcat:*", limit: 200 });
  } finally {
    cacheLoading.value = false;
  }
};

const loadInfo = async (): Promise<void> => {
  infoLoading.value = true;
  try {
    info.value = await opsApi.systemInfo();
  } finally {
    infoLoading.value = false;
  }
};

const refreshAll = async (): Promise<void> => {
  loading.value = true;
  try {
    await Promise.all([loadHealth(), loadCache(), loadInfo()]);
  } finally {
    loading.value = false;
  }
};

const purge = async (pattern: string, label: string): Promise<void> => {
  try {
    await ElMessageBox.confirm(
      `将清理 ${label}（${pattern}），业务会自动回源数据库重建，确定继续？`,
      "清理缓存",
      { type: "warning", confirmButtonText: "清理", cancelButtonText: "取消" }
    );
  } catch {
    return;
  }
  const result = await opsApi.purgeCache(pattern);
  ElMessage.success(`已清理 ${result.deleted} 个键`);
  await loadCache();
};

onMounted(async () => {
  await refreshAll();
});
</script>

<style lang="scss" scoped>
.admin-page { display: flex; flex-direction: column; gap: 12px; }
.page-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; h1 { margin: 0; font-size: 22px; font-weight: 700; color: var(--el-text-color-primary); } .page-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.settings-layout { display: grid; grid-template-columns: 220px 1fr; gap: 12px; align-items: start; }
.sub-menu { display: flex; flex-direction: column; gap: 6px; padding: 10px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; }
.sub-tab { display: flex; flex-direction: column; gap: 2px; padding: 10px 12px; text-align: left; background: transparent; border: 1px solid transparent; border-radius: 10px; cursor: pointer; transition: background 0.15s, border-color 0.15s; &:hover { background: var(--el-fill-color-light); } &.active { background: var(--el-color-primary-light-9); border-color: var(--el-color-primary-light-7); } }
.sub-tab-title { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.sub-tab-desc { font-size: 12px; color: var(--el-text-color-secondary); }
.sub-content { min-width: 0; }
.panel { display: flex; flex-direction: column; gap: 14px; padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; }
.panel-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h2 { margin: 0; font-size: 16px; font-weight: 700; color: var(--el-text-color-primary); } }
.panel-tip { margin: 6px 0 0; font-size: 12px; line-height: 1.6; color: var(--el-text-color-secondary); code { padding: 1px 4px; background: var(--el-fill-color); border-radius: 4px; } }
.panel-actions { display: flex; gap: 8px; }
.probe-list { display: flex; flex-direction: column; gap: 8px; }
.probe-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 12px 14px; background: var(--el-fill-color-lighter); border-radius: 12px; }
.probe-info { display: flex; flex-direction: column; gap: 3px; min-width: 0; }
.probe-name { font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }
.probe-detail { font-size: 12px; color: var(--el-text-color-secondary); }
.probe-status { display: flex; align-items: center; gap: 10px; flex: none; }
.probe-latency { font-size: 12px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
.checked-at { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); }
.empty-text { margin: 8px 2px; font-size: 12px; color: var(--el-text-color-secondary); }
.cache-body { display: flex; flex-direction: column; gap: 12px; }
.cache-groups { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 10px; }
.group-card { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 12px 14px; background: var(--el-fill-color-lighter); border-radius: 12px; }
.group-info { display: flex; flex-direction: column; gap: 3px; min-width: 0; }
.group-name { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; color: var(--el-color-primary); }
.group-meta { font-size: 12px; color: var(--el-text-color-secondary); }
.cache-total { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); }
.info-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 10px; }
.info-card { display: flex; flex-direction: column; gap: 4px; padding: 12px 14px; background: var(--el-fill-color-lighter); border-radius: 12px; }
.info-label { font-size: 12px; color: var(--el-text-color-secondary); }
.info-value { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); word-break: break-all; &.mono { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 13px; } }
</style>
