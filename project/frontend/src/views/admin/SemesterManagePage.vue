<template>
  <div class="p-16px">
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px">
        <el-button type="primary" :icon="Plus" @click="openEdit(null)">{{ $t('views.admin.semester.add') }}</el-button>
        <el-button :icon="Refresh" @click="loadList">{{ $t('common.btn.refresh') }}</el-button>
      </div>
    </el-card>

    <el-card shadow="never">
      <el-table :data="semesterList" stripe border>
        <el-table-column prop="name" :label="$t('views.admin.semester.table.name')" width="180" />
        <el-table-column prop="code" :label="$t('views.admin.semester.table.code')" width="140" />
        <el-table-column :label="$t('views.admin.semester.table.period')" width="240">
          <template #default="{ row }">{{ row.start_date }} {{ $t('common.connector.to') }} {{ row.end_date }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.semester.table.isCurrent')" width="100">
          <template #default="{ row }">
            <el-tag v-if="row.is_current" type="success">{{ $t('common.tag.current') }}</el-tag>
            <span v-else>—</span>
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.semester.table.sections')" min-width="300">
          <template #default="{ row }">
            <span v-for="p in row.periods" :key="p.index" class="m-r-8px text-12px">
              {{ $t('views.admin.semester.label.section', { n: p.index }) }} {{ p.start }}-{{ p.end }}
            </span>
          </template>
        </el-table-column>
        <el-table-column :label="$t('common.table.status')" width="100">
          <template #default="{ row }">
            <el-tag :type="SEMESTER_STATUS_DICT[row.status as SemesterStatus]?.tagType || 'info'">{{ SEMESTER_STATUS_DICT[row.status as SemesterStatus]?.label || row.status }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column :label="$t('common.table.operation')" width="160" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openEdit(row)">{{ $t('common.btn.edit') }}</el-button>
            <el-button v-if="!row.is_current" link type="success" @click="setCurrent(row)">{{ $t('views.admin.semester.btn.setCurrent') }}</el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-card>

    <el-dialog v-model="editVisible" :title="editForm.id ? $t('views.admin.semester.dialog.edit') : $t('views.admin.semester.dialog.add')" width="640px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item :label="$t('views.admin.semester.form.name')" prop="name">
          <el-input v-model="editForm.name" :placeholder="$t('views.admin.semester.placeholder.name')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.semester.form.code')" prop="code">
          <el-input v-model="editForm.code" :placeholder="$t('views.admin.semester.placeholder.code')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.semester.form.startDate')" prop="start_date">
          <el-date-picker v-model="editForm.start_date" type="date" value-format="YYYY-MM-DD" class="w-100%" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.semester.form.endDate')" prop="end_date">
          <el-date-picker v-model="editForm.end_date" type="date" value-format="YYYY-MM-DD" class="w-100%" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.semester.form.sectionTime')">
          <div v-for="(p, i) in editForm.periods" :key="i" class="flex flex-items-center gap-8px m-b-8px">
            <span class="w-60px">{{ $t('views.admin.semester.label.section', { n: p.index }) }}</span>
            <el-time-picker v-model="p.start" format="HH:mm" value-format="HH:mm" :placeholder="$t('views.admin.semester.placeholder.start')" />
            <el-time-picker v-model="p.end" format="HH:mm" value-format="HH:mm" :placeholder="$t('views.admin.semester.placeholder.end')" />
            <el-button link type="danger" :icon="Delete" @click="editForm.periods.splice(i, 1)" />
          </div>
          <el-button :icon="Plus" size="small" @click="editForm.periods.push({ index: editForm.periods.length + 1, start: '', end: '' })">{{ $t('views.admin.semester.btn.addSection') }}</el-button>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" @click="handleSubmit">{{ $t('common.btn.save') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Refresh, Delete } from "@element-plus/icons-vue";
import { SEMESTER_STATUS_DICT, SEMESTER_STATUS_KEY, type SemesterStatus } from "@/dict/semester-status.ts";

const { t } = useI18n();

interface Period { index: number; start: string; end: string; }
interface SemesterRow {
  id: string; name: string; code: string; start_date: string; end_date: string;
  is_current: boolean; status: string; periods: Period[];
}

const semesterList = ref<SemesterRow[]>([
  { id: "s1", name: "2026秋季学期", code: "2026-2", start_date: "2026-09-01", end_date: "2027-01-17", is_current: true, status: "active", periods: [
    { index: 1, start: "08:00", end: "08:45" }, { index: 2, start: "08:55", end: "09:40" }, { index: 3, start: "10:00", end: "10:45" }, { index: 4, start: "10:55", end: "11:40" },
    { index: 5, start: "14:00", end: "14:45" }, { index: 6, start: "14:55", end: "15:40" }, { index: 7, start: "16:00", end: "16:45" }, { index: 8, start: "16:55", end: "17:40" }
  ]},
  { id: "s2", name: "2026春季学期", code: "2026-1", start_date: "2026-02-24", end_date: "2026-06-28", is_current: false, status: "active", periods: [
    { index: 1, start: "08:00", end: "08:45" }, { index: 2, start: "08:55", end: "09:40" }, { index: 3, start: "10:00", end: "10:45" }, { index: 4, start: "10:55", end: "11:40" }
  ]},
  { id: "s3", name: "2025秋季学期", code: "2025-2", start_date: "2025-09-01", end_date: "2026-01-18", is_current: false, status: "archived", periods: [
    { index: 1, start: "08:00", end: "08:45" }, { index: 2, start: "08:55", end: "09:40" }
  ]}
]);

const loadList = () => {};
const editVisible = ref(false);
const editFormRef = ref<FormInstance>();
const editForm = reactive<SemesterRow & { id: string }>({
  id: "", name: "", code: "", start_date: "", end_date: "", is_current: false, status: SEMESTER_STATUS_KEY.ACTIVE, periods: []
});
const editRules = {
  name: [{ required: true, message: t('views.admin.semester.msg.reqName'), trigger: "blur" }],
  code: [{ required: true, message: t('views.admin.semester.msg.reqCode'), trigger: "blur" }],
  start_date: [{ required: true, message: t('views.admin.semester.msg.reqStartDate'), trigger: "change" }],
  end_date: [{ required: true, message: t('views.admin.semester.msg.reqEndDate'), trigger: "change" }]
};

const openEdit = (row: SemesterRow | null) => {
  if (row) {
    Object.assign(editForm, JSON.parse(JSON.stringify(row)));
  } else {
    Object.assign(editForm, { id: "", name: "", code: "", start_date: "", end_date: "", is_current: false, status: SEMESTER_STATUS_KEY.ACTIVE, periods: [{ index: 1, start: "08:00", end: "08:45" }] });
  }
  editVisible.value = true;
};

const handleSubmit = async () => {
  if (!editFormRef.value) return;
  await editFormRef.value.validate();
  if (editForm.id) {
    const idx = semesterList.value.findIndex(s => s.id === editForm.id);
    if (idx > -1) semesterList.value[idx] = { ...editForm };
    ElMessage.success(t('views.admin.semester.msg.editSuccess'));
  } else {
    semesterList.value.unshift({ ...editForm, id: "s" + Date.now() });
    ElMessage.success(t('views.admin.semester.msg.addSuccess'));
  }
  editVisible.value = false;
};

const setCurrent = async (row: SemesterRow) => {
  await ElMessageBox.confirm(t('views.admin.semester.msg.confirmSetCurrent', { name: row.name }), t('views.admin.semester.msg.setCurrentTitle'), { type: "warning" });
  semesterList.value.forEach(s => { s.is_current = s.id === row.id; });
  ElMessage.success(t('views.admin.semester.msg.setCurrentSuccess'));
};

onMounted(() => { loadList(); });
</script>