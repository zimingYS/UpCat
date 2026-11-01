<template>
  <div class="p-16px">
    <el-card shadow="never">
      <template #header>
        <span class="font-600 text-15px">制度文件库</span>
      </template>

      <!-- 顶部分类标签 -->
      <el-tabs v-model="activeCategory" class="m-b-16px" @tab-change="handleCategoryChange">
        <el-tab-pane v-for="c in categories" :key="c.value" :label="c.label" :name="c.value" />
      </el-tabs>

      <!-- 搜索框 -->
      <div class="flex gap-12px m-b-16px flex-wrap-wrap">
        <el-input
          v-model="keyword"
          placeholder="请输入关键词搜索制度文件"
          :prefix-icon="Search"
          clearable
          class="w-320px"
          @keyup.enter="handleSearch"
          @clear="handleSearch"
        />
        <el-button type="primary" :icon="Search" @click="handleSearch">搜索</el-button>
        <el-button :icon="RefreshLeft" @click="handleReset">重置</el-button>
      </div>

      <!-- 文档列表 -->
      <el-table v-loading="loading" :data="list" stripe border>
        <el-table-column label="标题" min-width="280" show-overflow-tooltip>
          <template #default="{ row }">
            <el-icon class="m-r-4px" color="var(--el-color-primary)"><Document /></el-icon>
            {{ row.title }}
          </template>
        </el-table-column>
        <el-table-column label="发布单位" prop="publisher" width="160" />
        <el-table-column label="版本" prop="version" width="100" align="center" />
        <el-table-column label="生效日期" prop="effective_date" width="140">
          <template #default="{ row }">{{ formatDate(row.effective_date) }}</template>
        </el-table-column>
        <el-table-column label="状态" width="100" align="center">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)" size="small" effect="light">{{ statusText(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="120" align="center" fixed="right">
          <template #default="{ row }">
            <el-button text type="primary" size="small" :icon="View" @click="handleView(row)">查看原文</el-button>
          </template>
        </el-table-column>
        <template #empty>
          <el-empty description="暂无制度文件" />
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

    <!-- 文档详情抽屉 -->
    <el-drawer v-model="drawerVisible" title="制度文件详情" size="50%" direction="rtl">
      <div v-if="current" class="reg-detail">
        <!-- 基本信息 -->
        <el-descriptions :column="2" border title="基本信息" class="m-b-16px">
          <el-descriptions-item label="标题" :span="2">{{ current.title }}</el-descriptions-item>
          <el-descriptions-item label="发布单位">{{ current.publisher }}</el-descriptions-item>
          <el-descriptions-item label="文号">{{ current.doc_no }}</el-descriptions-item>
          <el-descriptions-item label="版本">{{ current.version }}</el-descriptions-item>
          <el-descriptions-item label="生效日期">{{ formatDate(current.effective_date) }}</el-descriptions-item>
        </el-descriptions>

        <!-- 内容预览 -->
        <div class="reg-section-title">文档内容预览</div>
        <div class="reg-content">{{ current.content }}</div>

        <!-- 相关条款 -->
        <div v-if="current.clauses && current.clauses.length" class="reg-section-title m-t-16px">相关条款</div>
        <div v-for="c in current.clauses" :key="c.id" class="reg-clause">
          <div class="reg-clause-head">
            <el-tag size="small" type="info">{{ c.clause_no }}</el-tag>
            <span class="reg-clause-title">{{ c.title }}</span>
          </div>
          <div class="reg-clause-content">{{ c.content }}</div>
        </div>

        <!-- 向 AI 提问 -->
        <div class="reg-ask-ai">
          <el-button type="primary" :icon="ChatDotRound" @click="handleAskAi">向 AI 提问</el-button>
        </div>
      </div>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useRouter } from "vue-router";
import { ElMessage } from "element-plus";
import { Search, RefreshLeft, Document, View, ChatDotRound } from "@element-plus/icons-vue";
import { getRegulationListApi, getRegulationDetailApi, type RegulationDoc } from "@/api/regulation.ts";

const router = useRouter();
const loading = ref<boolean>(false);
const list = ref<RegulationDoc[]>([]);
const keyword = ref<string>("");
const activeCategory = ref<string>("all");

const categories = [
  { value: "all", label: "全部" },
  { value: "student_status", label: "学籍管理" },
  { value: "exam", label: "考试管理" },
  { value: "scholarship", label: "奖助学金" },
  { value: "dorm", label: "宿舍管理" },
  { value: "leave", label: "请假制度" },
  { value: "graduation", label: "毕业相关" }
];

const pagination = reactive<{ page: number; pageSize: number; total: number }>({
  page: 1, pageSize: 10, total: 0
});

const drawerVisible = ref<boolean>(false);
const current = ref<RegulationDoc | null>(null);

/** 状态文本 */
const statusText = (s: string): string => {
  const map: Record<string, string> = { effective: "有效", repealed: "已废止", draft: "草稿" };
  return map[s] || s;
};

/** 状态类型 */
const statusType = (s: string): "success" | "info" | "warning" => {
  const map: Record<string, "success" | "info" | "warning"> = { effective: "success", repealed: "info", draft: "warning" };
  return map[s] || "info";
};

/** 格式化日期 */
const formatDate = (t: string): string => {
  if (!t) return "";
  return new Date(t).toLocaleDateString("zh-CN");
};

/** 加载列表 */
const loadList = async () => {
  loading.value = true;
  try {

    const res = await getRegulationListApi({
      keyword: keyword.value,
      category: activeCategory.value
    });
    list.value = res.list;
    pagination.total = res.total;
  } catch (e) {
    ElMessage.error("加载制度文件失败");
  } finally {
    loading.value = false;
  }
};

/** 分类切换 */
const handleCategoryChange = () => {
  pagination.page = 1;
  loadList();
};

/** 搜索 */
const handleSearch = () => {
  pagination.page = 1;
  loadList();
};

/** 重置 */
const handleReset = () => {
  keyword.value = "";
  activeCategory.value = "all";
  pagination.page = 1;
  loadList();
};

/** 查看详情 */
const handleView = async (row: RegulationDoc) => {
  try {

    current.value = { ...row };
    drawerVisible.value = true;
  } catch (e) {
    ElMessage.error("加载详情失败");
  }
};

/** 向 AI 提问 */
const handleAskAi = () => {
  if (!current.value) return;
  const question = `关于《${current.value.title}》的疑问：`;
  router.push({ path: "/ai", query: { q: question } });
};

onMounted(() => {
  loadList();
});
</script>

<style lang="scss" scoped>
.reg-detail {
  padding: 0 4px;
}

.reg-section-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--el-text-color-primary);
  margin-bottom: 8px;
  padding-left: 8px;
  border-left: 3px solid var(--el-color-primary);
}

.reg-content {
  font-size: 14px;
  line-height: 1.8;
  color: var(--el-text-color-regular);
  background: var(--el-fill-color-light);
  padding: 12px;
  border-radius: 6px;
}

.reg-clause {
  margin-bottom: 12px;
  padding: 10px 12px;
  background: var(--el-fill-color-light);
  border-radius: 6px;
}

.reg-clause-head {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 6px;
}

.reg-clause-title {
  font-size: 14px;
  font-weight: 500;
  color: var(--el-text-color-primary);
}

.reg-clause-content {
  font-size: 13px;
  color: var(--el-text-color-regular);
  line-height: 1.6;
}

.reg-ask-ai {
  margin-top: 20px;
  text-align: center;
}
</style>