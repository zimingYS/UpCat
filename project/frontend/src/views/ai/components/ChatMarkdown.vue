<template>
  <!--
    markdown-it 渲染 + DOMPurify 白名单净化；彩色/字号等富文本由 span 内联样式承载。
    流式期间按"已定型块 + 增长中尾块"分片渲染：已定型块命中 HTML 缓存，
    DOM 上只有尾块那一个 div 被 patch，避免每吐一个字就重建整段内容。
  -->
  <div class="chat-md">
    <div v-for="block in blocks" :key="block.key" class="md-seg" v-html="block.html" />
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import MarkdownIt from "markdown-it";
import DOMPurify from "dompurify";

const props = defineProps<{
  text: string;
  /** 打字机进行中：启用增量分片渲染 + 末尾内联输入光标（历史消息不显示） */
  typing?: boolean;
}>();

/**
 * 回答排版：标题 / 列表 / 表格 / 引用 / 彩色强调 / 字号 / 高亮。
 * `html: true` 让模型能输出 span/u/mark 富文本；所有 HTML 经 DOMPurify
 * 白名单净化后才进 DOM，script/iframe/事件属性一律剔除。
 */
const md = new MarkdownIt({ html: true, linkify: true, breaks: true });

md.renderer.rules.link_open = (tokens, idx, options, _env, self) => {
  const token = tokens[idx];
  if (token) {
    token.attrSet("target", "_blank");
    token.attrSet("rel", "noopener noreferrer");
  }
  return self.renderToken(tokens, idx, options);
};

/** 内联样式白名单：只放行视觉强调相关属性，杜绝 position/url() 等危险值 */
const ALLOWED_STYLE_PROPS = new Set([
  "color",
  "background-color",
  "font-size",
  "font-weight",
  "text-decoration",
  "line-height",
  "border-radius",
  "padding",
]);

DOMPurify.addHook("afterSanitizeAttributes", (node) => {
  const el = node as Element;
  if (el.nodeType !== 1) return;
  const style = el.getAttribute("style");
  if (style != null) {
    const kept = style
      .split(";")
      .map((part) => part.trim())
      .filter((part) => {
        const prop = part.split(":")[0]?.trim().toLowerCase();
        return prop !== undefined && ALLOWED_STYLE_PROPS.has(prop) && !/expression|url\s*\(/i.test(part);
      })
      .join("; ");
    if (kept) el.setAttribute("style", kept);
    else el.removeAttribute("style");
  }
  // 经净化后重新加固外链
  if (el.tagName === "A") {
    el.setAttribute("target", "_blank");
    el.setAttribute("rel", "noopener noreferrer");
  }
});

/** 打字光标哨兵：拼在原文末尾随 Markdown 一起渲染，落在最后一个段落内部 */
const CARET = '<span class="type-caret"></span>';

const sanitize = (raw: string): string => DOMPurify.sanitize(raw, { ADD_ATTR: ["target", "rel", "style"] });

/** 已定型块的 HTML 缓存：流式期间同一段文字只做一次渲染 + 净化 */
const SEG_CACHE = new Map<string, string>();
const SEG_CACHE_LIMIT = 240;

const renderSegment = (segment: string): string => {
  const hit = SEG_CACHE.get(segment);
  if (hit !== undefined) return hit;
  const html = sanitize(md.render(segment));
  if (SEG_CACHE.size >= SEG_CACHE_LIMIT) SEG_CACHE.clear();
  SEG_CACHE.set(segment, html);
  return html;
};

interface MdBlock {
  key: string;
  html: string;
}

/** 最小尾块长度：太短就切会让缓存命中率下降、块数暴涨 */
const MIN_TAIL_CHARS = 80;

/**
 * 把「已经写完的前缀」与「还在增长的尾部」分开，只在不破坏 Markdown 结构的位置切：
 * 空行之后、不在围栏代码块内、下一行不是列表项 / 表格行 / 引用续行。
 * 这样每块都可以独立渲染，拼接后的排版与整段渲染一致（列表、表格、代码块不会被腰斩）。
 */
const splitStable = (text: string): { stable: string[]; tail: string } => {
  const stable: string[] = [];
  const lines = text.split("\n");
  let fence = false;
  let offset = 0;
  let start = 0;

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i] ?? "";
    const trimmed = line.trim();
    if (trimmed.startsWith("```")) fence = !fence;
    const lineEnd = offset + line.length + 1;
    offset = lineEnd;

    if (fence || trimmed !== "") continue;
    // 留足尾部缓冲，避免每来一个字都重新切分
    if (text.length - lineEnd < MIN_TAIL_CHARS) break;
    const nextTrimmed = (lines[i + 1] ?? "").trim();
    if (nextTrimmed === "") continue;
    const startsList = /^([-*+]|\d+[.)])\s/.test(nextTrimmed);
    const startsTable = nextTrimmed.startsWith("|");
    const startsQuote = nextTrimmed.startsWith(">");
    if (startsList || startsTable || startsQuote) continue;

    stable.push(text.slice(start, lineEnd));
    start = lineEnd;
  }

  return { stable, tail: text.slice(start) };
};

const blocks = computed<MdBlock[]>(() => {
  const text = props.text || "";

  // 静态消息（历史记录 / 已落定回答）：整段一次渲染，保证最终排版与光标位置完全正确
  if (!props.typing) {
    return [{ key: "all", html: sanitize(md.render(text)) }];
  }

  const { stable, tail } = splitStable(text);
  const out: MdBlock[] = stable.map((segment, index) => ({
    key: `s${index}`,
    html: renderSegment(segment),
  }));
  out.push({ key: "tail", html: sanitize(md.render(tail + CARET)) });
  return out;
});
</script>

<style lang="scss" scoped>
.chat-md {
  font-size: 14.5px;
  line-height: 1.72;
  letter-spacing: -0.005em;
  color: inherit;
  overflow-wrap: anywhere;

  /* 分片容器不生成盒子：子元素直接参与 .chat-md 的排版，块间距/外边距折叠与整段渲染一致 */
  :deep(.md-seg) {
    display: contents;
  }

  :deep(.md-seg:first-child > *:first-child) { margin-top: 0; }
  :deep(.md-seg:last-child > *:last-child) { margin-bottom: 0; }

  :deep(p) { margin: 0 0 10px; }

  :deep(h1),
  :deep(h2),
  :deep(h3),
  :deep(h4),
  :deep(h5) {
    margin: 16px 0 8px;
    font-weight: 600;
    line-height: 1.35;
    letter-spacing: -0.02em;
  }
  :deep(h1) { font-size: 19px; }
  :deep(h2) { font-size: 17px; }
  :deep(h3) { font-size: 15.5px; }
  :deep(h4),
  :deep(h5) { font-size: 14.5px; color: var(--el-text-color-regular); }

  :deep(strong) { font-weight: 600; }
  :deep(em) { font-style: italic; }
  :deep(del),
  :deep(s) { color: var(--el-text-color-secondary); }
  :deep(u) { text-underline-offset: 3px; }

  :deep(mark) {
    padding: 0 3px;
    border-radius: 4px;
    color: inherit;
    background: color-mix(in srgb, #f5a623 32%, transparent);
  }

  :deep(ul),
  :deep(ol) {
    margin: 0 0 10px;
    padding-left: 1.3em;
  }
  :deep(li) { margin: 3px 0; }
  :deep(li > p) { margin: 0 0 4px; }
  :deep(li::marker) { color: color-mix(in srgb, var(--el-color-primary) 65%, var(--el-text-color-secondary)); }

  :deep(blockquote) {
    margin: 10px 0;
    padding: 4px 0 4px 12px;
    border-left: 3px solid color-mix(in srgb, var(--el-color-primary) 38%, transparent);
    border-radius: 3px;
    color: var(--el-text-color-secondary);
    background: color-mix(in srgb, var(--el-color-primary) 4%, transparent);

    p:last-child { margin-bottom: 0; }
  }

  :deep(code) {
    font-family: "SF Mono", "JetBrains Mono", ui-monospace, Menlo, Consolas, monospace;
    font-size: 0.88em;
    padding: 1.5px 5px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--el-text-color-primary) 7%, transparent);
  }

  :deep(pre) {
    margin: 10px 0;
    padding: 12px 14px;
    border-radius: 12px;
    background: color-mix(in srgb, var(--el-text-color-primary) 5%, transparent);
    overflow-x: auto;

    code {
      padding: 0;
      background: transparent;
      font-size: 12.5px;
      line-height: 1.65;
    }
  }

  :deep(table) {
    width: 100%;
    margin: 10px 0;
    border: 1px solid color-mix(in srgb, var(--el-border-color) 70%, transparent);
    border-radius: 10px;
    border-collapse: separate;
    border-spacing: 0;
    overflow: hidden;
    font-size: 13px;
  }
  :deep(th),
  :deep(td) {
    padding: 7px 10px;
    text-align: left;
    vertical-align: top;
  }
  :deep(th) {
    font-weight: 600;
    background: color-mix(in srgb, var(--el-fill-color-light) 90%, transparent);
  }
  :deep(tr + tr td) { border-top: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent); }

  :deep(a) {
    color: var(--el-color-primary);
    text-decoration: none;
    border-bottom: 1px solid color-mix(in srgb, var(--el-color-primary) 28%, transparent);

    &:hover { border-bottom-color: var(--el-color-primary); }
  }

  :deep(hr) {
    margin: 14px 0;
    border: 0;
    border-top: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);
  }

  :deep(img) {
    max-width: 100%;
    border-radius: 10px;
  }

  /* 打字光标：内联在文字末尾，模拟真实输入光标的呼吸闪烁（纯 opacity，不触发布局） */
  :deep(.type-caret) {
    display: inline-block;
    width: 2px;
    height: 1.05em;
    margin-left: 1px;
    vertical-align: -0.15em;
    border-radius: 1.5px;
    background: var(--el-color-primary);
    animation: caret-breathe 1s ease-in-out infinite;
  }
}

@keyframes caret-breathe {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.15; }
}

@media (prefers-reduced-motion: reduce) {
  .chat-md :deep(.type-caret) { animation: none; }
}
</style>
