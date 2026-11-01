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
          <el-button type="primary" :icon="Upload">导入课程</el-button>
        </el-upload>
        <el-button type="success" :icon="Plus" @click="openEdit(null)">新增课程</el-button>
        <el-select v-model="termFilter" placeholder="学期筛选" clearable class="w-160px" @change="handleSearch">
          <el-option v-for="t in termList" :key="t" :label="t" :value="t" />
        </el-select>
        <el-input v-model="searchKey" placeholder="课程代码/课程名" :prefix-icon="Search" clearable class="w-220px" @keyup.enter="handleSearch" />
        <el-button :icon="Refresh" @click="handleSearch">刷新</el-button>
      </div>
    </el-card>

    <!-- 课程列表 -->
    <el-card shadow="never">
      <el-table :data="courseList" stripe border>
        <el-table-column prop="code" label="课程代码" width="120" />
        <el-table-column prop="name" label="课程名" min-width="180" show-overflow-tooltip />
        <el-table-column prop="teacher" label="教师" width="100" />
        <el-table-column prop="term" label="学期" width="160" />
        <el-table-column prop="studentCount" label="学生数" width="90" />
        <el-table-column label="操作" width="180" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openView(row)">查看</el-button>
            <el-button link type="warning" @click="openEdit(row)">编辑</el-button>
            <el-button link type="danger" @click="handleDelete(row)">删除</el-button>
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
    <el-dialog v-model="editVisible" :title="editForm.id ? '编辑课程' : '新增课程'" width="640px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item label="课程代码" prop="code">
          <el-input v-model="editForm.code" placeholder="如：CS101" />
        </el-form-item>
        <el-form-item label="课程名称" prop="name">
          <el-input v-model="editForm.name" placeholder="请输入课程名称" />
        </el-form-item>
        <el-form-item label="授课教师" prop="teacher">
          <el-input v-model="editForm.teacher" placeholder="请输入教师姓名" />
        </el-form-item>
        <el-form-item label="学期" prop="term">
          <el-select v-model="editForm.term" placeholder="选择学期" class="w-100%">
            <el-option v-for="t in termList" :key="t" :label="t" :value="t" />
          </el-select>
        </el-form-item>
        <el-form-item label="星期" prop="weekday">
          <el-select v-model="editForm.weekday" placeholder="选择星期" class="w-100%">
            <el-option v-for="w in weekList" :key="w" :label="w" :value="w" />
          </el-select>
        </el-form-item>
        <el-form-item label="节次范围" prop="section">
          <el-input v-model="editForm.section" placeholder="如：1-2节" />
        </el-form-item>
        <el-form-item label="周次范围" prop="weekRange">
          <el-input v-model="editForm.weekRange" placeholder="如：1-16周" />
        </el-form-item>
        <el-form-item label="单双周" prop="weekType">
          <el-radio-group v-model="editForm.weekType">
            <el-radio label="全">全周</el-radio>
            <el-radio label="单">单周</el-radio>
            <el-radio label="双">双周</el-radio>
          </el-radio-group>
        </el-form-item>
        <el-form-item label="教室" prop="classroom">
          <el-input v-model="editForm.classroom" placeholder="如：教学楼A栋301" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">取消</el-button>
        <el-button type="primary" @click="handleEditSubmit">保存</el-button>
      </template>
    </el-dialog>

    <!-- 查看对话框 -->
    <el-dialog v-model="viewVisible" title="课程详情" width="600px">
      <el-descriptions v-if="currentCourse" :column="2" border>
        <el-descriptions-item label="课程代码">{{ currentCourse.code }}</el-descriptions-item>
        <el-descriptions-item label="课程名称">{{ currentCourse.name }}</el-descriptions-item>
        <el-descriptions-item label="授课教师">{{ currentCourse.teacher }}</el-descriptions-item>
        <el-descriptions-item label="学期">{{ currentCourse.term }}</el-descriptions-item>
        <el-descriptions-item label="星期">{{ currentCourse.weekday }}</el-descriptions-item>
        <el-descriptions-item label="节次">{{ currentCourse.section }}</el-descriptions-item>
        <el-descriptions-item label="周次">{{ currentCourse.weekRange }}</el-descriptions-item>
        <el-descriptions-item label="单双周">{{ currentCourse.weekType }}</el-descriptions-item>
        <el-descriptions-item label="教室" :span="2">{{ currentCourse.classroom }}</el-descriptions-item>
        <el-descriptions-item label="学生数">{{ currentCourse.studentCount }}</el-descriptions-item>
      </el-descriptions>
      <template #footer>
        <el-button @click="viewVisible = false">关闭</el-button>
      </template>
    </el-dialog>

    <!-- 导入结果对话框 -->
    <el-dialog v-model="importResultVisible" title="导入结果" width="600px">
      <el-result :icon="importResult.failCount === 0 ? 'success' : 'warning'" :title="`成功导入 ${importResult.successCount} 条，失败 ${importResult.failCount} 条`">
        <template #sub-title>
          <span v-if="importResult.failCount > 0" class="text-13px text-[--el-text-color-secondary]">以下为失败行详情</span>
        </template>
      </el-result>
      <el-table v-if="importResult.errors.length > 0" :data="importResult.errors" stripe border class="m-t-16px">
        <el-table-column prop="row" label="行号" width="80" />
        <el-table-column prop="reason" label="失败原因" min-width="200" show-overflow-tooltip />
      </el-table>
      <template #footer>
        <el-button type="primary" @click="importResultVisible = false">确定</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Upload, Plus, Search, Refresh } from "@element-plus/icons-vue";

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
  code: [{ required: true, message: "请输入课程代码", trigger: "blur" }],
  name: [{ required: true, message: "请输入课程名称", trigger: "blur" }],
  teacher: [{ required: true, message: "请输入教师姓名", trigger: "blur" }],
  term: [{ required: true, message: "请选择学期", trigger: "change" }],
  weekday: [{ required: true, message: "请选择星期", trigger: "change" }],
  section: [{ required: true, message: "请输入节次范围", trigger: "blur" }],
  weekRange: [{ required: true, message: "请输入周次范围", trigger: "blur" }],
  classroom: [{ required: true, message: "请输入教室", trigger: "blur" }]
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
  await ElMessageBox.confirm("确认保存课程信息？", "提示", { type: "warning" });
  // TODO: editForm.id ? api.course.update(editForm) : api.course.create(editForm)
  if (editForm.id) {
    const idx = courseList.value.findIndex(i => i.id === editForm.id);
    if (idx > -1) Object.assign(courseList.value[idx]!, editForm);
    ElMessage.success("编辑成功");
  } else {
    courseList.value.push({ ...editForm, id: Date.now(), studentCount: 0 });
    ElMessage.success("新增成功");
  }
  editVisible.value = false;
};

const handleDelete = async (row: CourseRow) => {
  await ElMessageBox.confirm(`确认删除课程《${row.name}》？`, "危险操作", { type: "error" });
  // TODO: api.course.delete(row.id)
  courseList.value = courseList.value.filter(i => i.id !== row.id);
  ElMessage.success("删除成功");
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
  await ElMessageBox.confirm(`确认导入文件《${file.name}》？`, "提示", { type: "warning" });
  // TODO: api.course.import(file) 使用 FormData 上传 CSV/Excel
  // 模拟导入结果
  importResult.successCount = 38;
  importResult.failCount = 2;
  importResult.errors = [
    { row: 12, reason: "课程代码重复：CS101" },
    { row: 25, reason: "教师姓名为空" }
  ];
  importResultVisible.value = true;
  ElMessage.success("导入完成");
  loadList();
};

onMounted(() => {
  loadList();
});
</script>