<template>
  <div class="p-16px">
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px">
        <el-button type="primary" :icon="Plus" @click="openEdit(null)">新增学期</el-button>
        <el-button :icon="Refresh" @click="loadList">刷新</el-button>
      </div>
    </el-card>

    <el-card shadow="never">
      <el-table :data="semesterList" stripe border>
        <el-table-column prop="name" label="学期名称" width="180" />
        <el-table-column prop="code" label="学期代码" width="140" />
        <el-table-column label="起止时间" width="240">
          <template #default="{ row }">{{ row.start_date }} 至 {{ row.end_date }}</template>
        </el-table-column>
        <el-table-column label="当前学期" width="100">
          <template #default="{ row }">
            <el-tag v-if="row.is_current" type="success">当前</el-tag>
            <span v-else>—</span>
          </template>
        </el-table-column>
        <el-table-column label="节次配置" min-width="300">
          <template #default="{ row }">
            <span v-for="p in row.periods" :key="p.index" class="m-r-8px text-12px">
              第{{ p.index }}节 {{ p.start }}-{{ p.end }}
            </span>
          </template>
        </el-table-column>
        <el-table-column label="状态" width="100">
          <template #default="{ row }">
            <el-tag :type="row.status === 'active' ? 'success' : 'info'">{{ row.status === 'active' ? '启用' : '归档' }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="160" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-button v-if="!row.is_current" link type="success" @click="setCurrent(row)">设为当前</el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-card>

    <el-dialog v-model="editVisible" :title="editForm.id ? '编辑学期' : '新增学期'" width="640px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item label="学期名称" prop="name">
          <el-input v-model="editForm.name" placeholder="如：2026秋季学期" />
        </el-form-item>
        <el-form-item label="学期代码" prop="code">
          <el-input v-model="editForm.code" placeholder="如：2026-2" />
        </el-form-item>
        <el-form-item label="开始日期" prop="start_date">
          <el-date-picker v-model="editForm.start_date" type="date" value-format="YYYY-MM-DD" class="w-100%" />
        </el-form-item>
        <el-form-item label="结束日期" prop="end_date">
          <el-date-picker v-model="editForm.end_date" type="date" value-format="YYYY-MM-DD" class="w-100%" />
        </el-form-item>
        <el-form-item label="节次时间">
          <div v-for="(p, i) in editForm.periods" :key="i" class="flex flex-items-center gap-8px m-b-8px">
            <span class="w-60px">第{{ p.index }}节</span>
            <el-time-picker v-model="p.start" format="HH:mm" value-format="HH:mm" placeholder="开始" />
            <el-time-picker v-model="p.end" format="HH:mm" value-format="HH:mm" placeholder="结束" />
            <el-button link type="danger" :icon="Delete" @click="editForm.periods.splice(i, 1)" />
          </div>
          <el-button :icon="Plus" size="small" @click="editForm.periods.push({ index: editForm.periods.length + 1, start: '', end: '' })">添加节次</el-button>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">取消</el-button>
        <el-button type="primary" @click="handleSubmit">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Refresh, Delete } from "@element-plus/icons-vue";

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
  id: "", name: "", code: "", start_date: "", end_date: "", is_current: false, status: "active", periods: []
});
const editRules = {
  name: [{ required: true, message: "请输入学期名称", trigger: "blur" }],
  code: [{ required: true, message: "请输入学期代码", trigger: "blur" }],
  start_date: [{ required: true, message: "请选择开始日期", trigger: "change" }],
  end_date: [{ required: true, message: "请选择结束日期", trigger: "change" }]
};

const openEdit = (row: SemesterRow | null) => {
  if (row) {
    Object.assign(editForm, JSON.parse(JSON.stringify(row)));
  } else {
    Object.assign(editForm, { id: "", name: "", code: "", start_date: "", end_date: "", is_current: false, status: "active", periods: [{ index: 1, start: "08:00", end: "08:45" }] });
  }
  editVisible.value = true;
};

const handleSubmit = async () => {
  if (!editFormRef.value) return;
  await editFormRef.value.validate();
  if (editForm.id) {
    const idx = semesterList.value.findIndex(s => s.id === editForm.id);
    if (idx > -1) semesterList.value[idx] = { ...editForm };
    ElMessage.success("编辑成功");
  } else {
    semesterList.value.unshift({ ...editForm, id: "s" + Date.now() });
    ElMessage.success("新增成功");
  }
  editVisible.value = false;
};

const setCurrent = async (row: SemesterRow) => {
  await ElMessageBox.confirm(`确认将 ${row.name} 设为当前学期？`, "设置当前学期", { type: "warning" });
  semesterList.value.forEach(s => { s.is_current = s.id === row.id; });
  ElMessage.success("设置成功");
};

onMounted(() => { loadList(); });
</script>