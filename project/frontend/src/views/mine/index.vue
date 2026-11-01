<template>
  <div class="p-16px">
    <el-card shadow="never" class="mine-card">
      <template #header>
        <div class="flex flex-items-center flex-justify-between flex-wrap-wrap gap-12px">
          <span class="mine-title">我的申请</span>
          <el-radio-group v-model="statusFilter" @change="handleFilterChange">
            <el-radio-button v-for="opt in statusOptions" :key="opt.value" :label="opt.value">{{ opt.label }}</el-radio-button>
          </el-radio-group>
        </div>
      </template>

      <el-table :data="list" v-loading="loading" stripe style="width: 100%">
        <el-table-column type="index" label="序号" width="70" />
        <el-table-column prop="type" label="类型" width="120" />
        <el-table-column prop="title" label="标题" min-width="200" show-overflow-tooltip />
        <el-table-column label="状态" width="110">
          <template #default="{ row }">
            <el-tag :type="statusTagType(row.status)" effect="light">{{ statusText(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="submitted_at" label="提交时间" width="170" />
        <el-table-column label="操作" width="120" fixed="right">
          <template #default="{ row }">
            <el-button type="primary" link @click="handleDetail(row.id)">查看详情</el-button>
          </template>
        </el-table-column>
        <template #empty>
          <el-empty description="暂无申请记录" />
        </template>
      </el-table>

      <div class="flex flex-justify-end m-t-16px">
        <el-pagination
          v-model:current-page="page"
          v-model:page-size="pageSize"
          :total="total"
          :page-sizes="[5, 10, 20]"
          layout="total, sizes, prev, pager, next, jumper"
          @current-change="loadList"
          @size-change="loadList"
        />
      </div>
    </el-card>

    <!-- 详情对话框 -->
    <el-dialog v-model="detailVisible" title="申请详情" width="600px" destroy-on-close>
      <div v-loading="detailLoading">
        <el-descriptions :column="2" border>
          <el-descriptions-item label="申请编号">{{ detail?.id }}</el-descriptions-item>
          <el-descriptions-item label="类型">{{ detail?.type }}</el-descriptions-item>
          <el-descriptions-item label="标题" :span="2">{{ detail?.title }}</el-descriptions-item>
          <el-descriptions-item label="状态">
            <el-tag v-if="detail" :type="statusTagType(detail.status)" effect="light">{{ statusLabel[detail.status] }}</el-tag>
          </el-descriptions-item>
          <el-descriptions-item label="提交时间">{{ detail?.submitted_at }}</el-descriptions-item>
          <el-descriptions-item label="申请内容" :span="2">{{ detail?.content }}</el-descriptions-item>
        </el-descriptions>

        <div class="m-t-16px">
          <h4 class="mine-history-title">处理历史</h4>
          <el-timeline class="m-t-12px">
            <el-timeline-item
              v-for="node in detail?.history || []"
              :key="node.id"
              :timestamp="node.time"
              placement="top"
            >
              <h4 class="mine-history-action">{{ node.action }}</h4>
              <p class="mine-history-meta">操作人：{{ node.operator }}</p>
              <p class="mine-history-remark">{{ node.remark }}</p>
            </el-timeline-item>
          </el-timeline>
        </div>
      </div>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { ElMessage } from "element-plus";
import {
  getMyApplicationsApi,
  getApplicationDetailApi,
  statusLabel,
  type ApplicationItem,
  type ApplicationDetail,
  type ApplicationStatus
} from "@/api/mine/index.ts";

const loading = ref(false);
const list = ref<ApplicationItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = ref(10);
const statusFilter = ref<ApplicationStatus | "all">("all");

const detailVisible = ref(false);
const detailLoading = ref(false);
const detail = ref<ApplicationDetail | null>(null);

const statusOptions: { value: ApplicationStatus | "all"; label: string }[] = [
  { value: "all", label: "全部" },
  { value: "pending", label: "待受理" },
  { value: "processing", label: "处理中" },
  { value: "wait_confirm", label: "待确认" },
  { value: "done", label: "已完成" },
  { value: "cancelled", label: "已取消" }
];

const statusTagType = (s: ApplicationStatus): "info" | "warning" | "primary" | "success" | "danger" => {
  const map: Record<ApplicationStatus, "info" | "warning" | "primary" | "success" | "danger"> = {
    pending: "info",
    processing: "warning",
    wait_confirm: "primary",
    done: "success",
    cancelled: "danger"
  };
  return map[s];
};

const statusText = (s: ApplicationStatus): string => statusLabel[s];

const loadList = async () => {
  loading.value = true;
  try {
    const res = await getMyApplicationsApi({
      status: statusFilter.value,
      page: page.value,
      page_size: pageSize.value
    });
    list.value = res.list;
    total.value = res.total;
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || "加载申请列表失败");
  } finally {
    loading.value = false;
  }
};

const handleFilterChange = () => {
  page.value = 1;
  loadList();
};

const handleDetail = async (id: string) => {
  detailVisible.value = true;
  detailLoading.value = true;
  try {
    detail.value = await getApplicationDetailApi(id);
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || "加载详情失败");
  } finally {
    detailLoading.value = false;
  }
};

onMounted(loadList);
</script>

<style lang="scss" scoped>
.mine-card { border-radius: 10px; }
.mine-title { font-size: 16px; font-weight: 600; color: var(--el-text-color-primary); }
.mine-history-title { font-size: 14px; font-weight: 600; margin: 0; color: var(--el-text-color-primary); }
.mine-history-action { font-size: 14px; margin: 0 0 4px; }
.mine-history-meta { font-size: 12px; color: var(--el-text-color-secondary); margin: 0; }
.mine-history-remark { font-size: 13px; color: var(--el-text-color-regular); margin: 4px 0 0; }
</style>