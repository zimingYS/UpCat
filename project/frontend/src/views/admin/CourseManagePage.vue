<template>
  <div class="p-16px">
    <!-- 顶部操作栏 -->
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-upload
          :auto-upload="false"
          :show-file-list="false"
          accept=".csv,.xlsx,.xls"
          :on-change="handleImport"
        >
          <el-button type="primary" :icon="Upload">{{ $t('views.admin.course.import') }}</el-button>
        </el-upload>
        <el-button type="success" :icon="Plus" @click="openEdit(null)">{{ $t('views.admin.course.add') }}</el-button>
        <el-select v-model="termFilter" :placeholder="$t('views.admin.course.termFilter')" clearable class="w-160px" @change="handleSearch">
          <el-option v-for="t in termList" :key="t" :label="t" :value="t" />
        </el-select>
        <el-input v-model="searchKey" :placeholder="$t('views.admin.course.searchPlaceholder')" :prefix-icon="Search" clearable class="w-220px" @keyup.enter="handleSearch" />
        <el-button :icon="Refresh" @click="handleSearch">{{ $t('common.btn.refresh') }}</el-button>
      </div>
    </el-card>

    <!-- 课程列表 -->
    <el-card shadow="never">
      <el-table :data="courseList" stripe border>
        <el-table-column prop="code" :label="$t('views.admin.course.table.code')" width="120" />
        <el-table-column prop="name" :label="$t('views.admin.course.table.name')" min-width="180" show-overflow-tooltip />
        <el-table-column prop="teacher" :label="$t('views.admin.course.table.teacher')" width="100" />
        <el-table-column prop="term" :label="$t('views.admin.course.table.term')" width="160" />
        <el-table-column prop="studentCount" :label="$t('views.admin.course.table.studentCount')" width="90" />
        <el-table-column :label="$t('common.table.operation')" width="180" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openView(row)">{{ $t('common.btn.view') }}</el-button>
            <el-button link type="warning" @click="openEdit(row)">{{ $t('common.btn.edit') }}</el-button>
            <el-button link type="danger" @click="handleDelete(row)">{{ $t('common.btn.delete') }}</el-button>
          </template>
        </el-table-column>
      </el-table>
      <div class="flex flex-justify-end m-t-16px">
        <el-pagination
          v-model:current-page="page.current"
          v-model:page-size="page.size"
          :total="page.total"
          :page-sizes="[10, 20, 50]"
          layout="total, sizes, prev, pager, next, jumper"
          @size-change="loadList"
          @current-change="loadList"
        />
      </div>
    </el-card>

    <!-- 新增/编辑对话框 -->
    <el-dialog v-model="editVisible" :title="editForm.id ? $t('views.admin.course.dialog.edit') : $t('views.admin.course.dialog.add')" width="640px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item :label="$t('views.admin.course.form.code')" prop="code">
          <el-input v-model="editForm.code" :placeholder="$t('views.admin.course.placeholder.code')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.course.form.name')" prop="name">
          <el-input v-model="editForm.name" :placeholder="$t('views.admin.course.placeholder.name')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.course.form.teacher')" prop="teacher">
          <el-input v-model="editForm.teacher" :placeholder="$t('views.admin.course.placeholder.teacher')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.course.form.term')" prop="term">
          <el-select v-model="editForm.term" :placeholder="$t('views.admin.course.placeholder.term')" class="w-100%">
            <el-option v-for="t in termList" :key="t" :label="t" :value="t" />
          </el-select>
        </el-form-item>
        <el-form-item :label="$t('views.admin.course.form.weekday')" prop="weekday">
          <el-select v-model="editForm.weekday" :placeholder="$t('views.admin.course.placeholder.weekday')" class="w-100%">
            <el-option v-for="w in weekList" :key="w" :label="w" :value="w" />
          </el-select>
        </el-form-item>
        <el-form-item :label="$t('views.admin.course.form.sectionRange')" prop="section">
          <el-input v-model="editForm.section" :placeholder="$t('views.admin.course.placeholder.section')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.course.form.weekRange')" prop="weekRange">
          <el-input v-model="editForm.weekRange" :placeholder="$t('views.admin.course.placeholder.week')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.course.form.weekType')" prop="weekType">
          <el-radio-group v-model="editForm.weekType">
            <el-radio label="全">{{ $t('views.admin.course.radio.every') }}</el-radio>
            <el-radio label="单">{{ $t('views.admin.course.radio.odd') }}</el-radio>
            <el-radio label="双">{{ $t('views.admin.course.radio.even') }}</el-radio>
          </el-radio-group>
        </el-form-item>
        <el-form-item :label="$t('views.admin.course.form.classroom')" prop="classroom">
          <el-input v-model="editForm.classroom" :placeholder="$t('views.admin.course.placeholder.classroom')" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" @click="handleEditSubmit">{{ $t('common.btn.save') }}</el-button>
      </template>
    </el-dialog>

    <!-- 查看对话框 -->
    <el-dialog v-model="viewVisible" :title="$t('views.admin.course.dialog.detail')" width="600px">
      <el-descriptions v-if="currentCourse" :column="2" border>
        <el-descriptions-item :label="$t('views.admin.course.form.code')">{{ currentCourse.code }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.admin.course.form.name')">{{ currentCourse.name }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.admin.course.form.teacher')">{{ currentCourse.teacher }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.admin.course.form.term')">{{ currentCourse.term }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.admin.course.form.weekday')">{{ currentCourse.weekday }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.admin.course.form.sectionRange')">{{ currentCourse.section }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.admin.course.form.weekRange')">{{ currentCourse.weekRange }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.admin.course.form.weekType')">{{ currentCourse.weekType }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.admin.course.form.classroom')" :span="2">{{ currentCourse.classroom }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.admin.course.form.studentCount')">{{ currentCourse.studentCount }}</el-descriptions-item>
      </el-descriptions>
      <template #footer>
        <el-button @click="viewVisible = false">{{ $t('common.btn.close') }}</el-button>
      </template>
    </el-dialog>

    <!-- 导入结果对话框 -->
    <el-dialog v-model="importResultVisible" :title="$t('views.admin.course.dialog.importResult')" width="600px">
      <el-result :icon="importResult.failCount === 0 ? 'success' : 'warning'" :title="$t('views.admin.course.msg.importResult', { success: importResult.successCount, fail: importResult.failCount })">
        <template #sub-title>
          <span v-if="importResult.failCount > 0" class="text-13px text-[--el-text-color-secondary]">{{ $t('views.admin.course.msg.importFailDetail') }}</span>
        </template>
      </el-result>
      <el-table v-if="importResult.errors.length > 0" :data="importResult.errors" stripe border class="m-t-16px">
        <el-table-column prop="row" :label="$t('views.admin.course.msg.table.row')" width="80" />
        <el-table-column prop="reason" :label="$t('views.admin.course.msg.table.reason')" min-width="200" show-overflow-tooltip />
      </el-table>
      <template #footer>
        <el-button type="primary" @click="importResultVisible = false">{{ $t('common.btn.ok') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Upload, Plus, Search, Refresh } from "@element-plus/icons-vue";

const { t } = useI18n();

interface CourseRow {
  id: number | null;
  code: string;
  name: string;
  teacher: string;
  term: string;
  weekday: string;
  section: string;
  weekRange: string;
  weekType: string;
  classroom: string;
  studentCount?: number;
  [key: string]: unknown;
}

interface UploadFile {
  name: string;
  [key: string]: unknown;
}

const termList = ["2024春季学期", "2024秋季学期", "2025春季学期"];
const weekList = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

const searchKey = ref("");
const termFilter = ref("");
const page = reactive({ current: 1, size: 10, total: 0 });

const courseList = ref([
  { id: 1, code: "CS101", name: "数据结构与算法", teacher: "刘教授", term: "2024秋季学期", weekday: "周一", section: "1-2节", weekRange: "1-16周", weekType: "全", classroom: "教学楼A栋301", studentCount: 60 },
  { id: 2, code: "CS201", name: "操作系统原理", teacher: "陈教授", term: "2024秋季学期", weekday: "周三", section: "3-4节", weekRange: "1-16周", weekType: "全", classroom: "教学楼B栋205", studentCount: 45 },
  { id: 3, code: "MA101", name: "高等数学（上）", teacher: "王教授", term: "2024秋季学期", weekday: "周二", section: "5-6节", weekRange: "1-16周", weekType: "全", classroom: "教学楼C栋101", studentCount: 120 },
  { id: 4, code: "EN101", name: "大学英语（一）", teacher: "李老师", term: "2024秋季学期", weekday: "周四", section: "1-2节", weekRange: "1-16周", weekType: "全", classroom: "外语楼201", studentCount: 35 }
]);

const handleSearch = () => {
  page.current = 1;
  loadList();
};

const loadList = () => {
  // TODO: api.course.list({ keyword: searchKey.value, term: termFilter.value, page: page.current, size: page.size })
  page.total = courseList.value.length;
};

// 新增/编辑
const editVisible = ref(false);
const editFormRef = ref<FormInstance>();
const editForm = reactive<CourseRow>({
  id: null, code: "", name: "", teacher: "", term: "", weekday: "", section: "", weekRange: "", weekType: "全", classroom: ""
});
const editRules = {
  code: [{ required: true, message: t('views.admin.course.msg.reqCode'), trigger: "blur" }],
  name: [{ required: true, message: t('views.admin.course.msg.reqName'), trigger: "blur" }],
  teacher: [{ required: true, message: t('views.admin.course.msg.reqTeacher'), trigger: "blur" }],
  term: [{ required: true, message: t('views.admin.course.msg.reqTerm'), trigger: "change" }],
  weekday: [{ required: true, message: t('views.admin.course.msg.reqWeekday'), trigger: "change" }],
  section: [{ required: true, message: t('views.admin.course.msg.reqSection'), trigger: "blur" }],
  weekRange: [{ required: true, message: t('views.admin.course.msg.reqWeek'), trigger: "blur" }],
  classroom: [{ required: true, message: t('views.admin.course.msg.reqClassroom'), trigger: "blur" }]
};

const openEdit = (row: CourseRow | null) => {
  if (row) {
    Object.assign(editForm, row);
  } else {
    Object.assign(editForm, { id: null, code: "", name: "", teacher: "", term: "", weekday: "", section: "", weekRange: "", weekType: "全", classroom: "" });
  }
  editVisible.value = true;
};

const handleEditSubmit = async () => {
  if (!editFormRef.value) return;
  await editFormRef.value.validate();
  await ElMessageBox.confirm(t('views.admin.course.msg.confirmSave'), t('common.msg.confirmTitle'), { type: "warning" });
  // TODO: editForm.id ? api.course.update(editForm) : api.course.create(editForm)
  if (editForm.id) {
    const idx = courseList.value.findIndex(i => i.id === editForm.id);
    if (idx > -1) Object.assign(courseList.value[idx]!, editForm);
    ElMessage.success(t('views.admin.course.msg.editSuccess'));
  } else {
    courseList.value.push({ ...editForm, id: Date.now(), studentCount: 0 });
    ElMessage.success(t('views.admin.course.msg.addSuccess'));
  }
  editVisible.value = false;
};

const handleDelete = async (row: CourseRow) => {
  await ElMessageBox.confirm(t('views.admin.course.msg.confirmDelete', { name: row.name }), t('common.msg.dangerTitle'), { type: "error" });
  // TODO: api.course.delete(row.id)
  courseList.value = courseList.value.filter(i => i.id !== row.id);
  ElMessage.success(t('views.admin.course.msg.deleteSuccess'));
};

// 查看
const viewVisible = ref(false);
const currentCourse = ref<CourseRow | null>(null);
const openView = (row: CourseRow) => {
  currentCourse.value = row;
  viewVisible.value = true;
};

// 导入
const importResultVisible = ref(false);
const importResult = reactive({ successCount: 0, failCount: 0, errors: [] as Array<{ row: number; reason: string }> });

const handleImport = async (file: UploadFile) => {
  await ElMessageBox.confirm(t('views.admin.course.msg.confirmImport', { name: file.name }), t('common.msg.confirmTitle'), { type: "warning" });
  // TODO: api.course.import(file) 使用 FormData 上传 CSV/Excel
  // 模拟导入结果
  importResult.successCount = 38;
  importResult.failCount = 2;
  importResult.errors = [
    { row: 12, reason: "课程代码重复：CS101" },
    { row: 25, reason: "教师姓名为空" }
  ];
  importResultVisible.value = true;
  ElMessage.success(t('views.admin.course.msg.importSuccess'));
  loadList();
};

onMounted(() => {
  loadList();
});
</script>