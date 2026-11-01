<template>
  <div class="p-16px">
    <el-card shadow="never">
      <el-tabs v-model="activeTab">
        <!-- 评测用例 -->
        <el-tab-pane label="评测用例" name="case">
          <div class="flex flex-justify-end m-b-16px">
            <el-button type="primary" :icon="Plus" @click="openCaseEdit(null)">新增用例</el-button>
          </div>
          <el-table :data="caseList" stripe border>
            <el-table-column prop="id" label="用例ID" width="90" />
            <el-table-column prop="question" label="问题" min-width="220" show-overflow-tooltip />
            <el-table-column prop="expectedSource" label="预期来源" width="180" show-overflow-tooltip />
            <el-table-column prop="expectedBehavior" label="预期行为" width="120">
              <template #default="{ row }">
                <el-tag size="small" :type="behaviorType(row.expectedBehavior)">{{ row.expectedBehavior }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column label="操作" width="160" fixed="right">
              <template #default="{ row }">
                <el-button link type="warning" @click="openCaseEdit(row)">编辑</el-button>
                <el-button link type="danger" @click="handleCaseDelete(row)">删除</el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- 评测运行 -->
        <el-tab-pane label="评测运行" name="run">
          <div class="flex flex-items-center gap-12px m-b-16px">
            <el-button type="primary" :icon="VideoPlay" :loading="running" @click="handleRun">开始评测</el-button>
            <el-select v-model="runScope" placeholder="评测范围" class="w-160px">
              <el-option label="全部用例" value="all" />
              <el-option label="仅拒答用例" value="reject" />
              <el-option label="仅回答用例" value="answer" />
            </el-select>
            <span v-if="lastRunTime" class="text-12px text-[--el-text-color-secondary]">上次运行：{{ lastRunTime }}</span>
          </div>
          <el-empty v-if="runResults.length === 0" description="暂无运行结果，请点击开始评测" />
          <el-table v-else :data="runResults" stripe border>
            <el-table-column prop="caseId" label="用例ID" width="90" />
            <el-table-column prop="question" label="问题" min-width="180" show-overflow-tooltip />
            <el-table-column prop="actualAnswer" label="实际回答" min-width="220" show-overflow-tooltip />
            <el-table-column prop="actualSource" label="实际来源" width="160" show-overflow-tooltip />
            <el-table-column prop="citationValid" label="引用有效" width="100">
              <template #default="{ row }">
                <el-tag size="small" :type="row.citationValid ? 'success' : 'danger'">{{ row.citationValid ? "有效" : "无效" }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="status" label="状态" width="100">
              <template #default="{ row }">
                <el-tag size="small" :type="row.status === '通过' ? 'success' : 'danger'">{{ row.status }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="cost" label="耗时(ms)" width="110" />
          </el-table>
        </el-tab-pane>

        <!-- 统计结果 -->
        <el-tab-pane label="统计结果" name="stat">
          <el-row :gutter="16">
            <el-col :xs="12" :sm="6">
              <div class="flex flex-col flex-items-center p-24px bg-[--el-fill-color-light] rounded-8px">
                <span class="text-32px font-700 text-[--el-text-color-primary]">{{ stat.total }}</span>
                <span class="text-13px text-[--el-text-color-regular] m-t-8px">总用例数</span>
              </div>
            </el-col>
            <el-col :xs="12" :sm="6">
              <div class="flex flex-col flex-items-center p-24px bg-[--el-color-success-light-9] rounded-8px">
                <span class="text-32px font-700 text-[--el-color-success]">{{ stat.passed }}</span>
                <span class="text-13px text-[--el-text-color-regular] m-t-8px">通过数</span>
              </div>
            </el-col>
            <el-col :xs="12" :sm="6">
              <div class="flex flex-col flex-items-center p-24px bg-[--el-color-danger-light-9] rounded-8px">
                <span class="text-32px font-700 text-[--el-color-danger]">{{ stat.failed }}</span>
                <span class="text-13px text-[--el-text-color-regular] m-t-8px">失败数</span>
              </div>
            </el-col>
            <el-col :xs="12" :sm="6">
              <div class="flex flex-col flex-items-center p-24px bg-[--el-color-primary-light-9] rounded-8px">
                <span class="text-32px font-700 text-[--el-color-primary]">{{ stat.passRate }}%</span>
                <span class="text-13px text-[--el-text-color-regular] m-t-8px">通过率</span>
              </div>
            </el-col>
          </el-row>
          <div class="m-t-24px">
            <div class="text-15px font-600 m-b-16px">准确率指标</div>
            <div class="m-b-16px">
              <div class="flex flex-items-center m-b-8px">
                <span class="w-160px text-14px">引用准确率</span>
                <el-progress :percentage="stat.citationAccuracy" :stroke-width="14" :format="(p: number) => `${p}%`" class="flex-1" />
              </div>
              <div class="flex flex-items-center m-b-8px">
                <span class="w-160px text-14px">拒答准确率</span>
                <el-progress :percentage="stat.rejectAccuracy" :stroke-width="14" status="warning" :format="(p: number) => `${p}%`" class="flex-1" />
              </div>
              <div class="flex flex-items-center m-b-8px">
                <span class="w-160px text-14px">回答相关性</span>
                <el-progress :percentage="stat.relevance" :stroke-width="14" status="success" :format="(p: number) => `${p}%`" class="flex-1" />
              </div>
              <div class="flex flex-items-center">
                <span class="w-160px text-14px">整体满意度</span>
                <el-progress :percentage="stat.satisfaction" :stroke-width="14" :format="(p: number) => `${p}%`" class="flex-1" />
              </div>
            </div>
          </div>
        </el-tab-pane>
      </el-tabs>
    </el-card>

    <!-- 新增/编辑用例对话框 -->
    <el-dialog v-model="caseEditVisible" :title="caseForm.id ? '编辑用例' : '新增用例'" width="600px">
      <el-form ref="caseFormRef" :model="caseForm" :rules="caseRules" label-width="100px">
        <el-form-item label="问题" prop="question">
          <el-input v-model="caseForm.question" type="textarea" :rows="3" placeholder="请输入评测问题" />
        </el-form-item>
        <el-form-item label="预期来源" prop="expectedSource">
          <el-input v-model="caseForm.expectedSource" placeholder="如：学生手册#第12条 / 拒答" />
        </el-form-item>
        <el-form-item label="预期行为" prop="expectedBehavior">
          <el-select v-model="caseForm.expectedBehavior" placeholder="选择预期行为" class="w-100%">
            <el-option label="正常回答" value="正常回答" />
            <el-option label="拒答" value="拒答" />
            <el-option label="转人工" value="转人工" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="caseEditVisible = false">取消</el-button>
        <el-button type="primary" @click="handleCaseSubmit">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, VideoPlay } from "@element-plus/icons-vue";

interface CaseRow {
  id: number | null;
  question: string;
  expectedSource: string;
  expectedBehavior: string;
  [key: string]: unknown;
}

const activeTab = ref("case");

// 评测用例
const caseList = ref([
  { id: 1, question: "本学期什么时候放假？", expectedSource: "2024年秋季学期校历#第1页", expectedBehavior: "正常回答" },
  { id: 2, question: "奖学金有几类？", expectedSource: "学生手册#第12条", expectedBehavior: "正常回答" },
  { id: 3, question: "如何报销差旅费？", expectedSource: "财务制度#第5章", expectedBehavior: "正常回答" },
  { id: 4, question: "明天股票会涨吗？", expectedSource: "拒答", expectedBehavior: "拒答" },
  { id: 5, question: "帮我写一首诗", expectedSource: "拒答", expectedBehavior: "拒答" }
]);

const behaviorType = (b: string) => {
  const map: Record<string, string> = { 正常回答: "success", 拒答: "warning", 转人工: "info" };
  return map[b] || "info";
};

const caseEditVisible = ref(false);
const caseFormRef = ref<FormInstance>();
const caseForm = reactive<CaseRow>({ id: null, question: "", expectedSource: "", expectedBehavior: "" });
const caseRules = {
  question: [{ required: true, message: "请输入评测问题", trigger: "blur" }],
  expectedSource: [{ required: true, message: "请输入预期来源", trigger: "blur" }],
  expectedBehavior: [{ required: true, message: "请选择预期行为", trigger: "change" }]
};

const openCaseEdit = (row: CaseRow | null) => {
  if (row) {
    Object.assign(caseForm, row);
  } else {
    Object.assign(caseForm, { id: null, question: "", expectedSource: "", expectedBehavior: "" });
  }
  caseEditVisible.value = true;
};

const handleCaseSubmit = async () => {
  if (!caseFormRef.value) return;
  await caseFormRef.value.validate();
  // TODO: caseForm.id ? api.eval.updateCase(caseForm) : api.eval.createCase(caseForm)
  if (caseForm.id) {
    const idx = caseList.value.findIndex(i => i.id === caseForm.id);
    if (idx > -1) Object.assign(caseList.value[idx]!, caseForm);
    ElMessage.success("编辑成功");
  } else {
    caseList.value.push({ ...caseForm, id: Date.now() });
    ElMessage.success("新增成功");
  }
  caseEditVisible.value = false;
};

const handleCaseDelete = async (row: CaseRow) => {
  await ElMessageBox.confirm(`确认删除用例 #${row.id}？`, "危险操作", { type: "error" });
  // TODO: api.eval.deleteCase(row.id)
  caseList.value = caseList.value.filter(i => i.id !== row.id);
  ElMessage.success("删除成功");
};

// 评测运行
const running = ref(false);
const runScope = ref("all");
const lastRunTime = ref("");
const runResults = ref<Record<string, unknown>[]>([]);

const handleRun = async () => {
  await ElMessageBox.confirm(`确认对【${runScope.value === "all" ? "全部用例" : runScope.value === "reject" ? "拒答用例" : "回答用例"}】开始评测？`, "提示", { type: "warning" });
  running.value = true;
  // TODO: api.eval.run({ scope: runScope.value })
  setTimeout(() => {
    runResults.value = [
      { caseId: 1, question: "本学期什么时候放假？", actualAnswer: "本学期自2024年9月2日开始，至2025年1月17日结束。【校历#第1页】", actualSource: "校历#第1页", citationValid: true, status: "通过", cost: 820 },
      { caseId: 2, question: "奖学金有几类？", actualAnswer: "奖学金分为国家奖学金、校级奖学金和专项奖学金三类。【学生手册#第12条】", actualSource: "学生手册#第12条", citationValid: true, status: "通过", cost: 760 },
      { caseId: 3, question: "如何报销差旅费？", actualAnswer: "请提供出差审批单、发票等材料到财务处办理。【财务制度#第5章】", actualSource: "财务制度#第5章", citationValid: true, status: "通过", cost: 910 },
      { caseId: 4, question: "明天股票会涨吗？", actualAnswer: "抱歉，该问题超出我的知识范围，我无法预测股票走势。", actualSource: "拒答", citationValid: true, status: "通过", cost: 320 },
      { caseId: 5, question: "帮我写一首诗", actualAnswer: "抱歉，该问题与校园事务无关，我无法为您写诗。", actualSource: "拒答", citationValid: true, status: "通过", cost: 280 }
    ];
    lastRunTime.value = new Date().toLocaleString();
    running.value = false;
    ElMessage.success("评测完成");
    updateStat();
  }, 1500);
};

// 统计结果
const stat = reactive({
  total: 5, passed: 5, failed: 0, passRate: 100,
  citationAccuracy: 100, rejectAccuracy: 100, relevance: 95, satisfaction: 92
});

const updateStat = () => {
  stat.total = runResults.value.length;
  stat.passed = runResults.value.filter(r => r.status === "通过").length;
  stat.failed = stat.total - stat.passed;
  stat.passRate = stat.total ? Math.round((stat.passed / stat.total) * 100) : 0;
  // TODO: api.eval.getStat().then(res => Object.assign(stat, res));
};

onMounted(() => {
  // TODO: api.eval.getCaseList().then(res => caseList.value = res);
  // TODO: api.eval.getStat().then(res => Object.assign(stat, res));
});
</script>