<template>
  <div class="tr-page">
    <header class="board-head"><div><h1>{{ $t("views.teacher.resumes.title") }}</h1><p class="board-sub">{{ $t("views.teacher.resumes.subtitle") }}</p></div></header>
    <div class="tr-layout">
      <aside class="tr-list">
        <button v-for="r in resumes" :key="r.id" type="button" class="tr-item" :class="{ active: selectedId === r.id }" @click="selectedId = r.id">
          <div class="tr-item-head"><span class="tr-student">{{ r.student }}</span><el-tag :type="r.status === 'approved' ? 'success' : r.status === 'rejected' ? 'danger' : 'warning'" size="small" effect="light">{{ statusLabel(r.status) }}</el-tag></div>
          <p class="tr-meta">{{ r.position }} · {{ r.updatedAt }}</p>
        </button>
      </aside>
      <section class="tr-detail" v-if="current">
        <div class="tr-detail-head"><h2>{{ current.student }} · {{ current.position }}</h2><el-tag :type="current.status === 'approved' ? 'success' : current.status === 'rejected' ? 'danger' : 'warning'" effect="light">{{ statusLabel(current.status) }}</el-tag></div>
        <div class="tr-section"><h3>{{ $t("views.teacher.resumes.edu") }}</h3><div v-for="e in current.education" :key="e.school" class="tr-entry"><span class="tr-entry-title">{{ e.school }} · {{ e.major }}</span><span class="tr-entry-time">{{ e.range }}</span><p>{{ e.degree }} · GPA {{ e.gpa }}</p></div></div>
        <div class="tr-section"><h3>{{ $t("views.teacher.resumes.intern") }}</h3><div v-for="i in current.internships" :key="i.org" class="tr-entry"><span class="tr-entry-title">{{ i.org }} · {{ i.role }}</span><span class="tr-entry-time">{{ i.range }}</span><p>{{ i.desc }}</p></div></div>
        <div class="tr-section"><h3>{{ $t("views.teacher.resumes.project") }}</h3><div v-for="p in current.projects" :key="p.name" class="tr-entry"><span class="tr-entry-title">{{ p.name }} · {{ p.role }}</span><span class="tr-entry-time">{{ p.range }}</span><p>{{ p.desc }}</p></div></div>
        <div class="tr-actions" v-if="current.status === 'pending'">
          <el-button type="success" @click="handleReview('approved')">{{ $t("views.teacher.resumes.approve") }}</el-button>
          <el-button type="danger" @click="handleReview('rejected')">{{ $t("views.teacher.resumes.reject") }}</el-button>
        </div>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
const { t } = useI18n();
interface Resume { id: string; student: string; position: string; status: "pending" | "approved" | "rejected"; updatedAt: string; education: { school: string; major: string; degree: string; range: string; gpa: string }[]; internships: { org: string; role: string; range: string; desc: string }[]; projects: { name: string; role: string; range: string; desc: string }[]; }
const selectedId = ref("r1");
const resumes = ref<Resume[]>([
  { id: "r1", student: "许星河", position: "Java后端开发工程师", status: "pending", updatedAt: "10-22 14:30", education: [{ school: "江城大学", major: "软件工程", degree: "本科", range: "2023-09~2027-06", gpa: "3.41" }], internships: [{ org: "江城大学智能应用创新工作坊", role: "AI应用开发实践", range: "2026-07~2026-08", desc: "参与校园智能助手 RAG 链路落地。" }], projects: [{ name: "梧桐校园资料问答服务", role: "RAG后端开发", range: "2026-02~2026-06", desc: "基于 FastAPI + pgvector 搭建校园规章问答服务。" }] },
  { id: "r2", student: "林晓晴", position: "大模型应用工程师", status: "pending", updatedAt: "10-20 09:12", education: [{ school: "江城大学", major: "人工智能", degree: "本科", range: "2023-09~2027-06", gpa: "3.65" }], internships: [], projects: [{ name: "拾贝材料摘要助手", role: "结构化提取", range: "2026-07~2026-09", desc: "文档解析 + 任务编排 + 人工校对闭环。" }] },
  { id: "r3", student: "陈宇轩", position: "前端开发工程师", status: "approved", updatedAt: "10-18 16:00", education: [{ school: "江城大学", major: "软件工程", degree: "本科", range: "2023-09~2027-06", gpa: "3.28" }], internships: [{ org: "蚂蚁集团", role: "前端实习", range: "2026-06~2026-08", desc: "参与中后台组件库开发。" }], projects: [{ name: "校园活动平台", role: "前端负责人", range: "2026-03~2026-05", desc: "Vue3 + Element Plus 校园活动报名平台。" }] },
  { id: "r4", student: "赵敏", position: "数据分析师", status: "rejected", updatedAt: "10-15 11:20", education: [{ school: "江城大学", major: "统计学", degree: "本科", range: "2023-09~2027-06", gpa: "3.52" }], internships: [], projects: [{ name: "校园消费数据分析", role: "分析负责人", range: "2026-04~2026-06", desc: "基于校园一卡通数据做消费画像分析。" }] }
]);
const current = computed(() => resumes.value.find(r => r.id === selectedId.value) ?? null);
const statusLabel = (s: string) => s === "approved" ? t("views.teacher.resumes.st.approved") : s === "rejected" ? t("views.teacher.resumes.st.rejected") : t("views.teacher.resumes.st.pending");
const handleReview = (action: "approved" | "rejected") => { if (current.value) { current.value.status = action; ElMessage.success(action === "approved" ? t("views.teacher.resumes.approvedMsg", { n: current.value.student }) : t("views.teacher.resumes.rejectedMsg", { n: current.value.student })); } };
</script>

<style lang="scss" scoped>
.tr-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.tr-layout { display: grid; grid-template-columns: 280px 1fr; gap: 14px; align-items: start; }
.tr-list { display: flex; flex-direction: column; gap: 4px; padding: 10px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; }
.tr-item { display: flex; flex-direction: column; gap: 4px; padding: 10px; border: 1px solid transparent; border-radius: 10px; background: transparent; text-align: left; cursor: pointer; .tr-item-head { display: flex; align-items: center; justify-content: space-between; .tr-student { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } } .tr-meta { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); } &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); } &.active { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); border-color: var(--el-color-primary); } }
.tr-detail { padding: 18px 22px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; .tr-detail-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding-bottom: 14px; border-bottom: 1px solid var(--el-border-color-lighter); h2 { margin: 0; font-size: 18px; font-weight: 700; } } }
.tr-section { padding: 14px 0; border-bottom: 1px solid var(--el-border-color-lighter); &:last-child { border-bottom: 0; } h3 { margin: 0 0 10px; font-size: 15px; font-weight: 600; } }
.tr-entry { padding: 6px 0; .tr-entry-title { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } .tr-entry-time { font-size: 12px; color: var(--el-text-color-secondary); float: right; } p { margin: 4px 0 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); } }
.tr-actions { display: flex; gap: 10px; margin-top: 14px; }
@media (max-width: 900px) { .tr-layout { grid-template-columns: 1fr; } }
</style>