<template>
  <div class="ts-page" v-loading="loading">
    <header class="board-head"><div><h1>{{ $t("views.teacher.students.title") }}</h1><p class="board-sub">{{ $t("views.teacher.students.subtitle") }}</p></div></header>
    <div class="ts-stats">
      <div class="ts-stat-card"><span class="ts-stat-num">{{ students.length }}</span><span class="ts-stat-label">{{ $t("views.teacher.students.total") }}</span></div>
      <div class="ts-stat-card"><span class="ts-stat-num text-success">{{ confirmedCount }}</span><span class="ts-stat-label">{{ $t("views.teacher.students.confirmed") }}</span></div>
      <div class="ts-stat-card"><span class="ts-stat-num text-warning">{{ pendingCount }}</span><span class="ts-stat-label">{{ $t("views.teacher.students.unregistered") }}</span></div>
    </div>
    <div class="ts-filter">
      <el-input v-model="searchKey" size="small" style="width:220px" :placeholder="$t('views.teacher.students.search')" :prefix-icon="Search" clearable />
      <el-select v-model="statusFilter" size="small" style="width:130px">
        <el-option :label="$t('views.teacher.students.allStatus')" value="" />
        <el-option :label="$t('views.teacher.students.confirmed')" value="confirmed" />
        <el-option :label="$t('views.teacher.students.unregistered')" value="pending" />
      </el-select>
    </div>
    <el-table :data="filteredStudents" stripe>
      <el-table-column :label="$t('views.teacher.students.t.name')" prop="student_name" width="100"><template #default="{ row }">{{ row.student_name || '—' }}</template></el-table-column>
      <el-table-column label="学号" prop="student_no" width="120"><template #default="{ row }">{{ row.student_no || '—' }}</template></el-table-column>
      <el-table-column :label="$t('views.teacher.students.t.destination')" min-width="180">
        <template #default="{ row }">
          <el-tag v-if="row.kind === 'employment'" type="primary" size="small" effect="light">{{ row.company || '就业' }}{{ row.position ? ' · ' + row.position : '' }}</el-tag>
          <el-tag v-else-if="row.kind === 'further_study'" type="success" size="small" effect="light">{{ row.institution_name || '升学' }}</el-tag>
          <el-tag v-else-if="row.kind === 'job_hunting'" type="warning" size="small" effect="light">求职中</el-tag>
          <span v-else class="ts-empty">—</span>
        </template>
      </el-table-column>
      <el-table-column :label="$t('views.teacher.students.t.status')" width="100">
        <template #default="{ row }">
          <el-tag :type="statusType(row.status)" size="small" effect="light">{{ statusLabel(row.status) }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column label="操作" width="100">
        <template #default="{ row }">
          <el-button v-if="row.status === 'pending'" text size="small" type="primary" @click="confirmDest(row)">确认</el-button>
          <el-button v-if="row.status === 'pending'" text size="small" type="danger" @click="rejectDest(row)">退回</el-button>
        </template>
      </el-table-column>
    </el-table>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { Search } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox } from "element-plus";
import { getTeacherDestinationsApi, reviewDestinationApi, type DestinationTeacherItem } from "@/api/destination.ts";

const { t } = useI18n();
const loading = ref(false);
const searchKey = ref("");
const statusFilter = ref("");
const students = ref<DestinationTeacherItem[]>([]);

const confirmedCount = computed(() => students.value.filter(s => s.status === "confirmed").length);
const pendingCount = computed(() => students.value.filter(s => s.status === "pending").length);

const filteredStudents = computed(() => {
  let l = students.value.slice();
  if (statusFilter.value === "confirmed") l = l.filter(s => s.status === "confirmed");
  else if (statusFilter.value === "pending") l = l.filter(s => s.status === "pending");
  if (searchKey.value) {
    const k = searchKey.value.toLowerCase();
    l = l.filter(s => (s.student_name ?? "").toLowerCase().includes(k) || (s.student_no ?? "").toLowerCase().includes(k));
  }
  return l;
});

const statusLabel = (s: string) => {
  if (s === "confirmed") return t("views.teacher.students.confirmed");
  if (s === "rejected") return "已退回";
  return t("views.teacher.students.unregistered");
};
const statusType = (s: string): "success" | "warning" | "danger" => {
  if (s === "confirmed") return "success";
  if (s === "rejected") return "danger";
  return "warning";
};

const confirmDest = async (row: DestinationTeacherItem) => {
  try {
    await ElMessageBox.confirm(`确认 ${row.student_name ?? "该学生"} 的去向登记？`, "确认去向", { type: "warning" });
  } catch { return; }
  try {
    const updated = await reviewDestinationApi(row.student_id, "confirm");
    const idx = students.value.findIndex(s => s.student_id === row.student_id);
    if (idx >= 0) students.value[idx] = { ...students.value[idx]!, ...updated };
    ElMessage.success("已确认去向");
  } catch { /* 拦截器已提示 */ }
};

const rejectDest = async (row: DestinationTeacherItem) => {
  let reason = "";
  try {
    const res = await ElMessageBox.prompt("请填写退回原因", "退回去向", {
      confirmButtonText: "确定", cancelButtonText: "取消",
      inputType: "textarea", inputPlaceholder: "学生将看到此原因"
    });
    reason = res.value;
  } catch { return; }
  if (!reason.trim()) { ElMessage.warning("请填写退回原因"); return; }
  try {
    const updated = await reviewDestinationApi(row.student_id, "reject", reason);
    const idx = students.value.findIndex(s => s.student_id === row.student_id);
    if (idx >= 0) students.value[idx] = { ...students.value[idx]!, ...updated };
    ElMessage.success("已退回去向");
  } catch { /* 拦截器已提示 */ }
};

onMounted(async () => {
  loading.value = true;
  try {
    const res = await getTeacherDestinationsApi();
    students.value = res.items ?? [];
  } catch {
    students.value = [];
  } finally {
    loading.value = false;
  }
});
</script>

<style lang="scss" scoped>
.ts-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.ts-stats { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; }
.ts-stat-card { display: flex; flex-direction: column; align-items: center; padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; .ts-stat-num { font-size: 28px; font-weight: 700; color: var(--el-color-primary); } .text-success { color: var(--el-color-success); } .text-warning { color: var(--el-color-warning); } .ts-stat-label { font-size: 13px; color: var(--el-text-color-secondary); margin-top: 4px; } }
.ts-filter { display: flex; gap: 8px; }
.ts-empty { color: var(--el-text-color-secondary); }
</style>