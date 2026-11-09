<template>
  <div class="tr-page" v-loading="loading">
    <header class="board-head"><div><h1>{{ $t("views.teacher.resumes.title") }}</h1><p class="board-sub">{{ $t("views.teacher.resumes.subtitle") }}</p></div></header>
    <div class="tr-layout">
      <aside class="tr-list">
        <p v-if="!resumes.length" class="tr-empty">暂无待审核简历</p>
        <button v-for="r in resumes" :key="r.id" type="button" class="tr-item" :class="{ active: selectedId === r.id }" @click="selectResume(r.id)">
          <div class="tr-item-head">
            <span class="tr-student">{{ r.student_name }}</span>
            <el-tag :type="statusType(r.status)" size="small" effect="light">{{ statusLabel(r.status) }}</el-tag>
          </div>
          <p class="tr-meta">{{ r.title }} · {{ fmtTime(r.updated_at) }}</p>
        </button>
      </aside>
      <section class="tr-detail" v-if="current">
        <div class="tr-detail-head">
          <h2>{{ current.student_name }} · {{ current.title }}</h2>
          <el-tag :type="statusType(current.status)" effect="light">{{ statusLabel(current.status) }}</el-tag>
        </div>
        <div v-for="sec in sections" :key="sec.title" class="tr-section">
          <h3>{{ sec.title }}</h3>
          <div v-for="(item, i) in sec.items" :key="i" class="tr-entry"><p style="white-space: pre-wrap;">{{ formatItem(item) }}</p></div>
        </div>
        <div v-if="!sections.length" class="tr-section"><p class="tr-raw">{{ rawContent }}</p></div>
        <div v-if="current.review_comment" class="tr-review">
          <h3>上次审核意见</h3>
          <p>{{ current.review_comment }}</p>
        </div>
        <div class="tr-actions" v-if="current.status === 'pending'">
          <el-button type="success" :loading="reviewing" @click="handleReview('approved')">{{ $t("views.teacher.resumes.approve") }}</el-button>
          <el-button type="danger" :loading="reviewing" @click="handleReview('needs_revision')">{{ $t("views.teacher.resumes.reject") }}</el-button>
        </div>
      </section>
      <section class="tr-detail tr-empty-pane" v-else>
        <p>选择左侧简历查看详情</p>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import { resumeApi, type Resume } from "@/api/resume.ts";

const { t } = useI18n();
const loading = ref(false);
const reviewing = ref(false);
const selectedId = ref("");
const resumes = ref<Resume[]>([]);
const current = ref<Resume | null>(null);

interface ResumeSection { title: string; items: unknown[]; }

const sections = computed<ResumeSection[]>(() => {
  if (!current.value) return [];
  const c = current.value.content as Record<string, unknown>;
  const secs = c?.sections;
  if (Array.isArray(secs)) {
    return secs
      .filter((s): s is Record<string, unknown> => !!s && typeof s === "object" && "title" in s)
      .map(s => ({
        title: String(s.title ?? ""),
        items: Array.isArray(s.items) ? s.items : []
      }));
  }
  return [];
});

const formatItem = (item: unknown): string => {
  if (typeof item === "string") return item;
  if (item && typeof item === "object") {
    const o = item as Record<string, unknown>;
    if (o.school) return `${o.school ?? ""} ${o.major ?? ""} · ${o.degree ?? ""}（${o.range ?? ""}）· GPA ${o.gpa ?? ""}`;
    if (o.org) return `${o.org ?? ""} · ${o.role ?? ""}（${o.range ?? ""}）\n${o.desc ?? ""}`;
    if (o.name) {
      const stack = Array.isArray(o.stack) ? o.stack.join(" / ") : "";
      return `${o.name ?? ""} · ${o.role ?? ""}（${o.range ?? ""}）\n${o.desc ?? ""}${stack ? "\n技术栈：" + stack : ""}`;
    }
    try { return JSON.stringify(o); } catch { return String(o); }
  }
  return String(item);
};

const rawContent = computed(() => {
  if (!current.value) return "";
  try { return JSON.stringify(current.value.content, null, 2); } catch { return ""; }
});

const statusLabel = (s: string) => {
  if (s === "approved") return t("views.teacher.resumes.st.approved");
  if (s === "needs_revision") return t("views.teacher.resumes.st.rejected");
  return t("views.teacher.resumes.st.pending");
};
const statusType = (s: string): "success" | "warning" | "danger" => {
  if (s === "approved") return "success";
  if (s === "needs_revision") return "danger";
  return "warning";
};
const fmtTime = (iso: string) => (iso ? iso.slice(5, 16).replace("T", " ") : "");

const selectResume = async (id: string) => {
  selectedId.value = id;
  try {
    current.value = await resumeApi.detail("teacher", id);
  } catch { /* 拦截器已提示 */ }
};

const handleReview = async (verdict: "approved" | "needs_revision") => {
  if (!current.value) return;
  let comment = "";
  if (verdict === "needs_revision") {
    try {
      const res = await ElMessageBox.prompt("请填写修改意见", "退回简历", {
        confirmButtonText: "确定", cancelButtonText: "取消",
        inputType: "textarea", inputPlaceholder: "必填，学生将看到此意见"
      });
      comment = res.value;
    } catch { return; }
    if (!comment.trim()) { ElMessage.warning("退回简历时必须填写修改意见"); return; }
  }
  reviewing.value = true;
  try {
    const updated = await resumeApi.review("teacher", current.value.id, verdict, comment);
    const idx = resumes.value.findIndex(r => r.id === updated.id);
    if (idx >= 0) resumes.value[idx] = updated;
    current.value = updated;
    ElMessage.success(verdict === "approved"
      ? t("views.teacher.resumes.approvedMsg", { n: updated.student_name })
      : t("views.teacher.resumes.rejectedMsg", { n: updated.student_name }));
  } catch { /* 拦截器已提示 */ } finally {
    reviewing.value = false;
  }
};

onMounted(async () => {
  loading.value = true;
  try {
    const res = await resumeApi.list("teacher", { page_size: 50 });
    resumes.value = res.items ?? [];
    if (resumes.value.length) await selectResume(resumes.value[0]!.id);
  } catch {
    resumes.value = [];
  } finally {
    loading.value = false;
  }
});
</script>

<style lang="scss" scoped>
.tr-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.tr-layout { display: grid; grid-template-columns: 280px 1fr; gap: 14px; align-items: start; }
.tr-list { display: flex; flex-direction: column; gap: 4px; padding: 10px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; max-height: 70vh; overflow-y: auto; }
.tr-empty { margin: 20px 0; text-align: center; font-size: 13px; color: var(--el-text-color-secondary); }
.tr-item { display: flex; flex-direction: column; gap: 4px; padding: 10px; border: 1px solid transparent; border-radius: 10px; background: transparent; text-align: left; cursor: pointer; .tr-item-head { display: flex; align-items: center; justify-content: space-between; .tr-student { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } } .tr-meta { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); } &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); } &.active { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); border-color: var(--el-color-primary); } }
.tr-detail { padding: 18px 22px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; .tr-detail-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding-bottom: 14px; border-bottom: 1px solid var(--el-border-color-lighter); h2 { margin: 0; font-size: 18px; font-weight: 700; } } }
.tr-empty-pane { display: flex; align-items: center; justify-content: center; min-height: 300px; p { color: var(--el-text-color-secondary); } }
.tr-section { padding: 14px 0; border-bottom: 1px solid var(--el-border-color-lighter); &:last-child { border-bottom: 0; } h3 { margin: 0 0 10px; font-size: 15px; font-weight: 600; } }
.tr-entry { padding: 6px 0; p { margin: 4px 0 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); } }
.tr-raw { white-space: pre-wrap; font-size: 12px; color: var(--el-text-color-secondary); font-family: monospace; }
.tr-review { padding: 14px 0; h3 { margin: 0 0 8px; font-size: 14px; font-weight: 600; color: var(--el-color-warning); } p { margin: 0; font-size: 13px; line-height: 1.6; } }
.tr-actions { display: flex; gap: 10px; margin-top: 14px; }
@media (max-width: 900px) { .tr-layout { grid-template-columns: 1fr; } }
</style>