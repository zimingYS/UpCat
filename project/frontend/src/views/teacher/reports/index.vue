<template>
  <div class="admin-shell is-flow">
    <AdminHero title="AI 分析报告" subtitle="查看学生的 AI 求职方向分析报告">
      <template #actions>
        <el-button type="primary" :loading="generating" @click="generate">生成新报告</el-button>
      </template>

      <template #stats>
        <AdminStat :value="reports.length" label="总报告数" />
        <AdminStat :value="reports.filter(r => r.status === 'done').length" label="已完成" tone="ok" />
        <AdminStat :value="reports.filter(r => r.match >= 75).length" label="高匹配" tone="primary" />
        <AdminStat :value="reports.filter(r => r.status === 'running').length" label="分析中" tone="warn" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <span class="hero-count">共 {{ filteredReports.length }} 份报告</span>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-input v-model="keyword" placeholder="搜索学生 / 方向" :prefix-icon="Search" clearable class="admin-field" style="width: 260px" />
        </div>
      </template>
    </AdminHero>

    <div class="report-grid">
      <article
        v-for="r in filteredReports"
        :key="r.id"
        class="report-card"
        @click="r.status === 'done' && viewReport(r)"
      >
        <div class="rc-head">
          <strong>{{ r.student }}</strong>
          <el-tag :type="statusType(r.status)" size="small">{{ statusText(r.status) }}</el-tag>
        </div>
        <p class="rc-type">{{ r.type }}</p>
        <p class="rc-direction">推荐方向：<span class="rc-dir-val">{{ r.direction }}</span></p>
        <div v-if="r.status === 'done'" class="rc-match">
          <span class="match-label">匹配度</span>
          <el-progress :percentage="r.match" :color="matchColor(r.match)" :show-text="false" :stroke-width="6" />
          <span class="match-num" :style="{ color: matchColor(r.match) }">{{ r.match }}%</span>
        </div>
        <p class="rc-time">{{ r.createdAt }}</p>
      </article>
    </div>

    <el-dialog v-model="detailVisible" title="AI 分析报告详情" width="560px">
      <template v-if="current">
        <el-descriptions :column="2" border>
          <el-descriptions-item label="学生">{{ current.student }}</el-descriptions-item>
          <el-descriptions-item label="报告类型">{{ current.type }}</el-descriptions-item>
          <el-descriptions-item label="推荐方向">{{ current.direction }}</el-descriptions-item>
          <el-descriptions-item label="匹配度">{{ current.match }}%</el-descriptions-item>
        </el-descriptions>
        <h3 class="detail-section">能力评估</h3>
        <p class="detail-text">{{ current.ability }}</p>
        <h3 class="detail-section">发展建议</h3>
        <p class="detail-text">{{ current.suggestion }}</p>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { Search } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";

interface Report {
  id: string;
  student: string;
  type: string;
  direction: string;
  match: number;
  status: "done" | "running" | "failed";
  createdAt: string;
  ability: string;
  suggestion: string;
}

const reports = ref<Report[]>([
  { id: "rp1", student: "张三", type: "求职方向分析", direction: "后端开发", match: 87, status: "done", createdAt: "2024-10-20", ability: "Java/Go 后端能力突出，系统设计基础扎实，数据库能力良好。", suggestion: "建议加强分布式系统与微服务架构学习，补充消息队列实战经验。" },
  { id: "rp2", student: "李四", type: "求职方向分析", direction: "前端开发", match: 72, status: "done", createdAt: "2024-10-21", ability: "React/Vue 前端框架熟练，CSS 基础扎实，工程化能力中等。", suggestion: "建议深入学习 TypeScript 类型系统与前端性能优化，补充 SSR 经验。" },
  { id: "rp3", student: "王五", type: "升学方向分析", direction: "数据科学硕士", match: 91, status: "done", createdAt: "2024-10-18", ability: "数学基础优秀，Python/SQL 精通，有实际数据分析项目经验。", suggestion: "建议补充机器学习理论深度，参与 Kaggle 竞赛提升实战能力。" },
  { id: "rp4", student: "赵六", type: "求职方向分析", direction: "算法工程师", match: 65, status: "done", createdAt: "2024-10-19", ability: "NLP/LLM 方向有基础，熟悉 PyTorch，有 RAG 项目经验。", suggestion: "建议加强算法基础与论文阅读，补充大模型训练实战经验。" },
  { id: "rp5", student: "吴十", type: "求职方向分析", direction: "前端开发", match: 78, status: "running", createdAt: "2024-10-22", ability: "", suggestion: "" }
]);

const keyword = ref("");
const generating = ref(false);
const detailVisible = ref(false);
const current = ref<Report | null>(null);

const statusText = (s: Report["status"]) => ({ done: "已完成", running: "分析中", failed: "失败" })[s];
const statusType = (s: Report["status"]) => ({ done: "success", running: "warning", failed: "danger" })[s] as "success" | "warning" | "danger";
const matchColor = (m: number) => m >= 75 ? "#67c23a" : m >= 50 ? "#e6a23c" : "#909399";

const filteredReports = computed(() =>
  reports.value.filter(r => {
    const kw = keyword.value.trim();
    return !kw || r.student.includes(kw) || r.direction.includes(kw);
  })
);

const viewReport = (row: Report) => {
  current.value = row;
  detailVisible.value = true;
};

const generate = () => {
  generating.value = true;
  setTimeout(() => {
    generating.value = false;
    ElMessage.success("已提交分析任务，请稍后查看结果");
  }, 1500);
};
</script>

<style lang="scss" scoped>
.hero-count { font-size: 12px; color: var(--el-text-color-secondary); }

.report-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 12px; flex: 1; min-height: 0; align-content: stretch; }
.report-card {
  padding: 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px);
  cursor: pointer; transition: box-shadow 0.25s ease, transform 0.25s ease; .rc-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; } .rc-type { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } .rc-direction { margin: 4px 0 0; font-size: 14px; color: var(--el-text-color-regular); .rc-dir-val { font-weight: 600; color: var(--el-color-primary); } } .rc-match { display: flex; align-items: center; gap: 8px; margin-top: 10px; .match-label { font-size: 12px; color: var(--el-text-color-secondary); flex-shrink: 0; } .match-num { font-size: 13px; font-weight: 700; flex-shrink: 0; } } .rc-time { margin: 8px 0 0; font-size: 12px; color: var(--el-text-color-placeholder); } &:hover { box-shadow: 0 1px 2px rgba(16, 24, 40, 0.05), 0 22px 48px -26px rgba(16, 24, 40, 0.35); transform: translateY(-2px); } }

.detail-section { margin: 16px 0 8px; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
.detail-text { margin: 0; font-size: 14px; line-height: 1.7; color: var(--el-text-color-regular); }
</style>