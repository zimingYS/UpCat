<template>
  <div class="p-16px">
    <el-tabs v-model="activeTab" class="repair-tabs">
      <!-- 提交报修 -->
      <el-tab-pane :label="$t('views.repair.tab.submit')" name="create">
        <el-card shadow="never">
          <el-form ref="formRef" :model="form" :rules="rules" label-width="120px" class="max-w-680px m-auto">
            <el-form-item :label="$t('views.repair.form.category')" prop="category_id">
              <el-select v-model="form.category_id" :placeholder="$t('views.repair.placeholder.category')" class="w-100%" @focus="loadCategories">
                <el-option v-for="c in categories" :key="c.id" :label="c.name" :value="c.id" />
              </el-select>
            </el-form-item>
            <el-form-item :label="$t('views.repair.form.campus')" prop="campus_id">
              <el-select v-model="form.campus_id" :placeholder="$t('views.repair.placeholder.campus')" class="w-100%">
                <el-option v-for="c in CAMPUS_LIST" :key="c.value" :label="c.label" :value="c.value" />
              </el-select>
            </el-form-item>
            <el-form-item :label="$t('views.repair.form.building')" prop="building">
              <el-input v-model="form.building" :placeholder="$t('views.repair.placeholder.building')" />
            </el-form-item>
            <el-form-item :label="$t('views.repair.form.room')" prop="room">
              <el-input v-model="form.room" :placeholder="$t('views.repair.placeholder.room')" />
            </el-form-item>
            <el-form-item :label="$t('views.repair.form.location')" prop="location_detail">
              <el-input v-model="form.location_detail" :placeholder="$t('views.repair.placeholder.location')" />
            </el-form-item>
            <el-form-item :label="$t('views.repair.form.description')" prop="description">
              <el-input v-model="form.description" type="textarea" :rows="5" :placeholder="$t('views.repair.placeholder.description')" />
            </el-form-item>
            <el-form-item :label="$t('views.repair.form.attachment')">
              <el-upload action="#" :auto-upload="false" :limit="3">
                <el-button :icon="Upload">{{ $t('views.repair.btn.selectImage') }}</el-button>
                <template #tip>
                  <div class="text-12px text-[--el-text-color-secondary]">{{ $t('views.repair.tip.attachment') }}</div>
                </template>
              </el-upload>
            </el-form-item>
            <el-form-item>
              <el-button type="primary" :loading="submitting" @click="handleSubmit">{{ $t('views.repair.btn.submit') }}</el-button>
              <el-button @click="resetForm">{{ $t('views.repair.btn.reset') }}</el-button>
            </el-form-item>
          </el-form>
        </el-card>
      </el-tab-pane>

      <!-- 我的报修 -->
      <el-tab-pane :label="$t('views.repair.tab.mine')" name="list">
        <el-card shadow="never" class="m-b-16px">
          <div class="flex flex-items-center gap-12px">
            <el-select v-model="statusFilter" placeholder="状态筛选" clearable class="w-140px" @change="loadList">
              <el-option v-for="opt in REPAIR_STATUS_OPTIONS" :key="opt.value" :label="opt.label" :value="opt.value" />
            </el-select>
            <el-button :icon="Refresh" @click="loadList">{{ $t('common.btn.refresh') }}</el-button>
          </div>
        </el-card>

        <el-card shadow="never">
          <el-table :data="ticketList" stripe border :loading="listLoading">
            <el-table-column prop="ticket_no" :label="$t('views.repair.table.ticketNo')" width="160" />
            <el-table-column :label="$t('views.repair.table.category')" width="120">
              <template #default="{ row }">{{ categoryNameOf(row.category_id) }}</template>
            </el-table-column>
            <el-table-column :label="$t('views.repair.table.location')" min-width="180" show-overflow-tooltip>
              <template #default="{ row }">{{ row.building }} {{ row.room }} {{ row.location_detail }}</template>
            </el-table-column>
            <el-table-column :label="$t('views.repair.table.status')" width="100">
              <template #default="{ row }">
                <el-tag :type="REPAIR_STATUS_DICT[row.status as RepairStatus]?.tagType || 'info'">{{ REPAIR_STATUS_DICT[row.status as RepairStatus]?.label || row.status }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="created_at" :label="$t('views.repair.table.createdAt')" width="160" />
            <el-table-column :label="$t('views.repair.table.operation')" width="220" fixed="right">
              <template #default="{ row }">
                <el-button link type="primary" @click="openDetail(row)">{{ $t('common.btn.detail') }}</el-button>
                <el-button v-if="row.status === REPAIR_STATUS_KEY.SUBMITTED" link type="warning" @click="handleCancel(row)">{{ $t('common.btn.cancel') }}</el-button>
                <el-button v-if="row.status === REPAIR_STATUS_KEY.PENDING_CONFIRMATION" link type="success" @click="handleConfirm(row)">{{ $t('views.repair.btn.confirmComplete') }}</el-button>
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
    <el-dialog v-model="detailVisible" :title="$t('views.repair.dialog.detail')" width="640px">
      <el-descriptions v-if="currentTicket" :column="2" border>
        <el-descriptions-item :label="$t('views.repair.detailForm.ticketNo')">{{ currentTicket.ticket_no }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.repair.detailForm.category')">{{ categoryNameOf(currentTicket.category_id) }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.repair.detailForm.building')">{{ currentTicket.building }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.repair.detailForm.room')">{{ currentTicket.room }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.repair.detailForm.location')" :span="2">{{ currentTicket.location_detail }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.repair.detailForm.description')" :span="2">{{ currentTicket.description }}</el-descriptions-item>
        <el-descriptions-item :label="$t('views.repair.detailForm.status')">
          <el-tag :type="REPAIR_STATUS_DICT[currentTicket.status as RepairStatus]?.tagType">{{ REPAIR_STATUS_DICT[currentTicket.status as RepairStatus]?.label }}</el-tag>
        </el-descriptions-item>
        <el-descriptions-item :label="$t('views.repair.detailForm.createdAt')">{{ currentTicket.created_at }}</el-descriptions-item>
      </el-descriptions>

      <el-divider content-position="left">{{ $t('views.repair.label.flowHistory') }}</el-divider>
      <el-timeline v-if="events.length">
        <el-timeline-item v-for="e in events" :key="e.id" :timestamp="e.created_at" :type="e.new_status === REPAIR_STATUS_KEY.COMPLETED ? 'success' : 'primary'">
          <div class="font-600">{{ REPAIR_STATUS_DICT[e.new_status as RepairStatus]?.label || e.new_status }}</div>
          <div class="text-12px text-[--el-text-color-secondary]">{{ e.operator_id }} · {{ e.remark || "—" }}</div>
        </el-timeline-item>
      </el-timeline>
      <el-empty v-else :description="$t('views.repair.label.noFlow')" />
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Upload, Refresh } from "@element-plus/icons-vue";
import { repairApi } from "@/api/repair/index.ts";
import type { RepairTicket, RepairEvent, RepairStatus, RepairCategory, CreateRepairParams } from "@/api/repair/index.ts";
import { REPAIR_STATUS_DICT, REPAIR_STATUS_KEY, REPAIR_STATUS_OPTIONS } from "@/dict/repair-status.ts";
import { CAMPUS_LIST } from "@/dict/common.ts";

const { t } = useI18n();
const activeTab = ref("create");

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
  category_id: [{ required: true, message: t('views.repair.msg.reqCategory'), trigger: "change" }],
  campus_id: [{ required: true, message: t('views.repair.msg.reqCampus'), trigger: "change" }],
  building: [{ required: true, message: t('views.repair.msg.reqBuilding'), trigger: "blur" }],
  room: [{ required: true, message: t('views.repair.msg.reqRoom'), trigger: "blur" }],
  description: [{ required: true, message: t('views.repair.msg.reqDescription'), trigger: "blur" }]
};

const loadCategories = async () => {
  if (categories.value.length) return;
  try {
    const res = await repairApi.categories();
    categories.value = res.items || [];
  } catch {
    ElMessage.warning(t('views.repair.msg.loadCategoryFail'));
  }
};

/** 后端列表/详情均只返回 category_id，分类名由已加载分类列表解析 */
const categoryNameOf = (categoryId: string) =>
  categories.value.find((c) => c.id === categoryId)?.name || "—";

const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

const handleSubmit = async () => {
  if (!formRef.value) return;
  await formRef.value.validate();
  await ElMessageBox.confirm(t('views.repair.msg.confirmSubmit'), t('views.repair.msg.submitConfirm'), { type: "warning" });
  submitting.value = true;
  try {
    const payload: CreateRepairParams = { ...form };
    if (payload.campus_id && !UUID_RE.test(payload.campus_id)) {
      delete payload.campus_id;
    }
    await repairApi.create(payload);
    ElMessage.success(t('views.repair.msg.submitSuccess'));
    resetForm();
    activeTab.value = "list";
    loadList();
  } catch {
    ElMessage.error(t('views.repair.msg.submitFail'));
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
    ElMessage.warning(t('views.repair.msg.loadFlowFail'));
  }
};

const handleCancel = async (row: RepairTicket) => {
  await ElMessageBox.confirm(t('views.repair.msg.confirmCancel', { ticketNo: row.ticket_no }), t('views.repair.msg.cancelTitle'), { type: "warning" });
  try {
    await repairApi.cancel(row.id);
    ElMessage.success(t('views.repair.msg.cancelSuccess'));
    loadList();
  } catch {
    ElMessage.error(t('views.repair.msg.cancelFail'));
  }
};

const handleConfirm = async (row: RepairTicket) => {
  await ElMessageBox.confirm(t('views.repair.msg.confirmComplete'), t('views.repair.msg.completeTitle'), { type: "warning" });
  try {
    await repairApi.confirmCompletion(row.id);
    ElMessage.success(t('views.repair.msg.completeSuccess'));
    loadList();
  } catch {
    ElMessage.error(t('views.repair.msg.completeFail'));
  }
};

onMounted(() => {
  loadCategories();
  loadList();
});
</script>