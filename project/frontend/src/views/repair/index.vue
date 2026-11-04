<template>
  <div class="p-16px">
    <el-tabs v-model="activeTab" class="repair-tabs">
      <!-- 提交报修 -->
      <el-tab-pane label="提交报修" name="create">
        <el-card shadow="never">
          <el-form ref="formRef" :model="form" :rules="rules" label-width="120px" class="max-w-680px m-auto">
            <el-form-item label="报修分类" prop="category_id">
              <el-select v-model="form.category_id" placeholder="请选择报修分类" class="w-100%" @focus="loadCategories">
                <el-option v-for="c in categories" :key="c.id" :label="c.name" :value="c.id" />
              </el-select>
            </el-form-item>
            <el-form-item label="校区" prop="campus_id">
              <el-select v-model="form.campus_id" placeholder="请选择校区" class="w-100%">
                <el-option label="主校区" value="c001" />
                <el-option label="分校区" value="c002" />
              </el-select>
            </el-form-item>
            <el-form-item label="楼栋" prop="building">
              <el-input v-model="form.building" placeholder="如：5号宿舍楼" />
            </el-form-item>
            <el-form-item label="房间号" prop="room">
              <el-input v-model="form.room" placeholder="如：302" />
            </el-form-item>
            <el-form-item label="位置详情" prop="location_detail">
              <el-input v-model="form.location_detail" placeholder="如：卫生间、阳台" />
            </el-form-item>
            <el-form-item label="问题描述" prop="description">
              <el-input v-model="form.description" type="textarea" :rows="5" placeholder="详细描述故障情况，便于维修人员准备工具" />
            </el-form-item>
            <el-form-item label="附件">
              <el-upload action="#" :auto-upload="false" :limit="3">
                <el-button :icon="Upload">选择图片</el-button>
                <template #tip>
                  <div class="text-12px text-[--el-text-color-secondary]">支持上传故障现场照片，最多 3 张（后端对接后生效）</div>
                </template>
              </el-upload>
            </el-form-item>
            <el-form-item>
              <el-button type="primary" :loading="submitting" @click="handleSubmit">提交报修</el-button>
              <el-button @click="resetForm">重置</el-button>
            </el-form-item>
          </el-form>
        </el-card>
      </el-tab-pane>

      <!-- 我的报修 -->
      <el-tab-pane label="我的报修" name="list">
        <el-card shadow="never" class="m-b-16px">
          <div class="flex flex-items-center gap-12px">
            <el-select v-model="statusFilter" placeholder="状态筛选" clearable class="w-140px" @change="loadList">
              <el-option v-for="(v, k) in statusMap" :key="k" :label="v.label" :value="k" />
            </el-select>
            <el-button :icon="Refresh" @click="loadList">刷新</el-button>
          </div>
        </el-card>

        <el-card shadow="never">
          <el-table :data="ticketList" stripe border :loading="listLoading">
            <el-table-column prop="ticket_no" label="工单号" width="160" />
            <el-table-column label="分类" width="120">
              <template #default="{ row }">{{ categoryNameOf(row.category_id) }}</template>
            </el-table-column>
            <el-table-column label="位置" min-width="180" show-overflow-tooltip>
              <template #default="{ row }">{{ row.building }} {{ row.room }} {{ row.location_detail }}</template>
            </el-table-column>
            <el-table-column label="状态" width="100">
              <template #default="{ row }">
                <el-tag :type="statusMap[row.status as RepairStatus]?.type || 'info'">{{ statusMap[row.status as RepairStatus]?.label || row.status }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="created_at" label="提交时间" width="160" />
            <el-table-column label="操作" width="220" fixed="right">
              <template #default="{ row }">
                <el-button link type="primary" @click="openDetail(row)">详情</el-button>
                <el-button v-if="row.status === 'submitted'" link type="warning" @click="handleCancel(row)">取消</el-button>
                <el-button v-if="row.status === 'pending_confirmation'" link type="success" @click="handleConfirm(row)">确认完成</el-button>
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
      </el-tab-pane>
    </el-tabs>

    <!-- 工单详情弹窗 -->
    <el-dialog v-model="detailVisible" title="工单详情" width="640px">
      <el-descriptions v-if="currentTicket" :column="2" border>
        <el-descriptions-item label="工单号">{{ currentTicket.ticket_no }}</el-descriptions-item>
        <el-descriptions-item label="分类">{{ categoryNameOf(currentTicket.category_id) }}</el-descriptions-item>
        <el-descriptions-item label="楼栋">{{ currentTicket.building }}</el-descriptions-item>
        <el-descriptions-item label="房间">{{ currentTicket.room }}</el-descriptions-item>
        <el-descriptions-item label="位置详情" :span="2">{{ currentTicket.location_detail }}</el-descriptions-item>
        <el-descriptions-item label="问题描述" :span="2">{{ currentTicket.description }}</el-descriptions-item>
        <el-descriptions-item label="状态">
          <el-tag :type="statusMap[currentTicket.status]?.type">{{ statusMap[currentTicket.status]?.label }}</el-tag>
        </el-descriptions-item>
        <el-descriptions-item label="提交时间">{{ currentTicket.created_at }}</el-descriptions-item>
      </el-descriptions>

      <el-divider content-position="left">流转历史</el-divider>
      <el-timeline v-if="events.length">
        <el-timeline-item v-for="e in events" :key="e.id" :timestamp="e.created_at" :type="e.new_status === 'completed' ? 'success' : 'primary'">
          <div class="font-600">{{ statusMap[e.new_status as RepairStatus]?.label || e.new_status }}</div>
          <div class="text-12px text-[--el-text-color-secondary]">{{ e.operator_id }} · {{ e.remark || "—" }}</div>
        </el-timeline-item>
      </el-timeline>
      <el-empty v-else description="暂无流转记录" />
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Upload, Refresh } from "@element-plus/icons-vue";
import { repairApi } from "@/api/repair/index.ts";
import type { RepairTicket, RepairEvent, RepairStatus, RepairCategory, CreateRepairParams } from "@/api/repair/index.ts";

const activeTab = ref("create");

/** 状态映射 */
const statusMap: Record<RepairStatus, { label: string; type: string }> = {
  submitted: { label: "待受理", type: "info" },
  accepted: { label: "已受理", type: "warning" },
  processing: { label: "处理中", type: "primary" },
  pending_confirmation: { label: "待确认", type: "warning" },
  completed: { label: "已完成", type: "success" },
  rejected: { label: "已退回", type: "danger" },
  cancelled: { label: "已取消", type: "info" }
};

/** 提交报修表单 */
const formRef = ref<FormInstance>();
const categories = ref<RepairCategory[]>([]);
const submitting = ref(false);
const form = reactive<CreateRepairParams>({
  category_id: "",
  campus_id: "",
  building: "",
  room: "",
  location_detail: "",
  description: "",
  attachment_ids: []
});
const rules = {
  category_id: [{ required: true, message: "请选择报修分类", trigger: "change" }],
  campus_id: [{ required: true, message: "请选择校区", trigger: "change" }],
  building: [{ required: true, message: "请输入楼栋", trigger: "blur" }],
  room: [{ required: true, message: "请输入房间号", trigger: "blur" }],
  description: [{ required: true, message: "请描述问题", trigger: "blur" }]
};

const loadCategories = async () => {
  if (categories.value.length) return;
  try {
    const res = await repairApi.categories();
    categories.value = res.items || [];
  } catch {
    ElMessage.warning("报修分类加载失败，请检查后端服务");
  }
};

/** 后端列表/详情均只返回 category_id，分类名由已加载分类列表解析 */
const categoryNameOf = (categoryId: string) =>
  categories.value.find((c) => c.id === categoryId)?.name || "—";

const handleSubmit = async () => {
  if (!formRef.value) return;
  await formRef.value.validate();
  await ElMessageBox.confirm("确认提交报修工单？", "提交确认", { type: "warning" });
  submitting.value = true;
  try {
    await repairApi.create({ ...form });
    ElMessage.success("报修提交成功");
    resetForm();
    activeTab.value = "list";
    loadList();
  } catch {
    ElMessage.error("提交失败，请稍后重试");
  } finally {
    submitting.value = false;
  }
};

const resetForm = () => {
  formRef.value?.resetFields();
};

/** 我的报修列表 */
const statusFilter = ref("");
const listLoading = ref(false);
const ticketList = ref<RepairTicket[]>([]);
const page = reactive({ current: 1, size: 10, total: 0 });

const loadList = async () => {
  listLoading.value = true;
  try {
    const res = await repairApi.list({ status: statusFilter.value || undefined, page: page.current, page_size: page.size });
    const data = res as unknown as { total: number; items: RepairTicket[] };
    ticketList.value = data.items || [];
    page.total = data.total || 0;
  } catch {
    ticketList.value = [];
    page.total = 0;
  } finally {
    listLoading.value = false;
  }
};

/** 工单详情 */
const detailVisible = ref(false);
const currentTicket = ref<RepairTicket | null>(null);
const events = ref<RepairEvent[]>([]);

const openDetail = async (row: RepairTicket) => {
  detailVisible.value = true;
  currentTicket.value = row;
  events.value = [];
  try {
    const res = await repairApi.events(row.id);
    events.value = res.items || [];
  } catch {
    ElMessage.warning("流转历史加载失败");
  }
};

const handleCancel = async (row: RepairTicket) => {
  await ElMessageBox.confirm(`确认取消工单 ${row.ticket_no}？`, "取消工单", { type: "warning" });
  try {
    await repairApi.cancel(row.id);
    ElMessage.success("已取消");
    loadList();
  } catch {
    ElMessage.error("取消失败");
  }
};

const handleConfirm = async (row: RepairTicket) => {
  await ElMessageBox.confirm(`确认维修已完成？`, "确认完成", { type: "warning" });
  try {
    await repairApi.confirmCompletion(row.id);
    ElMessage.success("已确认完成");
    loadList();
  } catch {
    ElMessage.error("确认失败");
  }
};

onMounted(() => {
  loadCategories();
  loadList();
});
</script>