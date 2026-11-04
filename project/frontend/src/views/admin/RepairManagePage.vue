<template>
  <div class="p-16px">
    <!-- 顶部筛选 -->
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-select v-model="filter.status" placeholder="状态" clearable class="w-140px" @change="handleSearch">
          <el-option label="待受理" value="submitted" />
          <el-option label="已受理" value="accepted" />
          <el-option label="处理中" value="processing" />
          <el-option label="待学生确认" value="pending_confirmation" />
          <el-option label="已完成" value="completed" />
          <el-option label="已退回" value="rejected" />
          <el-option label="已取消" value="cancelled" />
        </el-select>
        <el-select v-model="filter.category_id" placeholder="类别" clearable class="w-140px" @change="handleSearch">
          <el-option v-for="c in categories" :key="c.id" :label="c.name" :value="c.id" />
        </el-select>
        <el-date-picker
          v-model="filter.dateRange"
          type="daterange"
          range-separator="至"
          start-placeholder="提交开始日期"
          end-placeholder="提交结束日期"
          value-format="YYYY-MM-DD"
          class="w-260px"
          @change="handleSearch"
        />
        <el-button :icon="Refresh" @click="handleSearch">刷新</el-button>
      </div>
    </el-card>

    <!-- 工单列表 -->
    <el-card shadow="never">
      <el-table v-loading="loading" :data="repairList" stripe border>
        <el-table-column prop="ticket_no" label="工单号" width="180" />
        <el-table-column label="类别" width="110">
          <template #default="{ row }">{{ categoryName(row.category_id) }}</template>
        </el-table-column>
        <el-table-column label="位置" min-width="160" show-overflow-tooltip>
          <template #default="{ row }">{{ row.building }} {{ row.room }}</template>
        </el-table-column>
        <el-table-column prop="status" label="状态" width="110">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">{{ statusLabel(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="提交时间" width="180">
          <template #default="{ row }">{{ formatTime(row.created_at) }}</template>
        </el-table-column>
        <el-table-column label="操作" width="260" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openDetail(row)">详情</el-button>
            <el-button v-if="row.status === 'submitted'" link type="primary" @click="doAction(row, 'accept')">受理</el-button>
            <el-button v-if="row.status === 'accepted'" link type="primary" @click="doAction(row, 'start')">开始处理</el-button>
            <el-button v-if="row.status === 'processing'" link type="primary" @click="doAction(row, 'request-confirmation')">请求确认</el-button>
            <el-button
              v-if="row.status === 'submitted' || row.status === 'accepted' || row.status === 'processing'"
              link type="danger"
              @click="openReject(row)"
            >退回</el-button>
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
    <el-dialog v-model="rejectVisible" title="退回工单" width="480px">
      <el-form ref="rejectFormRef" :model="rejectForm" :rules="rejectRules" label-width="80px">
        <el-form-item label="工单号">{{ currentRow?.ticket_no }}</el-form-item>
        <el-form-item label="退回原因" prop="reason">
          <el-input v-model="rejectForm.reason" type="textarea" :rows="4" placeholder="请输入退回原因（必填）" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="rejectVisible = false">取消</el-button>
        <el-button type="primary" :loading="submitting" @click="handleRejectSubmit">确认退回</el-button>
      </template>
    </el-dialog>

    <!-- 详情对话框 -->
    <el-dialog v-model="detailVisible" title="工单详情" width="720px">
      <div v-if="detail" v-loading="detailLoading">
        <el-descriptions :column="2" border>
          <el-descriptions-item label="工单号">{{ detail.ticket_no }}</el-descriptions-item>
          <el-descriptions-item label="状态">
            <el-tag :type="statusType(detail.status)">{{ statusLabel(detail.status) }}</el-tag>
          </el-descriptions-item>
          <el-descriptions-item label="类别">{{ categoryName(detail.category_id) }}</el-descriptions-item>
          <el-descriptions-item label="位置">{{ detail.building }} {{ detail.room }}<span v-if="detail.location_detail">（{{ detail.location_detail }}）</span></el-descriptions-item>
          <el-descriptions-item label="提交时间">{{ formatTime(detail.created_at) }}</el-descriptions-item>
          <el-descriptions-item label="更新时间">{{ formatTime(detail.updated_at) }}</el-descriptions-item>
          <el-descriptions-item label="问题描述" :span="2">{{ detail.description }}</el-descriptions-item>
        </el-descriptions>
        <div class="m-t-16px text-14px font-600 m-b-12px">流转历史</div>
        <el-timeline>
          <el-timeline-item
            v-for="e in events"
            :key="e.id"
            :timestamp="formatTime(e.created_at)"
            :type="eventType(e.new_status)"
          >
            状态变更为【{{ statusLabel(e.new_status) }}】<span v-if="e.remark">：{{ e.remark }}</span>
          </el-timeline-item>
          <div v-if="!detailLoading && events.length === 0" class="text-14px text-#909399">暂无流转记录</div>
        </el-timeline>
      </div>
      <template #footer>
        <el-button @click="detailVisible = false">关闭</el-button>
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

/** 后端状态枚举 → 中文 */
const STATUS_LABELS: Record<string, string> = {
  submitted: "待受理",
  accepted: "已受理",
  processing: "处理中",
  pending_confirmation: "待学生确认",
  completed: "已完成",
  rejected: "已退回",
  cancelled: "已取消"
};
const statusLabel = (s: string) => STATUS_LABELS[s] || s;
const statusType = (s: string) => {
  const map: Record<string, string> = {
    submitted: "warning",
    accepted: "primary",
    processing: "primary",
    pending_confirmation: "info",
    completed: "success",
    rejected: "danger",
    cancelled: "info"
  };
  return map[s] || "info";
};
const eventType = (s: string) => (s === "completed" ? "success" : s === "rejected" ? "danger" : "primary");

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
    accept: "受理",
    start: "开始处理",
    "request-confirmation": "请求学生确认"
  };
  try {
    await ElMessageBox.confirm(`确认对工单 ${row.ticket_no} 执行【${actionLabels[action]}】？`, "操作确认", { type: "warning" });
  } catch {
    return; // 用户取消
  }
  const fn = action === "accept" ? repairApi.accept : action === "start" ? repairApi.start : repairApi.requestConfirmation;
  try {
    await fn(row.id);
    ElMessage.success(`${actionLabels[action]}成功`);
    await loadList();
  } catch {
    // 拦截器已提示错误
  }
};

/** 退回（原因必填） */
const rejectVisible = ref(false);
const rejectFormRef = ref<FormInstance>();
const rejectForm = reactive({ reason: "" });
const rejectRules = { reason: [{ required: true, message: "请输入退回原因", trigger: "blur" }] };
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
    ElMessage.success("已退回");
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
