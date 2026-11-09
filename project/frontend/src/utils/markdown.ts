/**
 * 极简 Markdown 渲染器（仅覆盖报告用到的语法）
 *
 * 为什么不引三方库：报告正文由后端生成，语法集合固定（标题 / 表格 / 列表 / 引用 / 粗体 / 代码），
 * 自研 60 行足够，且能保证**先转义再渲染**，避免 LLM 生成内容里的 HTML 造成 XSS。
 *
 * 支持：`#`~`####`、表格、无序/有序列表、`>` 引用、`**粗体**`、`` `代码` ``、段落。
 */

/** HTML 转义：所有原文先过这一层，再拼标签。 */
function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

/** 行内元素：粗体与行内代码（输入已转义）。 */
function inline(text: string): string {
  return text
    .replace(/`([^`]+)`/g, '<code class="md-code">$1</code>')
    .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
}

/** 判断是否为表格分隔行（| --- | --- |）。 */
function isDivider(line: string): boolean {
  return /^\s*\|?[\s:-]*\|[\s:|-]*$/.test(line) && line.includes("-");
}

/** 拆分表格行单元格。 */
function cells(line: string): string[] {
  return line
    .trim()
    .replace(/^\|/, "")
    .replace(/\|$/, "")
    .split("|")
    .map((c) => c.trim());
}

/**
 * 渲染为 HTML 字符串（调用方用 `v-html`）。
 * 输出只包含白名单标签，不保留原始 HTML。
 */
export function renderMarkdown(source: string): string {
  const lines = source.replace(/\r\n/g, "\n").split("\n");
  const html: string[] = [];
  let index = 0;

  while (index < lines.length) {
    const line = (lines[index] ?? "");
    const trimmed = line.trim();

    if (!trimmed) {
      index += 1;
      continue;
    }

    // 标题
    const heading = /^(#{1,4})\s+(.*)$/.exec(trimmed);
    if (heading) {
      const level = (heading[1] ?? "#").length;
      html.push(`<h${level} class="md-h md-h${level}">${inline(escapeHtml(heading[2] ?? ""))}</h${level}>`);
      index += 1;
      continue;
    }

    // 引用
    if (trimmed.startsWith(">")) {
      const quote: string[] = [];
      while (index < lines.length && (lines[index] ?? "").trim().startsWith(">")) {
        quote.push(inline(escapeHtml((lines[index] ?? "").trim().replace(/^>\s?/, ""))));
        index += 1;
      }
      html.push(`<blockquote class="md-quote">${quote.join("<br />")}</blockquote>`);
      continue;
    }

    // 表格：当前行含 | 且下一行是分隔行
    if (trimmed.includes("|") && index + 1 < lines.length && isDivider(lines[index + 1] ?? "")) {
      const header = cells(trimmed);
      index += 2;
      const rows: string[][] = [];
      while (index < lines.length && (lines[index] ?? "").includes("|") && (lines[index] ?? "").trim()) {
        rows.push(cells((lines[index] ?? "")));
        index += 1;
      }
      const thead = header.map((c) => `<th>${inline(escapeHtml(c))}</th>`).join("");
      const tbody = rows
        .map((row) => `<tr>${row.map((c) => `<td>${inline(escapeHtml(c))}</td>`).join("")}</tr>`)
        .join("");
      html.push(
        `<div class="md-table-wrap"><table class="md-table"><thead><tr>${thead}</tr></thead><tbody>${tbody}</tbody></table></div>`
      );
      continue;
    }

    // 无序列表
    if (/^[-*]\s+/.test(trimmed)) {
      const items: string[] = [];
      while (index < lines.length && /^[-*]\s+/.test((lines[index] ?? "").trim())) {
        items.push(inline(escapeHtml((lines[index] ?? "").trim().replace(/^[-*]\s+/, ""))));
        index += 1;
      }
      html.push(`<ul class="md-list">${items.map((i) => `<li>${i}</li>`).join("")}</ul>`);
      continue;
    }

    // 有序列表
    if (/^\d+\.\s+/.test(trimmed)) {
      const items: string[] = [];
      while (index < lines.length && /^\d+\.\s+/.test((lines[index] ?? "").trim())) {
        items.push(inline(escapeHtml((lines[index] ?? "").trim().replace(/^\d+\.\s+/, ""))));
        index += 1;
      }
      html.push(`<ol class="md-list">${items.map((i) => `<li>${i}</li>`).join("")}</ol>`);
      continue;
    }

    // 段落：连续非空行合并
    const paragraph: string[] = [];
    while (
      index < lines.length &&
      (lines[index] ?? "").trim() &&
      !/^(#{1,4})\s+/.test((lines[index] ?? "").trim()) &&
      !(lines[index] ?? "").trim().startsWith(">") &&
      !/^[-*]\s+/.test((lines[index] ?? "").trim()) &&
      !/^\d+\.\s+/.test((lines[index] ?? "").trim())
    ) {
      paragraph.push(inline(escapeHtml((lines[index] ?? "").trim())));
      index += 1;
    }
    html.push(`<p class="md-p">${paragraph.join(" ")}</p>`);
  }

  return html.join("\n");
}
