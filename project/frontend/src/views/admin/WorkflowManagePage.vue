<template>
  <div class="p-16px">
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-button type="primary" :icon="Plus" @click="openEdit(null)">{{ $t('views.admin.workflow.add') }}</el-button>
        <el-input v-model="searchKey" :placeholder="$t('views.admin.workflow.searchPlaceholder')" :prefix-icon="Search" clearable class="w-220px" @keyup.enter="handleSearch" />
        <el-select v-model="statusFilter" :placeholder="$t('views.admin.workflow.statusFilter')" clearable class="w-140px" @change="handleSearch">
          <el-option v-for="opt in WORKFLOW_STATUS_OPTIONS" :key="opt.value" :label="opt.label" :value="opt.value" />
        </el-select>
        <el-button :icon="Refresh" @click="handleSearch">{{ $t('common.btn.refresh') }}</el-button>
      </div>
    </el-card>

    <el-card shadow="never">
      <el-table :data="workflowList" stripe border>
        <el-table-column prop="name" :label="$t('views.admin.workflow.table.name')" min-width="180" show-overflow-tooltip />
        <el-table-column prop="code" :label="$t('views.admin.workflow.table.code')" width="140" />
        <el-table-column prop="department" :label="$t('views.admin.workflow.table.department')" width="120" />
        <el-table-column prop="cycle" :label="$t('views.admin.workflow.table.cycle')" width="100" />
        <el-table-column :label="$t('views.admin.workflow.table.materialCount')" width="80">
          <template #default="{ row }">{{ row.materials.length }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.workflow.table.status')" width="100">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">{{ statusLabel(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.workflow.table.operation')" width="240" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openEdit(row)">{{ $t('common.btn.edit') }}</el-button>
            <el-button v-if="row.status === WORKFLOW_STATUS_KEY.DRAFT" link type="success" @click="handlePublish(row)">{{ $t('common.btn.publish') }}</el-button>
            <el-button v-if="row.status === WORKFLOW_STATUS_KEY.PUBLISHED" link type="warning" @click="handleWithdraw(row)">{{ $t('common.btn.withdraw') }}</el-button>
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

    <el-dialog v-model="editVisible" :title="editForm.id ? $t('views.admin.workflow.dialog.edit') : $t('views.admin.workflow.dialog.add')" width="720px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item :label="$t('views.admin.workflow.form.name')" prop="name">
          <el-input v-model="editForm.name" :placeholder="$t('views.admin.workflow.placeholder.name')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.workflow.form.code')" prop="code">
          <el-input v-model="editForm.code" placeholder="如：leave" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.workflow.form.department')" prop="department">
          <el-input v-model="editForm.department" :placeholder="$t('views.admin.workflow.placeholder.department')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.workflow.form.cycle')" prop="cycle">
          <el-input v-model="editForm.cycle" :placeholder="$t('views.admin.workflow.placeholder.cycle')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.workflow.form.process')" prop="process">
          <el-input v-model="editForm.process" type="textarea" :rows="4" :placeholder="$t('views.admin.workflow.placeholder.process')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.workflow.form.materials')" prop="materials">
          <el-input v-model="materialsText" type="textarea" :rows="4" :placeholder="$t('views.admin.workflow.placeholder.materials')" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" @click="handleSubmit">{{ $t('common.btn.saveDraft') }}</el-button>
        <el-button type="success" @click="handleSubmit(true)">{{ $t('common.btn.savePublish') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Search, Refresh } from "@element-plus/icons-vue";
import { WORKFLOW_STATUS_DICT, WORKFLOW_STATUS_KEY, WORKFLOW_STATUS_OPTIONS, type WorkflowStatus } from "@/dict/workflow-status.ts";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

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

const statusLabel = (s: string) => WORKFLOW_STATUS_DICT[s as WorkflowStatus]?.label ?? s;
const statusType = (s: string) => WORKFLOW_STATUS_DICT[s as WorkflowStatus]?.tagType ?? "info";

const handleSearch = () => { page.current = 1; loadList(); };
const loadList = () => { page.total = workflowList.value.length; };

const editVisible = ref(false);
const editFormRef = ref<FormInstance>();
const editForm = reactive<WorkflowRow>({ id: "", name: "", code: "", department: "", cycle: "", process: "", materials: [], status: WORKFLOW_STATUS_KEY.DRAFT });
const materialsText = computed({
  get: () => editForm.materials.join("\n"),
  set: (v: string) => { editForm.materials = v.split("\n").filter(Boolean); }
});
const editRules = {
  name: [{ required: true, message: t('views.admin.workflow.msg.reqName'), trigger: "blur" }],
  code: [{ required: true, message: t('views.admin.workflow.msg.reqCode'), trigger: "blur" }],
  department: [{ required: true, message: t('views.admin.workflow.msg.reqDepartment'), trigger: "blur" }]
};

const openEdit = (row: WorkflowRow | null) => {
  if (row) {
    Object.assign(editForm, JSON.parse(JSON.stringify(row)));
  } else {
    Object.assign(editForm, { id: "", name: "", code: "", department: "", cycle: "", process: "", materials: [], status: WORKFLOW_STATUS_KEY.DRAFT });
  }
  editVisible.value = true;
};

const handleSubmit = async (publish = false) => {
  if (!editFormRef.value) return;
  await editFormRef.value.validate();
  const status = publish ? WORKFLOW_STATUS_KEY.PUBLISHED : WORKFLOW_STATUS_KEY.DRAFT;
  if (editForm.id) {
    const idx = workflowList.value.findIndex(w => w.id === editForm.id);
    if (idx > -1) workflowList.value[idx] = { ...editForm, status };
    ElMessage.success(t('views.admin.workflow.msg.editSuccess'));
  } else {
    workflowList.value.unshift({ ...editForm, id: "w" + Date.now(), status });
    ElMessage.success(t('views.admin.workflow.msg.addSuccess'));
  }
  editVisible.value = false;
};

const handlePublish = async (row: WorkflowRow) => {
  await ElMessageBox.confirm(t('views.admin.workflow.msg.confirmPublish', { name: row.name }), t('views.admin.workflow.msg.publishConfirm'), { type: "warning" });
  row.status = WORKFLOW_STATUS_KEY.PUBLISHED;
  ElMessage.success(t('views.admin.workflow.msg.publishSuccess'));
};

const handleWithdraw = async (row: WorkflowRow) => {
  await ElMessageBox.confirm(t('views.admin.workflow.msg.confirmWithdraw', { name: row.name }), t('views.admin.workflow.msg.withdrawConfirm'), { type: "warning" });
  row.status = WORKFLOW_STATUS_KEY.WITHDRAWN;
  ElMessage.success(t('views.admin.workflow.msg.withdrawSuccess'));
};

const handleDelete = async (row: WorkflowRow) => {
  await ElMessageBox.confirm(t('views.admin.workflow.msg.confirmDelete', { name: row.name }), t('common.msg.dangerTitle'), { type: "error" });
  workflowList.value = workflowList.value.filter(w => w.id !== row.id);
  ElMessage.success(t('common.msg.deleteSuccess'));
};

onMounted(() => { loadList(); });
</script>