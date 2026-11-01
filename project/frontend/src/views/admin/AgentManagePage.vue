<template>
  <div class="p-16px">
    <el-card shadow="never">
      <el-tabs v-model="activeTab">
        <!-- 模型配置 -->
        <el-tab-pane label="模型配置" name="model">
          <el-form ref="modelFormRef" :model="modelForm" :rules="modelRules" label-width="120px" class="max-w-640px">
            <el-form-item label="模型名称" prop="modelName">
              <el-input v-model="modelForm.modelName" placeholder="如：gpt-4 / qwen-max" />
            </el-form-item>
            <el-form-item label="Provider" prop="provider">
              <el-select v-model="modelForm.provider" placeholder="选择模型提供商" class="w-100%">
                <el-option label="OpenAI" value="openai" />
                <el-option label="阿里通义" value="qwen" />
                <el-option label="智谱AI" value="zhipu" />
                <el-option label="本地部署" value="local" />
              </el-select>
            </el-form-item>
            <el-form-item label="API地址" prop="apiUrl">
              <el-input v-model="modelForm.apiUrl" placeholder="https://api.example.com/v1" />
            </el-form-item>
            <el-form-item label="API密钥" prop="apiKey">
              <el-input v-model="modelForm.apiKey" type="password" show-password placeholder="请输入API密钥" />
            </el-form-item>
            <el-form-item label="温度" prop="temperature">
              <el-slider v-model="modelForm.temperature" :min="0" :max="2" :step="0.1" show-input />
            </el-form-item>
            <el-form-item label="最大Token数" prop="maxTokens">
              <el-input-number v-model="modelForm.maxTokens" :min="256" :max="32768" :step="256" />
            </el-form-item>
            <el-form-item label="检索数量" prop="retrievalCount">
              <el-input-number v-model="modelForm.retrievalCount" :min="1" :max="20" />
            </el-form-item>
            <el-form-item label="检索阈值" prop="retrievalThreshold">
              <el-slider v-model="modelForm.retrievalThreshold" :min="0" :max="1" :step="0.05" show-input />
            </el-form-item>
            <el-form-item>
              <el-button type="primary" @click="handleSaveModel">保存配置</el-button>
              <el-button @click="handleResetModel">重置</el-button>
            </el-form-item>
          </el-form>
        </el-tab-pane>

        <!-- Prompt配置 -->
        <el-tab-pane label="Prompt配置" name="prompt">
          <div class="flex flex-items-center gap-12px m-b-16px">
            <span class="text-14px">系统提示词版本：</span>
            <el-select v-model="promptVersion" placeholder="选择版本" class="w-200px" @change="loadPromptVersion">
              <el-option label="v1.0（初始版本）" value="v1.0" />
              <el-option label="v1.1（增加拒答策略）" value="v1.1" />
              <el-option label="v1.2（优化引用格式）" value="v1.2" />
              <el-option label="新建版本" value="new" />
            </el-select>
            <el-button type="primary" :icon="Plus" @click="promptVersion = 'new'; promptContent = ''">新建版本</el-button>
          </div>
          <el-form label-width="120px">
            <el-form-item label="版本号" v-if="promptVersion === 'new'">
              <el-input v-model="newVersionName" placeholder="如：v1.3" class="w-200px" />
            </el-form-item>
            <el-form-item label="提示词内容">
              <el-input
                v-model="promptContent"
                type="textarea"
                :rows="18"
                placeholder="请输入系统提示词内容"
              />
            </el-form-item>
            <el-form-item>
              <el-button type="primary" @click="handleSavePrompt">保存提示词</el-button>
            </el-form-item>
          </el-form>
        </el-tab-pane>

        <!-- 工具白名单 -->
        <el-tab-pane label="工具白名单" name="tool">
          <div class="flex flex-justify-end m-b-16px">
            <el-input v-model="toolKey" placeholder="搜索工具" :prefix-icon="Search" clearable class="w-220px" />
          </div>
          <el-table :data="filteredTools" stripe border>
            <el-table-column prop="name" label="工具名" width="180" />
            <el-table-column prop="type" label="类型" width="120">
              <template #default="{ row }">
                <el-tag size="small">{{ row.type }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="desc" label="描述" min-width="280" show-overflow-tooltip />
            <el-table-column label="启用状态" width="120">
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
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Search } from "@element-plus/icons-vue";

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
  modelName: [{ required: true, message: "请输入模型名称", trigger: "blur" }],
  provider: [{ required: true, message: "请选择模型提供商", trigger: "change" }],
  apiUrl: [{ required: true, message: "请输入API地址", trigger: "blur" }],
  apiKey: [{ required: true, message: "请输入API密钥", trigger: "blur" }]
};

const handleSaveModel = async () => {
  if (!modelFormRef.value) return;
  await modelFormRef.value.validate();
  await ElMessageBox.confirm("确认保存模型配置？", "提示", { type: "warning" });
  // TODO: api.agent.saveModelConfig(modelForm)
  ElMessage.success("模型配置已保存");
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
    ElMessage.warning("请输入提示词内容");
    return;
  }
  if (promptVersion.value === "new" && !newVersionName.value) {
    ElMessage.warning("请输入版本号");
    return;
  }
  await ElMessageBox.confirm("确认保存提示词配置？", "提示", { type: "warning" });
  // TODO: api.agent.savePrompt({ version: promptVersion.value === 'new' ? newVersionName.value : promptVersion.value, content: promptContent.value })
  ElMessage.success("提示词已保存");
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
  await ElMessageBox.confirm(`确认${row.enabled ? "启用" : "禁用"}工具【${row.name}】？`, "提示", { type: "warning" });
  // TODO: api.agent.toggleTool({ name: row.name, enabled: row.enabled })
  ElMessage.success(row.enabled ? "已启用" : "已禁用");
};

onMounted(() => {
  loadPromptVersion(promptVersion.value);
  // TODO: api.agent.getModelConfig().then(res => Object.assign(modelForm, res));
  // TODO: api.agent.getToolList().then(res => toolList.value = res);
});
</script>