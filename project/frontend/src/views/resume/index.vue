<template>
  <div class="resume-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.resume.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.resume.subtitle", { n: resumes.length }) }}</p>
      </div>
      <div class="flex flex-items-center gap-8px">
        <el-button size="small" @click="handleUpload"><el-icon><Upload /></el-icon>{{ $t("views.portal.resume.upload") }}</el-button>
        <el-button type="primary" size="small" @click="handleCreate"><el-icon><Plus /></el-icon>{{ $t("views.portal.resume.create") }}</el-button>
      </div>
    </header>

    <div class="resume-layout">
      <!-- 左侧：简历列表 -->
      <aside class="resume-list">
        <button v-for="r in resumes" :key="r.id" type="button" class="resume-card" :class="{ active: selectedId === r.id }" @click="selectedId = r.id">
          <div class="resume-card-head">
            <span class="resume-title">{{ r.title }}</span>
            <el-tag size="small" :type="r.status === 'approved' ? 'success' : 'warning'" effect="light">{{ statusLabel(r.status) }}</el-tag>
          </div>
          <p class="resume-meta">{{ sourceLabel(r.source) }} · {{ r.updatedAt }}</p>
        </button>
      </aside>

      <!-- 右侧：简历预览 -->
      <section class="resume-preview" v-if="current">
        <div class="preview-head">
          <div>
            <h2>{{ current.title }}</h2>
            <p class="preview-sub">{{ $t("views.portal.resume.intent") }}：{{ current.intent.join(" / ") }}</p>
          </div>
          <el-tag :type="current.status === 'approved' ? 'success' : 'warning'" effect="light">{{ statusLabel(current.status) }}</el-tag>
        </div>

        <!-- 基本信息 -->
        <div class="preview-section">
          <h3>{{ $t("views.portal.resume.basic") }}</h3>
          <div class="info-grid">
            <div><span class="info-label">{{ $t("views.portal.resume.name") }}</span><span>{{ current.name }}</span></div>
            <div><span class="info-label">{{ $t("views.portal.resume.phone") }}</span><span>{{ current.phone }}</span></div>
            <div><span class="info-label">{{ $t("views.portal.resume.email") }}</span><span>{{ current.email }}</span></div>
            <div><span class="info-label">{{ $t("views.portal.resume.intentLabel") }}</span><span>{{ current.intent.join("、") }}</span></div>
          </div>
        </div>

        <!-- 教育经历 -->
        <div class="preview-section">
          <h3>{{ $t("views.portal.resume.edu") }}</h3>
          <div v-for="edu in current.education" :key="edu.school" class="entry-item">
            <div class="entry-head">
              <span class="entry-title">{{ edu.school }} · {{ edu.major }}</span>
              <span class="entry-time">{{ edu.range }}</span>
            </div>
            <p class="entry-detail">{{ edu.degree }} · GPA {{ edu.gpa }}</p>
          </div>
        </div>

        <!-- 实践经历 -->
        <div class="preview-section">
          <h3>{{ $t("views.portal.resume.practice") }}</h3>
          <div v-for="p in current.practice" :key="p.org" class="entry-item">
            <div class="entry-head">
              <span class="entry-title">{{ p.org }} · {{ p.role }}</span>
              <span class="entry-time">{{ p.range }}</span>
            </div>
            <p class="entry-detail">{{ p.desc }}</p>
          </div>
        </div>

        <!-- 项目经历 -->
        <div class="preview-section">
          <h3>{{ $t("views.portal.resume.project") }}</h3>
          <div v-for="proj in current.projects" :key="proj.name" class="entry-item">
            <div class="entry-head">
              <span class="entry-title">{{ proj.name }} · {{ proj.role }}</span>
              <span class="entry-time">{{ proj.range }}</span>
            </div>
            <p class="entry-detail">{{ proj.desc }}</p>
            <div class="entry-skills">
              <span v-for="s in proj.stack" :key="s" class="skill-chip">{{ s }}</span>
            </div>
          </div>
        </div>

        <!-- 技能标签 -->
        <div class="preview-section">
          <h3>{{ $t("views.portal.resume.skills") }}</h3>
          <div class="skill-cloud">
            <span v-for="s in current.skills" :key="s" class="skill-chip">{{ s }}</span>
          </div>
        </div>

        <!-- 内容顺序 -->
        <div class="preview-section">
          <h3>{{ $t("views.portal.resume.order") }}</h3>
          <div class="order-list">
            <div v-for="(sec, idx) in sectionOrder" :key="sec" class="order-item">
              <span class="order-idx">{{ idx + 1 }}</span>
              <span class="order-name">{{ sectionLabel(sec) }}</span>
              <div class="order-btns">
                <el-button text size="small" :disabled="idx === 0" @click="moveSection(idx, -1)">{{ $t("views.portal.resume.up") }}</el-button>
                <el-button text size="small" :disabled="idx === sectionOrder.length - 1" @click="moveSection(idx, 1)">{{ $t("views.portal.resume.down") }}</el-button>
              </div>
            </div>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { Upload, Plus } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

interface Resume {
  id: string;
  title: string;
  status: "approved" | "pending";
  source: "edit" | "upload";
  updatedAt: string;
  name: string;
  phone: string;
  email: string;
  intent: string[];
  education: { school: string; major: string; degree: string; range: string; gpa: string }[];
  practice: { org: string; role: string; range: string; desc: string }[];
  projects: { name: string; role: string; range: string; desc: string; stack: string[] }[];
  skills: string[];
}

const resumes = ref<Resume[]>([
  {
    id: "r1", title: "Java后端投递版", status: "approved", source: "edit", updatedAt: "10-22 14:30",
    name: "许星河", phone: "138****0028", email: "xinghe.demo@example.com", intent: ["大模型应用工程师", "Java后端开发工程师"],
    education: [{ school: "江城大学", major: "软件工程", degree: "本科", range: "2023-09 ~ 2027-06", gpa: "3.41" }],
    practice: [{ org: "江城大学智能应用创新工作坊", role: "AI应用开发实践", range: "2026-07 ~ 2026-08", desc: "参与校园智能助手 RAG 链路落地，负责检索召回与 prompt 编排。" }],
    projects: [
      { name: "梧桐校园资料问答服务", role: "RAG后端与接口开发", range: "2026-02 ~ 2026-06", desc: "基于 FastAPI + pgvector 搭建校园规章问答服务，支持 SSE 流式输出与多轮上下文。", stack: ["FastAPI", "PostgreSQL", "pgvector", "Redis", "SSE"] },
      { name: "拾贝材料摘要与核对助手", role: "结构化提取与任务编排", range: "2026-07 ~ 2026-09", desc: "将非结构化材料解析为结构化字段，支持人工校对与任务编排。", stack: ["Python", "LangChain", "OpenAI"] }
    ],
    skills: ["Python", "Java", "MySQL", "Redis", "Linux", "Git", "FastAPI", "RAG", "pgvector"]
  },
  {
    id: "r2", title: "大模型方向定制版", status: "pending", source: "upload", updatedAt: "10-20 09:12",
    name: "许星河", phone: "138****0028", email: "xinghe.demo@example.com", intent: ["大模型应用工程师"],
    education: [{ school: "江城大学", major: "软件工程", degree: "本科", range: "2023-09 ~ 2027-06", gpa: "3.41" }],
    practice: [{ org: "江城大学智能应用创新工作坊", role: "AI应用开发实践", range: "2026-07 ~ 2026-08", desc: "探索 Agent 编排与工具调用，沉淀多智能体协作模板。" }],
    projects: [
      { name: "拾贝材料摘要与核对助手", role: "结构化提取与任务编排", range: "2026-07 ~ 2026-09", desc: "文档解析 + 任务编排 + 人工校对闭环。", stack: ["Python", "LangChain", "OpenAI"] }
    ],
    skills: ["Python", "LangChain", "RAG", "FastAPI", "pgvector", "LLM"]
  },
  {
    id: "r3", title: "通用版简历", status: "approved", source: "edit", updatedAt: "10-15 20:05",
    name: "许星河", phone: "138****0028", email: "xinghe.demo@example.com", intent: ["Java后端开发工程师", "测试开发工程师"],
    education: [{ school: "江城大学", major: "软件工程", degree: "本科", range: "2023-09 ~ 2027-06", gpa: "3.41" }],
    practice: [],
    projects: [
      { name: "梧桐校园资料问答服务", role: "RAG后端与接口开发", range: "2026-02 ~ 2026-06", desc: "校园规章问答服务后端。", stack: ["FastAPI", "PostgreSQL", "Redis"] }
    ],
    skills: ["Java", "Python", "MySQL", "Linux", "Git"]
  }
]);

const selectedId = ref("r1");
const current = computed(() => resumes.value.find(r => r.id === selectedId.value));

const sectionOrder = ref(["basic", "edu", "practice", "project", "skills"]);

const statusLabel = (s: string) => s === "approved" ? t("views.portal.resume.status.approved") : t("views.portal.resume.status.pending");
const sourceLabel = (s: string) => s === "edit" ? t("views.portal.resume.src.edit") : t("views.portal.resume.src.upload");
const sectionLabel = (sec: string) => {
  const map: Record<string, string> = { basic: t("views.portal.resume.basic"), edu: t("views.portal.resume.edu"), practice: t("views.portal.resume.practice"), project: t("views.portal.resume.project"), skills: t("views.portal.resume.skills") };
  return map[sec] ?? sec;
};

const moveSection = (idx: number, dir: number) => {
  const target = idx + dir;
  if (target < 0 || target >= sectionOrder.value.length) return;
  const arr = sectionOrder.value;
  const tmp = arr[idx]!;
  arr[idx] = arr[target]!;
  arr[target] = tmp;
};

const handleUpload = () => ElMessage.info(t("views.portal.resume.uploadTip"));
const handleCreate = () => ElMessage.info(t("views.portal.resume.createTip"));
</script>

<style lang="scss" scoped>
.resume-page {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.board-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); }
  .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
}

.resume-layout {
  display: grid;
  grid-template-columns: 280px 1fr;
  gap: 14px;
  align-items: start;
}

.resume-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 10px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 14px;
}

.resume-card {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  border: 1px solid transparent;
  border-radius: 10px;
  background: transparent;
  text-align: left;
  cursor: pointer;
  transition: background 0.18s, border-color 0.18s;
  .resume-card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; .resume-title { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } }
  .resume-meta { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); }
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); }
  &.active { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); border-color: var(--el-color-primary); }
}

.resume-preview {
  padding: 18px 22px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 14px;
}

.preview-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--el-border-color-lighter);
  h2 { margin: 0; font-size: 18px; font-weight: 700; color: var(--el-text-color-primary); }
  .preview-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
}

.preview-section {
  padding: 16px 0;
  border-bottom: 1px solid var(--el-border-color-lighter);
  &:last-child { border-bottom: 0; }
  h3 { margin: 0 0 10px; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
}

.info-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 8px 24px;
  > div { display: flex; gap: 8px; font-size: 13px; .info-label { color: var(--el-text-color-secondary); flex-shrink: 0; } }
}

.entry-item {
  padding: 8px 0;
  .entry-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; .entry-title { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } .entry-time { font-size: 12px; color: var(--el-text-color-secondary); } }
  .entry-detail { margin: 4px 0 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); }
  .entry-skills { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 6px; }
}

.skill-cloud {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.skill-chip {
  padding: 3px 10px;
  border-radius: 6px;
  font-size: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
  color: var(--el-text-color-regular);
}

.order-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.order-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 6px 10px;
  border-radius: 8px;
  background: var(--el-fill-color-light);
  .order-idx { width: 22px; height: 22px; display: flex; align-items: center; justify-content: center; border-radius: 50%; background: var(--el-color-primary); color: #fff; font-size: 12px; }
  .order-name { flex: 1; font-size: 13px; }
  .order-btns { display: flex; gap: 4px; }
}

@media (max-width: 900px) {
  .resume-layout { grid-template-columns: 1fr; }
}
</style>