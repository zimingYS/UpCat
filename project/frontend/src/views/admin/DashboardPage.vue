<template>
  <div class="p-16px">
    <!-- 顶部统计卡片 -->
    <el-row :gutter="16">
      <el-col v-for="(item, idx) in statCards" :key="idx" :xs="12" :sm="8" :md="4">
        <el-card shadow="never" class="m-b-16px">
          <div class="flex flex-items-center gap-12px">
            <el-icon :size="28" :color="item.color"><component :is="item.icon" /></el-icon>
            <div class="flex flex-col">
              <span class="text-22px font-700 text-[--el-text-color-primary]">{{ item.value }}</span>
              <span class="text-12px text-[--el-text-color-secondary]">{{ item.label }}</span>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- 左右两栏：最近文档任务 / 最近工单 -->
    <el-row :gutter="16">
      <el-col :xs="24" :md="14">
        <el-card shadow="never" class="m-b-16px">
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="text-15px font-600">{{ $t('views.admin.dashboard.card.docTasks') }}</span>
              <el-link type="primary" :underline="false" @click="goDocument">{{ $t('common.btn.viewAll') }}</el-link>
            </div>
          </template>
          <el-table :data="docTasks" size="small" stripe>
            <el-table-column prop="name" :label="$t('views.admin.dashboard.table.docName')" min-width="180" show-overflow-tooltip />
            <el-table-column prop="status" :label="$t('views.admin.dashboard.table.status')" width="100">
              <template #default="{ row }">
                <el-tag size="small" :type="docStatusType(row.status)">{{ docStatusLabel(row.status) }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="time" :label="$t('views.admin.dashboard.table.processTime')" width="160" />
          </el-table>
        </el-card>
      </el-col>
      <el-col :xs="24" :md="10">
        <el-card shadow="never" class="m-b-16px">
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="text-15px font-600">{{ $t('views.admin.dashboard.card.recentRepairs') }}</span>
              <el-link type="primary" :underline="false" @click="goRepair">{{ $t('common.btn.viewAll') }}</el-link>
            </div>
          </template>
          <el-table :data="recentRepairs" size="small" stripe>
            <el-table-column prop="no" :label="$t('views.admin.dashboard.table.ticketNo')" width="110" />
            <el-table-column prop="category" :label="$t('views.admin.dashboard.table.category')" width="90" />
            <el-table-column prop="status" :label="$t('views.admin.dashboard.table.status')" width="90">
              <template #default="{ row }">
                <el-tag size="small" :type="repairStatusType(row.status)">{{ repairStatusLabel(row.status) }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="time" :label="$t('views.admin.dashboard.table.createdAt')" min-width="140" />
          </el-table>
        </el-card>
      </el-col>
    </el-row>

    <!-- 底部：AI 问答统计 -->
    <el-card shadow="never">
      <template #header>
        <span class="text-15px font-600">{{ $t('views.admin.dashboard.card.aiStats') }}</span>
      </template>
      <el-row :gutter="16">
        <el-col v-for="(item, idx) in aiStats" :key="idx" :xs="12" :sm="6">
          <div class="flex flex-col flex-items-center p-16px bg-[--el-fill-color-light] rounded-8px">
            <span class="text-28px font-700 text-[--el-color-primary]">{{ item.value }}</span>
            <span class="text-13px text-[--el-text-color-regular] m-t-8px">{{ item.label }}</span>
          </div>
        </el-col>
      </el-row>
      <div class="m-t-16px text-12px text-[--el-text-color-secondary]">
        {{ $t('views.admin.dashboard.label.period') }}{{ updateTime }}
      </div>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { useRouter } from "vue-router";
import { Document, Files, DocumentChecked, ChatDotRound, Warning, Tools } from "@element-plus/icons-vue";
import { adminDashboardApi } from "@/api/admin/dashboard.ts";

const { t } = useI18n();
const router = useRouter();

const statCards = ref([
  { label: t('views.admin.dashboard.stats.docTotal'), value: 0, icon: Document, color: "#409EFF" },
  { label: t('views.admin.dashboard.stats.chunkCount'), value: 0, icon: Files, color: "#67C23A" },
  { label: t('views.admin.dashboard.stats.pendingReview'), value: 0, icon: DocumentChecked, color: "#E6A23C" },
  { label: t('views.admin.dashboard.stats.qaCount'), value: 0, icon: ChatDotRound, color: "#909399" },
  { label: t('views.admin.dashboard.stats.pendingRepair'), value: 0, icon: Warning, color: "#F56C6C" },
  { label: t('views.admin.dashboard.stats.processingRepair'), value: 0, icon: Tools, color: "#9B59B6" }
]);

const docTasks = ref<{ name: string; status: string; time: string }[]>([]);
const recentRepairs = ref<{ no: string; category: string; status: string; time: string }[]>([]);

const aiStats = ref([
  { label: t('views.admin.dashboard.aiStats.total'), value: 0 },
  { label: t('views.admin.dashboard.aiStats.dailyAvg'), value: 0 },
  { label: t('views.admin.dashboard.aiStats.avgResponse'), value: 0 },
  { label: t('views.admin.dashboard.aiStats.satisfaction'), value: "—" }
]);

const updateTime = ref("");

const docStatusType = (s: string) => {
  const map: Record<string, string> = {
    published: "success", succeeded: "success",
    pending_review: "warning", processing: "warning",
    archived: "info", failed: "danger",
  };
  return map[s] || "info";
};

const repairStatusType = (s: string) => {
  const map: Record<string, string> = {
    submitted: "warning",
    processing: "primary",
    assigned: "info",
    completed: "success",
    rejected: "danger",
    cancelled: "info",
    pending_confirmation: "success",
  };
  return map[s] || "info";
};

const repairStatusLabel = (s: string) => {
  const map: Record<string, string> = {
    submitted: "待受理", processing: "处理中", assigned: "已派单",
    completed: "已完成", rejected: "已驳回", cancelled: "已取消",
    pending_confirmation: "待确认",
  };
  return map[s] || s;
};

const docStatusLabel = (s: string) => {
  const map: Record<string, string> = {
    published: "已发布", pending_review: "待审核", archived: "已归档",
  };
  return map[s] || s;
};

const goDocument = () => router.push("/admin/documents");
const goRepair = () => router.push("/admin/repairs");

onMounted(async () => {
  try {
    const data = await adminDashboardApi.get();
    statCards.value[0]!.value = data.stats.doc_total;
    statCards.value[1]!.value = data.stats.chunk_count;
    statCards.value[2]!.value = data.stats.pending_review;
    statCards.value[3]!.value = data.stats.qa_count;
    statCards.value[4]!.value = data.stats.pending_repair;
    statCards.value[5]!.value = data.stats.processing_repair;

    docTasks.value = data.recent_documents.map((d) => ({
      name: d.title,
      status: d.publish_status,
      time: d.created_at.replace("T", " ").slice(0, 16),
    }));

    recentRepairs.value = data.recent_repairs.map((r) => ({
      no: r.ticket_no,
      category: "",
      status: r.status,
      time: r.created_at.replace("T", " ").slice(0, 16),
    }));

    aiStats.value[0]!.value = data.stats.qa_count;
    updateTime.value = new Date().toLocaleString("zh-CN");
  } catch {
    // 加载失败保留默认 0 值
  }
});
</script>