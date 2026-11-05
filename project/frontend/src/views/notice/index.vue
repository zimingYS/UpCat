<template>
  <div class="p-16px">
    <el-card shadow="never">
      <template #header>
        <span class="font-600 text-15px">{{ $t('views.notice.title') }}</span>
      </template>

      <!-- 顶部筛选 -->
      <div class="flex gap-12px m-b-16px flex-wrap-wrap">
        <el-input
          v-model="filters.keyword"
          :placeholder="$t('views.notice.placeholder.title')"
          :prefix-icon="Search"
          clearable
          class="w-240px"
          @keyup.enter="handleSearch"
          @clear="handleSearch"
        />
        <el-select v-model="filters.publisher" :placeholder="$t('views.notice.placeholder.publisher')" clearable class="w-180px" @change="handleSearch">
          <el-option v-for="o in publisherOptions" :key="o.value" :label="o.label" :value="o.value" />
        </el-select>
        <el-select v-model="filters.status" :placeholder="$t('views.notice.placeholder.status')" clearable class="w-140px" @change="handleSearch">
          <el-option :label="$t('views.notice.statusOption.valid')" value="active" />
          <el-option :label="$t('views.notice.statusOption.expired')" value="expired" />
          <el-option :label="$t('views.notice.statusOption.draft')" value="draft" />
        </el-select>
        <el-button type="primary" :icon="Search" @click="handleSearch">{{ $t('common.btn.search') }}</el-button>
        <el-button :icon="RefreshLeft" @click="handleReset">{{ $t('common.btn.reset') }}</el-button>
      </div>

      <!-- 公告列表 -->
      <el-table v-loading="loading" :data="list" stripe border @row-click="handleView">
        <el-table-column :label="$t('views.notice.table.title')" min-width="280" show-overflow-tooltip>
          <template #default="{ row }">
            <div class="flex flex-items-center gap-8px">
              <el-badge v-if="!row.is_read" is-dot type="danger">
                <span class="font-600">{{ row.title }}</span>
              </el-badge>
              <span v-else>{{ row.title }}</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.notice.table.publisher')" prop="publisher" width="160" />
        <el-table-column :label="$t('views.notice.table.publishTime')" prop="publish_time" width="160">
          <template #default="{ row }">{{ formatDate(row.publish_time) }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.notice.table.validPeriod')" width="220">
          <template #default="{ row }">{{ formatDate(row.valid_from) }} {{ $t('common.connector.to') }} {{ formatDate(row.valid_to) }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.notice.table.status')" width="100" align="center">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)" size="small" effect="light">{{ statusText(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.notice.table.operation')" width="100" align="center" fixed="right">
          <template #default="{ row }">
            <el-button text type="primary" size="small" @click.stop="handleView(row)">{{ $t('views.notice.btn.view') }}</el-button>
          </template>
        </el-table-column>
        <template #empty>
          <el-empty :description="$t('views.notice.empty')" />
        </template>
      </el-table>

      <!-- 分页 -->
      <div class="flex flex-justify-end m-t-16px">
        <el-pagination
          v-model:current-page="pagination.page"
          v-model:page-size="pagination.pageSize"
          :total="pagination.total"
          :page-sizes="[10, 20, 50, 100]"
          layout="total, sizes, prev, pager, next, jumper"
          background
          @size-change="loadList"
          @current-change="loadList"
        />
      </div>
    </el-card>

    <!-- 详情对话框 -->
    <el-dialog v-model="detailVisible" :title="$t('views.notice.dialog.detail')" width="720px" top="6vh">
      <div v-if="current" class="notice-detail">
        <h2 class="notice-detail-title">{{ current.title }}</h2>
        <div class="notice-detail-meta">
          <span><el-icon><OfficeBuilding /></el-icon> {{ current.publisher }}</span>
          <span><el-icon><Clock /></el-icon> {{ $t('views.notice.label.publishedAt') }} {{ formatDate(current.publish_time) }}</span>
          <span><el-icon><Calendar /></el-icon> {{ $t('views.notice.label.validUntil') }} {{ formatDate(current.valid_to) }}</span>
          <el-tag :type="statusType(current.status)" size="small" effect="light">{{ statusText(current.status) }}</el-tag>
        </div>
        <el-divider />
        <div class="notice-detail-content" v-html="current.content"></div>
        <div v-if="current.is_read" class="notice-detail-read">
          <el-icon><CircleCheck /></el-icon> {{ $t('views.notice.label.read') }}
        </div>
      </div>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
import { Search, RefreshLeft, OfficeBuilding, Clock, Calendar, CircleCheck } from "@element-plus/icons-vue";
import { getNoticeListApi, getNoticeDetailApi, markNoticeReadApi, getPublisherOptionsApi, type NoticeItem, type PublisherOption } from "@/api/notice.ts";

const { t } = useI18n();
const loading = ref<boolean>(false);
const list = ref<NoticeItem[]>([]);
const publisherOptions = ref<PublisherOption[]>([]);

const filters = reactive<{ keyword: string; publisher: string; status: string }>({
  keyword: "", publisher: "", status: ""
});

const pagination = reactive<{ page: number; pageSize: number; total: number }>({
  page: 1, pageSize: 10, total: 0
});

const detailVisible = ref<boolean>(false);
const current = ref<NoticeItem | null>(null);

/** 状态文本 */
const statusText = (s: string): string => {
  const map: Record<string, string> = { active: t('views.notice.statusOption.valid'), expired: t('views.notice.statusOption.expired'), draft: t('views.notice.statusOption.draft') };
  return map[s] || s;
};

/** 状态类型 */
const statusType = (s: string): "success" | "info" | "warning" => {
  const map: Record<string, "success" | "info" | "warning"> = { active: "success", expired: "info", draft: "warning" };
  return map[s] || "info";
};

/** 格式化日期 */
const formatDate = (t: string): string => {
  if (!t) return "";
  return new Date(t).toLocaleString("zh-CN", { year: "numeric", month: "2-digit", day: "2-digit" });
};

/** 加载列表 */
const loadList = async () => {
  loading.value = true;
  try {

    const res = await getNoticeListApi({
      page: pagination.page,
      page_size: pagination.pageSize,
      keyword: filters.keyword,
      publisher: filters.publisher,
      status: filters.status
    });
    list.value = res.list;
    pagination.total = res.total;
  } catch (e) {
    ElMessage.error(t('views.notice.msg.loadListFail'));
  } finally {
    loading.value = false;
  }
};

/** 加载发布单位选项 */
const loadPublishers = async () => {
  try {
    publisherOptions.value = await getPublisherOptionsApi();
  } catch (e) {
    /* 忽略 */
  }
};

/** 搜索 */
const handleSearch = () => {
  pagination.page = 1;
  loadList();
};

/** 重置 */
const handleReset = () => {
  filters.keyword = "";
  filters.publisher = "";
  filters.status = "";
  pagination.page = 1;
  loadList();
};

/** 查看详情 */
const handleView = async (row: NoticeItem) => {
  try {

    current.value = { ...row };
    detailVisible.value = true;
    if (!row.is_read) {

      row.is_read = true;
    }
  } catch (e) {
    ElMessage.error(t('views.notice.msg.loadDetailFail'));
  }
};

onMounted(() => {
  loadList();
  loadPublishers();
});
</script>

<style lang="scss" scoped>
.notice-detail-title {
  font-size: 20px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  margin: 0 0 12px;
  text-align: center;
}

.notice-detail-meta {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 16px;
  font-size: 13px;
  color: var(--el-text-color-secondary);
  flex-wrap: wrap;
  span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
}

.notice-detail-content {
  font-size: 14px;
  line-height: 1.8;
  color: var(--el-text-color-primary);
  :deep(p) {
    margin: 8px 0;
  }
}

.notice-detail-read {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  margin-top: 16px;
  font-size: 12px;
  color: var(--el-color-success);
}
</style>