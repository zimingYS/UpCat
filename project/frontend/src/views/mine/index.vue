<template>
  <div class="p-16px">
    <el-card shadow="never" class="mine-card">
      <template #header>
        <div class="flex flex-items-center flex-justify-between flex-wrap-wrap gap-12px">
          <span class="mine-title">{{ $t('views.mine.title') }}</span>
          <el-radio-group v-model="statusFilter" @change="handleFilterChange">
            <el-radio-button v-for="opt in statusOptions" :key="opt.value" :label="opt.value">{{ opt.label }}</el-radio-button>
          </el-radio-group>
        </div>
      </template>

      <el-table :data="list" v-loading="loading" stripe style="width: 100%">
        <el-table-column type="index" :label="$t('views.mine.table.index')" width="70" />
        <el-table-column prop="type" :label="$t('views.mine.table.type')" width="120" />
        <el-table-column prop="title" :label="$t('views.mine.table.title')" min-width="200" show-overflow-tooltip />
        <el-table-column :label="$t('views.mine.table.status')" width="110">
          <template #default="{ row }">
            <el-tag :type="statusTagType(row.status)" effect="light">{{ statusText(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="submitted_at" :label="$t('views.mine.table.createdAt')" width="170" />
        <el-table-column :label="$t('views.mine.table.operation')" width="120" fixed="right">
          <template #default="{ row }">
            <el-button type="primary" link @click="handleDetail(row.id)">{{ $t('views.mine.btn.viewDetail') }}</el-button>
          </template>
        </el-table-column>
        <template #empty>
          <el-empty :description="$t('views.mine.empty')" />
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
    <el-dialog v-model="detailVisible" :title="$t('views.mine.dialog.detail')" width="600px" destroy-on-close>
      <div v-loading="detailLoading">
        <el-descriptions :column="2" border>
          <el-descriptions-item :label="$t('views.mine.form.applyNo')">{{ detail?.id }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.mine.form.type')">{{ detail?.type }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.mine.form.title')" :span="2">{{ detail?.title }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.mine.form.status')">
            <el-tag v-if="detail" :type="statusTagType(detail.status)" effect="light">{{ statusText(detail.status) }}</el-tag>
          </el-descriptions-item>
          <el-descriptions-item :label="$t('views.mine.form.createdAt')">{{ detail?.submitted_at }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.mine.form.content')" :span="2">{{ detail?.content }}</el-descriptions-item>
        </el-descriptions>

        <div class="m-t-16px">
          <h4 class="mine-history-title">{{ $t('views.mine.label.flowHistory') }}</h4>
          <el-timeline class="m-t-12px">
            <el-timeline-item
              v-for="node in detail?.history || []"
              :key="node.id"
              :timestamp="node.time"
              placement="top"
            >
              <h4 class="mine-history-action">{{ node.action }}</h4>
              <p class="mine-history-meta">{{ $t('views.mine.label.operator') }}{{ node.operator }}</p>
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
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
import {
  getMyApplicationsApi,
  getApplicationDetailApi,
  type ApplicationItem,
  type ApplicationDetail,
  type ApplicationStatus
} from "@/api/mine/index.ts";
import { APPLICATION_STATUS_DICT, APPLICATION_STATUS_OPTIONS } from "@/dict/application-status.ts";

const { t } = useI18n();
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
  { value: "all", label: t('views.mine.statusFilter.all') },
  ...APPLICATION_STATUS_OPTIONS.map((o) => ({ value: o.value as ApplicationStatus, label: o.label })),
];

const statusTagType = (s: ApplicationStatus): "info" | "warning" | "primary" | "success" | "danger" =>
  APPLICATION_STATUS_DICT[s]?.tagType ?? "info";

const statusText = (s: ApplicationStatus): string => APPLICATION_STATUS_DICT[s]?.label ?? s;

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
    ElMessage.error((e instanceof Error && e.message) || t('views.mine.msg.loadListFail'));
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
    ElMessage.error((e instanceof Error && e.message) || t('views.mine.msg.loadDetailFail'));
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