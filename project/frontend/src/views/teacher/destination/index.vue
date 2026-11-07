<template>
  <div class="td-page">
    <header class="board-head"><div><h1>{{ $t("views.teacher.destination.title") }}</h1><p class="board-sub">{{ $t("views.teacher.destination.subtitle") }}</p></div></header>
    <div class="td-layout">
      <section class="td-form-section">
        <h3>{{ $t("views.teacher.destination.register") }}</h3>
        <el-form :model="form" label-width="100px" size="small">
          <el-form-item :label="$t('views.teacher.destination.type')">
            <el-radio-group v-model="form.type">
              <el-radio value="job">{{ $t("views.teacher.destination.typeJob") }}</el-radio>
              <el-radio value="study">{{ $t("views.teacher.destination.typeStudy") }}</el-radio>
            </el-radio-group>
          </el-form-item>
          <template v-if="form.type === 'job'">
            <el-form-item :label="$t('views.teacher.destination.company')"><el-input v-model="form.company" :placeholder="$t('views.teacher.destination.companyPh')" /></el-form-item>
            <el-form-item :label="$t('views.teacher.destination.position')"><el-input v-model="form.position" :placeholder="$t('views.teacher.destination.positionPh')" /></el-form-item>
            <el-form-item :label="$t('views.teacher.destination.salary')"><el-input v-model="form.salary" :placeholder="$t('views.teacher.destination.salaryPh')" /></el-form-item>
          </template>
          <template v-else>
            <el-form-item :label="$t('views.teacher.destination.school')"><el-input v-model="form.school" :placeholder="$t('views.teacher.destination.schoolPh')" /></el-form-item>
            <el-form-item :label="$t('views.teacher.destination.major')"><el-input v-model="form.major" :placeholder="$t('views.teacher.destination.majorPh')" /></el-form-item>
            <el-form-item :label="$t('views.teacher.destination.mode')"><el-radio-group v-model="form.mode"><el-radio value="kaoyan">{{ $t("views.teacher.destination.kaoyan") }}</el-radio><el-radio value="baoyan">{{ $t("views.teacher.destination.baoyan") }}</el-radio></el-radio-group></el-form-item>
          </template>
          <el-form-item><el-button type="primary" @click="handleSubmit">{{ $t("views.teacher.destination.submit") }}</el-button></el-form-item>
        </el-form>
      </section>
      <aside class="td-info-section">
        <h3>{{ $t("views.teacher.destination.current") }}</h3>
        <div v-if="registered" class="td-registered">
          <el-tag :type="registered.type === 'job' ? 'primary' : 'success'" effect="light">{{ registered.type === 'job' ? $t('views.teacher.destination.typeJob') : $t('views.teacher.destination.typeStudy') }}</el-tag>
          <div v-if="registered.type === 'job'" class="td-reg-detail"><p><b>{{ registered.company }}</b></p><p>{{ registered.position }} · {{ registered.salary }}</p></div>
          <div v-else class="td-reg-detail"><p><b>{{ registered.school }}</b></p><p>{{ registered.major }} · {{ registered.mode === 'kaoyan' ? $t('views.teacher.destination.kaoyan') : $t('views.teacher.destination.baoyan') }}</p></div>
          <el-button size="small" @click="registered = null">{{ $t("views.teacher.destination.clear") }}</el-button>
        </div>
        <el-empty v-else :description="$t('views.teacher.destination.empty')" :image-size="60" />
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
const { t } = useI18n();
const form = reactive({ type: "job" as "job" | "study", company: "", position: "", salary: "", school: "", major: "", mode: "kaoyan" as "kaoyan" | "baoyan" });
const registered = ref<{ type: "job" | "study"; company?: string; position?: string; salary?: string; school?: string; major?: string; mode?: string } | null>(null);
const handleSubmit = () => {
  if (form.type === "job") { if (!form.company || !form.position) return ElMessage.warning(t("views.teacher.destination.validate")); registered.value = { type: "job", company: form.company, position: form.position, salary: form.salary }; }
  else { if (!form.school || !form.major) return ElMessage.warning(t("views.teacher.destination.validate")); registered.value = { type: "study", school: form.school, major: form.major, mode: form.mode }; }
  ElMessage.success(t("views.teacher.destination.submitted"));
};
</script>

<style lang="scss" scoped>
.td-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.td-layout { display: grid; grid-template-columns: 1fr 320px; gap: 14px; align-items: start; }
.td-form-section, .td-info-section { padding: 18px 22px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; h3 { margin: 0 0 16px; font-size: 16px; font-weight: 600; } }
.td-registered { display: flex; flex-direction: column; gap: 10px; .td-reg-detail { p { margin: 4px 0; font-size: 14px; color: var(--el-text-color-regular); } } }
@media (max-width: 900px) { .td-layout { grid-template-columns: 1fr; } }
</style>