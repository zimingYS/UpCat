<template>
  <div class="tp-page">
    <header class="board-head"><div><h1>{{ $t("views.teacher.profile.title") }}</h1><p class="board-sub">{{ $t("views.teacher.profile.subtitle") }}</p></div></header>
    <div class="tp-layout">
      <section class="tp-section">
        <h3>{{ $t("views.teacher.profile.basic") }}</h3>
        <el-form :model="profile" label-width="80px" size="small">
          <el-form-item :label="$t('views.teacher.profile.name')"><el-input v-model="profile.name" /></el-form-item>
          <el-form-item :label="$t('views.teacher.profile.email')"><el-input v-model="profile.email" /></el-form-item>
          <el-form-item :label="$t('views.teacher.profile.phone')"><el-input v-model="profile.phone" /></el-form-item>
          <el-form-item :label="$t('views.teacher.profile.gender')"><el-radio-group v-model="profile.gender"><el-radio value="male">{{ $t("views.teacher.profile.male") }}</el-radio><el-radio value="female">{{ $t("views.teacher.profile.female") }}</el-radio></el-radio-group></el-form-item>
          <el-form-item :label="$t('views.teacher.profile.age')"><el-input-number v-model="profile.age" :min="18" :max="100" /></el-form-item>
          <el-form-item :label="$t('views.teacher.profile.bio')"><el-input v-model="profile.bio" type="textarea" :rows="3" /></el-form-item>
          <el-form-item><el-button type="primary" @click="handleSaveBasic">{{ $t("views.teacher.profile.save") }}</el-button></el-form-item>
        </el-form>
      </section>
      <section class="tp-section">
        <h3>{{ $t("views.teacher.profile.security") }}</h3>
        <el-form :model="password" label-width="80px" size="small">
          <el-form-item :label="$t('views.teacher.profile.oldPwd')"><el-input v-model="password.old" type="password" show-password /></el-form-item>
          <el-form-item :label="$t('views.teacher.profile.newPwd')"><el-input v-model="password.new" type="password" show-password /></el-form-item>
          <el-form-item :label="$t('views.teacher.profile.confirmPwd')"><el-input v-model="password.confirm" type="password" show-password /></el-form-item>
          <el-form-item><el-button type="primary" @click="handleSavePassword">{{ $t("views.teacher.profile.update") }}</el-button></el-form-item>
        </el-form>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { reactive } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
const { t } = useI18n();
const profile = reactive({ name: "李文静", email: "liwenjing@kewen.edu.cn", phone: "138****1001", gender: "female", age: 32, bio: "就业指导中心教师，负责计算机方向学生升学就业咨询。" });
const password = reactive({ old: "", new: "", confirm: "" });
const handleSaveBasic = () => ElMessage.success(t("views.teacher.profile.saved"));
const handleSavePassword = () => { if (!password.old || !password.new || !password.confirm) return ElMessage.warning(t("views.teacher.profile.pwdValidate")); if (password.new !== password.confirm) return ElMessage.warning(t("views.teacher.profile.pwdMismatch")); ElMessage.success(t("views.teacher.profile.pwdUpdated")); password.old = ""; password.new = ""; password.confirm = ""; };
</script>

<style lang="scss" scoped>
.tp-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.tp-layout { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; align-items: start; }
.tp-section { padding: 18px 22px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; h3 { margin: 0 0 16px; font-size: 16px; font-weight: 600; } }
@media (max-width: 900px) { .tp-layout { grid-template-columns: 1fr; } }
</style>