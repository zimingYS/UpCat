<template>
  <!-- 只渲染 markdown-it 生成的受信 HTML；模型输出里的原始 HTML 已被转义（html:false） -->
  <div class="chat-md" v-html="html" />
</template>

<script setup lang="ts">
import { computed } from "vue";
import MarkdownIt from "markdown-it";

const props = defineProps<{ text: string }>();

/**
 * 回答排版：标题 / 列表 / 表格 / 引用 / 代码块。
 * `html: false` 是所有模型输出的 HTML 一律转义，`linkify` 自动识别 URL，
 * 链接强制新窗口打开并带 `noopener`（markdown-it 默认已拦截 javascript: 协议）。
 */
const md = new MarkdownIt({ html: false, linkify: true, breaks: true });

md.renderer.rules.link_open = (tokens, idx, options, _env, self) => {
  const token = tokens[idx];
  if (token) {
    token.attrSet("target", "_blank");
    token.attrSet("rel", "noopener noreferrer");
  }
  return self.renderToken(tokens, idx, options);
};

const html = computed(() => md.render(props.text || ""));
</script>

<style lang="scss" scoped>
.chat-md {
  font-size: 14.5px;
  line-height: 1.72;
  letter-spacing: -0.005em;
  color: inherit;
  overflow-wrap: anywhere;

  :deep(> *:first-child) { margin-top: 0; }
  :deep(> *:last-child) { margin-bottom: 0; }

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
  :deep(del) { color: var(--el-text-color-secondary); }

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
}
</style>
