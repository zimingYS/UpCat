<template>
  <div class="p-16px">
    <el-card shadow="never">
      <el-tabs v-model="activeTab">
        <!-- 入库任务 -->
        <el-tab-pane :label="$t('views.admin.knowledge.tab.tasks')" name="task">
          <el-table :data="taskList" stripe border>
            <el-table-column prop="docName" :label="$t('views.admin.knowledge.table.docName')" min-width="200" show-overflow-tooltip />
            <el-table-column prop="status" :label="$t('views.admin.knowledge.table.status')" width="100">
              <template #default="{ row }">
                <el-tag :type="taskStatusType(row.status)">{{ row.status }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column :label="$t('views.admin.knowledge.table.progress')" width="180">
              <template #default="{ row }">
                <el-progress :percentage="row.progress" :status="row.status === '失败' ? 'exception' : row.status === '已完成' ? 'success' : ''" />
              </template>
            </el-table-column>
            <el-table-column prop="error" :label="$t('views.admin.knowledge.table.error')" min-width="200" show-overflow-tooltip />
            <el-table-column :label="$t('views.admin.knowledge.table.operation')" width="100" fixed="right">
              <template #default="{ row }">
                <el-button v-if="row.status === '失败'" link type="primary" @click="handleRetry(row)">{{ $t('views.admin.knowledge.btn.retry') }}</el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- 检索测试 -->
        <el-tab-pane :label="$t('views.admin.knowledge.tab.search')" name="search">
          <div class="flex gap-12px m-b-16px">
            <el-input
              v-model="searchQuery"
              :placeholder="$t('views.admin.knowledge.placeholder.searchQuestion')"
              :prefix-icon="Search"
              clearable
              class="w-400px"
              @keyup.enter="handleSearch"
            />
            <el-button type="primary" @click="handleSearch">{{ $t('views.admin.knowledge.btn.search') }}</el-button>
          </div>
          <el-empty v-if="searchResults.length === 0" :description="$t('views.admin.knowledge.label.noResult')" />
          <el-table v-else :data="searchResults" stripe border>
            <el-table-column prop="content" :label="$t('views.admin.knowledge.table.content')" min-width="320" show-overflow-tooltip />
            <el-table-column prop="source" :label="$t('views.admin.knowledge.table.source')" width="180" show-overflow-tooltip />
            <el-table-column prop="score" :label="$t('views.admin.knowledge.table.score')" width="120">
              <template #default="{ row }">
                <span class="font-600 text-[--el-color-primary]">{{ row.score.toFixed(3) }}</span>
              </template>
            </el-table-column>
            <el-table-column prop="page" :label="$t('views.admin.knowledge.table.page')" width="80" />
          </el-table>
        </el-tab-pane>

        <!-- 知识片段 -->
        <el-tab-pane :label="$t('views.admin.knowledge.tab.chunks')" name="chunk">
          <div class="flex flex-justify-end m-b-16px">
            <el-input v-model="chunkKey" :placeholder="$t('views.admin.knowledge.placeholder.searchChunk')" :prefix-icon="Search" clearable class="w-240px" @keyup.enter="loadChunks" />
          </div>
          <el-table :data="chunkList" stripe border>
            <el-table-column prop="docName" :label="$t('views.admin.knowledge.table.docName')" width="180" show-overflow-tooltip />
            <el-table-column prop="titlePath" :label="$t('views.admin.knowledge.table.titlePath')" min-width="180" show-overflow-tooltip />
            <el-table-column prop="clauseNo" :label="$t('views.admin.knowledge.table.clauseNo')" width="100" />
            <el-table-column prop="page" :label="$t('views.admin.knowledge.table.page')" width="80" />
            <el-table-column prop="summary" :label="$t('views.admin.knowledge.table.summary')" min-width="280" show-overflow-tooltip />
          </el-table>
          <div class="flex flex-justify-end m-t-16px">
            <el-pagination
              v-model:current-page="chunkPage.current"
              v-model:page-size="chunkPage.size"
              :total="chunkPage.total"
              :page-sizes="[10, 20, 50]"
              layout="total, sizes, prev, pager, next, jumper"
            />
          </div>
        </el-tab-pane>
      </el-tabs>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import { Search } from "@element-plus/icons-vue";

const { t } = useI18n();

interface KnowledgeRow {
  id: number | string;
  docName: string;
  status: string;
  progress: number;
  error: string;
  [key: string]: unknown;
}

const activeTab = ref("task");

// 入库任务
const taskList = ref([
  { id: 1, docName: "2024年秋季学期校历.pdf", status: "已完成", progress: 100, error: "" },
  { id: 2, docName: "学生手册（修订版）.docx", status: "处理中", progress: 60, error: "" },
  { id: 3, docName: "实验室安全管理办法.pdf", status: "已完成", progress: 100, error: "" },
  { id: 4, docName: "奖学金评定通知.docx", status: "失败", progress: 30, error: "PDF解析失败：文件加密无法读取" },
  { id: 5, docName: "宿舍管理规程.pdf", status: "已完成", progress: 100, error: "" }
]);

const taskStatusType = (s: string) => {
  const map: Record<string, string> = { 已完成: "success", 处理中: "warning", 失败: "danger", 待处理: "info" };
  return map[s] || "info";
};

const handleRetry = async (row: KnowledgeRow) => {
  await ElMessageBox.confirm(t('views.admin.knowledge.msg.confirmRetry', { name: row.docName }), t('common.msg.confirmTitle'), { type: "warning" });
  // TODO: api.knowledge.retryTask(row.id)
  row.status = "处理中";
  row.progress = 0;
  row.error = "";
  ElMessage.success(t('views.admin.knowledge.msg.retrySuccess'));
};

// 检索测试
const searchQuery = ref("");
const searchResults = ref<Record<string, unknown>[]>([]);

const handleSearch = () => {
  if (!searchQuery.value) {
    ElMessage.warning(t('views.admin.knowledge.msg.reqQuestion'));
    return;
  }
  // TODO: api.knowledge.search({ query: searchQuery.value, topK: 5 })
  searchResults.value = [
    { content: "本学期自2024年9月2日开始，至2025年1月17日结束，共20周。", source: "2024年秋季学期校历.pdf", score: 0.923, page: 1 },
    { content: "国庆节放假安排：10月1日至10月7日放假调休，共7天。", source: "2024年秋季学期校历.pdf", score: 0.871, page: 2 },
    { content: "期中考试安排在第11周进行，具体时间由各学院通知。", source: "2024年秋季学期校历.pdf", score: 0.812, page: 3 }
  ];
};

// 知识片段
const chunkKey = ref("");
const chunkPage = reactive({ current: 1, size: 10, total: 0 });
const chunkList = ref([
  { id: 1, docName: "学生手册（修订版）.docx", titlePath: "第一章 学籍管理 / 第一节 入学与注册", clauseNo: "第3条", page: 5, summary: "新生凭录取通知书按规定日期到校报到，因故不能如期报到者..." },
  { id: 2, docName: "学生手册（修订版）.docx", titlePath: "第二章 奖惩办法 / 第一节 奖学金", clauseNo: "第12条", page: 18, summary: "奖学金分为国家奖学金、校级奖学金和专项奖学金三类..." },
  { id: 3, docName: "实验室安全管理办法.pdf", titlePath: "第三章 实验操作规范", clauseNo: "第7条", page: 9, summary: "进入实验室前必须接受安全教育培训，考核合格后方可进行实验..." },
  { id: 4, docName: "宿舍管理规程.pdf", titlePath: "第二章 日常管理", clauseNo: "第5条", page: 4, summary: "宿舍熄灯时间为23:00，熄灯后不得大声喧哗影响他人休息..." }
]);

const loadChunks = () => {
  // TODO: api.knowledge.listChunks({ keyword: chunkKey.value, page: chunkPage.current, size: chunkPage.size })
  chunkPage.total = chunkList.value.length;
};

onMounted(() => {
  loadChunks();
});
</script>