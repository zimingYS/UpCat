<template>
  <div class="p-16px">
    <el-card shadow="never">
      <el-tabs v-model="activeTab">
        <!-- 模型配置 -->
        <el-tab-pane :label="$t('views.admin.agent.tab.model')" name="model">
          <el-form ref="modelFormRef" :model="modelForm" :rules="modelRules" label-width="120px" class="max-w-640px">
            <el-form-item :label="$t('views.admin.agent.form.modelName')" prop="modelName">
              <el-input v-model="modelForm.modelName" :placeholder="$t('views.admin.agent.placeholder.modelName')" />
            </el-form-item>
            <el-form-item :label="$t('views.admin.agent.form.provider')" prop="provider">
              <el-select v-model="modelForm.provider" :placeholder="$t('views.admin.agent.placeholder.provider')" class="w-100%">
                <el-option label="OpenAI" value="openai" />
                <el-option :label="$t('views.admin.agent.provider.aliyun')" value="qwen" />
                <el-option :label="$t('views.admin.agent.provider.zhipu')" value="zhipu" />
                <el-option :label="$t('views.admin.agent.provider.local')" value="local" />
              </el-select>
            </el-form-item>
            <el-form-item :label="$t('views.admin.agent.form.apiUrl')" prop="apiUrl">
              <el-input v-model="modelForm.apiUrl" placeholder="https://api.example.com/v1" />
            </el-form-item>
            <el-form-item :label="$t('views.admin.agent.form.apiKey')" prop="apiKey">
              <el-input v-model="modelForm.apiKey" type="password" show-password :placeholder="$t('views.admin.agent.placeholder.apiKey')" />
            </el-form-item>
            <el-form-item :label="$t('views.admin.agent.form.temperature')" prop="temperature">
              <el-slider v-model="modelForm.temperature" :min="0" :max="2" :step="0.1" show-input />
            </el-form-item>
            <el-form-item :label="$t('views.admin.agent.form.maxToken')" prop="maxTokens">
              <el-input-number v-model="modelForm.maxTokens" :min="256" :max="32768" :step="256" />
            </el-form-item>
            <el-form-item :label="$t('views.admin.agent.form.retrievalCount')" prop="retrievalCount">
              <el-input-number v-model="modelForm.retrievalCount" :min="1" :max="20" />
            </el-form-item>
            <el-form-item :label="$t('views.admin.agent.form.retrievalThreshold')" prop="retrievalThreshold">
              <el-slider v-model="modelForm.retrievalThreshold" :min="0" :max="1" :step="0.05" show-input />
            </el-form-item>
            <el-form-item>
              <el-button type="primary" @click="handleSaveModel">{{ $t('views.admin.agent.btn.save') }}</el-button>
              <el-button @click="handleResetModel">{{ $t('views.admin.agent.btn.reset') }}</el-button>
            </el-form-item>
          </el-form>
        </el-tab-pane>

        <!-- Prompt配置 -->
        <el-tab-pane :label="$t('views.admin.agent.tab.prompt')" name="prompt">
          <div class="flex flex-items-center gap-12px m-b-16px">
            <span class="text-14px">{{ $t('views.admin.agent.label.versionLabel') }}</span>
            <el-select v-model="promptVersion" :placeholder="$t('views.admin.agent.placeholder.selectVersion')" class="w-200px" @change="loadPromptVersion">
              <el-option label="v1.0（初始版本）" value="v1.0" />
              <el-option label="v1.1（增加拒答策略）" value="v1.1" />
              <el-option label="v1.2（优化引用格式）" value="v1.2" />
              <el-option :label="$t('views.admin.agent.btn.newVersion')" value="new" />
            </el-select>
            <el-button type="primary" :icon="Plus" @click="promptVersion = 'new'; promptContent = ''">{{ $t('views.admin.agent.btn.newVersion') }}</el-button>
          </div>
          <el-form label-width="120px">
            <el-form-item :label="$t('views.admin.agent.form.version')" v-if="promptVersion === 'new'">
              <el-input v-model="newVersionName" :placeholder="$t('views.admin.agent.placeholder.version')" class="w-200px" />
            </el-form-item>
            <el-form-item :label="$t('views.admin.agent.form.content')">
              <el-input
                v-model="promptContent"
                type="textarea"
                :rows="18"
                :placeholder="$t('views.admin.agent.placeholder.content')"
              />
            </el-form-item>
            <el-form-item>
              <el-button type="primary" @click="handleSavePrompt">{{ $t('views.admin.agent.btn.savePrompt') }}</el-button>
            </el-form-item>
          </el-form>
        </el-tab-pane>

        <!-- 工具白名单 -->
        <el-tab-pane :label="$t('views.admin.agent.tab.tools')" name="tool">
          <div class="flex flex-justify-end m-b-16px">
            <el-input v-model="toolKey" :placeholder="$t('views.admin.agent.placeholder.searchTool')" :prefix-icon="Search" clearable class="w-220px" />
          </div>
          <el-table :data="filteredTools" stripe border>
            <el-table-column prop="name" :label="$t('views.admin.agent.table.name')" width="180" />
            <el-table-column prop="type" :label="$t('views.admin.agent.table.type')" width="120">
              <template #default="{ row }">
                <el-tag size="small">{{ row.type }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="desc" :label="$t('views.admin.agent.table.desc')" min-width="280" show-overflow-tooltip />
            <el-table-column :label="$t('views.admin.agent.table.enabled')" width="120">
              <template #default="{ row }">
                <el-switch v-model="row.enabled" @change="handleToggleTool(row)" />
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>
      </el-tabs>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Search } from "@element-plus/icons-vue";

const { t } = useI18n();

interface ToolRow {
  name: string;
  type: string;
  desc: string;
  enabled: boolean;
  [key: string]: unknown;
}

const activeTab = ref("model");

// 模型配置
const modelFormRef = ref<FormInstance>();
const modelForm = ref({
  modelName: "qwen-max",
  provider: "qwen",
  apiUrl: "https://dashscope.aliyuncs.com/api/v1",
  apiKey: "",
  temperature: 0.3,
  maxTokens: 2048,
  retrievalCount: 5,
  retrievalThreshold: 0.6
});
const modelRules = {
  modelName: [{ required: true, message: t('views.admin.agent.msg.reqModelName'), trigger: "blur" }],
  provider: [{ required: true, message: t('views.admin.agent.msg.reqProvider'), trigger: "change" }],
  apiUrl: [{ required: true, message: t('views.admin.agent.msg.reqApiUrl'), trigger: "blur" }],
  apiKey: [{ required: true, message: t('views.admin.agent.msg.reqApiKey'), trigger: "blur" }]
};

const handleSaveModel = async () => {
  if (!modelFormRef.value) return;
  await modelFormRef.value.validate();
  await ElMessageBox.confirm(t('views.admin.agent.msg.confirmSave'), t('common.msg.confirmTitle'), { type: "warning" });
  // TODO: api.agent.saveModelConfig(modelForm)
  ElMessage.success(t('views.admin.agent.msg.saveSuccess'));
};

const handleResetModel = () => {
  Object.assign(modelForm.value, {
    modelName: "", provider: "", apiUrl: "", apiKey: "",
    temperature: 0.3, maxTokens: 2048, retrievalCount: 5, retrievalThreshold: 0.6
  });
};

// Prompt配置
const promptVersion = ref("v1.2");
const newVersionName = ref("");
const promptContent = ref("");

const versionContentMap: Record<string, string> = {
  "v1.0": "你是一个校园智能问答助手。请根据知识库内容回答用户问题。\n如果知识库中没有相关信息，请如实告知。",
  "v1.1": "你是一个校园智能问答助手。请根据知识库内容回答用户问题。\n如果知识库中没有相关信息，请明确告知用户该问题超出当前知识范围，不要编造答案。\n回答时请标注信息来源。",
  "v1.2": "你是一个校园智能问答助手。请根据知识库内容回答用户问题。\n规则：\n1. 仅依据知识库片段作答，不得编造；\n2. 引用来源使用【文档名#页码】格式；\n3. 无相关信息时明确告知超出知识范围；\n4. 涉及办理流程时给出具体步骤。"
};

const loadPromptVersion = (v: string) => {
  if (v === "new") {
    promptContent.value = "";
  } else {
    promptContent.value = versionContentMap[v] || "";
  }
};

const handleSavePrompt = async () => {
  if (!promptContent.value) {
    ElMessage.warning(t('views.admin.agent.msg.reqContent'));
    return;
  }
  if (promptVersion.value === "new" && !newVersionName.value) {
    ElMessage.warning(t('views.admin.agent.msg.reqVersion'));
    return;
  }
  await ElMessageBox.confirm(t('views.admin.agent.msg.confirmSavePrompt'), t('common.msg.confirmTitle'), { type: "warning" });
  // TODO: api.agent.savePrompt({ version: promptVersion.value === 'new' ? newVersionName.value : promptVersion.value, content: promptContent.value })
  ElMessage.success(t('views.admin.agent.msg.savePromptSuccess'));
};

// 工具白名单
const toolKey = ref("");
const toolList = ref([
  { name: "knowledge_search", type: "检索", desc: "从知识库检索相关文档片段", enabled: true },
  { name: "course_query", type: "查询", desc: "查询课程信息", enabled: true },
  { name: "repair_create", type: "操作", desc: "创建报修工单", enabled: true },
  { name: "notice_query", type: "查询", desc: "查询公告信息", enabled: true },
  { name: "document_query", type: "查询", desc: "查询制度文档", enabled: true },
  { name: "weather_query", type: "查询", desc: "查询天气信息", enabled: false },
  { name: "calculator", type: "工具", desc: "数学计算器", enabled: true },
  { name: "email_send", type: "操作", desc: "发送邮件通知", enabled: false }
]);

const filteredTools = computed(() => {
  if (!toolKey.value) return toolList.value;
  return toolList.value.filter(t => t.name.includes(toolKey.value) || t.desc.includes(toolKey.value));
});

const handleToggleTool = async (row: ToolRow) => {
  await ElMessageBox.confirm(t('views.admin.agent.msg.confirmToggle', { action: row.enabled ? t('common.tag.enabled') : t('common.tag.disabled'), name: row.name }), t('common.msg.confirmTitle'), { type: "warning" });
  // TODO: api.agent.toggleTool({ name: row.name, enabled: row.enabled })
  ElMessage.success(t('views.admin.agent.msg.toggleSuccess', { action: row.enabled ? t('common.tag.enabled') : t('common.tag.disabled') }));
};

onMounted(() => {
  loadPromptVersion(promptVersion.value);
  // TODO: api.agent.getModelConfig().then(res => Object.assign(modelForm, res));
  // TODO: api.agent.getToolList().then(res => toolList.value = res);
});
</script>