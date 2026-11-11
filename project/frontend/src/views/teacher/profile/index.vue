<template>
  <div class="me-page" v-loading="loading">
    <!-- 顶部身份卡 -->
    <section class="hero-card">
      <div class="hero-left">
        <div class="ava">{{ initial }}</div>
        <div class="hero-info">
          <div class="hero-name-row">
            <h2>{{ profile.display_name || profile.username }}</h2>
            <span v-for="r in profile.roles" :key="r" class="role-badge">{{ roleLabel(r) }}</span>
          </div>
          <p class="hero-sub">{{ heroEmail }}</p>
        </div>
      </div>
      <button type="button" class="primary-btn" :disabled="saving" @click="saveProfile">
        <el-icon><CircleCheck /></el-icon>
        {{ $t("views.portal.profile.saveAll") }}
      </button>
    </section>

    <div class="me-grid">
      <!-- 左列：账户概览 -->
      <aside class="col-side">
        <div class="me-card">
          <h3 class="card-title">{{ $t("views.portal.profile.overview") }}</h3>
          <div class="ov-row">
            <span class="ov-label"><el-icon><Calendar /></el-icon>{{ $t("views.portal.profile.registeredAt") }}</span>
            <b>{{ fmtDate(profile.created_at) }}</b>
          </div>
          <div class="ov-row">
            <span class="ov-label"><el-icon><Promotion /></el-icon>{{ $t("views.portal.profile.accountRole") }}</span>
            <b>{{ roleText }}</b>
          </div>
          <div class="ov-row">
            <span class="ov-label"><el-icon><Clock /></el-icon>{{ $t("views.portal.profile.accountStatus") }}</span>
            <b>{{ $t("views.portal.profile.statusNormal") }}</b>
          </div>
        </div>

        <!-- 去向审核概览（保留教师端工作入口） -->
        <div class="me-card">
          <h3 class="card-title">{{ $t("views.teacher.profile.destTitle") }}</h3>
          <div class="ov-row">
            <span class="ov-label">{{ $t("views.teacher.profile.destPending", { n: dest.pending }) }}</span>
            <b class="warn">{{ dest.pending }}</b>
          </div>
          <div class="ov-row">
            <span class="ov-label">{{ $t("views.teacher.profile.destConfirmed", { n: dest.confirmed }) }}</span>
            <b class="ok">{{ dest.confirmed }}</b>
          </div>
          <router-link class="go" to="/teacher/students">{{ $t("views.teacher.profile.goReview") }} →</router-link>
        </div>
      </aside>

      <!-- 右列：标签页 -->
      <section class="me-card main">
        <el-tabs v-model="tab" class="me-tabs">
          <!-- 基本资料 -->
          <el-tab-pane :label="$t('views.portal.profile.tabProfile')" name="info">
            <el-form :model="form" label-position="top" class="form-grid">
              <el-form-item :label="$t('views.portal.profile.coreAccount')">
                <el-input :model-value="profile.username" disabled :placeholder="profile.username" />
              </el-form-item>
              <el-form-item required :label="$t('views.portal.profile.displayName')">
                <el-input v-model="form.display_name" maxlength="60" show-word-limit />
              </el-form-item>
              <el-form-item :label="$t('views.portal.profile.email')">
                <el-input v-model="form.email" :placeholder="$t('views.portal.profile.emailPh')" maxlength="120" />
              </el-form-item>
              <el-form-item :label="$t('views.portal.profile.phone')">
                <el-input v-model="form.phone" :placeholder="$t('views.portal.profile.phonePh')" maxlength="20" />
              </el-form-item>
              <el-form-item :label="$t('views.portal.profile.gender')">
                <el-select v-model="form.gender" class="full" clearable>
                  <el-option value="male" :label="$t('views.portal.profile.male')" />
                  <el-option value="female" :label="$t('views.portal.profile.female')" />
                  <el-option value="secret" :label="$t('views.portal.profile.secret')" />
                </el-select>
              </el-form-item>
              <el-form-item :label="$t('views.portal.profile.age')">
                <el-input-number v-model="form.age" :min="10" :max="80" class="full" />
              </el-form-item>
              <el-form-item :label="$t('views.portal.profile.bioSign')" class="span-2">
                <el-input v-model="form.bio" type="textarea" :rows="3" maxlength="500" show-word-limit :placeholder="$t('views.portal.profile.bioPh')" />
              </el-form-item>
            </el-form>
          </el-tab-pane>

          <!-- 账户安全 -->
          <el-tab-pane :label="$t('views.portal.profile.tabSecurity')" name="security">
            <el-form label-position="top" class="form-grid narrow">
              <el-form-item :label="$t('views.portal.profile.oldPwd')">
                <el-input v-model="pwd.old" type="password" show-password autocomplete="current-password" />
              </el-form-item>
              <el-form-item :label="$t('views.portal.profile.newPwd')">
                <el-input v-model="pwd.next" type="password" show-password autocomplete="new-password" />
              </el-form-item>
              <el-form-item :label="$t('views.portal.profile.confirmPwd')">
                <el-input v-model="pwd.confirm" type="password" show-password autocomplete="new-password" />
              </el-form-item>
            </el-form>
            <div class="pane-foot">
              <span class="pane-note">{{ $t("views.portal.profile.savePwdTip") }}</span>
              <button type="button" class="primary-btn" :disabled="savingPwd" @click="savePassword">
                {{ $t("views.portal.profile.update") }}
              </button>
            </div>
          </el-tab-pane>
        </el-tabs>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Calendar, CircleCheck, Clock, Promotion } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import {
  changePasswordApi,
  getProfileApi,
  updateProfileApi,
  type UserProfile
} from "@/api/profile/index.ts";
import { getTeacherDestinationsApi } from "@/api/destination.ts";
import useUserStore from "@/stores/modules/user.ts";

const { t } = useI18n();
const userStore = useUserStore();

const loading = ref(false);
const saving = ref(false);
const savingPwd = ref(false);
const tab = ref<string>("info");

const profile = reactive<UserProfile>({
  id: "",
  username: "",
  display_name: "",
  student_no: null,
  school_id: null,
  campus_id: null,
  college: null,
  major: null,
  grade: null,
  class_name: null,
  gpa: null,
  goal_direction: null,
  skill_tags: [],
  email: null,
  phone: null,
  gender: null,
  age: null,
  bio: null,
  created_at: null,
  roles: []
});

const form = reactive<{ display_name: string; email: string; phone: string; gender: string; age: number | undefined; bio: string }>({
  display_name: "",
  email: "",
  phone: "",
  gender: "",
  age: undefined,
  bio: ""
});

const pwd = reactive({ old: "", next: "", confirm: "" });

const dest = reactive({ pending: 0, confirmed: 0 });

const initial = computed(() => (profile.display_name || profile.username || "?").charAt(0).toUpperCase());
const heroEmail = computed(() => profile.email || "");

const roleLabel = (r: string) =>
  ({
    student: t("views.portal.profile.roleStudent"),
    teacher: t("views.portal.profile.roleTeacher"),
    admin: t("views.portal.profile.roleAdmin")
  })[r] ?? t("views.portal.profile.roleOther");

const roleText = computed(() => (profile.roles.length ? profile.roles.map(roleLabel).join(" / ") : "—"));
const fmtDate = (iso: string | null) => (iso ? iso.slice(0, 10) : "—");

const loadProfile = async () => {
  try {
    const p = await getProfileApi();
    Object.assign(profile, p);
    form.display_name = profile.display_name ?? "";
    form.email = profile.email ?? "";
    form.phone = profile.phone ?? "";
    form.gender = profile.gender ?? "";
    form.age = profile.age ?? undefined;
    form.bio = profile.bio ?? "";
  } catch {
    /* 拦截器已提示 */
  }
};

const loadDest = async () => {
  try {
    const res = await getTeacherDestinationsApi();
    dest.pending = res.summary?.pending ?? 0;
    dest.confirmed = (res.items ?? []).filter((x) => x.status === "confirmed").length;
  } catch {
    dest.pending = 0;
    dest.confirmed = 0;
  }
};

const saveProfile = async () => {
  if (!form.display_name.trim()) {
    ElMessage.warning(t("views.portal.profile.nameRequired"));
    return;
  }
  saving.value = true;
  try {
    const res = await updateProfileApi({
      display_name: form.display_name,
      email: form.email,
      phone: form.phone,
      gender: form.gender,
      age: form.age,
      bio: form.bio
    });
    profile.email = res.email;
    profile.phone = res.phone;
    profile.gender = res.gender;
    profile.age = res.age;
    profile.bio = res.bio;
    profile.display_name = form.display_name;
    userStore.setDisplayName(form.display_name);
    ElMessage.success(t("views.portal.profile.basicSaved"));
  } catch {
    /* 拦截器已提示 */
  } finally {
    saving.value = false;
  }
};

const savePassword = async () => {
  if (!pwd.old || !pwd.next || !pwd.confirm) {
    ElMessage.warning(t("views.portal.profile.pwdValidate"));
    return;
  }
  if (pwd.next !== pwd.confirm) {
    ElMessage.warning(t("views.portal.profile.pwdMismatch"));
    return;
  }
  savingPwd.value = true;
  try {
    await changePasswordApi(pwd.old, pwd.next);
    ElMessage.success(t("views.portal.profile.pwdUpdated"));
    pwd.old = "";
    pwd.next = "";
    pwd.confirm = "";
  } catch {
    /* 拦截器已提示 */
  } finally {
    savingPwd.value = false;
  }
};

onMounted(async () => {
  loading.value = true;
  await Promise.all([loadProfile(), loadDest()]);
  loading.value = false;
});
</script>

<style lang="scss" scoped>
.me-page { display: flex; flex-direction: column; gap: 14px; }

/* 顶部身份卡 */
.hero-card {
  display: flex; align-items: center; justify-content: space-between; gap: 16px;
  padding: 22px 24px; border-radius: 18px;
  background: var(--el-bg-color); border: 1px solid var(--el-border-color-lighter);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.03);
}
.hero-left { display: flex; align-items: center; gap: 18px; min-width: 0; }
.ava {
  width: 76px; height: 76px; border-radius: 50%; flex-shrink: 0;
  display: flex; align-items: center; justify-content: center;
  font-size: 28px; font-weight: 600; color: #fff;
  background: linear-gradient(135deg, #7ed0c0, #38b2ac 55%, #2c8f8a);
  box-shadow: 0 6px 18px color-mix(in srgb, #38b2ac 30%, transparent);
}
.hero-info { min-width: 0; }
.hero-name-row { display: flex; align-items: center; gap: 10px; flex-wrap: wrap;
  h2 { margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.3px; color: var(--el-text-color-primary); } }
.role-badge {
  padding: 2px 10px; border-radius: 999px; font-size: 12px; font-weight: 600;
  background: color-mix(in srgb, var(--el-color-warning) 12%, transparent);
  color: var(--el-color-warning);
}
.hero-sub { margin: 8px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }

.primary-btn {
  display: inline-flex; align-items: center; gap: 6px;
  height: 38px; padding: 0 20px; border: none; border-radius: 12px; font-size: 13.5px; cursor: pointer;
  background: var(--el-color-primary); color: #fff; transition: all 0.18s ease; white-space: nowrap;
  box-shadow: 0 2px 10px color-mix(in srgb, var(--el-color-primary) 30%, transparent);
  &:hover { filter: brightness(1.06); transform: translateY(-1px); }
  &:disabled { opacity: 0.6; cursor: not-allowed; transform: none; }
}
.plain-btn {
  height: 36px; padding: 0 20px; border: 1px solid var(--el-border-color); border-radius: 12px;
  background: var(--el-bg-color); color: var(--el-text-color-regular); font-size: 13.5px; cursor: pointer;
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
}

/* 布局 */
.me-grid { display: grid; grid-template-columns: 300px minmax(0, 1fr); gap: 14px; align-items: start; }
.me-card {
  background: var(--el-bg-color); border: 1px solid var(--el-border-color-lighter); border-radius: 18px;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.03);
}
.col-side { display: flex; flex-direction: column; gap: 14px; }
.card-title { margin: 0 0 12px; font-size: 14px; font-weight: 650; color: var(--el-text-color-primary); }
.col-side .me-card { padding: 18px; }

.ov-row {
  display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 6px 0; font-size: 13px;
  .ov-label { display: inline-flex; align-items: center; gap: 7px; color: var(--el-text-color-secondary);
    .el-icon { font-size: 14px; color: var(--el-text-color-placeholder); } }
  b { font-weight: 600; color: var(--el-text-color-primary); }
  b.ok { color: var(--el-color-success); }
  b.warn { color: var(--el-color-warning); }
}
.go { display: inline-block; margin-top: 10px; font-size: 12.5px; color: var(--el-color-primary); text-decoration: none; &:hover { text-decoration: underline; } }

/* 右列 */
.main { padding: 6px 22px 18px; min-height: 480px; }
.me-tabs :deep(.el-tabs__header) { margin-bottom: 18px; }
.me-tabs :deep(.el-tabs__item) { font-size: 14.5px; }
.form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0 20px; max-width: 760px; }
.form-grid.narrow { grid-template-columns: 1fr; max-width: 360px; }
.span-2 { grid-column: 1 / -1; }
.pane-foot { display: flex; align-items: center; gap: 12px; margin-top: 6px; }
.pane-note { font-size: 11.5px; color: var(--el-text-color-secondary); }
.full { width: 100%; }

@media (max-width: 960px) {
  .me-grid { grid-template-columns: 1fr; }
  .form-grid { grid-template-columns: 1fr; }
  .hero-card { flex-direction: column; align-items: flex-start; }
}
</style>
