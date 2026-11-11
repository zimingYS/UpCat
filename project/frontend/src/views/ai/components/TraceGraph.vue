<template>
  <div class="trace-graph" :class="{ compact: !interactive }">
    <div ref="container" class="canvas" :style="{ height: `${canvasHeight}px` }" />
    <!-- 缩放工具条：拖拽平移 / 滚轮缩放之外提供确定性按钮 -->
    <div v-if="interactive" class="tools">
      <button type="button" title="放大" aria-label="放大" @click="zoomBy(1.25)"><el-icon><Plus /></el-icon></button>
      <button type="button" title="缩小" aria-label="缩小" @click="zoomBy(0.8)"><el-icon><Minus /></el-icon></button>
      <button type="button" title="适应画布" aria-label="适应画布" @click="fitView"><el-icon><FullScreen /></el-icon></button>
    </div>
    <span v-if="running" class="beam" aria-hidden="true" />
    <span class="meter" aria-hidden="true"><i :style="{ width: `${progress}%` }" /></span>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { Graph } from "@antv/g6";
import type { EdgeData, NodeData } from "@antv/g6";
import { FullScreen, Minus, Plus } from "@element-plus/icons-vue";
import type { TraceNode } from "@/api/ai.ts";

/**
 * 执行拓扑 v2（三层视图）：
 *   第一层 意图识别 —— 按意图路由；
 *   第二层 四个意图分支（命中分支点亮）；
 *   第三层 真实执行链 —— 知识检索、联网搜索、院校库检索等工具节点
 *          按实际发生顺序动态插入，串行连到 装配提示词 → 生成回答。
 * 节点状态全部来自真实事件流；未识别的节点 id 自动落入执行链，不会丢节点。
 * 交互：画布可拖拽平移、滚轮缩放、节点可拖动（interactive 模式）。
 */
const props = withDefaults(
  defineProps<{
    nodes: TraceNode[];
    running?: boolean;
    active?: string;
    /** 命中的意图（决定哪个分支点亮）：career / study / campus / general */
    intent?: string;
    interactive?: boolean;
    height?: number;
  }>(),
  { running: false, active: "", intent: "", interactive: true, height: 300 }
);

const container = ref<HTMLElement | null>(null);
/** 画布实际高度：执行链换行时自动加高（初始取 props.height） */
const canvasHeight = ref(props.height);

/** 主管线：真实 LangGraph 节点 */
const ROUTER = "router";
const COMPOSE = "compose_prompt";
const ANSWER = "answer";

/** 常见节点的中文兜底名（事件缺 label 时使用） */
const NODE_LABELS: Record<string, string> = {
  router: "意图识别",
  retrieve_knowledge: "知识库检索",
  web_search: "联网搜索",
  school_search: "院校库检索",
  compose_prompt: "装配提示词",
  answer: "生成回答"
};

/** 意图分支：与 ai-service 的 route 取值一致 */
const BRANCHES = [
  { id: "study", label: "升学规划" },
  { id: "career", label: "求职就业" },
  { id: "campus", label: "校园服务" },
  { id: "general", label: "通用咨询" }
] as const;

type Status = "pending" | "start" | "end" | "error";

let graph: Graph | null = null;
let observer: ResizeObserver | null = null;

/** 读 Element Plus 主题变量，深浅色都跟随全局 */
const cssVar = (name: string, fallback: string): string => {
  const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  return value || fallback;
};

const PALETTE = () => ({
  primary: cssVar("--el-color-primary", "#409eff"),
  primaryFill: cssVar("--el-color-primary-light-9", "#ecf5ff"),
  success: cssVar("--el-color-success", "#67c23a"),
  successFill: cssVar("--el-color-success-light-9", "#f0f9eb"),
  danger: cssVar("--el-color-danger", "#f56c6c"),
  dangerFill: cssVar("--el-color-danger-light-9", "#fef0f0"),
  border: cssVar("--el-border-color", "#dcdfe6"),
  borderLight: cssVar("--el-border-color-lighter", "#e4e7ed"),
  mutedFill: cssVar("--el-fill-color-light", "#f5f7fa"),
  bg: cssVar("--el-bg-color", "#fff"),
  textPrimary: cssVar("--el-text-color-primary", "#303133"),
  textMuted: cssVar("--el-text-color-secondary", "#909399")
});

/** 节点当前状态：同 id 取最后一条事件 */
function statusOf(id: string): Status {
  for (let i = props.nodes.length - 1; i >= 0; i -= 1) {
    if (props.nodes[i]?.node === id) {
      return (props.nodes[i]?.status ?? "pending") as Status;
    }
  }
  return "pending";
}

/** 节点展示名：事件 label 优先，其次内置映射，最后用原始 id */
function labelOf(node: TraceNode): string {
  return node.label || NODE_LABELS[node.node] || node.node;
}

/** 某节点最近一次事件的耗时文本（1.24s / 320ms） */
function elapsedOf(id: string): string {
  for (let i = props.nodes.length - 1; i >= 0; i -= 1) {
    const item = props.nodes[i];
    if (item?.node === id && item.elapsed_ms && item.elapsed_ms > 0) {
      return item.elapsed_ms >= 1000
        ? `${(item.elapsed_ms / 1000).toFixed(2)}s`
        : `${item.elapsed_ms}ms`;
    }
  }
  return "";
}

/** 分支状态：意图识别结束后，命中分支视为「路由完成」 */
function branchStatus(id: string): Status {
  const routerStatus = statusOf(ROUTER);
  if (statusOf(id) !== "pending") return statusOf(id);
  if (routerStatus === "error") return "error";
  if (routerStatus === "end" && props.intent === id) return "end";
  return "pending";
}

const fillOf = (status: Status): string => {
  const p = PALETTE();
  if (status === "start") return p.primaryFill;
  if (status === "end") return p.successFill;
  if (status === "error") return p.dangerFill;
  return p.mutedFill;
};

const strokeOf = (status: Status): string => {
  const p = PALETTE();
  if (status === "start") return p.primary;
  if (status === "end") return p.success;
  if (status === "error") return p.danger;
  return p.borderLight;
};

const textOf = (status: Status): string => {
  const p = PALETTE();
  if (status === "start") return p.primary;
  if (status === "end") return p.success;
  if (status === "error") return p.danger;
  return p.textMuted;
};

/** 执行链：按事件首次出现顺序取真实工具节点（排除 router 与分支），
 *  装配提示词 → 生成回答 固定收尾（事件缺失时显示骨架）。 */
const CHAIN = computed<string[]>(() => {
  const tools: string[] = [];
  for (const node of props.nodes) {
    if (node.node === ROUTER || BRANCHES.some((b) => b.id === node.node)) continue;
    if (node.node === COMPOSE || node.node === ANSWER) continue;
    if (!tools.includes(node.node)) tools.push(node.node);
  }
  return [...tools, COMPOSE, ANSWER];
});

const chainLabel = (id: string): string => {
  const hit = [...props.nodes].reverse().find((node) => node.node === id);
  const base = hit?.label || NODE_LABELS[id] || id;
  const elapsed = elapsedOf(id);
  return elapsed ? `${base} · ${elapsed}` : base;
};

/** 完成度：执行链中非 pending 节点占比 */
const progress = computed(() => {
  const chain = CHAIN.value;
  if (!chain.length) return 0;
  const done = chain.filter((id) => statusOf(id) !== "pending").length;
  return Math.round((done / chain.length) * 100);
});

const buildData = () => {
  const width = container.value?.clientWidth || 480;
  const height = props.height;
  const routerY = 32;

  // ---- 第三层布局先算：执行链按标签实测宽度自适应，一行放不下自动换行 ----
  const chain = CHAIN.value;
  const CHAIN_GAP = 14;
  const CHAIN_H = 36;
  const PAD = 18;
  const ROW_GAP = 26;
  const avail = Math.max(width - PAD * 2, 220);

  // 中文按全宽、数字/符号按 0.55 宽估算标签像素宽，节点宽度 = 文本 + 内边距
  const measureW = (text: string): number => {
    let tw = 0;
    for (const ch of text) tw += ch.charCodeAt(0) > 255 ? 11 : 6.2;
    return Math.ceil(tw);
  };
  const nodeW = chain.map((id) => Math.min(150, Math.max(86, measureW(chainLabel(id)) + 26)));

  // 贪心分行：当前行装不下就另起一行
  const rows: number[][] = [];
  let cur: number[] = [];
  let curW = 0;
  chain.forEach((_, i) => {
    const w = nodeW[i]!;
    const next = cur.length ? curW + CHAIN_GAP + w : w;
    if (cur.length && next > avail) {
      rows.push(cur);
      cur = [i];
      curW = w;
    } else {
      cur.push(i);
      curW = next;
    }
  });
  if (cur.length) rows.push(cur);

  const rowCount = rows.length;
  // 多行时画布加高，每行向下错开；单行保持原视觉
  const canvasH = height + (rowCount - 1) * (CHAIN_H + ROW_GAP);
  const branchY = Math.round(canvasH * 0.44);
  const chainBottom = canvasH - 42;
  // 行 y 坐标：第 0 行在最上，依次往下
  const rowY = (r: number): number => chainBottom - (rowCount - 1 - r) * (CHAIN_H + ROW_GAP);

  // 每行内容水平居中，记录每个链节点的中心坐标
  const posOf = new Map<number, { x: number; y: number }>();
  rows.forEach((idxs, r) => {
    const wSum = idxs.reduce((acc, i) => acc + nodeW[i]!, 0) + CHAIN_GAP * (idxs.length - 1);
    let x = (width - wSum) / 2 + nodeW[idxs[0]!]! / 2;
    const y = rowY(r);
    idxs.forEach((i, k) => {
      posOf.set(i, { x, y });
      const nextW = k + 1 < idxs.length ? nodeW[idxs[k + 1]!]! : 0;
      x += nodeW[i]! / 2 + CHAIN_GAP + nextW / 2;
    });
  });

  const routerStatus = statusOf(ROUTER);
  const nodes: NodeData[] = [];
  const edges: EdgeData[] = [];
  const p = PALETTE();

  // ---- 第一层：意图识别 ----
  nodes.push({
    id: ROUTER,
    type: "rect",
    data: { label: "意图识别", status: routerStatus },
    style: {
      x: width / 2,
      y: routerY,
      size: [128, 36],
      radius: 18,
      fill: fillOf(routerStatus),
      stroke: strokeOf(routerStatus),
      lineWidth: routerStatus === "pending" ? 1 : 1.6,
      lineDash: routerStatus === "pending" ? [5, 4] : undefined,
      shadowColor:
        routerStatus === "start"
          ? colorMix(p.primary, 0.35)
          : routerStatus === "error"
            ? colorMix(p.danger, 0.35)
            : undefined,
      shadowBlur: routerStatus === "pending" ? 0 : 14,
      labelText: "意图识别",
      labelPlacement: "center",
      labelFill: textOf(routerStatus),
      labelFontSize: 12,
      labelFontWeight: 600,
      cursor: props.interactive ? "move" : "default"
    }
  });

  // ---- 第二层：意图分支（窄卡片时按均分间距收缩宽度） ----
  const branchGap = width / (BRANCHES.length + 1);
  const branchW = Math.min(92, Math.max(64, branchGap - 16));
  for (const [index, branch] of BRANCHES.entries()) {
    const status = branchStatus(branch.id);
    const active = props.intent === branch.id;
    nodes.push({
      id: branch.id,
      type: "rect",
      data: { label: branch.label, status },
      style: {
        x: branchGap * (index + 1),
        y: branchY,
        size: [branchW, 32],
        radius: 16,
        fill: fillOf(status),
        stroke: strokeOf(status),
        lineWidth: active && status !== "pending" ? 1.6 : 1,
        lineDash: status === "pending" ? [5, 4] : undefined,
        labelText: branch.label,
        labelPlacement: "center",
        labelFill: textOf(status),
        labelFontSize: 11.5,
        labelFontWeight: active && status !== "pending" ? 700 : 500,
        cursor: props.interactive ? "move" : "default"
      }
    });

    const hit = status === "end";
    edges.push({
      id: `e-router-${branch.id}`,
      source: ROUTER,
      target: branch.id,
      style: {
        stroke: hit ? p.primary : p.borderLight,
        lineWidth: hit ? 1.6 : 1,
        endArrow: true,
        endArrowSize: hit ? 8 : 6,
        endArrowFill: hit ? p.primary : p.textMuted,
        lineDash: hit ? undefined : [4, 4],
        labelText: hit ? "路由" : undefined,
        labelFill: p.primary,
        labelFontSize: 10,
        labelFontWeight: 600,
        labelBackground: true,
        labelBackgroundFill: p.bg,
        labelBackgroundRadius: 6,
        labelPadding: [1, 5],
        opacity: hit ? 0.95 : 0.55
      }
    });
  }

  // ---- 第三层：真实执行链（工具节点动态插入，宽度自适应 + 自动换行） ----
  for (const [index, id] of chain.entries()) {
    const status = statusOf(id);
    const pos = posOf.get(index)!;
    const w = nodeW[index]!;
    nodes.push({
      id,
      type: "rect",
      data: { label: chainLabel(id), status },
      style: {
        x: pos.x,
        y: pos.y,
        size: [w, CHAIN_H],
        radius: 11,
        fill: fillOf(status),
        stroke: strokeOf(status),
        lineWidth: status === "pending" ? 1 : 1.6,
        lineDash: status === "pending" ? [5, 4] : undefined,
        shadowColor:
          status === "start"
            ? colorMix(p.primary, 0.35)
            : status === "error"
              ? colorMix(p.danger, 0.35)
              : undefined,
        shadowBlur: status === "pending" ? 0 : 12,
        labelText: chainLabel(id),
        labelPlacement: "center",
        labelMaxWidth: w - 12,
        labelFill: status === "pending" ? p.textMuted : p.textPrimary,
        labelFontSize: 11,
        labelFontWeight: status === "pending" ? 500 : 600,
        cursor: props.interactive ? "move" : "default"
      }
    });
  }

  // 命中分支 → 执行链首节点；意图未命中任何分支（如闲聊）时由意图识别直连
  const hitBranch = BRANCHES.find((b) => b.id === props.intent);
  const chainFirst = chain[0];
  const flowSource = hitBranch?.id ?? ROUTER;
  if (chainFirst) {
    const started = statusOf(chainFirst) !== "pending";
    edges.push({
      id: `e-${flowSource}-${chainFirst}`,
      source: flowSource,
      target: chainFirst,
      style: {
        stroke: started ? p.primary : p.borderLight,
        lineWidth: 1.4,
        endArrow: true,
        endArrowSize: 7,
        endArrowFill: started ? p.primary : p.textMuted,
        lineDash: started ? undefined : [4, 4],
        opacity: started ? 0.9 : 0.5
      }
    });
  }

  // 执行链内依次相连
  for (let i = 0; i < chain.length - 1; i += 1) {
    const source = chain[i]!;
    const target = chain[i + 1]!;
    const started = statusOf(target) !== "pending";
    const running = statusOf(target) === "start";
    edges.push({
      id: `e-${source}-${target}`,
      source,
      target,
      style: {
        stroke: started ? p.primary : p.borderLight,
        lineWidth: running ? 1.8 : 1.4,
        endArrow: true,
        endArrowSize: 7,
        endArrowFill: started ? p.primary : p.textMuted,
        lineDash: started ? undefined : [4, 4],
        opacity: running ? 1 : started ? 0.85 : 0.5
      }
    });
  }

  return { nodes, edges, height: canvasH };
};

/** 十六进制主题色 → 半透明 rgba（G6 shadowColor 不接受 color-mix） */
function colorMix(hex: string, alpha: number): string {
  const m = hex.trim().match(/^#?([0-9a-f]{6})$/i);
  if (!m) return hex;
  const value = parseInt(m[1]!, 16);
  const r = (value >> 16) & 0xff;
  const g = (value >> 8) & 0xff;
  const b = value & 0xff;
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

const draw = async () => {
  if (!graph) return;
  const data = buildData();
  // 换行导致画布加高时同步 resize，避免节点被裁掉
  if (data.height !== canvasHeight.value) {
    canvasHeight.value = data.height;
    const width = container.value?.clientWidth || 480;
    graph.resize(width, data.height);
  }
  graph.setData({ nodes: data.nodes, edges: data.edges });
  await graph.draw();
};

const resize = async () => {
  const width = container.value?.clientWidth || 480;
  graph?.resize(width, canvasHeight.value);
  await draw();
};

const zoomBy = async (factor: number): Promise<void> => {
  if (!graph) return;
  const current = graph.getZoom();
  await graph.zoomTo(Math.min(2.5, Math.max(0.4, (current ?? 1) * factor)));
};

const fitView = async (): Promise<void> => {
  await graph?.fitView();
};

onMounted(async () => {
  await nextTick();
  if (!container.value) return;
  const width = container.value.clientWidth || 480;
  const data = buildData();
  canvasHeight.value = data.height;
  graph = new Graph({
    container: container.value,
    width,
    height: data.height,
    data: { nodes: data.nodes, edges: data.edges },
    node: { type: "rect" },
    edge: { type: "line" },
    // 可拖拽平移、滚轮缩放、节点可拖动；拖拽节点时屏蔽画布拖拽由 G6 自动处理
    behaviors: props.interactive ? ["drag-canvas", "zoom-canvas", "drag-element"] : [],
    animation: false
  });
  await graph.render();
  observer = new ResizeObserver(() => {
    void resize();
  });
  observer.observe(container.value);
});

watch(
  () => [
    props.nodes.map((node) => `${node.node}:${node.status}:${node.elapsed_ms ?? ""}`).join("|"),
    props.intent
  ].join("#"),
  () => {
    void draw();
  }
);

onBeforeUnmount(() => {
  observer?.disconnect();
  graph?.destroy();
  graph = null;
});
</script>

<style lang="scss" scoped>
.trace-graph {
  position: relative;
  min-width: 0;
  border-radius: 14px;
  background:
    radial-gradient(circle at 50% 0%, color-mix(in srgb, var(--el-color-primary) 4%, transparent), transparent 60%),
    color-mix(in srgb, var(--el-fill-color-lighter) 60%, transparent);
  overflow: hidden;
}
.canvas { width: 100%; }

.tools {
  position: absolute;
  top: 8px;
  right: 8px;
  display: flex;
  flex-direction: column;
  gap: 4px;

  button {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 1px solid color-mix(in srgb, var(--el-border-color) 70%, transparent);
    border-radius: 8px;
    background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
    color: var(--el-text-color-secondary);
    font-size: 13px;
    cursor: pointer;
    transition: color 0.16s ease, border-color 0.16s ease;

    &:hover {
      color: var(--el-color-primary);
      border-color: color-mix(in srgb, var(--el-color-primary) 45%, transparent);
    }
  }
}

/* 扫描光带：正在执行时才出现 */
.beam {
  position: absolute;
  bottom: 6px;
  left: 0;
  width: 34%;
  height: calc(100% - 12px);
  pointer-events: none;
  background: linear-gradient(
    90deg,
    transparent,
    color-mix(in srgb, var(--el-color-primary) 12%, transparent),
    transparent
  );
  animation: beam 2.6s cubic-bezier(0.45, 0, 0.55, 1) infinite;
}

.meter {
  position: absolute;
  left: 12px;
  right: 12px;
  bottom: 7px;
  height: 2px;
  border-radius: 2px;
  background: color-mix(in srgb, var(--el-border-color) 55%, transparent);
  overflow: hidden;

  i {
    display: block;
    height: 100%;
    border-radius: 2px;
    background: color-mix(in srgb, var(--el-color-primary) 65%, transparent);
    transition: width 0.4s cubic-bezier(0.22, 1, 0.36, 1);
  }
}

@keyframes beam {
  0% { transform: translateX(-40%); opacity: 0; }
  15% { opacity: 1; }
  85% { opacity: 1; }
  100% { transform: translateX(320%); opacity: 0; }
}

@media (prefers-reduced-motion: reduce) {
  .beam { animation: none; }
}
</style>
