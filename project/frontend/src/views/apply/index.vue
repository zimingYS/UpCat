<template>
  <div class="p-16px">
    <el-row :gutter="16">
      <!-- 左侧主区域 -->
      <el-col :xs="24" :sm="24" :md="17" :lg="17" :xl="17">
        <!-- 提交成功页面 -->
        <el-card v-if="submitted" shadow="never">
          <el-result icon="success" title="申请提交成功" :sub-title="`申请编号：${submitResult.apply_no}`">
            <template #extra>
              <div class="apply-success-extra">
                <p>预计处理时间：{{ submitResult.estimate_finish_time }}</p>
                <div class="flex gap-12px flex-justify-center m-t-12px">
                  <el-button type="primary" @click="handleViewProgress">查看进度</el-button>
                  <el-button @click="handleReset">继续办理</el-button>
                </div>
              </div>
            </template>
          </el-result>
        </el-card>

        <!-- 办理表单页面 -->
        <template v-else>
          <!-- 面包屑 + 事项标题 -->
          <el-card shadow="never" class="m-b-16px">
            <el-breadcrumb separator=">" class="m-b-12px">
              <el-breadcrumb-item>办事大厅</el-breadcrumb-item>
              <el-breadcrumb-item>{{ applyItem?.title || "当前事项" }}</el-breadcrumb-item>
            </el-breadcrumb>
            <div class="flex flex-items-center gap-12px">
              <el-icon class="text-24px" color="var(--el-color-primary)">
                <component :is="iconMap[applyItem?.icon || 'EditPen']" />
              </el-icon>
              <span class="text-18px font-600">{{ applyItem?.title }}</span>
            </div>
          </el-card>

          <!-- 事项说明卡片 -->
          <el-card shadow="never" class="m-b-16px">
            <template #header><span class="font-600">事项说明</span></template>
            <el-tabs>
              <el-tab-pane label="事项简介">
                <div class="apply-desc">{{ applyItem?.description }}</div>
              </el-tab-pane>
              <el-tab-pane label="办理流程">
                <el-steps :active="applyItem?.process.length || 0" finish-status="success" align-center>
                  <el-step v-for="(p, idx) in applyItem?.process" :key="idx" :title="p" />
                </el-steps>
              </el-tab-pane>
              <el-tab-pane label="所需材料">
                <ul class="apply-materials">
                  <li v-for="(m, idx) in applyItem?.materials" :key="idx">
                    <el-icon color="var(--el-color-success)"><Check /></el-icon> {{ m }}
                  </li>
                </ul>
              </el-tab-pane>
              <el-tab-pane label="注意事项">
                <ul class="apply-notices">
                  <li v-for="(n, idx) in applyItem?.notices" :key="idx">
                    <el-icon color="var(--el-color-warning)"><Warning /></el-icon> {{ n }}
                  </li>
                </ul>
              </el-tab-pane>
            </el-tabs>
          </el-card>

          <!-- 办理表单 -->
          <el-card shadow="never">
            <template #header><span class="font-600">办理表单</span></template>
            <el-form ref="formRef" :model="formData" :rules="formRules" label-width="120px" class="apply-form">
              <el-form-item
                v-for="field in applyItem?.fields"
                :key="field.key"
                :label="field.label"
                :prop="field.key"
              >
                <!-- 文本输入 -->
                <el-input
                  v-if="field.type === 'input'"
                  v-model="formData[field.key]"
                  :placeholder="field.placeholder"
                  :maxlength="field.max_length"
                  show-word-limit
                />
                <!-- 多行文本 -->
                <el-input
                  v-else-if="field.type === 'textarea'"
                  v-model="formData[field.key]"
                  type="textarea"
                  :rows="4"
                  :placeholder="field.placeholder"
                  :maxlength="field.max_length"
                  show-word-limit
                />
                <!-- 数字输入 -->
                <el-input-number
                  v-else-if="field.type === 'number'"
                  v-model="formData[field.key]"
                  :placeholder="field.placeholder"
                />
                <!-- 日期选择 -->
                <el-date-picker
                  v-else-if="field.type === 'date'"
                  v-model="formData[field.key]"
                  type="date"
                  :placeholder="field.placeholder || '请选择日期'"
                  value-format="YYYY-MM-DD"
                  class="w-full"
                />
                <!-- 日期范围 -->
                <el-date-picker
                  v-else-if="field.type === 'daterange'"
                  v-model="formData[field.key]"
                  type="daterange"
                  range-separator="至"
                  start-placeholder="开始日期"
                  end-placeholder="结束日期"
                  value-format="YYYY-MM-DD"
                  class="w-full"
                />
                <!-- 下拉选择 -->
                <el-select
                  v-else-if="field.type === 'select'"
                  v-model="formData[field.key]"
                  :placeholder="field.placeholder || '请选择'"
                  class="w-full"
                >
                  <el-option v-for="o in field.options" :key="o.value" :label="o.label" :value="o.value" />
                </el-select>
                <!-- 文件上传 -->
                <el-upload
                  v-else-if="field.type === 'upload'"
                  v-model:file-list="fileListMap[field.key]"
                  :accept="field.accept"
                  :multiple="field.multiple"
                  :auto-upload="false"
                  :limit="field.multiple ? 5 : 1"
                >
                  <el-button type="primary" plain :icon="Upload">选择文件</el-button>
                  <template #tip>
                    <div class="el-form-item__help text-12px">{{ field.placeholder || "支持上传文件" }}</div>
                  </template>
                </el-upload>
              </el-form-item>

              <el-form-item>
                <el-button type="primary" :loading="submitting" @click="handleSubmit">提交申请</el-button>
                <el-button @click="handleCancel">取消</el-button>
              </el-form-item>
            </el-form>
          </el-card>
        </template>
      </el-col>

      <!-- 右侧：进度时间线 + FAQ -->
      <el-col :xs="24" :sm="24" :md="7" :lg="7" :xl="7">
        <!-- 办事步骤时间线 -->
        <el-card shadow="never" class="m-b-16px">
          <template #header><span class="font-600">办理进度</span></template>
          <el-timeline>
            <el-timeline-item
              v-for="node in trackNodes"
              :key="node.id"
              :type="timelineType(node.status)"
              :timestamp="node.time || ''"
              :hollow="node.status === 'pending'"
            >
              <div class="font-600">{{ node.title }}</div>
              <div class="text-12px text-[--el-text-color-secondary]">{{ node.description }}</div>
            </el-timeline-item>
          </el-timeline>
        </el-card>

        <!-- 常见问题 FAQ -->
        <el-card shadow="never">
          <template #header><span class="font-600">常见问题</span></template>
          <el-collapse>
            <el-collapse-item v-for="f in faqList" :key="f.id" :title="f.question" :name="f.id">
              <div class="apply-faq-answer">{{ f.answer }}</div>
            </el-collapse-item>
          </el-collapse>
        </el-card>
      </el-col>
    </el-row>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted } from "vue";
import { useRouter, useRoute } from "vue-router";
import { ElMessage, type FormInstance, type FormRules } from "element-plus";
import {
  EditPen, Check, Warning, Upload, Document, Wallet, HomeFilled, Calendar, User
} from "@element-plus/icons-vue";
import { getApplyItemApi, submitApplyApi, getApplyTrackApi, getApplyFaqApi, type ApplyItem, type ApplyTrackNode, type ApplyFaq } from "@/api/apply.ts";

const router = useRouter();
const route = useRoute();

const iconMap: Record<string, any> = { EditPen, Document, Wallet, HomeFilled, Calendar, User };

const applyItem = ref<ApplyItem | null>(null);
const formRef = ref<FormInstance>();
const formData = reactive<Record<string, any>>({});
const fileListMap = reactive<Record<string, any[]>>({});
const formRules = computed<FormRules>(() => {
  const rules: FormRules = {};
  applyItem.value?.fields.forEach((f) => {
    if (f.required) {
      rules[f.key] = [{ required: true, message: `请输入${f.label}`, trigger: f.type === "select" || f.type === "date" || f.type === "daterange" ? "change" : "blur" }];
    }
  });
  return rules;
});

const submitting = ref<boolean>(false);
const submitted = ref<boolean>(false);
const submitResult = reactive<{ apply_no: string; estimate_finish_time: string; track_url: string }>({
  apply_no: "", estimate_finish_time: "", track_url: ""
});

const trackNodes = ref<ApplyTrackNode[]>([]);
const faqList = ref<ApplyFaq[]>([]);

/** 时间线类型 */
const timelineType = (s: string): "primary" | "success" | "info" => {
  const map: Record<string, "primary" | "success" | "info"> = { done: "success", current: "primary", pending: "info" };
  return map[s] || "info";
};

/** 加载事项详情 */
const loadApplyItem = async () => {
  const itemId = (route.query.id as string) || "leave";
  try {
    // applyItem.value = await getApplyItemApi(itemId);
    // 模拟数据
    applyItem.value = {
      id: itemId,
      title: "学生请假申请",
      icon: "EditPen",
      description: "学生因病因事需要请假的，可通过本事项提交请假申请。3 天以内由辅导员审批，3 天以上需学院审批。",
      process: ["填写申请", "辅导员审批", "学院审批(如需)", "审批完成"],
      materials: ["请假申请单", "医院证明(病假)", "相关说明材料(事假)"],
      notices: ["病假需附医院诊断证明", "事假需说明具体原因", "请假期间需保持通讯畅通", "返校后需及时销假"],
      fields: [
        { key: "leave_type", label: "请假类型", type: "select", required: true, options: [{ value: "sick", label: "病假" }, { value: "personal", label: "事假" }, { value: "public", label: "公假" }] },
        { key: "date_range", label: "请假时间", type: "daterange", required: true },
        { key: "days", label: "请假天数", type: "number", required: true },
        { key: "reason", label: "申请理由", type: "textarea", required: true, placeholder: "请详细说明请假原因", max_length: 500 },
        { key: "attachment", label: "附件材料", type: "upload", accept: ".pdf,.jpg,.png", multiple: true, placeholder: "上传医院证明等材料" },
        { key: "contact", label: "请假期间联系方式", type: "input", required: true, placeholder: "请输入手机号" }
      ],
      estimate_days: 3
    };
    // 初始化表单默认值
    applyItem.value.fields.forEach((f) => {
      if (f.default !== undefined) formData[f.key] = f.default;
    });
  } catch (e) {
    ElMessage.error("加载事项失败");
  }
};

/** 加载进度 */
const loadTrack = async () => {
  try {
    // trackNodes.value = await getApplyTrackApi("current");
    // 模拟数据
    trackNodes.value = [
      { id: "t1", title: "填写申请", description: "填写并提交申请表单", status: "done", time: "2026-11-01 09:00" },
      { id: "t2", title: "辅导员审批", description: "等待辅导员审核", status: "current" },
      { id: "t3", title: "学院审批", description: "如超过 3 天需学院审批", status: "pending" },
      { id: "t4", title: "审批完成", description: "审批通过后生效", status: "pending" }
    ];
  } catch (e) {
    /* 忽略 */
  }
};

/** 加载 FAQ */
const loadFaq = async () => {
  try {
    // faqList.value = await getApplyFaqApi(applyItem.value?.id || "");
    // 模拟数据
    faqList.value = [
      { id: "f1", question: "请假需要哪些材料？", answer: "病假需附医院诊断证明，事假需说明具体原因，公假需附单位证明。" },
      { id: "f2", question: "审批需要多长时间？", answer: "3 天以内辅导员 1 个工作日内审批，3 天以上学院 3 个工作日内审批。" },
      { id: "f3", question: "可以撤回申请吗？", answer: "审批中的申请可联系辅导员撤回，已审批的不可撤回。" },
      { id: "f4", question: "请假期间如何销假？", answer: "返校后 3 日内到辅导员处办理销假手续。" }
    ];
  } catch (e) {
    /* 忽略 */
  }
};

/** 提交申请 */
const handleSubmit = async () => {
  if (!formRef.value) return;
  try {
    await formRef.value.validate();
    submitting.value = true;
    // const res = await submitApplyApi({ item_id: applyItem.value!.id, form_data: { ...formData } });
    // 模拟提交
    await new Promise((r) => setTimeout(r, 800));
    submitResult.apply_no = `LV${Date.now()}`;
    submitResult.estimate_finish_time = "3 个工作日内";
    submitResult.track_url = "/apply/track";
    submitted.value = true;
    ElMessage.success("申请提交成功");
  } catch (e) {
    /* 校验失败 */
  } finally {
    submitting.value = false;
  }
};

/** 取消 */
const handleCancel = () => {
  router.back();
};

/** 查看进度 */
const handleViewProgress = () => {
  router.push(submitResult.track_url || "/portal");
};

/** 继续办理 */
const handleReset = () => {
  submitted.value = false;
  Object.keys(formData).forEach((k) => delete formData[k]);
  loadApplyItem();
};

onMounted(() => {
  loadApplyItem();
  loadTrack();
  loadFaq();
});
</script>

<style lang="scss" scoped>
.apply-desc {
  font-size: 14px;
  line-height: 1.8;
  color: var(--el-text-color-regular);
}

.apply-materials,
.apply-notices {
  list-style: none;
  padding: 0;
  margin: 0;
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    color: var(--el-text-color-regular);
    margin-bottom: 8px;
    &:last-child {
      margin-bottom: 0;
    }
  }
}

.apply-form {
  max-width: 640px;
}

.apply-success-extra {
  p {
    font-size: 14px;
    color: var(--el-text-color-regular);
    margin: 8px 0;
  }
}

.apply-faq-answer {
  font-size: 13px;
  color: var(--el-text-color-regular);
  line-height: 1.6;
}
</style>