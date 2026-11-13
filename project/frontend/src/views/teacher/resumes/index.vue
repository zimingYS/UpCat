<template>
  <div class="admin-shell" v-loading="loading">
    <AdminHero :title="$t('views.teacher.resumes.title')" :subtitle="$t('views.teacher.resumes.subtitle')">
      <template #stats>
        <AdminStat :value="resumes.length" label="简历总数" />
        <AdminStat :value="pendingCount" label="待审核" tone="warn" />
        <AdminStat :value="approvedCount" label="已通过" tone="ok" />
        <AdminStat :value="revisionCount" label="需修改" tone="danger" />
      </template>
    </AdminHero>

    <div class="tr-layout">
      <aside class="tr-list">
        <p v-if="!resumes.length" class="tr-empty">暂无待审核简历</p>
        <button v-for="r in resumes" :key="r.id" type="button" class="tr-item" :class="{ active: selectedId === r.id }" @click="selectResume(r.id)">
          <div class="tr-item-head">
            <span class="tr-ava">
              <UserAvatar :name="r.student_name || '?'" :avatar-url="r.student_avatar_url || ''" :size="26" />
            </span>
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
        <div class="tr-paper">
          <ResumePaper
            :name="current.student_name"
            :content="current.content"
            :student-no="current.student_no ?? ''"
            :major="current.major ?? ''"
            :grade="current.grade ?? ''"
          />
        </div>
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

      <!-- 右：学生档案卡片（与管理端同一组件） -->
      <StudentProfileCard
        :name="current?.student_name"
        :avatar-url="current?.student_avatar_url"
        :student-no="current?.student_no"
        :grade="current?.grade"
        :class-name="current?.class_name"
        :major="current?.major"
        :gpa="current?.gpa"
        :goal-direction="current?.goal_direction"
        :skill-tags="current?.skill_tags"
        :holland-code="current?.holland_code"
        :version="current?.version"
        :sections="sectionsOf(current)"
        :review-round="current?.review_round"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import { resumeApi, type Resume } from "@/api/resume.ts";
import ResumePaper from "@/components/resume/ResumePaper.vue";
import StudentProfileCard from "@/components/resume/StudentProfileCard.vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import UserAvatar from "@/components/user/UserAvatar.vue";

const { t } = useI18n();
const loading = ref(false);
const reviewing = ref(false);
const selectedId = ref("");
const resumes = ref<Resume[]>([]);
const current = ref<Resume | null>(null);

const pendingCount = computed(() => resumes.value.filter(r => r.status === "pending").length);
const approvedCount = computed(() => resumes.value.filter(r => r.status === "approved").length);
const revisionCount = computed(() => resumes.value.filter(r => r.status === "needs_revision").length);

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

/** content.sections 结构由后端生成，取不到时回退空数组 */
const sectionsOf = (r: Resume | null): { title: string; items: string[] }[] => {
  const raw = (r?.content as { sections?: { title: string; items: string[] }[] } | undefined)?.sections;
  return Array.isArray(raw) ? raw : [];
};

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
.tr-layout { flex: 1; min-height: 0; display: grid; grid-template-columns: 300px minmax(0, 1fr) 300px; gap: 12px; align-items: stretch; }
.tr-list {
  display: flex; flex-direction: column; gap: 4px; padding: 10px; min-height: 0; overflow-y: auto;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px);
}
.tr-empty { margin: 20px 0; text-align: center; font-size: 13px; color: var(--el-text-color-secondary); }
.tr-item { display: flex; flex-direction: column; gap: 4px; padding: 10px; border: 1px solid transparent; border-radius: 10px; background: transparent; text-align: left; cursor: pointer; .tr-ava { display: inline-flex; flex-shrink: 0; }
.tr-item-head { display: flex; align-items: center; justify-content: space-between; .tr-student { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } } .tr-meta { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); } &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); } &.active { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); border-color: var(--el-color-primary); } }
.tr-detail {
  display: flex; flex-direction: column; min-height: 0; padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px);
  .tr-detail-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding-bottom: 12px; border-bottom: 1px solid color-mix(in srgb, var(--el-border-color) 35%, transparent); h2 { margin: 0; font-size: 16px; font-weight: 600; letter-spacing: -0.01em; } }
}
.tr-paper { flex: 1; min-height: 0; overflow-y: auto; padding: 12px 4px; }
.tr-empty-pane { display: flex; align-items: center; justify-content: center; p { color: var(--el-text-color-secondary); } }
.tr-review { padding: 12px 14px; border-radius: 14px; background: color-mix(in srgb, var(--el-color-warning) 8%, transparent); h3 { margin: 0 0 6px; font-size: 13px; font-weight: 600; color: var(--el-color-warning); } p { margin: 0; font-size: 13px; line-height: 1.6; } }
.tr-actions { display: flex; gap: 10px; padding-top: 12px; }
@media (max-width: 1280px) { .tr-layout { grid-template-columns: 280px minmax(0, 1fr) 280px; } }
@media (max-width: 1100px) { .tr-layout { grid-template-columns: 1fr; } }
</style>