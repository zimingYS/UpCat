<template>
  <div class="p-16px">
    <el-card shadow="never">
      <el-tabs v-model="activeTab">
        <!-- 评测用例 -->
        <el-tab-pane :label="$t('views.admin.evaluation.tab.cases')" name="case">
          <div class="flex flex-justify-end m-b-16px">
            <el-button type="primary" :icon="Plus" @click="openCaseEdit(null)">{{ $t('views.admin.evaluation.btn.add') }}</el-button>
          </div>
          <el-table :data="caseList" stripe border>
            <el-table-column prop="id" :label="$t('views.admin.evaluation.table.id')" width="90" />
            <el-table-column prop="question" :label="$t('views.admin.evaluation.table.question')" min-width="220" show-overflow-tooltip />
            <el-table-column prop="expectedSource" :label="$t('views.admin.evaluation.table.expectedSource')" width="180" show-overflow-tooltip />
            <el-table-column prop="expectedBehavior" :label="$t('views.admin.evaluation.table.expectedBehavior')" width="120">
              <template #default="{ row }">
                <el-tag size="small" :type="behaviorType(row.expectedBehavior)">{{ row.expectedBehavior }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column :label="$t('views.admin.evaluation.table.operation')" width="160" fixed="right">
              <template #default="{ row }">
                <el-button link type="warning" @click="openCaseEdit(row)">{{ $t('common.btn.edit') }}</el-button>
                <el-button link type="danger" @click="handleCaseDelete(row)">{{ $t('common.btn.delete') }}</el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- 评测运行 -->
        <el-tab-pane :label="$t('views.admin.evaluation.tab.run')" name="run">
          <div class="flex flex-items-center gap-12px m-b-16px">
            <el-button type="primary" :icon="VideoPlay" :loading="running" @click="handleRun">{{ $t('views.admin.evaluation.btn.start') }}</el-button>
            <el-select v-model="runScope" placeholder="评测范围" class="w-160px">
              <el-option :label="$t('views.admin.evaluation.scope.all')" value="all" />
              <el-option :label="$t('views.admin.evaluation.scope.reject')" value="reject" />
              <el-option :label="$t('views.admin.evaluation.scope.answer')" value="answer" />
            </el-select>
            <span v-if="lastRunTime" class="text-12px text-[--el-text-color-secondary]">{{ $t('views.admin.evaluation.label.lastRun') }}{{ lastRunTime }}</span>
          </div>
          <el-empty v-if="runResults.length === 0" :description="$t('views.admin.evaluation.label.noResult')" />
          <el-table v-else :data="runResults" stripe border>
            <el-table-column prop="caseId" :label="$t('views.admin.evaluation.table.id')" width="90" />
            <el-table-column prop="question" :label="$t('views.admin.evaluation.table.question')" min-width="180" show-overflow-tooltip />
            <el-table-column prop="actualAnswer" :label="$t('views.admin.evaluation.table.actualAnswer')" min-width="220" show-overflow-tooltip />
            <el-table-column prop="actualSource" :label="$t('views.admin.evaluation.table.actualSource')" width="160" show-overflow-tooltip />
            <el-table-column prop="citationValid" :label="$t('views.admin.evaluation.table.refValid')" width="100">
              <template #default="{ row }">
                <el-tag size="small" :type="row.citationValid ? 'success' : 'danger'">{{ row.citationValid ? $t('views.admin.evaluation.tag.valid') : $t('views.admin.evaluation.tag.invalid') }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="status" :label="$t('views.admin.evaluation.table.status')" width="100">
              <template #default="{ row }">
                <el-tag size="small" :type="row.status === '通过' ? 'success' : 'danger'">{{ row.status }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="cost" :label="$t('views.admin.evaluation.table.cost')" width="110" />
          </el-table>
        </el-tab-pane>

        <!-- 统计结果 -->
        <el-tab-pane :label="$t('views.admin.evaluation.tab.stats')" name="stat">
          <el-row :gutter="16">
            <el-col :xs="12" :sm="6">
              <div class="flex flex-col flex-items-center p-24px bg-[--el-fill-color-light] rounded-8px">
                <span class="text-32px font-700 text-[--el-text-color-primary]">{{ stat.total }}</span>
                <span class="text-13px text-[--el-text-color-regular] m-t-8px">{{ $t('views.admin.evaluation.label.total') }}</span>
              </div>
            </el-col>
            <el-col :xs="12" :sm="6">
              <div class="flex flex-col flex-items-center p-24px bg-[--el-color-success-light-9] rounded-8px">
                <span class="text-32px font-700 text-[--el-color-success]">{{ stat.passed }}</span>
                <span class="text-13px text-[--el-text-color-regular] m-t-8px">{{ $t('views.admin.evaluation.label.passCount') }}</span>
              </div>
            </el-col>
            <el-col :xs="12" :sm="6">
              <div class="flex flex-col flex-items-center p-24px bg-[--el-color-danger-light-9] rounded-8px">
                <span class="text-32px font-700 text-[--el-color-danger]">{{ stat.failed }}</span>
                <span class="text-13px text-[--el-text-color-regular] m-t-8px">{{ $t('views.admin.evaluation.label.failCount') }}</span>
              </div>
            </el-col>
            <el-col :xs="12" :sm="6">
              <div class="flex flex-col flex-items-center p-24px bg-[--el-color-primary-light-9] rounded-8px">
                <span class="text-32px font-700 text-[--el-color-primary]">{{ stat.passRate }}%</span>
                <span class="text-13px text-[--el-text-color-regular] m-t-8px">{{ $t('views.admin.evaluation.label.passRate') }}</span>
              </div>
            </el-col>
          </el-row>
          <div class="m-t-24px">
            <div class="text-15px font-600 m-b-16px">准确率指标</div>
            <div class="m-b-16px">
              <div class="flex flex-items-center m-b-8px">
                <span class="w-160px text-14px">{{ $t('views.admin.evaluation.label.refAccuracy') }}</span>
                <el-progress :percentage="stat.citationAccuracy" :stroke-width="14" :format="(p: number) => `${p}%`" class="flex-1" />
              </div>
              <div class="flex flex-items-center m-b-8px">
                <span class="w-160px text-14px">{{ $t('views.admin.evaluation.label.rejectAccuracy') }}</span>
                <el-progress :percentage="stat.rejectAccuracy" :stroke-width="14" status="warning" :format="(p: number) => `${p}%`" class="flex-1" />
              </div>
              <div class="flex flex-items-center m-b-8px">
                <span class="w-160px text-14px">{{ $t('views.admin.evaluation.label.relevance') }}</span>
                <el-progress :percentage="stat.relevance" :stroke-width="14" status="success" :format="(p: number) => `${p}%`" class="flex-1" />
              </div>
              <div class="flex flex-items-center">
                <span class="w-160px text-14px">{{ $t('views.admin.evaluation.label.satisfaction') }}</span>
                <el-progress :percentage="stat.satisfaction" :stroke-width="14" :format="(p: number) => `${p}%`" class="flex-1" />
              </div>
            </div>
          </div>
        </el-tab-pane>
      </el-tabs>
    </el-card>

    <!-- 新增/编辑用例对话框 -->
    <el-dialog v-model="caseEditVisible" :title="caseForm.id ? $t('views.admin.evaluation.dialog.edit') : $t('views.admin.evaluation.dialog.add')" width="600px">
      <el-form ref="caseFormRef" :model="caseForm" :rules="caseRules" label-width="100px">
        <el-form-item :label="$t('views.admin.evaluation.form.question')" prop="question">
          <el-input v-model="caseForm.question" type="textarea" :rows="3" :placeholder="$t('views.admin.evaluation.placeholder.question')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.evaluation.form.expectedSource')" prop="expectedSource">
          <el-input v-model="caseForm.expectedSource" :placeholder="$t('views.admin.evaluation.placeholder.expectedSource')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.evaluation.form.expectedBehavior')" prop="expectedBehavior">
          <el-select v-model="caseForm.expectedBehavior" :placeholder="$t('views.admin.evaluation.placeholder.behavior')" class="w-100%">
            <el-option :label="$t('views.admin.evaluation.behavior.answer')" value="正常回答" />
            <el-option :label="$t('views.admin.evaluation.behavior.reject')" value="拒答" />
            <el-option :label="$t('views.admin.evaluation.behavior.transfer')" value="转人工" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="caseEditVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" @click="handleCaseSubmit">{{ $t('common.btn.save') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, VideoPlay } from "@element-plus/icons-vue";

const { t } = useI18n();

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
  question: [{ required: true, message: t('views.admin.evaluation.msg.reqQuestion'), trigger: "blur" }],
  expectedSource: [{ required: true, message: t('views.admin.evaluation.msg.reqSource'), trigger: "blur" }],
  expectedBehavior: [{ required: true, message: t('views.admin.evaluation.msg.reqBehavior'), trigger: "change" }]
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
    ElMessage.success(t('views.admin.evaluation.msg.editSuccess'));
  } else {
    caseList.value.push({ ...caseForm, id: Date.now() });
    ElMessage.success(t('views.admin.evaluation.msg.addSuccess'));
  }
  caseEditVisible.value = false;
};

const handleCaseDelete = async (row: CaseRow) => {
  await ElMessageBox.confirm(t('views.admin.evaluation.msg.confirmDelete', { id: row.id }), t('common.msg.dangerTitle'), { type: "error" });
  // TODO: api.eval.deleteCase(row.id)
  caseList.value = caseList.value.filter(i => i.id !== row.id);
  ElMessage.success(t('common.msg.deleteSuccess'));
};

// 评测运行
const running = ref(false);
const runScope = ref("all");
const lastRunTime = ref("");
const runResults = ref<Record<string, unknown>[]>([]);

const handleRun = async () => {
  await ElMessageBox.confirm(t('views.admin.evaluation.msg.confirmRun', { scope: runScope.value === "all" ? t('views.admin.evaluation.scope.all') : runScope.value === "reject" ? t('views.admin.evaluation.scope.reject') : t('views.admin.evaluation.scope.answer') }), t('common.msg.confirmTitle'), { type: "warning" });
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
    ElMessage.success(t('views.admin.evaluation.msg.runSuccess'));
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