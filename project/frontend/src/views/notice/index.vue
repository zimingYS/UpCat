<template>
  <div class="p-16px">
    <el-card shadow="never">
      <template #header>
        <span class="font-600 text-15px">通知公告</span>
      </template>

      <!-- 顶部筛选 -->
      <div class="flex gap-12px m-b-16px flex-wrap-wrap">
        <el-input
          v-model="filters.keyword"
          placeholder="请输入公告标题搜索"
          :prefix-icon="Search"
          clearable
          class="w-240px"
          @keyup.enter="handleSearch"
          @clear="handleSearch"
        />
        <el-select v-model="filters.publisher" placeholder="发布单位" clearable class="w-180px" @change="handleSearch">
          <el-option v-for="o in publisherOptions" :key="o.value" :label="o.label" :value="o.value" />
        </el-select>
        <el-select v-model="filters.status" placeholder="有效状态" clearable class="w-140px" @change="handleSearch">
          <el-option label="有效" value="active" />
          <el-option label="已失效" value="expired" />
          <el-option label="草稿" value="draft" />
        </el-select>
        <el-button type="primary" :icon="Search" @click="handleSearch">搜索</el-button>
        <el-button :icon="RefreshLeft" @click="handleReset">重置</el-button>
      </div>

      <!-- 公告列表 -->
      <el-table v-loading="loading" :data="list" stripe border @row-click="handleView">
        <el-table-column label="标题" min-width="280" show-overflow-tooltip>
          <template #default="{ row }">
            <div class="flex flex-items-center gap-8px">
              <el-badge v-if="!row.is_read" is-dot type="danger">
                <span class="font-600">{{ row.title }}</span>
              </el-badge>
              <span v-else>{{ row.title }}</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="发布单位" prop="publisher" width="160" />
        <el-table-column label="发布时间" prop="publish_time" width="160">
          <template #default="{ row }">{{ formatDate(row.publish_time) }}</template>
        </el-table-column>
        <el-table-column label="有效期" width="220">
          <template #default="{ row }">{{ formatDate(row.valid_from) }} 至 {{ formatDate(row.valid_to) }}</template>
        </el-table-column>
        <el-table-column label="状态" width="100" align="center">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)" size="small" effect="light">{{ statusText(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="100" align="center" fixed="right">
          <template #default="{ row }">
            <el-button text type="primary" size="small" @click.stop="handleView(row)">查看</el-button>
          </template>
        </el-table-column>
        <template #empty>
          <el-empty description="暂无公告" />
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
    <el-dialog v-model="detailVisible" title="公告详情" width="720px" top="6vh">
      <div v-if="current" class="notice-detail">
        <h2 class="notice-detail-title">{{ current.title }}</h2>
        <div class="notice-detail-meta">
          <span><el-icon><OfficeBuilding /></el-icon> {{ current.publisher }}</span>
          <span><el-icon><Clock /></el-icon> 发布于 {{ formatDate(current.publish_time) }}</span>
          <span><el-icon><Calendar /></el-icon> 有效期至 {{ formatDate(current.valid_to) }}</span>
          <el-tag :type="statusType(current.status)" size="small" effect="light">{{ statusText(current.status) }}</el-tag>
        </div>
        <el-divider />
        <div class="notice-detail-content" v-html="current.content"></div>
        <div v-if="current.is_read" class="notice-detail-read">
          <el-icon><CircleCheck /></el-icon> 已读
        </div>
      </div>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage } from "element-plus";
import { Search, RefreshLeft, OfficeBuilding, Clock, Calendar, CircleCheck } from "@element-plus/icons-vue";
import { getNoticeListApi, getNoticeDetailApi, markNoticeReadApi, getPublisherOptionsApi, type NoticeItem, type PublisherOption } from "@/api/notice.ts";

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
  const map: Record<string, string> = { active: "有效", expired: "已失效", draft: "草稿" };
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
    // const res = await getNoticeListApi({
    //   page: pagination.page,
    //   page_size: pagination.pageSize,
    //   keyword: filters.keyword,
    //   publisher: filters.publisher,
    //   status: filters.status
    // });
    // list.value = res.list;
    // pagination.total = res.total;
    // 模拟数据
    const mock: NoticeItem[] = [
      { id: "n1", title: "关于 2026 年寒假放假安排的通知", publisher: "教务处", publish_time: new Date(Date.now() - 86400000).toISOString(), valid_from: new Date().toISOString(), valid_to: new Date(Date.now() + 30 * 86400000).toISOString(), status: "active", is_read: false, content: "<p>各学院、各位同学：</p><p>2026 年寒假放假时间为 1 月 20 日至 2 月 25 日，2 月 26 日正式上课。请同学们做好离校登记。</p>", read_count: 234 },
      { id: "n2", title: "关于开展奖学金评定工作的通知", publisher: "学生处", publish_time: new Date(Date.now() - 3 * 86400000).toISOString(), valid_from: new Date().toISOString(), valid_to: new Date(Date.now() + 15 * 86400000).toISOString(), status: "active", is_read: false, content: "<p>2026 年度奖学金评定工作开始，请符合条件的同学于 11 月 15 日前提交申请。</p>", read_count: 567 },
      { id: "n3", title: "关于宿舍安全检查的通知", publisher: "后勤管理处", publish_time: new Date(Date.now() - 7 * 86400000).toISOString(), valid_from: new Date().toISOString(), valid_to: new Date(Date.now() - 86400000).toISOString(), status: "expired", is_read: true, content: "<p>本周将开展宿舍安全检查，请同学们注意用电安全。</p>", read_count: 890 },
      { id: "n4", title: "关于期末考试安排的公告", publisher: "教务处", publish_time: new Date(Date.now() - 10 * 86400000).toISOString(), valid_from: new Date().toISOString(), valid_to: new Date(Date.now() + 60 * 86400000).toISOString(), status: "active", is_read: true, content: "<p>期末考试将于 1 月 10 日开始，具体安排请查看考试系统。</p>", read_count: 1234 }
    ];
    list.value = mock;
    pagination.total = mock.length;
  } catch (e) {
    ElMessage.error("加载公告列表失败");
  } finally {
    loading.value = false;
  }
};

/** 加载发布单位选项 */
const loadPublishers = async () => {
  try {
    // publisherOptions.value = await getPublisherOptionsApi();
    publisherOptions.value = [
      { value: "教务处", label: "教务处" },
      { value: "学生处", label: "学生处" },
      { value: "后勤管理处", label: "后勤管理处" }
    ];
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
    // const detail = await getNoticeDetailApi(row.id);
    // current.value = detail;
    current.value = { ...row };
    detailVisible.value = true;
    if (!row.is_read) {
      // await markNoticeReadApi(row.id);
      row.is_read = true;
    }
  } catch (e) {
    ElMessage.error("加载详情失败");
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