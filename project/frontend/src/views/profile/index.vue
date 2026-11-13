<template>
  <div class="me-page" v-loading="loading">
    <!-- 顶部身份卡 -->
    <section class="hero-card">
      <div class="hero-left">
        <button type="button" class="ava-edit" :title="$t('views.portal.avatar.title')" @click="pickerOpen = true">
          <UserAvatar :name="initial" :avatar-url="profile.avatar_url ?? ''" :size="72" />
          <span class="ava-hint"><el-icon><Plus /></el-icon>{{ $t("views.portal.avatar.change") }}</span>
        </button>
        <div class="hero-info">
          <div class="hero-name-row">
            <h2>{{ profile.display_name || profile.username || $t("views.portal.profile.noName") }}</h2>
            <span v-for="r in profile.roles" :key="r" class="role-badge">{{ roleLabel(r) }}</span>
          </div>
          <p class="hero-sub">
            <template v-if="profile.student_no">学号 {{ profile.student_no }}</template>
            <template v-if="heroEmail"> · {{ heroEmail }}</template>
          </p>
          <!-- 归属关系一眼可见：班级 · 专业 · 我的老师 -->
          <div v-if="profile.roles.includes('student')" class="hero-chips">
            <span v-if="profile.class_name" class="chip">{{ profile.class_name }}</span>
            <span v-if="profile.major" class="chip">{{ profile.major }}</span>
            <span v-if="profile.grade" class="chip">{{ profile.grade }}</span>
            <span class="chip teacher">
              {{ profile.advisor_name ? `指导老师 ${profile.advisor_name}` : "尚未分配指导老师" }}
            </span>
            <button v-if="profile.advisor_name" type="button" class="chip link" @click="goConsult">
              咨询老师
            </button>
          </div>
        </div>
      </div>
      <button type="button" class="primary-btn" :disabled="saving" @click="saveProfile">
        <el-icon><CircleCheck /></el-icon>
        {{ $t("views.portal.profile.saveAll") }}
      </button>
    </section>

    <!-- 头像库窗口：内置头像 / 上传裁剪 / 恢复默认 -->
    <AvatarPicker
      v-model:visible="pickerOpen"
      :display-name="profile.display_name || profile.username || initial"
      :current-url="profile.avatar_url ?? ''"
      @updated="onAvatarUpdated"
    />

    <div class="me-grid">
      <!-- 左列：账户概览 + 学籍档案 -->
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

        <div class="me-card">
          <h3 class="card-title">{{ $t("views.portal.profile.studentFile") }}</h3>
          <div class="ov-row">
            <span class="ov-label">{{ $t("views.portal.profile.status") }}</span>
            <span class="state-badge" :class="{ done: fileCompleted }">
              {{ fileCompleted ? $t("views.portal.profile.fileCompleted") : $t("views.portal.profile.fileEmpty") }}
            </span>
          </div>
          <div class="ov-row">
            <span class="ov-label">{{ $t("views.portal.profile.advisor") }}</span>
            <b>{{ profile.advisor_name || $t("views.portal.profile.advisorNone") }}</b>
          </div>
          <p class="file-line">
            {{ fileCompleted
              ? $t("views.portal.profile.fileRegistered", { info: [profile.major, profile.grade].filter(Boolean).join("·") })
              : $t("views.portal.profile.fileNotRegistered") }}
          </p>
          <button type="button" class="file-btn" @click="openFileDrawer">
            {{ $t("views.portal.profile.viewEditFile") }}
          </button>
        </div>
      </aside>

      <!-- 右列：标签页 -->
      <section class="me-card main">
        <el-tabs v-model="tab" class="me-tabs" @tab-change="onTabChange">
          <!-- 基本资料 -->
          <el-tab-pane :label="$t('views.portal.profile.tabProfile')" name="info">
            <el-form ref="formRef" :model="form" label-position="top" class="form-grid">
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
                <el-input-number v-model="form.age" :min="10" :max="80" class="full" :placeholder="$t('views.portal.profile.agePh')" />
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

          <!-- 我的收藏 -->
          <el-tab-pane :label="$t('views.portal.profile.tabFavorites')" name="fav">
            <div class="pane-tip-line">{{ $t("views.portal.profile.favCount", { n: favorites.length }) }}</div>
            <div v-if="favorites.length" class="fav-grid">
              <router-link v-for="f in favorites" :key="f.id" class="fav-card" :to="`/schools/${f.id}`">
                <span class="fav-name">{{ f.name }}</span>
                <span class="fav-meta">{{ [f.province, f.city].filter(Boolean).join(" · ") || "—" }}</span>
                <span class="fav-tag">{{ f.level }}</span>
              </router-link>
            </div>
            <div v-else class="pane-empty">
              <p>{{ $t("views.portal.profile.favEmpty") }}</p>
              <router-link class="link-btn" to="/schools">{{ $t("views.portal.profile.goSchools") }} →</router-link>
            </div>
          </el-tab-pane>

          <!-- 对话历史 -->
          <el-tab-pane :label="$t('views.portal.profile.tabChats')" name="chats">
            <ul v-if="chats.length" class="row-list">
              <li v-for="c in chats" :key="c.id">
                <span class="row-main">{{ c.title }}</span>
                <span class="row-meta">{{ $t("views.portal.profile.chatMsgs", { n: c.message_count }) }}</span>
                <span class="row-time">{{ fmtTime(c.last_time) }}</span>
              </li>
            </ul>
            <div v-else class="pane-empty"><p>{{ $t("views.portal.profile.chatsEmpty") }}</p></div>
          </el-tab-pane>

          <!-- 反馈记录 -->
          <el-tab-pane :label="$t('views.portal.profile.tabFeedback')" name="feedback">
            <ul v-if="feedbacks.length" class="row-list">
              <li v-for="f in feedbacks" :key="f.id">
                <span class="rate" :class="f.rating === 'like' ? 'up' : 'down'">
                  {{ f.rating === "like" ? $t("views.portal.profile.ratingLike") : $t("views.portal.profile.ratingDislike") }}
                </span>
                <div class="row-body">
                  <span class="row-main">{{ f.question }}</span>
                  <span v-if="f.remark" class="row-desc">{{ f.remark }}</span>
                </div>
                <span class="row-time">{{ fmtTime(f.time) }}</span>
              </li>
            </ul>
            <div v-else class="pane-empty"><p>{{ $t("views.portal.profile.feedbackEmpty") }}</p></div>
          </el-tab-pane>
        </el-tabs>
      </section>
    </div>

    <!-- 学籍档案抽屉 -->
    <el-drawer v-model="fileDrawer" size="560px" class="file-drawer" :with-header="false">
      <div class="drawer-body">
        <div class="drawer-head">
          <div class="drawer-title-row">
            <h3>{{ $t("views.portal.profile.fileDrawerTitle") }}</h3>
            <span class="state-badge" :class="{ done: fileCompleted }">
              {{ fileCompleted ? $t("views.portal.profile.fileCompleted") : $t("views.portal.profile.fileEmpty") }}
            </span>
          </div>
          <p class="drawer-desc">{{ $t("views.portal.profile.fileDrawerDesc") }}</p>
        </div>

        <el-form :model="fileForm" label-position="top" class="file-form">
          <div class="form-grid">
            <el-form-item required :label="$t('views.portal.profile.studentNo')">
              <el-input v-model="fileForm.student_no" maxlength="32" />
            </el-form-item>
            <el-form-item required :label="$t('views.portal.profile.gradeLabel')">
              <el-select v-model="fileForm.grade" class="full" filterable allow-create default-first-option>
                <el-option v-for="g in gradeOptions" :key="g" :value="g" :label="g" />
              </el-select>
            </el-form-item>
            <el-form-item :label="$t('views.portal.profile.classLabel')">
              <el-select
                v-model="fileForm.class_name"
                class="full"
                filterable
                allow-create
                default-first-option
                clearable
                :placeholder="$t('views.portal.profile.classPh')"
              >
                <el-option v-for="c in classOptions" :key="c" :value="c" :label="c" />
              </el-select>
            </el-form-item>
            <el-form-item required :label="$t('views.portal.profile.majorLabel')">
              <el-select
                v-model="fileForm.major"
                class="full"
                filterable
                allow-create
                default-first-option
                clearable
                :placeholder="$t('views.portal.profile.majorLabel')"
              >
                <el-option v-for="m in majorOptions" :key="m" :value="m" :label="m" />
              </el-select>
            </el-form-item>
            <el-form-item :label="$t('views.portal.profile.gpaLabel')">
              <el-input-number
                v-model="fileForm.gpa"
                :min="0"
                :max="5"
                :precision="2"
                :step="0.1"
                :controls="false"
                class="full gpa-input"
                :placeholder="$t('views.portal.profile.gpaPh')"
              />
            </el-form-item>
            <el-form-item class="span-2" required :label="$t('views.portal.profile.targetDirection')">
              <el-radio-group v-model="fileForm.goal_direction" class="dir-group">
                <el-radio-button value="employ">{{ $t("views.portal.profile.dirEmploy") }}</el-radio-button>
                <el-radio-button value="kaoyan">{{ $t("views.portal.profile.dirKaoyan") }}</el-radio-button>
                <el-radio-button value="baoyan">{{ $t("views.portal.profile.dirBaoyan") }}</el-radio-button>
                <el-radio-button value="abroad">{{ $t("views.portal.profile.dirAbroad") }}</el-radio-button>
                <el-radio-button value="undecided">{{ $t("views.portal.profile.dirUndecided") }}</el-radio-button>
              </el-radio-group>
            </el-form-item>
            <el-form-item class="span-2" :label="$t('views.portal.profile.skillTags')">
              <el-select
                v-model="fileForm.skill_tags"
                class="full"
                multiple
                filterable
                :loading="skillsLoading"
                :placeholder="$t('views.portal.profile.skillPh')"
                :no-data-text="$t('views.portal.profile.skillNoData')"
              >
                <el-option v-for="s in skillOptions" :key="s.slug" :value="s.slug" :label="s.name" />
              </el-select>
              <p class="skill-hint">{{ $t("views.portal.profile.skillSelected", { n: fileForm.skill_tags.length }) }}</p>
            </el-form-item>
          </div>
          <p class="dict-hint">年级 / 班级 / 专业取自标签字典，可直接输入新值，保存后自动入库并同步给教师端与管理端。</p>
        </el-form>

        <div class="drawer-foot">
          <button type="button" class="plain-btn" @click="fileDrawer = false">
            {{ $t("common.btn.cancel") }}
          </button>
          <button type="button" class="primary-btn" :disabled="savingFile" @click="saveFile">
            {{ $t("views.portal.profile.saveFile") }}
          </button>
        </div>
      </div>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import { Calendar, CircleCheck, Clock, Plus, Promotion } from "@element-plus/icons-vue";
import type { FormInstance } from "element-plus";
import { ElMessage } from "element-plus";
import {
  changePasswordApi,
  getChatHistoryApi,
  getFeedbackListApi,
  getProfileApi,
  updateProfileApi,
  type ChatSession,
  type FeedbackItem,
  type UserProfile
} from "@/api/profile/index.ts";
import { institutionApi, type InstitutionSummary } from "@/api/school.ts";
import { tagApi } from "@/api/tag.ts";
import UserAvatar from "@/components/user/UserAvatar.vue";
import AvatarPicker from "@/components/user/AvatarPicker.vue";
import useUserStore from "@/stores/modules/user.ts";

const { t } = useI18n();
const router = useRouter();
/** 从档案直接去「咨询消息」给指导老师发消息 */
const goConsult = () => void router.push("/consult");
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
  college: null,
  major: null,
  grade: null,
  class_name: null,
  gpa: null,
  goal_direction: null,
  skill_tags: [],
  advisor_name: null,
  avatar_url: null,
  email: null,
  phone: null,
  gender: null,
  age: null,
  bio: null,
  created_at: null,
  roles: []
});

/* ---- 头像库窗口 ---- */
const pickerOpen = ref(false);

/** 头像更新：同步回个人中心与全局 store（顶栏即时刷新） */
const onAvatarUpdated = (url: string) => {
  profile.avatar_url = url || null;
  userStore.setAvatarUrl(url);
};

const formRef = ref<FormInstance>();
const form = reactive<{ display_name: string; email: string; phone: string; gender: string; age: number | undefined; bio: string }>({
  display_name: "",
  email: "",
  phone: "",
  gender: "",
  age: undefined,
  bio: ""
});

const pwd = reactive({ old: "", next: "", confirm: "" });

const favorites = ref<InstitutionSummary[]>([]);
const chats = ref<ChatSession[]>([]);
const feedbacks = ref<FeedbackItem[]>([]);

/* ---- 学籍档案抽屉 ---- */
const fileDrawer = ref(false);
const savingFile = ref(false);
const skillsLoading = ref(false);
const skillOptions = ref<Array<{ slug: string; name: string }>>([]);

const fileForm = reactive<{
  student_no: string;
  grade: string;
  class_name: string;
  major: string;
  gpa: number | undefined;
  goal_direction: string;
  skill_tags: string[];
}>({
  student_no: "",
  grade: "",
  class_name: "",
  major: "",
  gpa: undefined,
  goal_direction: "",
  skill_tags: []
});

/** 年级下拉：标签字典优先，未配置时回落到 2019 级起 10 届 */
const dictGrade = ref<string[]>([]);
const dictClass = ref<string[]>([]);
const dictMajor = ref<string[]>([]);

const gradeOptions = computed(() => {
  const fallback = Array.from({ length: 10 }, (_, i) => `${2019 + i}级`);
  const merged = new Set([...dictGrade.value, ...fallback]);
  return [...merged].sort((a, b) => b.localeCompare(a));
});
const classOptions = computed(() => dictClass.value);
const majorOptions = computed(() => dictMajor.value);

/** 拉取学籍标签字典（年级 / 班级 / 专业）——三端共用同一份数据 */
const loadFileDictionaries = async () => {
  try {
    const [g, c, m] = await Promise.all([
      tagApi.list(false, "grade"),
      tagApi.list(false, "class"),
      tagApi.list(false, "major")
    ]);
    dictGrade.value = g.map((t) => t.name);
    dictClass.value = c.map((t) => t.name);
    dictMajor.value = m.map((t) => t.name);
  } catch {
    dictGrade.value = [];
    dictClass.value = [];
    dictMajor.value = [];
  }
};

const initial = computed(() => (profile.display_name || profile.username || "?").charAt(0).toUpperCase());
const heroEmail = computed(() => profile.email || profile.username || "");
const fileCompleted = computed(() => Boolean(profile.student_no && profile.major && profile.grade));

const roleLabel = (r: string) =>
  ({
    student: t("views.portal.profile.roleStudent"),
    teacher: t("views.portal.profile.roleTeacher"),
    admin: t("views.portal.profile.roleAdmin")
  })[r] ?? t("views.portal.profile.roleOther");

const roleText = computed(() => (profile.roles.length ? profile.roles.map(roleLabel).join(" / ") : "—"));

const fmtDate = (iso: string | null) => (iso ? iso.slice(0, 10) : "—");
const fmtTime = (iso: string) => (iso ? iso.slice(0, 16).replace("T", " ") : "");

const fillForm = () => {
  form.display_name = profile.display_name ?? "";
  form.email = profile.email ?? "";
  form.phone = profile.phone ?? "";
  form.gender = profile.gender ?? "";
  form.age = profile.age ?? undefined;
  form.bio = profile.bio ?? "";
};

const loadProfile = async () => {
  try {
    const p = await getProfileApi();
    Object.assign(profile, p);
    fillForm();
  } catch {
    /* 拦截器已提示 */
  }
};

const loadSkillOptions = async () => {
  skillsLoading.value = true;
  try {
    const tags = await tagApi.list(false, "skill");
    skillOptions.value = tags.map((t) => ({ slug: t.slug, name: t.name }));
  } catch {
    skillOptions.value = [];
  } finally {
    skillsLoading.value = false;
  }
};

const onTabChange = async (key: string | number) => {
  const k = String(key);
  if (key === "fav" && !favorites.value.length) {
    try {
      favorites.value = (await institutionApi.favorites()) ?? [];
    } catch {
      favorites.value = [];
    }
  }
  if (key === "chats" && !chats.value.length) {
    try {
      chats.value = await getChatHistoryApi();
    } catch {
      chats.value = [];
    }
  }
  if (key === "feedback" && !feedbacks.value.length) {
    try {
      feedbacks.value = await getFeedbackListApi();
    } catch {
      feedbacks.value = [];
    }
  }
};

/** 「保存全部更改」= 保存基本资料表单 */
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

const openFileDrawer = () => {
  fileForm.student_no = profile.student_no ?? "";
  fileForm.grade = profile.grade ?? "";
  fileForm.class_name = profile.class_name ?? "";
  fileForm.major = profile.major ?? "";
  fileForm.gpa = profile.gpa ? Number(profile.gpa) : undefined;
  fileForm.goal_direction = profile.goal_direction ?? "undecided";
  fileForm.skill_tags = [...(profile.skill_tags ?? [])];
  if (!skillOptions.value.length) loadSkillOptions();
  if (!dictGrade.value.length) loadFileDictionaries();
  fileDrawer.value = true;
};

const saveFile = async () => {
  if (!fileForm.student_no.trim()) {
    ElMessage.warning(t("views.portal.profile.studentNoRequired"));
    return;
  }
  if (!fileForm.grade.trim() || !fileForm.major.trim()) {
    ElMessage.warning(t("views.portal.profile.fileRequired"));
    return;
  }
  savingFile.value = true;
  try {
    const res = await updateProfileApi({
      student_no: fileForm.student_no.trim(),
      grade: fileForm.grade.trim(),
      class_name: fileForm.class_name.trim(),
      major: fileForm.major.trim(),
      gpa: fileForm.gpa === undefined || fileForm.gpa === null ? "" : String(fileForm.gpa),
      goal_direction: fileForm.goal_direction,
      skill_tags: [...fileForm.skill_tags]
    });
    profile.student_no = res.student_no ?? profile.student_no;
    profile.grade = res.grade ?? null;
    profile.class_name = res.class_name ?? null;
    profile.major = res.major ?? null;
    profile.gpa = res.gpa ?? null;
    profile.goal_direction = res.goal_direction ?? null;
    profile.skill_tags = res.skill_tags ?? [];
    ElMessage.success(t("views.portal.profile.fileSaved"));
    fileDrawer.value = false;
  } catch {
    /* 拦截器已提示 */
  } finally {
    savingFile.value = false;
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
  await Promise.all([loadProfile(), loadSkillOptions()]);
  loading.value = false;
});
</script>

<style lang="scss" scoped>
.me-page { display: flex; flex-direction: column; gap: 14px; min-height: calc(100vh - 88px); }

/* 顶部身份卡 */
.hero-card {
  display: flex; align-items: center; justify-content: space-between; gap: 16px;
  padding: 22px 24px; border-radius: 18px;
  background: var(--el-bg-color); border: 1px solid var(--el-border-color-lighter);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.03);
}
.hero-left { display: flex; align-items: center; gap: 18px; min-width: 0; }
/* 头像 + 更换入口：悬停浮现「更换头像」提示 */
.ava-edit {
  position: relative;
  flex-shrink: 0;
  padding: 0;
  border: none;
  border-radius: 50%;
  background: transparent;
  cursor: pointer;
  line-height: 0;
}
.ava-hint {
  position: absolute;
  left: 50%;
  bottom: -4px;
  transform: translateX(-50%);
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 3px 9px;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  background: color-mix(in srgb, var(--el-bg-color) 82%, transparent);
  backdrop-filter: saturate(180%) blur(10px);
  box-shadow: 0 4px 12px -6px rgba(16, 24, 40, 0.28);
  color: var(--el-text-color-primary);
  font-size: 11px;
  font-weight: 500;
  line-height: 1.4;
  opacity: 0;
  transition: opacity 0.18s ease;
  pointer-events: none;
  white-space: nowrap;
}
.ava-hint .el-icon { font-size: 11px; }
.ava-edit:hover .ava-hint,
.ava-edit:focus-visible .ava-hint { opacity: 1; }
.hero-info { min-width: 0; }
.hero-name-row { display: flex; align-items: center; gap: 10px; flex-wrap: wrap;
  h2 { margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.3px; color: var(--el-text-color-primary); } }
.role-badge {
  padding: 2px 10px; border-radius: 999px; font-size: 12px; font-weight: 600;
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  color: var(--el-color-primary);
}
.hero-sub { margin: 8px 0 0; font-size: 13px; color: var(--el-text-color-secondary); font-variant-numeric: tabular-nums; }
.hero-chips { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
.chip {
  display: inline-flex; align-items: center; height: 24px; padding: 0 10px; border-radius: 999px;
  font-size: 12px; color: var(--el-text-color-regular);
  background: color-mix(in srgb, var(--el-fill-color-light) 70%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent);
  &.teacher { color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent);
    background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); }
  &.link { cursor: pointer; font: inherit; font-size: 12px; color: var(--el-color-primary);
    background: transparent; &:hover { border-color: var(--el-color-primary); } }
}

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
  transition: all 0.18s ease;
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
}

/* 布局：栅格撑满剩余视口高度，消除底部空白 */
.me-grid { display: grid; grid-template-columns: 300px minmax(0, 1fr); gap: 14px; flex: 1; min-height: 0; }
.me-card {
  background: var(--el-bg-color); border: 1px solid var(--el-border-color-lighter); border-radius: 18px;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.03);
}
.col-side { display: flex; flex-direction: column; gap: 14px; min-height: 0; }
.col-side .me-card:last-child { flex: 1 1 auto; }
.card-title { margin: 0 0 12px; font-size: 14px; font-weight: 650; color: var(--el-text-color-primary); }
.col-side .me-card { padding: 18px; }

.ov-row {
  display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 6px 0; font-size: 13px;
  .ov-label { display: inline-flex; align-items: center; gap: 7px; color: var(--el-text-color-secondary);
    .el-icon { font-size: 14px; color: var(--el-text-color-placeholder); } }
  b { font-weight: 600; color: var(--el-text-color-primary); }
}
.state-badge {
  padding: 2px 10px; border-radius: 8px; font-size: 11.5px; font-weight: 600;
  background: var(--el-fill-color-light); color: var(--el-text-color-secondary);
  &.done { background: color-mix(in srgb, var(--el-color-success) 12%, transparent); color: var(--el-color-success); }
}
.file-line { margin: 10px 0 12px; font-size: 12.5px; color: var(--el-text-color-secondary); }
.file-btn {
  width: 100%; height: 38px; border: none; border-radius: 10px; font-size: 13px; font-weight: 600; cursor: pointer;
  background: color-mix(in srgb, var(--el-color-primary) 9%, transparent); color: var(--el-color-primary);
  transition: all 0.18s ease;
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 16%, transparent); }
}

/* 右列 */
.main { padding: 6px 22px 18px; min-height: 480px; }
.me-tabs :deep(.el-tabs__header) { margin-bottom: 18px; }
.me-tabs :deep(.el-tabs__item) { font-size: 14.5px; }
.form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0 20px; max-width: 760px; }
.form-grid.narrow { grid-template-columns: 1fr; max-width: 360px; }
.span-2 { grid-column: 1 / -1; }
.pane-foot { display: flex; align-items: center; gap: 12px; margin-top: 6px; }
.pane-note { font-size: 11.5px; color: var(--el-text-color-secondary); }
.pane-tip-line { font-size: 12.5px; color: var(--el-text-color-secondary); margin-bottom: 12px; }

.fav-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 10px; }
.fav-card {
  display: flex; flex-direction: column; gap: 4px; padding: 12px 14px; border-radius: 12px; text-decoration: none;
  border: 1px solid var(--el-border-color-lighter); background: var(--el-fill-color-blank); transition: all 0.18s ease;
  &:hover { border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent); box-shadow: 0 6px 18px rgba(0, 0, 0, 0.06); transform: translateY(-2px); }
  .fav-name { font-size: 13.5px; font-weight: 600; color: var(--el-text-color-primary); }
  .fav-meta { font-size: 11.5px; color: var(--el-text-color-secondary); }
  .fav-tag { font-size: 11px; color: var(--el-color-primary); }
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
.pane-empty {
  padding: 40px 0; text-align: center;
  p { margin: 0 0 10px; font-size: 13px; color: var(--el-text-color-secondary); }
}
.link-btn { font-size: 13px; color: var(--el-color-primary); text-decoration: none; &:hover { text-decoration: underline; } }
.full { width: 100%; }

/* 抽屉 */
.drawer-body { display: flex; flex-direction: column; height: 100%; padding: 4px 6px 0; }
.drawer-head {
  padding-bottom: 14px; border-bottom: 1px solid var(--el-border-color-lighter);
  .drawer-title-row { display: flex; align-items: center; gap: 10px;
    h3 { margin: 0; font-size: 18px; font-weight: 700; color: var(--el-text-color-primary); } }
  .drawer-desc { margin: 8px 0 0; font-size: 12.5px; color: var(--el-text-color-secondary); }
}
.file-form { flex: 1; overflow-y: auto; padding-top: 14px; }
.gpa-input :deep(.el-input__inner) { text-align: center; }
.dir-group { display: flex; flex-wrap: wrap; gap: 0;
  :deep(.el-radio-button__inner) { min-width: 72px; } }
.skill-hint { margin: 8px 0 0; font-size: 12px; color: var(--el-text-color-secondary); }
.dict-hint { margin: 4px 2px 0; font-size: 12px; line-height: 1.6; color: var(--el-text-color-secondary); }
.drawer-foot {
  display: flex; justify-content: flex-end; gap: 12px;
  padding: 14px 0 4px; border-top: 1px solid var(--el-border-color-lighter);
  .primary-btn, .plain-btn { height: 40px; }
}

@media (max-width: 960px) {
  .me-grid { grid-template-columns: 1fr; }
  .form-grid { grid-template-columns: 1fr; }
  .hero-card { flex-direction: column; align-items: flex-start; }
}
</style>
