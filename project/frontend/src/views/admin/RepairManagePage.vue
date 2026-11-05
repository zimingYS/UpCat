<template>
  <div class="p-16px">
    <!-- 顶部筛选 -->
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-select v-model="filter.status" :placeholder="$t('views.admin.repair.statusFilter')" clearable class="w-140px" @change="handleSearch">
          <el-option v-for="opt in REPAIR_STATUS_OPTIONS" :key="opt.value" :label="opt.label" :value="opt.value" />
        </el-select>
        <el-select v-model="filter.category_id" :placeholder="$t('views.admin.repair.categoryFilter')" clearable class="w-140px" @change="handleSearch">
          <el-option v-for="c in categories" :key="c.id" :label="c.name" :value="c.id" />
        </el-select>
        <el-date-picker
          v-model="filter.dateRange"
          type="daterange"
          :range-separator="$t('common.connector.to')"
          :start-placeholder="$t('views.admin.repair.dateFrom')"
          :end-placeholder="$t('views.admin.repair.dateTo')"
          value-format="YYYY-MM-DD"
          class="w-260px"
          @change="handleSearch"
        />
        <el-button :icon="Refresh" @click="handleSearch">{{ $t('common.btn.refresh') }}</el-button>
      </div>
    </el-card>

    <!-- 工单列表 -->
    <el-card shadow="never">
      <el-table v-loading="loading" :data="repairList" stripe border>
        <el-table-column prop="ticket_no" :label="$t('views.admin.repair.table.ticketNo')" width="180" />
        <el-table-column :label="$t('views.admin.repair.table.category')" width="110">
          <template #default="{ row }">{{ categoryName(row.category_id) }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.repair.table.location')" min-width="160" show-overflow-tooltip>
          <template #default="{ row }">{{ row.building }} {{ row.room }}</template>
        </el-table-column>
        <el-table-column prop="status" :label="$t('views.admin.repair.table.status')" width="110">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">{{ statusLabel(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.repair.table.createdAt')" width="180">
          <template #default="{ row }">{{ formatTime(row.created_at) }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.repair.table.operation')" width="260" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openDetail(row)">{{ $t('common.btn.detail') }}</el-button>
            <el-button v-if="row.status === REPAIR_STATUS_KEY.SUBMITTED" link type="primary" @click="doAction(row, 'accept')">{{ $t('views.admin.repair.btn.accept') }}</el-button>
            <el-button v-if="row.status === REPAIR_STATUS_KEY.ACCEPTED" link type="primary" @click="doAction(row, 'start')">{{ $t('views.admin.repair.btn.startProcess') }}</el-button>
            <el-button v-if="row.status === REPAIR_STATUS_KEY.PROCESSING" link type="primary" @click="doAction(row, 'request-confirmation')">{{ $t('views.admin.repair.btn.requestConfirm') }}</el-button>
            <el-button
              v-if="row.status === REPAIR_STATUS_KEY.SUBMITTED || row.status === REPAIR_STATUS_KEY.ACCEPTED || row.status === REPAIR_STATUS_KEY.PROCESSING"
              link type="danger"
              @click="openReject(row)"
            >{{ $t('views.admin.repair.btn.reject') }}</el-button>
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

    <!-- 退回对话框（原因必填） -->
    <el-dialog v-model="rejectVisible" :title="$t('views.admin.repair.dialog.reject')" width="480px">
      <el-form ref="rejectFormRef" :model="rejectForm" :rules="rejectRules" label-width="80px">
        <el-form-item :label="$t('views.admin.repair.form.ticketNo')">{{ currentRow?.ticket_no }}</el-form-item>
        <el-form-item :label="$t('views.admin.repair.form.rejectReason')" prop="reason">
          <el-input v-model="rejectForm.reason" type="textarea" :rows="4" :placeholder="$t('views.admin.repair.placeholder.rejectReason')" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="rejectVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" :loading="submitting" @click="handleRejectSubmit">{{ $t('views.admin.repair.btn.confirmReject') }}</el-button>
      </template>
    </el-dialog>

    <!-- 详情对话框 -->
    <el-dialog v-model="detailVisible" :title="$t('views.admin.repair.dialog.detail')" width="720px">
      <div v-if="detail" v-loading="detailLoading">
        <el-descriptions :column="2" border>
          <el-descriptions-item :label="$t('views.admin.repair.form.ticketNo')">{{ detail.ticket_no }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.repair.form.status')">
            <el-tag :type="statusType(detail.status)">{{ statusLabel(detail.status) }}</el-tag>
          </el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.repair.form.category')">{{ categoryName(detail.category_id) }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.repair.form.location')">{{ detail.building }} {{ detail.room }}<span v-if="detail.location_detail">（{{ detail.location_detail }}）</span></el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.repair.form.createdAt')">{{ formatTime(detail.created_at) }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.repair.form.updatedAt')">{{ formatTime(detail.updated_at) }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.repair.form.description')" :span="2">{{ detail.description }}</el-descriptions-item>
        </el-descriptions>
        <div class="m-t-16px text-14px font-600 m-b-12px">{{ $t('views.admin.repair.label.flowHistory') }}</div>
        <el-timeline>
          <el-timeline-item
            v-for="e in events"
            :key="e.id"
            :timestamp="formatTime(e.created_at)"
            :type="eventType(e.new_status)"
          >
            {{ $t('views.admin.repair.label.statusChange', { action: statusLabel(e.new_status) }) }}<span v-if="e.remark">：{{ e.remark }}</span>
          </el-timeline-item>
          <div v-if="!detailLoading && events.length === 0" class="text-14px text-#909399">{{ $t('views.admin.repair.label.noFlow') }}</div>
        </el-timeline>
      </div>
      <template #footer>
        <el-button @click="detailVisible = false">{{ $t('common.btn.close') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Refresh } from "@element-plus/icons-vue";
import { repairApi, type RepairCategory, type RepairTicket, type RepairEvent } from "@/api/repair/index.ts";
import { REPAIR_STATUS_DICT, REPAIR_STATUS_KEY, REPAIR_STATUS_OPTIONS } from "@/dict/repair-status.ts";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

/** 后端状态枚举 → 中文（从字典派生） */
const statusLabel = (s: string) => REPAIR_STATUS_DICT[s as keyof typeof REPAIR_STATUS_DICT]?.label ?? s;
const statusType = (s: string) => REPAIR_STATUS_DICT[s as keyof typeof REPAIR_STATUS_DICT]?.tagType ?? "info";
const eventType = (s: string) =>
  s === REPAIR_STATUS_KEY.COMPLETED ? "success" : s === REPAIR_STATUS_KEY.REJECTED ? "danger" : "primary";

const formatTime = (t?: string) => (t ? new Date(t).toLocaleString() : "-");

const categories = ref<RepairCategory[]>([]);
const categoryName = (id: string) => categories.value.find(c => c.id === id)?.name || id;

const filter = reactive({
  status: "",
  category_id: "",
  dateRange: [] as string[]
});
const page = reactive({ current: 1, size: 10, total: 0 });

const loading = ref(false);
const repairList = ref<RepairTicket[]>([]);

const loadCategories = async () => {
  try {
    const res = await repairApi.categories();
    categories.value = res.items;
  } catch {
    // 分类加载失败不阻塞列表
  }
};

const loadList = async () => {
  loading.value = true;
  try {
    const res = await repairApi.adminList({
      status: filter.status || undefined,
      category_id: filter.category_id || undefined,
      created_from: filter.dateRange?.[0],
      created_to: filter.dateRange?.[1],
      page: page.current,
      page_size: page.size
    });
    repairList.value = res.items;
    page.total = res.total;
  } catch {
    repairList.value = [];
    page.total = 0;
  } finally {
    loading.value = false;
  }
};

const handleSearch = () => {
  page.current = 1;
  loadList();
};

/** 状态动作：受理 / 开始处理 / 请求确认 */
const doAction = async (row: RepairTicket, action: "accept" | "start" | "request-confirmation") => {
  const actionLabels: Record<string, string> = {
    accept: t('views.admin.repair.msg.accept'),
    start: t('views.admin.repair.msg.startProcess'),
    "request-confirmation": t('views.admin.repair.msg.requestConfirm')
  };
  try {
    await ElMessageBox.confirm(t('views.admin.repair.msg.confirmAction', { ticketNo: row.ticket_no, action: actionLabels[action] }), t('views.admin.repair.msg.actionConfirm'), { type: "warning" });
  } catch {
    return; // 用户取消
  }
  const fn = action === "accept" ? repairApi.accept : action === "start" ? repairApi.start : repairApi.requestConfirmation;
  try {
    await fn(row.id);
    ElMessage.success(t('views.admin.repair.msg.actionSuccess', { action: actionLabels[action] }));
    await loadList();
  } catch {
    // 拦截器已提示错误
  }
};

/** 退回（原因必填） */
const rejectVisible = ref(false);
const rejectFormRef = ref<FormInstance>();
const rejectForm = reactive({ reason: "" });
const rejectRules = { reason: [{ required: true, message: t('views.admin.repair.msg.reqRejectReason'), trigger: "blur" }] };
const currentRow = ref<RepairTicket | null>(null);
const submitting = ref(false);

const openReject = (row: RepairTicket) => {
  currentRow.value = row;
  rejectForm.reason = "";
  rejectVisible.value = true;
};

const handleRejectSubmit = async () => {
  if (!rejectFormRef.value) return;
  await rejectFormRef.value.validate();
  if (!currentRow.value) return;
  submitting.value = true;
  try {
    await repairApi.reject(currentRow.value.id, rejectForm.reason);
    ElMessage.success(t('views.admin.repair.msg.rejected'));
    rejectVisible.value = false;
    await loadList();
  } catch {
    // 拦截器已提示错误
  } finally {
    submitting.value = false;
  }
};

/** 详情（含流转历史） */
const detailVisible = ref(false);
const detailLoading = ref(false);
const detail = ref<RepairTicket | null>(null);
const events = ref<RepairEvent[]>([]);

const openDetail = async (row: RepairTicket) => {
  detailVisible.value = true;
  detailLoading.value = true;
  events.value = [];
  try {
    detail.value = await repairApi.adminDetail(row.id);
    const ev = await repairApi.events(row.id);
    events.value = ev.items;
  } catch {
    detail.value = null;
  } finally {
    detailLoading.value = false;
  }
};

onMounted(() => {
  loadCategories();
  loadList();
});
</script>
