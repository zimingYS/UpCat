<template>
  <!-- PDF 纸张风格简历预览：渲染规则与学生端 /resume 预览模式完全一致 -->
  <div class="paper-sheet">
    <div class="paper-header">
      <h1 class="paper-name">{{ name }}</h1>
      <p v-if="intent.length" class="paper-intent">{{ intent.join(" / ") }}</p>
      <div class="paper-contact">
        <span v-if="studentNo">学号 {{ studentNo }}</span>
        <span v-if="studentNo && (major || classOf)"> · </span>
        <span v-if="major">{{ major }}</span>
        <span v-if="classOf"> · Class of {{ classOf }}</span>
      </div>
      <div v-if="phone || email" class="paper-contact">
        <span v-if="phone">{{ phone }}</span>
        <span v-if="phone && email"> | </span>
        <span v-if="email">{{ email }}</span>
      </div>
    </div>

    <section v-if="education.length" class="paper-section">
      <h2 class="paper-section-title">教育经历</h2>
      <div v-for="(edu, i) in education" :key="i" class="paper-entry">
        <div class="paper-entry-head">
          <span class="paper-entry-title">{{ edu.school }} · {{ edu.major }} · {{ edu.degree }}</span>
          <span class="paper-entry-time">{{ edu.range }}</span>
        </div>
        <p v-if="edu.gpa" class="paper-entry-detail">GPA {{ edu.gpa }}</p>
      </div>
    </section>

    <section v-if="practice.length" class="paper-section">
      <h2 class="paper-section-title">实践与实习经历</h2>
      <div v-for="(p, i) in practice" :key="i" class="paper-entry">
        <div class="paper-entry-head">
          <span class="paper-entry-title">{{ p.org }}</span>
          <span class="paper-entry-time">{{ p.range }}</span>
        </div>
        <p v-if="p.role" class="paper-entry-role">{{ p.role }}</p>
        <p v-if="p.desc" class="paper-entry-detail">{{ p.desc }}</p>
      </div>
    </section>

    <section v-if="projects.length" class="paper-section">
      <h2 class="paper-section-title">项目经历</h2>
      <div v-for="(proj, i) in projects" :key="i" class="paper-entry">
        <div class="paper-entry-head">
          <span class="paper-entry-title">{{ proj.name }}</span>
          <span class="paper-entry-time">{{ proj.range }}</span>
        </div>
        <p v-if="proj.role" class="paper-entry-role">{{ proj.role }}</p>
        <p v-if="proj.desc" class="paper-entry-detail">{{ proj.desc }}</p>
        <div v-if="proj.stack.length" class="paper-stack">
          <span class="paper-stack-label">技术栈：</span>
          <span>{{ proj.stack.join(" / ") }}</span>
        </div>
      </div>
    </section>

    <section v-if="skills.length" class="paper-section">
      <h2 class="paper-section-title">技能</h2>
      <div class="paper-skills">
        <span v-for="(s, i) in skills" :key="i" class="paper-skill-chip">{{ s }}</span>
      </div>
    </section>

    <!-- 其余未识别节：字符串直显、对象条目格式化为一行，绝不吐原始 JSON -->
    <section v-for="sec in extraSections" :key="sec.title" class="paper-section">
      <h2 class="paper-section-title">{{ sec.title }}</h2>
      <ul class="paper-extra">
        <li v-for="(line, i) in sec.lines" :key="i">{{ line }}</li>
      </ul>
    </section>

    <div v-if="empty" class="paper-empty">
      该简历没有结构化正文（可能是上传原件，解析失败降级）
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";

interface SectionLike {
  title?: string;
  items?: unknown[];
}

const props = defineProps<{
  name: string;
  /** content jsonb 原值（含 sections 数组） */
  content: Record<string, unknown> | null | undefined;
  studentNo?: string;
  major?: string;
  grade?: string;
}>();

const sections = computed<SectionLike[]>(
  () => ((props.content?.sections as SectionLike[] | undefined) ?? []).filter((s) => s && typeof s === "object"),
);

const findSection = (keywords: string[]) =>
  sections.value.find((s) => keywords.some((k) => (s.title ?? "").includes(k)));

const str = (v: unknown): string => (typeof v === "string" ? v.trim() : "");

/** 基本信息行：优先按「电话：/邮箱：/求职意向：」前缀解析，位置索引兜底（与学生端一致） */
const basicLines = computed<string[]>(() => {
  const basic = findSection(["基本信息", "basic"]);
  return ((basic?.items as unknown[] | undefined) ?? []).map(str).filter(Boolean);
});

const pickBasic = (prefix: string, fallbackIndex: number): string => {
  const byPrefix = basicLines.value.find((line) => line.startsWith(prefix))?.slice(prefix.length).trim();
  return byPrefix || basicLines.value[fallbackIndex] || "";
};

const phone = computed(() => pickBasic("电话：", 1));
const email = computed(() => pickBasic("邮箱：", 2));
const intent = computed(() => [pickBasic("求职意向：", 3)].filter(Boolean));
const classOf = computed(() => (props.grade || "").replace(/\D/g, "") || "");

interface EduEntry { school: string; major: string; degree: string; range: string; gpa: string }
const education = computed<EduEntry[]>(() =>
  ((findSection(["教育", "education"])?.items as Array<Record<string, unknown>> | undefined) ?? [])
    .filter((e) => e && typeof e === "object")
    .map((e) => ({
      school: str(e.school), major: str(e.major), degree: str(e.degree),
      range: str(e.range), gpa: str(e.gpa),
    }))
    .filter((e) => e.school || e.major || e.degree || e.range),
);

interface PracticeEntry { org: string; role: string; range: string; desc: string }
const practice = computed<PracticeEntry[]>(() =>
  ((findSection(["实践", "实习", "practice"])?.items as Array<Record<string, unknown>> | undefined) ?? [])
    .filter((p) => p && typeof p === "object")
    .map((p) => ({ org: str(p.org), role: str(p.role), range: str(p.range), desc: str(p.desc) }))
    .filter((p) => p.org || p.desc),
);

interface ProjectEntry { name: string; role: string; range: string; desc: string; stack: string[] }
const projects = computed<ProjectEntry[]>(() =>
  ((findSection(["项目", "project"])?.items as Array<Record<string, unknown>> | undefined) ?? [])
    .filter((p) => p && typeof p === "object")
    .map((p) => ({
      name: str(p.name), role: str(p.role), range: str(p.range), desc: str(p.desc),
      stack: Array.isArray(p.stack) ? p.stack.map(str).filter(Boolean) : [],
    }))
    .filter((p) => p.name || p.desc),
);

const skills = computed<string[]>(() =>
  ((findSection(["技能", "skill"])?.items as unknown[] | undefined) ?? []).map(str).filter(Boolean),
);

/** 除上述五类之外的节统一降级为文本行 */
const KNOWN = ["基本信息", "basic", "教育", "education", "实践", "实习", "practice", "项目", "project", "技能", "skill"];
const extraSections = computed<{ title: string; lines: string[] }[]>(() => {
  const out: { title: string; lines: string[] }[] = [];
  for (const sec of sections.value) {
    const title = (sec.title ?? "").trim();
    if (!title || KNOWN.some((k) => title.includes(k))) continue;
    const lines = (sec.items ?? []).map((item) => {
      if (typeof item === "string") return item.trim();
      if (item && typeof item === "object") {
        return Object.entries(item as Record<string, unknown>)
          .filter(([, v]) => v !== null && v !== undefined && String(v).trim() !== "")
          .map(([k, v]) => `${k}: ${String(v).trim()}`)
          .join("，");
      }
      return "";
    }).filter(Boolean);
    if (lines.length) out.push({ title, lines });
  }
  return out;
});

const empty = computed(
  () => !intent.value.length && !education.value.length && !practice.value.length
    && !projects.value.length && !skills.value.length && !extraSections.value.length,
);
</script>

<style lang="scss" scoped>
/* 样式与学生端 /resume 预览模式（paper-sheet）保持一致 */
.paper-sheet {
  max-width: 720px;
  margin: 20px auto;
  padding: 48px 56px;
  background: #fff;
  border-radius: 4px;
  box-shadow: 0 2px 16px rgba(0, 0, 0, 0.08);
}
.paper-header {
  padding-bottom: 18px;
  border-bottom: 2px solid var(--el-text-color-primary);
  margin-bottom: 22px;
}
.paper-name { margin: 0; font-size: 26px; font-weight: 700; color: var(--el-text-color-primary); letter-spacing: 1px; }
.paper-intent { margin: 6px 0 0; font-size: 14px; color: var(--el-text-color-secondary); }
.paper-contact { margin-top: 8px; font-size: 13px; color: var(--el-text-color-secondary); display: flex; gap: 4px; flex-wrap: wrap; }
.paper-section { margin-bottom: 20px; }
.paper-section-title {
  margin: 0 0 12px;
  font-size: 16px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  padding-bottom: 6px;
  border-bottom: 1px solid var(--el-border-color-light);
}
.paper-entry { margin-bottom: 14px; }
.paper-entry-head { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; }
.paper-entry-title { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.paper-entry-time { font-size: 12px; color: var(--el-text-color-secondary); flex-shrink: 0; }
.paper-entry-role { margin: 3px 0 0; font-size: 13px; font-weight: 500; color: var(--el-text-color-regular); }
.paper-entry-detail { margin: 4px 0 0; font-size: 13px; line-height: 1.7; color: var(--el-text-color-regular); white-space: pre-wrap; }
.paper-stack { margin-top: 6px; font-size: 12px; color: var(--el-text-color-secondary); }
.paper-stack-label { font-weight: 600; }
.paper-skills { display: flex; flex-wrap: wrap; gap: 8px; }
.paper-skill-chip {
  padding: 4px 12px;
  border-radius: 6px;
  font-size: 12px;
  background: var(--el-fill-color-light);
  color: var(--el-text-color-regular);
}
.paper-extra {
  margin: 0;
  padding-left: 18px;
  font-size: 13px;
  line-height: 1.8;
  color: var(--el-text-color-regular);
}
.paper-empty {
  padding: 24px 0;
  text-align: center;
  font-size: 13px;
  color: var(--el-text-color-secondary);
}
</style>
