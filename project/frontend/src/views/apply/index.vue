<template>
  <div class="p-16px">
    <el-row :gutter="16">
      <el-col :xs="24" :sm="24" :md="17" :lg="17" :xl="17">
        <!-- 提交成功页面 -->
        <el-card v-if="submitted" shadow="never">
          <el-result icon="success" :title="$t('views.apply.result.success')" :sub-title="$t('views.apply.result.applyNo') + submitResult.apply_no">
            <template #extra>
              <div class="apply-success-extra">
                <p>{{ $t('views.apply.result.estimatedTime') }}{{ submitResult.estimate_finish_time }}</p>
                <div class="flex gap-12px flex-justify-center m-t-12px">
                  <el-button type="primary" @click="handleViewProgress">{{ $t('views.apply.btn.viewProgress') }}</el-button>
                  <el-button @click="handleReset">{{ $t('views.apply.btn.continue') }}</el-button>
                </div>
              </div>
            </template>
          </el-result>
        </el-card>

        <template v-else>
          <!-- 面包屑 + 事项标题 -->
          <el-card shadow="never" class="m-b-16px">
            <el-breadcrumb separator=">" class="m-b-12px">
              <el-breadcrumb-item>{{ $t('views.apply.breadcrumb.hall') }}</el-breadcrumb-item>
              <el-breadcrumb-item>{{ applyItem?.title || $t('views.apply.breadcrumb.current') }}</el-breadcrumb-item>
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
            <template #header><span class="font-600">{{ $t('views.apply.card.instruction') }}</span></template>
            <el-tabs>
              <el-tab-pane :label="$t('views.apply.tab.intro')">
                <div class="apply-desc">{{ applyItem?.description }}</div>
              </el-tab-pane>
              <el-tab-pane :label="$t('views.apply.tab.process')">
                <el-steps :active="applyItem?.process.length || 0" finish-status="success" align-center>
                  <el-step v-for="(p, idx) in applyItem?.process" :key="idx" :title="p" />
                </el-steps>
              </el-tab-pane>
              <el-tab-pane :label="$t('views.apply.tab.materials')">
                <ul class="apply-list">
                  <li v-for="(m, idx) in applyItem?.materials" :key="idx">
                    <el-icon color="var(--el-color-success)"><Check /></el-icon> {{ m }}
                  </li>
                </ul>
              </el-tab-pane>
              <el-tab-pane :label="$t('views.apply.tab.notice')">
                <ul class="apply-list">
                  <li v-for="(n, idx) in applyItem?.notices" :key="idx">
                    <el-icon color="var(--el-color-warning)"><Warning /></el-icon> {{ n }}
                  </li>
                </ul>
              </el-tab-pane>
            </el-tabs>
          </el-card>

          <!-- 办理表单 -->
          <el-card shadow="never">
            <template #header><span class="font-600">{{ $t('views.apply.card.form') }}</span></template>
            <el-form ref="formRef" :model="formData" :rules="formRules" label-width="120px" class="apply-form">
              <el-form-item v-for="field in applyItem?.fields" :key="field.key" :label="field.label" :prop="field.key">
                <el-input v-if="field.type === 'input'" v-model="formData[field.key]" :placeholder="field.placeholder" :maxlength="field.max_length" show-word-limit />
                <el-input v-else-if="field.type === 'textarea'" v-model="formData[field.key]" type="textarea" :rows="4" :placeholder="field.placeholder" :maxlength="field.max_length" show-word-limit />
                <el-input-number v-else-if="field.type === 'number'" v-model="formData[field.key]" :placeholder="field.placeholder" />
                <el-date-picker v-else-if="field.type === 'date'" v-model="formData[field.key]" type="date" :placeholder="field.placeholder || $t('views.apply.placeholder.date')" value-format="YYYY-MM-DD" class="w-full" />
                <el-date-picker v-else-if="field.type === 'daterange'" v-model="formData[field.key]" type="daterange" :range-separator="$t('common.connector.to')" :start-placeholder="$t('views.apply.placeholder.start')" :end-placeholder="$t('views.apply.placeholder.end')" value-format="YYYY-MM-DD" class="w-full" />
                <el-select v-else-if="field.type === 'select'" v-model="formData[field.key]" :placeholder="field.placeholder || $t('views.apply.placeholder.select')" class="w-full">
                  <el-option v-for="o in field.options" :key="o.value" :label="o.label" :value="o.value" />
                </el-select>
                <el-upload v-else-if="field.type === 'upload'" v-model:file-list="fileListMap[field.key]" :accept="field.accept" :multiple="field.multiple" :auto-upload="false" :limit="field.multiple ? 5 : 1">
                  <el-button type="primary" plain :icon="Upload">{{ $t('views.apply.btn.selectFile') }}</el-button>
                  <template #tip>
                    <div class="el-form-item__help text-12px">{{ field.placeholder || $t('views.apply.placeholder.fileTip') }}</div>
                  </template>
                </el-upload>
              </el-form-item>
              <el-form-item>
                <el-button type="primary" :loading="submitting" @click="handleSubmit">{{ $t('views.apply.btn.submit') }}</el-button>
                <el-button @click="handleCancel">{{ $t('common.btn.cancel') }}</el-button>
              </el-form-item>
            </el-form>
          </el-card>
        </template>
      </el-col>

      <!-- 右侧：进度时间线 + FAQ -->
      <el-col :xs="24" :sm="24" :md="7" :lg="7" :xl="7">
        <ApplySteps :nodes="trackNodes" />
        <ApplyFaq :items="faqList" />
      </el-col>
    </el-row>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from "vue";
import { EditPen, Check, Warning, Upload, Document, Wallet, HomeFilled, Calendar, User } from "@element-plus/icons-vue";
import { useApplyForm } from "./composables/useApplyForm.ts";
import ApplySteps from "./components/ApplySteps.vue";
import ApplyFaq from "./components/ApplyFaq.vue";

const iconMap: Record<string, any> = { EditPen, Document, Wallet, HomeFilled, Calendar, User };
const {
  applyItem, formRef, formData, fileListMap, formRules,
  submitting, submitted, submitResult, trackNodes, faqList,
  loadApplyItem, loadTrack, loadFaq,
  handleSubmit, handleCancel, handleViewProgress, handleReset
} = useApplyForm();

onMounted(() => {
  loadApplyItem();
  loadTrack();
  loadFaq();
});
</script>

<style lang="scss" scoped>
.apply-desc { font-size: 14px; line-height: 1.8; color: var(--el-text-color-regular); }
.apply-list {
  list-style: none; padding: 0; margin: 0;
  li {
    display: flex; align-items: center; gap: 8px; font-size: 14px;
    color: var(--el-text-color-regular); margin-bottom: 8px;
    &:last-child { margin-bottom: 0; }
  }
}
.apply-form { max-width: 640px; }
.apply-success-extra { p { font-size: 14px; color: var(--el-text-color-regular); margin: 8px 0; } }
</style>