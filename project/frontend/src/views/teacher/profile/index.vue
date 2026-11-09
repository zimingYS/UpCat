<template>
  <div class="me-page" v-loading="loading">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.teacher.profile.title") }}</h1>
        <p class="board-sub">{{ $t("views.teacher.profile.subtitle") }}</p>
      </div>
    </header>

    <div class="me-grid">
      <aside class="me-card side">
        <div class="side-top">
          <div class="ava">{{ initial }}</div>
          <h2>{{ profile.display_name || profile.username }}</h2>
          <p class="me-sub">{{ profile.username }}</p>
          <div class="role-tags">
            <span v-for="r in profile.roles" :key="r" class="role-tag">{{ roleLabel(r) }}</span>
          </div>
          <p v-if="metaLine" class="meta-line">{{ metaLine }}</p>
        </div>

        <nav class="me-nav">
          <button
            v-for="m in MENUS"
            :key="m.key"
            type="button"
            class="nav-item"
            :class="{ active: tab === m.key }"
            @click="switchTab(m.key)"
          >
            <el-icon><component :is="m.icon" /></el-icon>
            <span>{{ $t(m.label) }}</span>
          </button>
        </nav>

        <div class="overview">
          <p class="ov-title">{{ $t("views.portal.profile.overview") }}</p>
          <div class="ov-row">
            <span>{{ $t("views.portal.profile.registeredAt") }}</span>
            <b>{{ fmtDate(profile.created_at) }}</b>
          </div>
          <div class="ov-row">
            <span>{{ $t("views.portal.profile.accountRole") }}</span>
            <b>{{ roleText }}</b>
          </div>
          <div class="ov-row">
            <span>{{ $t("views.portal.profile.accountStatus") }}</span>
            <b class="ok"><i class="dot" />{{ $t("views.portal.profile.statusNormal") }}</b>
          </div>

          <p class="ov-title m-t">{{ $t("views.teacher.profile.destTitle") }}</p>
          <div class="ov-row">
            <span>{{ $t("views.teacher.profile.destPending", { n: dest.pending }) }}</span>
            <b class="warn">{{ dest.pending }}</b>
          </div>
          <div class="ov-row">
            <span>{{ $t("views.teacher.profile.destConfirmed", { n: dest.confirmed }) }}</span>
            <b class="ok">{{ dest.confirmed }}</b>
          </div>
          <router-link class="go" to="/teacher/students">{{ $t("views.teacher.profile.goReview") }} →</router-link>
        </div>
      </aside>

      <section class="me-card main">
        <div v-show="tab === 'info'" class="pane">
          <div class="pane-head">
            <h3>{{ $t("views.portal.profile.basic") }}</h3>
            <span class="pane-tip">{{ $t("views.teacher.profile.title") }}</span>
          </div>
          <el-form :model="form" label-position="top" class="form-grid">
            <el-form-item :label="$t('views.portal.profile.name')">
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
              <el-input-number v-model="form.age" :min="10" :max="80" controls-position="right" class="full" />
            </el-form-item>
            <el-form-item :label="$t('views.portal.profile.bio')" class="span-2">
              <el-input v-model="form.bio" type="textarea" :rows="3" maxlength="500" show-word-limit :placeholder="$t('views.portal.profile.bioPh')" />
            </el-form-item>
          </el-form>
          <div class="pane-foot">
            <button type="button" class="primary-btn" :disabled="saving" @click="saveProfile">
              {{ $t("common.btn.save") }}
            </button>
          </div>
        </div>

        <div v-show="tab === 'security'" class="pane">
          <div class="pane-head">
            <h3>{{ $t("views.portal.profile.security") }}</h3>
            <span class="pane-tip">{{ $t("views.portal.profile.pwdTip") }}</span>
          </div>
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
        </div>

      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, markRaw, onMounted, reactive, ref } from "vue";
import { useI18n } from "vue-i18n";
import { Lock, User } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import {
  changePasswordApi,
  getProfileApi,
  updateProfileApi,
  type UserProfile
} from "@/api/profile/index.ts";
import { getTeacherDestinationsApi } from "@/api/destination.ts";

const { t } = useI18n();

const MENUS = [
  { key: "info", label: "views.portal.profile.tabProfile", icon: markRaw(User) },
  { key: "security", label: "views.portal.profile.tabSecurity", icon: markRaw(Lock) }
] as const;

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
const metaLine = computed(() => [profile.college, profile.major].filter(Boolean).join(" · "));

const roleLabel = (r: string) =>
  ({
    student: t("views.portal.profile.roleStudent"),
    teacher: t("views.portal.profile.roleTeacher"),
    admin: t("views.portal.profile.roleAdmin")
  })[r] ?? t("views.portal.profile.roleOther");

const roleText = computed(() => (profile.roles.length ? profile.roles.map(roleLabel).join(" / ") : "—"));
const fmtDate = (iso: string | null) => (iso ? iso.slice(0, 10) : "—");
const fmtTime = (iso: string) => (iso ? iso.slice(0, 16).replace("T", " ") : "");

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

const switchTab = (key: string) => {
  tab.value = key;
};

const saveProfile = async () => {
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
.board-head {
  h1 { font-size: 22px; font-weight: 700; margin: 0; letter-spacing: -0.3px; color: var(--el-text-color-primary); }
  .board-sub { margin: 5px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
}

.me-grid { display: grid; grid-template-columns: 296px minmax(0, 1fr); gap: 14px; align-items: start; }
.me-card {
  background: var(--el-bg-color); border: 1px solid var(--el-border-color-lighter); border-radius: 18px;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.03);
}

.side { padding: 20px 18px 16px; position: sticky; top: 12px; }
.side-top {
  display: flex; flex-direction: column; align-items: center; text-align: center; gap: 6px;
  padding-bottom: 16px; border-bottom: 1px solid var(--el-border-color-lighter);
  h2 { margin: 6px 0 0; font-size: 17px; font-weight: 650; letter-spacing: -0.2px; color: var(--el-text-color-primary); }
  .me-sub { margin: 0; font-size: 12px; color: var(--el-text-color-secondary); }
  .meta-line { margin: 2px 0 0; font-size: 11.5px; color: var(--el-text-color-secondary); }
}
.ava {
  width: 64px; height: 64px; border-radius: 50%; display: flex; align-items: center; justify-content: center;
  font-size: 24px; font-weight: 600; color: #fff;
  background: linear-gradient(135deg, #7ed0c0, #38b2ac 55%, #2c8f8a);
  box-shadow: 0 6px 18px color-mix(in srgb, #38b2ac 30%, transparent);
}
.role-tags { display: flex; gap: 6px; flex-wrap: wrap; justify-content: center; }
.role-tag { padding: 1px 9px; border-radius: 999px; font-size: 11px; background: var(--el-fill-color-light); color: var(--el-text-color-regular); }

.me-nav { display: flex; flex-direction: column; gap: 2px; padding: 12px 0; border-bottom: 1px solid var(--el-border-color-lighter); }
.nav-item {
  display: flex; align-items: center; gap: 9px; height: 36px; padding: 0 11px; border: none; border-radius: 10px;
  background: transparent; color: var(--el-text-color-regular); font-size: 13px; cursor: pointer; text-align: left;
  transition: all 0.16s ease;
  &:hover { background: var(--el-fill-color-light); }
  &.active { background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); color: var(--el-color-primary); font-weight: 600; }
}

.overview { padding-top: 14px; }
.ov-title { margin: 0 0 8px; font-size: 12px; font-weight: 600; color: var(--el-text-color-secondary); letter-spacing: 0.3px; &.m-t { margin-top: 16px; } }
.ov-row {
  display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 4px 0; font-size: 12px;
  span { color: var(--el-text-color-secondary); }
  b { font-weight: 600; color: var(--el-text-color-regular); display: inline-flex; align-items: center; gap: 5px; }
  b.ok { color: var(--el-color-success); }
  b.warn { color: var(--el-color-warning); }
  .dot { width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
}
.go { display: inline-block; margin-top: 10px; font-size: 12px; color: var(--el-color-primary); text-decoration: none; &:hover { text-decoration: underline; } }

.main { padding: 18px 20px 16px; min-height: 420px; }
.pane-head {
  display: flex; align-items: baseline; justify-content: space-between; gap: 10px; margin-bottom: 14px;
  h3 { margin: 0; font-size: 15px; font-weight: 650; color: var(--el-text-color-primary); }
  .pane-tip { font-size: 12px; color: var(--el-text-color-secondary); }
}
.form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0 16px; max-width: 720px; }
.form-grid.narrow { grid-template-columns: 1fr; max-width: 360px; }
.span-2 { grid-column: 1 / -1; }
.pane-foot { display: flex; align-items: center; gap: 12px; margin-top: 4px; }
.pane-note { font-size: 11.5px; color: var(--el-text-color-secondary); }
.primary-btn {
  height: 32px; padding: 0 18px; border: none; border-radius: 10px; font-size: 13px; cursor: pointer;
  background: var(--el-color-primary); color: #fff; transition: all 0.18s ease;
  box-shadow: 0 2px 8px color-mix(in srgb, var(--el-color-primary) 28%, transparent);
  &:hover { filter: brightness(1.06); transform: translateY(-1px); }
  &:disabled { opacity: 0.6; cursor: not-allowed; transform: none; }
}

.row-list {
  list-style: none; margin: 0; padding: 0;
  li {
    display: flex; align-items: center; gap: 12px; padding: 11px 0;
    border-bottom: 1px solid var(--el-border-color-lighter);
    &:last-child { border-bottom: none; }
  }
  .row-main { flex: 1; font-size: 13px; color: var(--el-text-color-regular); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row-body { flex: 1; display: flex; flex-direction: column; gap: 3px; min-width: 0; }
  .row-desc { font-size: 11.5px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row-meta { font-size: 11.5px; color: var(--el-text-color-secondary); white-space: nowrap; }
  .row-time { font-size: 11.5px; color: var(--el-text-color-placeholder); white-space: nowrap; font-variant-numeric: tabular-nums; }
}
.rate {
  padding: 2px 9px; border-radius: 7px; font-size: 11px; font-weight: 600; white-space: nowrap;
  &.up { background: color-mix(in srgb, var(--el-color-success) 14%, transparent); color: #4d9a3a; }
  &.down { background: color-mix(in srgb, var(--el-color-danger) 12%, transparent); color: #d9534f; }
}
.pane-empty { padding: 40px 0; text-align: center; p { margin: 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.full { width: 100%; }

@media (max-width: 960px) {
  .me-grid { grid-template-columns: 1fr; }
  .side { position: static; }
  .form-grid { grid-template-columns: 1fr; }
}
</style>
