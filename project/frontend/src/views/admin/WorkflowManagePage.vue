<template>
  <div class="p-16px">
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-button type="primary" :icon="Plus" @click="openEdit(null)">新增事项模板</el-button>
        <el-input v-model="searchKey" placeholder="事项名称" :prefix-icon="Search" clearable class="w-220px" @keyup.enter="handleSearch" />
        <el-select v-model="statusFilter" placeholder="状态筛选" clearable class="w-140px" @change="handleSearch">
          <el-option label="草稿" value="draft" />
          <el-option label="已发布" value="published" />
          <el-option label="已撤回" value="withdrawn" />
        </el-select>
        <el-button :icon="Refresh" @click="handleSearch">刷新</el-button>
      </div>
    </el-card>

    <el-card shadow="never">
      <el-table :data="workflowList" stripe border>
        <el-table-column prop="name" label="事项名称" min-width="180" show-overflow-tooltip />
        <el-table-column prop="code" label="事项代码" width="140" />
        <el-table-column prop="department" label="办理部门" width="120" />
        <el-table-column prop="cycle" label="办理周期" width="100" />
        <el-table-column label="材料数" width="80">
          <template #default="{ row }">{{ row.materials.length }}</template>
        </el-table-column>
        <el-table-column label="状态" width="100">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">{{ statusLabel(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="240" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-button v-if="row.status === 'draft'" link type="success" @click="handlePublish(row)">发布</el-button>
            <el-button v-if="row.status === 'published'" link type="warning" @click="handleWithdraw(row)">撤回</el-button>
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

    <el-dialog v-model="editVisible" :title="editForm.id ? '编辑事项模板' : '新增事项模板'" width="720px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item label="事项名称" prop="name">
          <el-input v-model="editForm.name" placeholder="如：请假申请" />
        </el-form-item>
        <el-form-item label="事项代码" prop="code">
          <el-input v-model="editForm.code" placeholder="如：leave" />
        </el-form-item>
        <el-form-item label="办理部门" prop="department">
          <el-input v-model="editForm.department" placeholder="如：教务处" />
        </el-form-item>
        <el-form-item label="办理周期" prop="cycle">
          <el-input v-model="editForm.cycle" placeholder="如：3个工作日" />
        </el-form-item>
        <el-form-item label="办理流程" prop="process">
          <el-input v-model="editForm.process" type="textarea" :rows="4" placeholder="每行一个步骤" />
        </el-form-item>
        <el-form-item label="所需材料" prop="materials">
          <el-input v-model="materialsText" type="textarea" :rows="4" placeholder="每行一个材料名称" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">取消</el-button>
        <el-button type="primary" @click="handleSubmit">保存草稿</el-button>
        <el-button type="success" @click="handleSubmit(true)">保存并发布</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Search, Refresh } from "@element-plus/icons-vue";

interface WorkflowRow {
  id: string; name: string; code: string; department: string; cycle: string;
  process: string; materials: string[]; status: string;
}

const searchKey = ref("");
const statusFilter = ref("");
const page = reactive({ current: 1, size: 10, total: 0 });

const workflowList = ref<WorkflowRow[]>([
  { id: "w1", name: "请假申请", code: "leave", department: "教务处", cycle: "3个工作日", process: "1.填写请假申请表\n2.提交证明材料\n3.辅导员审批\n4.教务处备案", materials: ["请假申请表", "证明材料（病假需医院证明）"], status: "published" },
  { id: "w2", name: "在读证明开具", code: "cert", department: "教务处", cycle: "1个工作日", process: "1.在线提交申请\n2.教务处审核\n3.到教务处领取", materials: ["身份证复印件", "申请表"], status: "published" },
  { id: "w3", name: "宿舍报修", code: "repair", department: "后勤处", cycle: "2个工作日", process: "1.填写报修单\n2.后勤派工\n3.维修完成确认", materials: ["报修单"], status: "published" },
  { id: "w4", name: "奖学金申请", code: "scholar", department: "学生处", cycle: "15个工作日", process: "1.填写申请表\n2.提交成绩单\n3.学院初审\n4.学校终审", materials: ["申请表", "成绩单", "家庭情况说明"], status: "draft" },
  { id: "w5", name: "毕业证明补办", code: "grad-cert", department: "教务处", cycle: "5个工作日", process: "1.提交申请\n2.审核学籍\n3.补发证明", materials: ["身份证", "申请表"], status: "withdrawn" }
]);

const statusLabel = (s: string) => ({ draft: "草稿", published: "已发布", withdrawn: "已撤回" }[s] || s);
const statusType = (s: string) => ({ draft: "info", published: "success", withdrawn: "warning" }[s] || "info");

const handleSearch = () => { page.current = 1; loadList(); };
const loadList = () => { page.total = workflowList.value.length; };

const editVisible = ref(false);
const editFormRef = ref<FormInstance>();
const editForm = reactive<WorkflowRow>({ id: "", name: "", code: "", department: "", cycle: "", process: "", materials: [], status: "draft" });
const materialsText = computed({
  get: () => editForm.materials.join("\n"),
  set: (v: string) => { editForm.materials = v.split("\n").filter(Boolean); }
});
const editRules = {
  name: [{ required: true, message: "请输入事项名称", trigger: "blur" }],
  code: [{ required: true, message: "请输入事项代码", trigger: "blur" }],
  department: [{ required: true, message: "请输入办理部门", trigger: "blur" }]
};

const openEdit = (row: WorkflowRow | null) => {
  if (row) {
    Object.assign(editForm, JSON.parse(JSON.stringify(row)));
  } else {
    Object.assign(editForm, { id: "", name: "", code: "", department: "", cycle: "", process: "", materials: [], status: "draft" });
  }
  editVisible.value = true;
};

const handleSubmit = async (publish = false) => {
  if (!editFormRef.value) return;
  await editFormRef.value.validate();
  const status = publish ? "published" : "draft";
  if (editForm.id) {
    const idx = workflowList.value.findIndex(w => w.id === editForm.id);
    if (idx > -1) workflowList.value[idx] = { ...editForm, status };
    ElMessage.success("编辑成功");
  } else {
    workflowList.value.unshift({ ...editForm, id: "w" + Date.now(), status });
    ElMessage.success("新增成功");
  }
  editVisible.value = false;
};

const handlePublish = async (row: WorkflowRow) => {
  await ElMessageBox.confirm(`确认发布事项《${row.name}》？`, "发布确认", { type: "warning" });
  row.status = "published";
  ElMessage.success("发布成功");
};

const handleWithdraw = async (row: WorkflowRow) => {
  await ElMessageBox.confirm(`确认撤回事项《${row.name}》？`, "撤回确认", { type: "warning" });
  row.status = "withdrawn";
  ElMessage.success("撤回成功");
};

const handleDelete = async (row: WorkflowRow) => {
  await ElMessageBox.confirm(`确认删除事项《${row.name}》？`, "危险操作", { type: "error" });
  workflowList.value = workflowList.value.filter(w => w.id !== row.id);
  ElMessage.success("删除成功");
};

onMounted(() => { loadList(); });
</script>