<template>
  <div class="trace-card" :class="{ open, playing: isRunning }">
    <div class="trace-bar">
      <button type="button" class="bar-main" @click="open = !open">
        <span class="bar-icon" aria-hidden="true">
          <el-icon><Share /></el-icon>
        </span>
        <span class="bar-text">
          <b>{{ $t("views.ai.studio.en") }}</b>
          <small>{{ nodeCountText }}</small>
        </span>
        <em v-if="isRunning" class="live">
          <i /><i /><i />
          <span>{{ replaying ? $t("views.ai.studio.trace.replaying") : $t("views.ai.studio.trace.searching") }}</span>
        </em>
        <el-icon class="chevron" :class="{ flip: open }"><ArrowDown /></el-icon>
      </button>
      <button
        type="button"
        class="bar-action"
        :disabled="isRunning || !trace.nodes.length"
        :title="$t('views.ai.studio.trace.replayHint')"
        @click.stop="replay"
      >
        <el-icon><RefreshRight /></el-icon>
        <span>{{ $t("views.ai.studio.trace.replay") }}</span>
      </button>
    </div>

    <el-collapse-transition>
      <div v-show="open" class="trace-body">
        <div class="trace-grid">
          <!-- 左：G6 拓扑（节点逐个点亮 + 扫描光带） -->
          <div class="graph-wrap">
            <button type="button" class="graph-toggle" @click="graphOpen = !graphOpen">
              <span>{{ $t("views.ai.studio.trace.graphTitle") }}</span>
              <el-icon class="chevron" :class="{ flip: graphOpen }"><ArrowDown /></el-icon>
            </button>
            <el-collapse-transition>
              <div v-show="graphOpen" class="graph-inner">
                <p class="panel-label" v-if="currentLabel">
                  <small>{{ currentLabel }}</small>
                </p>
                <TraceGraph :nodes="shown" :running="isRunning" :active="activeId" :intent="props.trace.intent || ''" :height="280" />
              </div>
            </el-collapse-transition>
          </div>

          <!-- 右：执行轨迹（前一条落定，下一条点亮） -->
          <div class="timeline-wrap">
            <p class="panel-label">
              {{ $t("views.ai.studio.trace.timelineTitle") }}
              <small v-if="shown.length">{{ progressText }}</small>
            </p>
            <div v-if="!shown.length" class="thinking">
              <span class="dots"><i /><i /><i /></span>
              <span>{{ $t("views.ai.studio.trace.thinking") }}</span>
            </div>
            <ol v-else class="nodes">
              <!-- 工具链首项：本次命中的 Agent（升学规划 / 院校库 / 就业辅导…），
                   它的入口卡只在真的走到该 Agent 时出现，替换原来的常驻按钮 -->
              <li v-if="agentLabel" class="node agent">
                <span class="dot end" aria-hidden="true">
                  <el-icon><Opportunity /></el-icon>
                </span>
                <div class="node-main">
                  <p class="node-title">
                    <b>{{ agentLabel }}</b>
                    <em class="node-status tool">{{ $t("views.ai.studio.trace.toolchain") }}</em>
                  </p>
                  <div v-if="agentLinks.length" class="tool-links">
                    <button
                      v-for="link in agentLinks"
                      :key="link.path"
                      type="button"
                      @click="emit('navigate', link.path)"
                    >
                      {{ link.label }}
                      <el-icon><ArrowRight /></el-icon>
                    </button>
                  </div>
                </div>
              </li>
              <li v-for="node in shown" :key="node.node" class="node" :class="node.status">
                <span class="dot" :class="node.status" aria-hidden="true">
                  <el-icon v-if="node.status === 'end'"><Check /></el-icon>
                  <el-icon v-else-if="node.status === 'error'"><Close /></el-icon>
                </span>
                <div class="node-main">
                  <p class="node-title">
                    <b>{{ node.label }}</b>
                    <em class="node-status" :class="node.status">{{ statusText(node.status) }}</em>
                  </p>
                  <small v-if="detailText(node)" class="node-detail">{{ detailText(node) }}</small>
                  <!-- 院校库节点：同时充当检索结果卡片（只在真实命中时出现） -->
                  <div v-if="node.node === 'school_search' && schoolHits.length" class="tool-result">
                    <p class="tool-result-head">
                      <el-icon><School /></el-icon>
                      <b>{{ $t("views.ai.studio.trace.schoolHits", { n: schoolHits.length }) }}</b>
                    </p>
                    <div v-for="(school, index) in schoolHits.slice(0, 2)" :key="`${node.node}-sch-${index}`" class="tool-school">
                      <b>{{ school.title }}</b>
                      <span v-if="school.level" class="lv">{{ levelLabel(school.level) }}</span>
                      <small v-if="school.min_rank != null">{{ $t("views.ai.studio.trace.rank", { n: school.min_rank }) }}</small>
                      <small v-else-if="school.latest_min_score != null">{{ school.latest_min_score }}</small>
                    </div>
                    <button type="button" class="tool-result-more" @click="sourcesOpen = true">
                      {{ $t("views.ai.studio.trace.viewSources") }}
                      <el-icon><ArrowRight /></el-icon>
                    </button>
                  </div>
                  <span v-if="node.status === 'start'" class="node-scan" aria-hidden="true" />
                </div>
                <small v-if="node.elapsed_ms != null" class="node-time">{{ seconds(node.elapsed_ms) }}</small>
              </li>
            </ol>
            <p v-if="isRunning && shown.length" class="generating">
              <span class="dots"><i /><i /><i /></span>
              {{ $t("views.ai.studio.trace.generating") }}
            </p>
          </div>
        </div>

        <!-- 检索来源触发行：点击弹出抽屉看全部来源明细（知识库 / 院校库 / 联网） -->
        <button
          v-if="trace.citations.length"
          type="button"
          class="evidence-trigger"
          @click="sourcesOpen = true"
        >
          <el-icon><Coin /></el-icon>
          <b>{{ $t("views.ai.studio.sourcesButton", { n: trace.citations.length }) }}</b>
          <small>{{ countParts.join(" · ") }}</small>
          <span class="trigger-hint">{{ $t("views.ai.studio.trace.sourcesHint") }}</span>
          <el-icon class="chevron"><ArrowRight /></el-icon>
        </button>
      </div>
    </el-collapse-transition>

    <!-- 检索来源抽屉：结构化明细（片段相似度 / 院校位次分数 / 网页直达链接） -->
    <el-drawer v-model="sourcesOpen" size="460px" :title="$t('views.ai.studio.sourcesDrawerTitle')">
      <div class="sources-body">
        <template v-for="(item, index) in trace.citations" :key="item.chunk_id ?? item.school_id ?? item.url ?? index">
          <!-- 联网网页：直达原文 -->
          <a
            v-if="item.category === 'web' && item.url"
            class="citation web"
            :href="item.url"
            target="_blank"
            rel="noopener noreferrer"
          >
            <span class="site-chip">
              <el-icon><Search /></el-icon>
              {{ item.site || hostOf(item.url) }}
            </span>
            <span class="citation-main">
              <b class="citation-title">{{ item.title }}</b>
              <p>{{ item.snippet }}</p>
            </span>
            <el-icon class="citation-arrow"><TopRight /></el-icon>
          </a>
          <!-- 院校库命中：层级徽标 + 位次/分数事实 -->
          <div v-else-if="item.category === 'school'" class="citation school">
            <span class="site-chip school-chip">
              <el-icon><School /></el-icon>
              {{ levelLabel(item.level) }}
            </span>
            <span class="citation-main">
              <b class="citation-title">{{ item.title }}</b>
              <small v-if="item.province">{{ item.province }}<template v-if="item.city"> · {{ item.city }}</template></small>
              <p>{{ item.snippet }}</p>
            </span>
            <span class="score">
              <i class="score-bar" :style="{ width: scorePercent(item) + '%' }" />
              <b>{{ scorePercent(item) }}%</b>
            </span>
          </div>
          <!-- 岗位匹配命中：匹配分 + 命中/待补技能 -->
          <div v-else-if="item.category === 'job'" class="citation job">
            <span class="site-chip job-chip">
              <el-icon><Briefcase /></el-icon>
              {{ item.match_score ?? "—" }}%
            </span>
            <span class="citation-main">
              <b class="citation-title">{{ item.title }}</b>
              <small v-if="item.salary || item.location">
                <template v-if="item.location">{{ item.location }}</template>
                <template v-if="item.location && item.salary"> · </template>
                <template v-if="item.salary">{{ item.salary }}</template>
              </small>
              <p>
                命中：{{ (item.hit_skills ?? []).join("、") || "—" }}
                <template v-if="(item.missing_skills ?? []).length"> · 待补：{{ (item.missing_skills ?? []).join("、") }}</template>
              </p>
            </span>
            <button type="button" class="citation-go" @click="emit('navigate', '/jobs')">
              <el-icon><ArrowRight /></el-icon>
            </button>
          </div>
          <!-- 个人档案：画像字段作为一层"属于你的事实" -->
          <div v-else-if="item.category === 'profile'" class="citation profile">
            <span class="site-chip profile-chip">
              <el-icon><User /></el-icon>
              {{ $t("views.ai.studio.sourcesProfileTag") }}
            </span>
            <span class="citation-main">
              <b class="citation-title">{{ item.title }}</b>
              <small v-if="item.major || item.grade">
                <template v-if="item.major">{{ item.major }}</template>
                <template v-if="item.major && item.grade"> · </template>
                <template v-if="item.grade">{{ item.grade }} 级</template>
              </small>
              <p>{{ item.snippet }}</p>
              <div v-if="(item.skills ?? []).length" class="skill-chips">
                <span v-for="skill in item.skills ?? []" :key="skill">{{ skill }}</span>
              </div>
            </span>
          </div>
          <!-- 知识库片段：点击打开溯源抽屉 -->
          <button v-else type="button" class="citation" @click="emit('open', item)">
            <span class="score">
              <i class="score-bar" :style="{ width: scorePercent(item) + '%' }" />
              <b>{{ scorePercent(item) }}%</b>
            </span>
            <span class="citation-main">
              <b class="citation-title">{{ item.title }}</b>
              <small v-if="item.heading_path">{{ item.heading_path }}</small>
              <p>{{ item.snippet }}</p>
            </span>
            <el-icon class="citation-arrow"><ArrowRight /></el-icon>
          </button>
        </template>
      </div>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { ArrowDown, ArrowRight, Briefcase, Check, Close, Coin, Opportunity, RefreshRight, School, Search, Share, TopRight, User } from "@element-plus/icons-vue";
import type { ChatCitation, ChatTrace, TraceNode } from "@/api/ai.ts";
import TraceGraph from "./TraceGraph.vue";

const props = defineProps<{
  trace: ChatTrace;
  /** 流是否还在跑（真实事件尚未收尾） */
  running: boolean;
  /** 历史消息：节点直接展示终态，不按节拍重播动画 */
  instant?: boolean;
}>();
const emit = defineEmits<{ open: [citation: ChatCitation]; settled: []; navigate: [path: string] }>();

const { t } = useI18n();
const open = ref(false);
const graphOpen = ref(false);
/** 检索来源抽屉 */
const sourcesOpen = ref(false);

/** 展示列表：一次只让一条"执行中"，前一条落定后下一条才点亮 */
const shown = ref<TraceNode[]>([]);
/** 待揭示队列（每节点一条，保持首次到达顺序） */
let queue: TraceNode[] = [];
const seen = new Set<string>();
/** 是否正在按节拍播放（实时推进或回放） */
const playing = ref(false);
/** 是否处于"用户点回放"模式（与实时流区分，结束时不重复通知打字机） */
const replaying = ref(false);
/** settled 只通知一次：它负责放行打字机 */
let settledSent = false;

const TICK_MS = 380;

/** 后端节点通常几十毫秒跑完；这里按固定节拍揭示，让思考过程真正「被看见」 */
let ticker: number | null = null;

const latestOf = (node: string): TraceNode | undefined => {
  for (let i = props.trace.nodes.length - 1; i >= 0; i -= 1) {
    if (props.trace.nodes[i]?.node === node) return props.trace.nodes[i];
  }
  return undefined;
};

const statusText = (status: TraceNode["status"]): string => {
  if (status === "error") return t("views.ai.studio.trace.failed");
  if (status === "start") return t("views.ai.studio.trace.running");
  return t("views.ai.studio.trace.done");
};

const seconds = (ms?: number): string => {
  if (ms == null) return "";
  return ms >= 1000 ? `${(ms / 1000).toFixed(1)}s` : `${ms}ms`;
};

const scorePercent = (item: ChatCitation): number => {
  const score = typeof item.score === "number" ? item.score : 0;
  return Math.max(0, Math.min(100, Math.round(score * 100)));
};

/** 知识库片段数 / 院校库数 / 岗位命中数 / 档案卡数 / 联网网页数（触发行上的分类计数） */
const PERSONAL_CATEGORIES = ["profile", "job"];
const kbCount = computed(
  () => props.trace.citations.filter((item) => item.category !== "web" && item.category !== "school" && !PERSONAL_CATEGORIES.includes(item.category ?? "")).length
);
const schoolCount = computed(() => props.trace.citations.filter((item) => item.category === "school").length);
const jobCount = computed(() => props.trace.citations.filter((item) => item.category === "job").length);
const profileCount = computed(() => props.trace.citations.filter((item) => item.category === "profile").length);
const webCount = computed(() => props.trace.citations.filter((item) => item.category === "web").length);

/** 触发行上的分类计数：只显示真实命中的来源类别 */
const countParts = computed(() => {
  const parts: string[] = [];
  if (kbCount.value) parts.push(`${kbCount.value} KB`);
  if (schoolCount.value) parts.push(`${schoolCount.value} 校`);
  if (jobCount.value) parts.push(`${jobCount.value} 岗`);
  if (profileCount.value) parts.push(`${profileCount.value} 档`);
  if (webCount.value) parts.push(`${webCount.value} web`);
  return parts;
});

/** 院校层次入库枚举 → 展示名（与后端 LEVEL_LABELS 对齐） */
const LEVEL_LABELS: Record<string, string> = {
  "985": "985",
  "211": "211",
  double_first_class: "双一流",
  undergraduate: "本科",
  vocational: "专科",
  overseas: "海外"
};
const levelLabel = (level?: string): string => (level ? LEVEL_LABELS[level] ?? level : "");

/** 意图 → Agent 显示名：优先 meta 帧的 intent，运行中回退 router 节点 detail.route */
const AGENT_KEYS = ["study", "school", "career", "general", "chitchat", "job", "profile"] as const;
const intentOf = computed(() => {
  if (props.trace.intent) return props.trace.intent;
  const route = latestOf("router")?.detail?.route;
  return typeof route === "string" ? route : "";
});
const agentName = computed(() => {
  const intent = intentOf.value;
  return (AGENT_KEYS as readonly string[]).includes(intent)
    ? t(`views.ai.studio.agents.${intent}`)
    : t("views.ai.studio.en");
});

/** 工具链行只在意图明确时出现（历史消息同样能还原） */
const agentLabel = computed(() => (intentOf.value ? agentName.value : ""));

/** Agent 入口卡：随意图出现，替代原先挂在回答下方的常驻按钮。
    优先用后端 meta 帧下发的 actions（注册表驱动），没有时回退本表（历史消息）。 */
const AGENT_LINKS: Record<string, { path: string; key: string }[]> = {
  study: [
    { path: "/plan", key: "views.ai.studio.actions.plan" },
    { path: "/direction", key: "views.ai.studio.actions.direction" }
  ],
  school: [
    { path: "/schools", key: "views.ai.studio.actions.schools" },
    { path: "/plan", key: "views.ai.studio.actions.plan" }
  ],
  career: [
    { path: "/jobs", key: "views.ai.studio.actions.jobs" },
    { path: "/resume", key: "views.ai.studio.actions.resume" },
    { path: "/interview", key: "views.ai.studio.actions.interview" }
  ],
  job: [
    { path: "/jobs", key: "views.ai.studio.actions.jobs" },
    { path: "/resume", key: "views.ai.studio.actions.resume" }
  ],
  profile: [
    { path: "/profile", key: "views.ai.studio.actions.profile" },
    { path: "/resume", key: "views.ai.studio.actions.resume" }
  ]
};
const agentLinks = computed(() => {
  const fromMeta = props.trace.actions ?? [];
  if (fromMeta.length) {
    return fromMeta.map((item) => ({ path: item.path, label: t(item.label_key) }));
  }
  return (AGENT_LINKS[intentOf.value] ?? []).map((item) => ({ path: item.path, label: t(item.key) }));
});

/** 院校库命中：学校节点卡与来源抽屉共用这份数据 */
const schoolHits = computed(() => props.trace.citations.filter((item) => item.category === "school"));

/** 从 URL 提取展示域名（site 缺失时兜底） */
const hostOf = (url: string): string => {
  try {
    return new URL(url).hostname.replace(/^www\./, "");
  } catch {
    return "";
  }
};

/** 搜索后端上报的是引擎代号，展示成用户看得懂的名字 */
const ENGINE_LABELS: Record<string, string> = {
  doubao: "火山豆包",
  so360: "360搜索",
  sogou: "搜狗",
  baidu: "百度",
  bing: "Bing",
};

const engineText = (provider: string): string =>
  provider
    .split("+")
    .map((name) => ENGINE_LABELS[name] ?? name)
    .join("+");

/** router 展示 route+reason，检索展示 mode+hits，联网展示 provider+hits */
const detailText = (node: TraceNode): string => {
  const detail = node.detail;
  if (!detail) return "";
  const parts: string[] = [];
  if (detail.route) parts.push(`${t("views.ai.studio.trace.intent")}=${detail.route}`);
  if (detail.reason) parts.push(detail.reason);
  if (detail.mode) parts.push(`${t("views.ai.studio.trace.mode")}=${detail.mode}`);
  if (detail.provider) parts.push(engineText(detail.provider));
  if (detail.hits != null) parts.push(t("views.ai.studio.trace.hits", { n: detail.hits }));
  // 工具失败但对话继续：标出「降级」，让用户知道这条来源不完整
  if (detail.degraded) parts.push(t("views.ai.studio.trace.degraded"));
  return parts.join(" · ");
};

const isRunning = computed(() => props.running || replaying.value);

/** 顶栏副标题：运行中显示当前步骤（数字不再跳动），跑完显示总节点数与总耗时 */
const totalElapsed = computed(() => {
  const ms = props.trace.nodes.reduce((acc, node) => acc + (node.elapsed_ms ?? 0), 0);
  return seconds(ms);
});

const nodeCountText = computed(() => {
  if (isRunning.value) {
    const label = currentLabel.value;
    return label
      ? t("views.ai.studio.trace.nodeRunning", { label })
      : t("views.ai.studio.trace.nodeRunningFallback");
  }
  const n = props.trace.nodes.length;
  const time = totalElapsed.value;
  return time
    ? t("views.ai.studio.trace.nodeCountWithTime", { n, time })
    : t("views.ai.studio.trace.nodeCount", { n });
});

const currentLabel = computed(() => {
  for (let i = shown.value.length - 1; i >= 0; i -= 1) {
    const item = shown.value[i];
    if (item && item.status === "start") return item.label;
  }
  return "";
});

const activeId = computed(() => {
  for (let i = shown.value.length - 1; i >= 0; i -= 1) {
    const item = shown.value[i];
    if (item && item.status === "start") return item.node;
  }
  return "";
});

const progressText = computed(() => {
  const done = shown.value.filter((node) => node.status !== "start").length;
  return `${done}/${shown.value.length}`;
});

/** 把展示中的这条落定为真实终态（error 保留红色，其余按完成处理） */
const settleNode = (node: TraceNode) => {
  if (node.status !== "start") return;
  const real = latestOf(node.node);
  node.status = real && real.status !== "start" ? real.status : "end";
  node.elapsed_ms = real?.elapsed_ms ?? node.elapsed_ms;
  node.detail = real?.detail ?? node.detail;
};

/** 整段播放结束：落定最后一条，放行打字机 */
const settle = () => {
  const last = shown.value[shown.value.length - 1];
  if (last) settleNode(last);
  playing.value = false;
  replaying.value = false;
  if (!settledSent) {
    settledSent = true;
    emit("settled");
  }
};

/** 一拍：有下一条 → 先落定当前条再点亮下一条；没有且流已结束 → 收尾 */
const tick = () => {
  if (!playing.value) return;
  const next = queue.shift();
  if (!next) {
    // 队列空：实时流还在跑就等下一拍，否则（流结束/回放到头）收尾
    if (replaying.value || !props.running) settle();
    return;
  }
  const last = shown.value[shown.value.length - 1];
  if (last) settleNode(last);
  shown.value.push({ ...next, status: "start", elapsed_ms: undefined });
  if (!queue.length && (replaying.value || !props.running)) {
    // 最后一拍留一点呼吸时间，再落定为完成
    window.setTimeout(() => {
      if (!queue.length && playing.value) settle();
    }, TICK_MS + 120);
  }
};

/** 消费新的节点事件：同一节点只入列一次；空场时首条立即上屏 */
const enqueue = () => {
  for (const node of props.trace.nodes) {
    if (seen.has(node.node)) continue;
    seen.add(node.node);
    queue.push({ ...node });
  }
  if (!shown.value.length && queue.length) {
    const first = queue.shift();
    if (first) shown.value.push({ ...first, status: "start", elapsed_ms: undefined });
  }
};

const startTicker = () => {
  if (ticker === null) ticker = window.setInterval(tick, TICK_MS);
};

const stopTicker = () => {
  if (ticker !== null) {
    window.clearInterval(ticker);
    ticker = null;
  }
};

/** 回放本次执行过程：清空展示，按原节点顺序重新逐个点亮 */
const replay = () => {
  if (isRunning.value) return;
  stopTicker();
  shown.value = [];
  queue = [];
  seen.clear();
  open.value = true;
  replaying.value = true;
  playing.value = true;
  enqueue();
  startTicker();
};

/** 历史回显：节点直接以终态铺开，不按节拍重播（回放按钮仍可用） */
const primeInstant = (): boolean => {
  if (!props.instant) return false;
  if (shown.value.length) return true;
  shown.value = props.trace.nodes.map((node) => ({
    ...node,
    status: node.status === "start" ? "end" : node.status
  }));
  props.trace.nodes.forEach((node) => seen.add(node.node));
  queue = [];
  playing.value = false;
  return true;
};

watch(
  () => props.trace.nodes.length,
  () => {
    if (primeInstant()) return;
    enqueue();
    if (!playing.value && queue.length) {
      playing.value = true;
      startTicker();
    }
  },
  { immediate: true }
);

watch(
  () => props.running,
  (running) => {
    if (running) {
      // 默认收起：只在顶栏显示运行中的动效，用户想看过程再手动展开
      if (!playing.value) {
        playing.value = true;
        startTicker();
      }
      return;
    }
    // 流结束：队列里剩下的按节拍播完再收尾
    if (!queue.length && playing.value && !replaying.value) {
      window.setTimeout(() => {
        if (!queue.length && playing.value) settle();
      }, TICK_MS + 120);
    }
  },
  { immediate: true }
);

onMounted(() => {
  if (!primeInstant()) startTicker();
});

onBeforeUnmount(() => {
  stopTicker();
});
</script>

<style lang="scss" scoped>
.trace-card {
  margin: 0 0 8px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent);
  border-radius: 18px;
  background: color-mix(in srgb, var(--el-bg-color) 78%, transparent);
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.04), 0 10px 30px -18px rgba(16, 24, 40, 0.25);
  backdrop-filter: saturate(180%) blur(16px);
  overflow: hidden;
  font-size: 13px;
  width: 100%;
}

.trace-bar {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 10px 8px 6px;
}

.bar-main {
  display: flex;
  align-items: center;
  gap: 10px;
  flex: 1;
  min-width: 0;
  padding: 4px 6px;
  border: 0;
  border-radius: 12px;
  background: transparent;
  color: inherit;
  font: inherit;
  cursor: pointer;
  text-align: left;
  transition: background 0.2s ease;

  &:hover {
    background: color-mix(in srgb, var(--el-fill-color-light) 70%, transparent);
  }
  &:hover .bar-text b { color: var(--el-color-primary); }
}

.bar-icon {
  display: grid;
  place-items: center;
  width: 26px;
  height: 26px;
  flex: none;
  border-radius: 9px;
  color: var(--el-color-primary);
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
}

.bar-text {
  flex: 1;
  min-width: 0;

  b { display: block; font-size: 13px; font-weight: 600; transition: color 0.2s ease; }
  small { display: block; color: var(--el-text-color-secondary); font-size: 11.5px; }
}

.live {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  flex: none;
  font-style: normal;
  font-size: 12px;
  color: var(--el-color-primary);
  padding: 3px 9px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);

  i {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--el-color-primary);
    animation: bounce 1.1s ease-in-out infinite;
  }
  i:nth-child(2) { animation-delay: 0.15s; }
  i:nth-child(3) { animation-delay: 0.3s; }
  span { margin-left: 2px; }
}

.chevron { flex: none; color: var(--el-text-color-secondary); transition: transform 0.25s ease; }
.chevron.flip { transform: rotate(180deg); }

.bar-action {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  flex: none;
  height: 26px;
  padding: 0 10px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);
  border-radius: 999px;
  background: color-mix(in srgb, var(--el-bg-color) 70%, transparent);
  color: var(--el-text-color-secondary);
  font: inherit;
  font-size: 11.5px;
  cursor: pointer;
  transition: color 0.2s ease, border-color 0.2s ease, background 0.2s ease;

  &:hover:not(:disabled) {
    color: var(--el-color-primary);
    border-color: color-mix(in srgb, var(--el-color-primary) 45%, transparent);
    background: color-mix(in srgb, var(--el-color-primary) 7%, transparent);
  }
  &:disabled { opacity: 0.45; cursor: default; }
}

.trace-body {
  padding: 2px 14px 14px;
  border-top: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
}

.trace-grid {
  display: grid;
  grid-template-columns: minmax(260px, 1.1fr) minmax(220px, 1fr);
  gap: 12px;
  padding-top: 10px;
}

.panel-label {
  display: flex;
  align-items: baseline;
  gap: 8px;
  margin: 0 0 6px;
  font-size: 11.5px;
  font-weight: 600;
  letter-spacing: 0.02em;
  color: var(--el-text-color-secondary);

  small { font-weight: 500; color: var(--el-color-primary); }
}

.graph-wrap { min-width: 0; }

.graph-toggle {
  display: flex;
  align-items: center;
  gap: 6px;
  width: 100%;
  padding: 6px 10px;
  border: 0;
  border-radius: 10px;
  background: color-mix(in srgb, var(--el-fill-color-light) 60%, transparent);
  font: inherit;
  font-size: 12px;
  font-weight: 600;
  color: var(--el-text-color-secondary);
  cursor: pointer;
  transition: background 0.2s ease, color 0.2s ease;
  margin-bottom: 8px;

  &:hover { color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); }
  .chevron { margin-left: auto; transition: transform 0.25s ease; }
  .chevron.flip { transform: rotate(180deg); }
}

.graph-inner { padding: 4px 0; }

.timeline-wrap { min-width: 0; }

.thinking {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 26px 4px;
  color: var(--el-text-color-secondary);
  font-size: 12.5px;
}

.dots {
  display: inline-flex;
  gap: 4px;

  i {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--el-color-primary);
    animation: bounce 1.1s ease-in-out infinite;
  }
  i:nth-child(2) { animation-delay: 0.15s; }
  i:nth-child(3) { animation-delay: 0.3s; }
}

.nodes {
  margin: 0;
  padding: 0;
  list-style: none;
  max-height: 168px;
  overflow: auto;
}

.node {
  position: relative;
  display: flex;
  align-items: flex-start;
  gap: 9px;
  padding: 6px 6px 6px 4px;
  border-radius: 9px;
  animation: node-in 0.32s cubic-bezier(0.22, 1, 0.36, 1) both;
  transition: background 0.3s ease;

  & + .node { margin-top: 1px; }
  &.start { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); }
}

.dot {
  display: grid;
  place-items: center;
  width: 17px;
  height: 17px;
  margin-top: 1px;
  border-radius: 50%;
  flex: none;
  font-size: 10px;
  transition: background 0.3s ease, color 0.3s ease;

  &.end { background: color-mix(in srgb, var(--el-color-success) 15%, transparent); color: var(--el-color-success); }
  &.start { background: color-mix(in srgb, var(--el-color-primary) 15%, transparent); color: var(--el-color-primary); }
  &.error { background: color-mix(in srgb, var(--el-color-danger) 15%, transparent); color: var(--el-color-danger); }

  &.start::after {
    content: "";
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--el-color-primary);
    box-shadow: 0 0 0 0 color-mix(in srgb, var(--el-color-primary) 55%, transparent);
    animation: pulse-ring 1.4s ease-out infinite;
  }
}

.node-main { flex: 1; min-width: 0; position: relative; }

.node-title {
  margin: 0;
  display: flex;
  align-items: baseline;
  gap: 6px;

  b { font-weight: 600; font-size: 12.5px; }
}

.node-status {
  font-style: normal;
  font-size: 11px;
  padding: 1px 6px;
  border-radius: 999px;

  &.end { color: var(--el-color-success); background: color-mix(in srgb, var(--el-color-success) 10%, transparent); }
  &.start { color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); }
  &.error { color: var(--el-color-danger); background: color-mix(in srgb, var(--el-color-danger) 10%, transparent); }
}

.node-detail {
  display: block;
  margin-top: 2px;
  font-size: 11.5px;
  line-height: 1.5;
  color: var(--el-text-color-secondary);
  word-break: break-all;
}

/* 工具链首项：Agent 身份 + 随意图出现的入口卡 */
.node-status.tool {
  color: var(--el-color-primary);
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
}

.node.agent .node-main { padding-bottom: 2px; }

.tool-links {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 5px;

  button {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    height: 24px;
    padding: 0 9px;
    border: 1px solid color-mix(in srgb, var(--el-color-primary) 30%, transparent);
    border-radius: 999px;
    background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
    color: var(--el-color-primary);
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
    transition: background 0.2s ease, border-color 0.2s ease;

    .el-icon { font-size: 11px; }
    &:hover {
      border-color: color-mix(in srgb, var(--el-color-primary) 55%, transparent);
      background: color-mix(in srgb, var(--el-color-primary) 12%, transparent);
    }
  }
}

/* 院校库检索结果卡：节点里直接展示命中院校，点击看全部来源 */
.tool-result {
  margin-top: 6px;
  padding: 8px 9px;
  border: 1px solid color-mix(in srgb, var(--el-color-primary) 22%, transparent);
  border-radius: 10px;
  background: color-mix(in srgb, var(--el-color-primary) 4%, transparent);
}

.tool-result-head {
  display: flex;
  align-items: center;
  gap: 5px;
  margin: 0 0 5px;
  font-size: 11.5px;
  color: var(--el-color-primary);

  .el-icon { font-size: 12px; }
  b { font-weight: 600; }
}

.tool-school {
  display: flex;
  align-items: baseline;
  gap: 6px;
  padding: 3px 0;
  font-size: 11.5px;

  & + .tool-school { border-top: 1px dashed color-mix(in srgb, var(--el-border-color) 55%, transparent); }
  b { font-weight: 600; }
  .lv {
    flex: none;
    padding: 0 5px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
    color: var(--el-color-primary);
    font-size: 10px;
    font-style: normal;
  }
  small { margin-left: auto; color: var(--el-text-color-secondary); font-size: 11px; }
}

.tool-result-more {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  margin-top: 6px;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--el-color-primary);
  font: inherit;
  font-size: 11.5px;
  cursor: pointer;

  .el-icon { font-size: 11px; }
  &:hover { text-decoration: underline; }
}

/* 执行中节点下沿的往复扫光，表示"这一拍还没走完" */
.node-scan {
  position: absolute;
  left: 0;
  right: 0;
  bottom: -3px;
  height: 1.5px;
  border-radius: 2px;
  overflow: hidden;
  background: color-mix(in srgb, var(--el-color-primary) 12%, transparent);

  &::after {
    content: "";
    position: absolute;
    inset: 0;
    width: 42%;
    border-radius: 2px;
    background: linear-gradient(90deg, transparent, var(--el-color-primary), transparent);
    animation: sweep 1.5s ease-in-out infinite;
  }
}

.node-time {
  flex: none;
  color: var(--el-text-color-secondary);
  font-size: 11.5px;
  font-variant-numeric: tabular-nums;
}

.generating {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 6px 0 0;
  font-size: 11.5px;
  color: var(--el-text-color-secondary);
}

/* 检索来源触发行：一行胶囊按钮，点击弹抽屉看全部来源明细 */
.evidence-trigger {
  display: flex;
  align-items: center;
  gap: 7px;
  width: 100%;
  margin-top: 10px;
  padding: 9px 12px;
  border: 1px solid color-mix(in srgb, var(--el-color-primary) 26%, transparent);
  border-radius: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  color: var(--el-color-primary);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
  transition: border-color 0.2s ease, background 0.2s ease, transform 0.2s ease;

  .el-icon { font-size: 13px; flex: none; }
  b { font-weight: 600; }
  small {
    color: var(--el-text-color-secondary);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
  .trigger-hint {
    margin-left: auto;
    color: var(--el-text-color-secondary);
    font-size: 11px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .chevron { color: var(--el-color-primary); }

  &:hover {
    border-color: color-mix(in srgb, var(--el-color-primary) 55%, transparent);
    background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
    transform: translateY(-1px);
  }
}

/* 来源抽屉：结构化明细列表 */
.sources-body { padding: 0 4px; }

/* 院校库来源：层级徽标蓝底，与普通站点徽标区分 */
.citation.school {
  cursor: default;
  border-color: color-mix(in srgb, var(--el-color-primary) 30%, transparent);
  background: color-mix(in srgb, var(--el-color-primary) 5%, transparent);

  .school-chip { color: var(--el-color-primary); }
  small { color: var(--el-text-color-secondary); font-size: 11.5px; display: block; }
}

/* 岗位匹配命中卡：匹配分做成徽标，命中/待补技能直接可读 */
.citation.job {
  cursor: default;
  border-color: color-mix(in srgb, #e6a23c 32%, transparent);
  background: color-mix(in srgb, #e6a23c 6%, transparent);

  .job-chip {
    color: #c8871f;
    font-weight: 700;
  }
  small { color: var(--el-text-color-secondary); font-size: 11.5px; display: block; }
  p { color: var(--el-text-color-regular); }
  .citation-go {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border: 0;
    border-radius: 8px;
    cursor: pointer;
    color: var(--el-text-color-secondary);
    background: color-mix(in srgb, #e6a23c 12%, transparent);
    &:hover { color: #c8871f; }
  }
}

/* 个人档案卡：技能做成 chip，一眼看清"AI 依据什么认识我" */
.citation.profile {
  cursor: default;
  border-color: color-mix(in srgb, #30a46c 30%, transparent);
  background: color-mix(in srgb, #30a46c 5%, transparent);

  .profile-chip { color: #2c8f5a; }
  small { color: var(--el-text-color-secondary); font-size: 11.5px; display: block; }
  .skill-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 6px;
    span {
      padding: 1px 8px;
      border-radius: 999px;
      font-size: 11px;
      color: var(--el-text-color-regular);
      background: color-mix(in srgb, #30a46c 10%, transparent);
    }
  }
}

.citation {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  width: 100%;
  padding: 9px 10px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 12px;
  background: color-mix(in srgb, var(--el-fill-color-lighter) 80%, transparent);
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition: border-color 0.2s ease, transform 0.2s ease;

  & + .citation { margin-top: 6px; }

  &:hover {
    border-color: color-mix(in srgb, var(--el-color-primary) 45%, transparent);
    transform: translateY(-1px);
  }
}

.score {
  position: relative;
  flex: none;
  width: 62px;
  height: 18px;
  margin-top: 2px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  overflow: hidden;

  b {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: 10px;
    font-weight: 600;
    color: var(--el-text-color-primary);
  }
}

.score-bar {
  position: absolute;
  inset: 0 auto 0 0;
  background: color-mix(in srgb, var(--el-color-primary) 38%, transparent);
  transition: width 0.4s cubic-bezier(0.22, 1, 0.36, 1);
}

.citation-main {
  flex: 1;
  min-width: 0;

  small { color: var(--el-text-color-secondary); font-size: 11.5px; }

  p {
    margin: 2px 0 0;
    color: var(--el-text-color-secondary);
    font-size: 11.5px;
    line-height: 1.5;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
}

.citation-title { display: block; font-weight: 600; font-size: 12.5px; }

.citation-arrow { flex: none; margin-top: 4px; color: var(--el-text-color-secondary); }

/* 网页来源卡片：站点徽标 + 直达链接，与知识库卡片区分 */
.citation.web {
  text-decoration: none;
  color: inherit;
  display: flex;
  align-items: flex-start;
  gap: 10px;
  width: 100%;
  padding: 9px 10px;
  border: 1px solid color-mix(in srgb, var(--el-color-primary) 22%, var(--el-border-color));
  border-radius: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 4%, transparent);
  transition: border-color 0.2s ease, transform 0.2s ease;

  & + .citation { margin-top: 6px; }
  &:hover {
    border-color: color-mix(in srgb, var(--el-color-primary) 55%, transparent);
    transform: translateY(-1px);
  }
  .citation-arrow { color: var(--el-color-primary); }
}

.site-chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  flex: none;
  max-width: 140px;
  margin-top: 2px;
  padding: 2px 8px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  color: var(--el-color-primary);
  font-size: 10.5px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;

  .el-icon { font-size: 11px; flex: none; }
}

@keyframes bounce {
  0%, 100% { opacity: 0.35; transform: translateY(0); }
  50% { opacity: 1; transform: translateY(-2px); }
}

@keyframes pulse-ring {
  0% { box-shadow: 0 0 0 0 color-mix(in srgb, var(--el-color-primary) 45%, transparent); }
  70% { box-shadow: 0 0 0 6px transparent; }
  100% { box-shadow: 0 0 0 0 transparent; }
}

@keyframes sweep {
  0% { transform: translateX(-110%); }
  100% { transform: translateX(240%); }
}

@keyframes node-in {
  from { opacity: 0; transform: translateY(6px); }
  to { opacity: 1; transform: translateY(0); }
}

@media (max-width: 1080px) {
  .trace-grid { grid-template-columns: 1fr; }
  .nodes { max-height: none; }
}

@media (prefers-reduced-motion: reduce) {
  .live i, .dots i, .dot.start::after, .node, .node-scan::after { animation: none; }
}
</style>
