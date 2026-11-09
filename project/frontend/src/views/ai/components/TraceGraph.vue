<template>
  <div class="trace-graph" :class="{ compact: !interactive }">
    <div ref="container" class="canvas" :style="{ height: `${height}px` }" />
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
 * 执行拓扑（supervisor 分叉视图）：
 *   router 按意图路由到 4 个专家分支，命中分支后串行经过
 *   知识检索 → 装配提示词 → 生成回答。节点状态全部来自真实事件流。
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

/** 主管线：真实 LangGraph 节点 */
const ROUTER = "router";
const PIPELINE = [
  { id: "retrieve_knowledge", label: "知识检索" },
  { id: "compose_prompt", label: "装配提示词" },
  { id: "answer", label: "生成回答" }
] as const;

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
  mutedFill: cssVar("--el-fill-color-light", "#f5f7fa"),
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
  return p.border;
};

const textOf = (status: Status): string => {
  const p = PALETTE();
  if (status === "start") return p.primary;
  if (status === "end") return p.success;
  if (status === "error") return p.danger;
  return p.textMuted;
};

/** 完成度：主管线非 pending 的比例 */
const progress = computed(() => {
  const total = PIPELINE.length + 1;
  const done = [ROUTER, ...PIPELINE.map((item) => item.id)].filter(
    (id) => statusOf(id) !== "pending"
  ).length;
  return Math.round((done / total) * 100);
});

const buildData = () => {
  const width = container.value?.clientWidth || 480;
  const height = props.height;
  const routerX = width / 2;

  // 分支行：四个分支均分宽度
  const branchY = 36;
  const pipelineY = height - 44;
  const midY = height / 2 + 12;
  const branchGap = width / (BRANCHES.length + 1);

  const routerStatus = statusOf(ROUTER);
  const nodes: NodeData[] = [];

  nodes.push({
    id: ROUTER,
    type: "rect",
    data: { label: "意图识别", status: routerStatus },
    style: {
      x: routerX,
      y: branchY,
      size: [104, 38],
      radius: 12,
      fill: fillOf(routerStatus),
      stroke: strokeOf(routerStatus),
      lineWidth: routerStatus === "pending" ? 1 : 1.6,
      labelText: "意图识别 · supervisor",
      labelPlacement: "center",
      labelFill: textOf(routerStatus),
      labelFontSize: 11.5,
      labelFontWeight: 600,
      cursor: props.interactive ? "move" : "default"
    }
  });

  for (const [index, branch] of BRANCHES.entries()) {
    const status = branchStatus(branch.id);
    const active = props.intent === branch.id;
    nodes.push({
      id: branch.id,
      type: "rect",
      data: { label: branch.label, status },
      style: {
        x: branchGap * (index + 1),
        y: midY,
        size: [92, 34],
        radius: 10,
        fill: fillOf(status),
        stroke: strokeOf(status),
        lineWidth: active && status !== "pending" ? 1.8 : 1,
        labelText: branch.label,
        labelPlacement: "center",
        labelFill: textOf(status),
        labelFontSize: 11.5,
        labelFontWeight: active ? 700 : 500,
        cursor: props.interactive ? "move" : "default"
      }
    });
  }

  const pipeGap = (width - 120) / 2;
  for (const [index, item] of PIPELINE.entries()) {
    const status = statusOf(item.id);
    nodes.push({
      id: item.id,
      type: "rect",
      data: { label: item.label, status },
      style: {
        x: 60 + index * pipeGap,
        y: pipelineY,
        size: [104, 38],
        radius: 12,
        fill: fillOf(status),
        stroke: strokeOf(status),
        lineWidth: status === "pending" ? 1 : 1.6,
        labelText: item.label,
        labelPlacement: "center",
        labelFill: textOf(status),
        labelFontSize: 11.5,
        labelFontWeight: 600,
        cursor: props.interactive ? "move" : "default"
      }
    });
  }

  // 边：router → 四个分支（路由虚线），命中分支 → 知识检索 → 装配 → 回答
  const edges: EdgeData[] = [];
  const p = PALETTE();
  for (const branch of BRANCHES) {
    const status = branchStatus(branch.id);
    const hit = status === "end";
    edges.push({
      id: `e-router-${branch.id}`,
      source: ROUTER,
      target: branch.id,
      style: {
        stroke: hit ? p.primary : p.border,
        lineWidth: hit ? 1.6 : 1,
        endArrow: true,
        lineDash: hit ? undefined : [4, 4],
        labelText: hit ? "路由" : undefined,
        labelFill: p.textMuted,
        labelFontSize: 10.5,
        labelBackground: true,
        labelBackgroundFill: cssVar("--el-bg-color", "#fff"),
        labelBackgroundRadius: 6,
        labelPadding: [1, 5],
        opacity: hit ? 0.95 : 0.6
      }
    });
  }

  const chain = [BRANCHES.find((b) => b.id === props.intent)?.id ?? "general", ...PIPELINE.map((i) => i.id)];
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
        stroke: started ? p.primary : p.border,
        lineWidth: 1.4,
        endArrow: true,
        lineDash: started ? undefined : [4, 4],
        opacity: running ? 1 : started ? 0.85 : 0.7
      }
    });
  }

  return { nodes, edges };
};

const draw = async () => {
  if (!graph) return;
  graph.setData(buildData());
  await graph.draw();
};

const resize = async () => {
  const width = container.value?.clientWidth || 480;
  graph?.resize(width, props.height);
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
  graph = new Graph({
    container: container.value,
    width,
    height: props.height,
    data: buildData(),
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
  () => [props.nodes.map((node) => `${node.node}:${node.status}`).join("|"), props.intent].join("#"),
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
  background: color-mix(in srgb, var(--el-fill-color-lighter) 60%, transparent);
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
