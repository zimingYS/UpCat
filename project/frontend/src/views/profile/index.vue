<template>
  <div class="p-16px">
    <!-- 用户信息卡片 -->
    <el-card shadow="never" class="profile-card" v-loading="loading">
      <div class="flex flex-items-center gap-24px flex-wrap-wrap">
        <el-avatar :size="72">{{ profile.display_name?.charAt(0) }}</el-avatar>
        <div class="flex-1">
          <h2 class="profile-name">{{ profile.display_name }}</h2>
          <div class="flex flex-wrap-wrap gap-24px m-t-8px">
            <span class="profile-meta">{{ $t('views.profile.label.studentNo') }}{{ profile.student_no }}</span>
            <span class="profile-meta">{{ schoolName }}</span>
            <span class="profile-meta">{{ profile.college }}</span>
            <span class="profile-meta">{{ profile.major }}</span>
            <span class="profile-meta">{{ profile.grade }}</span>
          </div>
        </div>
      </div>
    </el-card>

    <!-- 详情 Tabs -->
    <el-card shadow="never" class="profile-card m-t-16px">
      <el-tabs v-model="activeTab" @tab-change="loadTabData">
        <!-- 基本资料 -->
        <el-tab-pane :label="$t('views.profile.tab.basic')" name="info">
          <el-form
            ref="formRef"
            :model="form"
            :rules="rules"
            label-width="80px"
            class="m-t-8px"
            style="max-width: 480px"
          >
            <el-form-item :label="$t('views.profile.form.nickname')" prop="nickname">
              <el-input v-model="form.nickname" :placeholder="$t('views.profile.placeholder.nickname')" />
            </el-form-item>
            <el-form-item>
              <el-button type="primary" :loading="saving" @click="handleSave">{{ $t('common.btn.save') }}</el-button>
            </el-form-item>
          </el-form>
        </el-tab-pane>

        <!-- 我的课程 -->
        <el-tab-pane :label="$t('views.profile.tab.courses')" name="course">
          <el-table :data="courses" v-loading="tabLoading" stripe style="width: 100%">
            <el-table-column type="index" :label="$t('views.profile.table.course.index')" width="70" />
            <el-table-column prop="name" :label="$t('views.profile.table.course.name')" min-width="160" />
            <el-table-column prop="teacher" :label="$t('views.profile.table.course.teacher')" width="120" />
            <el-table-column prop="credit" :label="$t('views.profile.table.course.credit')" width="80" />
            <el-table-column prop="classroom" :label="$t('views.profile.table.course.location')" width="120" />
            <el-table-column prop="schedule" :label="$t('views.profile.table.course.time')" min-width="180" />
            <template #empty><el-empty :description="$t('views.profile.empty.noCourse')" /></template>
          </el-table>
        </el-tab-pane>

        <!-- 我的工单 -->
        <el-tab-pane :label="$t('views.profile.tab.tickets')" name="ticket">
          <el-table :data="tickets" v-loading="tabLoading" stripe style="width: 100%">
            <el-table-column prop="id" :label="$t('views.profile.table.ticket.ticketNo')" width="160" />
            <el-table-column prop="title" :label="$t('views.profile.table.ticket.title')" min-width="160" show-overflow-tooltip />
            <el-table-column prop="type" :label="$t('views.profile.table.ticket.type')" width="120" />
            <el-table-column :label="$t('views.profile.table.ticket.status')" width="100">
              <template #default="{ row }">
                <el-tag :type="ticketStatusType(row.status)" effect="light">{{ row.status }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="created_at" :label="$t('views.profile.table.ticket.createdAt')" width="170" />
            <template #empty><el-empty :description="$t('views.profile.empty.noTicket')" /></template>
          </el-table>
        </el-tab-pane>

        <!-- 对话历史 -->
        <el-tab-pane :label="$t('views.profile.tab.chats')" name="chat">
          <el-table :data="chats" v-loading="tabLoading" stripe style="width: 100%">
            <el-table-column type="index" :label="$t('views.profile.table.chat.index')" width="70" />
            <el-table-column prop="title" :label="$t('views.profile.table.chat.topic')" min-width="200" show-overflow-tooltip />
            <el-table-column prop="message_count" :label="$t('views.profile.table.chat.msgCount')" width="100" />
            <el-table-column prop="last_time" :label="$t('views.profile.table.chat.lastTime')" width="170" />
            <template #empty><el-empty :description="$t('views.profile.empty.noChat')" /></template>
          </el-table>
        </el-tab-pane>

        <!-- 反馈记录 -->
        <el-tab-pane :label="$t('views.profile.tab.feedback')" name="feedback">
          <el-table :data="feedbacks" v-loading="tabLoading" stripe style="width: 100%">
            <el-table-column type="index" :label="$t('views.profile.table.feedback.index')" width="70" />
            <el-table-column prop="question" :label="$t('views.profile.table.feedback.question')" min-width="200" show-overflow-tooltip />
            <el-table-column :label="$t('views.profile.table.feedback.rating')" width="100">
              <template #default="{ row }">
                <el-tag :type="feedbackRatingType(row.rating)" effect="light">{{ row.rating }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="remark" :label="$t('views.profile.table.feedback.remark')" min-width="160" show-overflow-tooltip />
            <el-table-column prop="time" :label="$t('views.profile.table.feedback.time')" width="170" />
            <template #empty><el-empty :description="$t('views.profile.empty.noFeedback')" /></template>
          </el-table>
        </el-tab-pane>
      </el-tabs>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import type { FormInstance, FormRules } from "element-plus";
import { ElMessage } from "element-plus";
import {
  getProfileApi,
  updateProfileApi,
  getMyCoursesApi,
  getMyTicketsApi,
  getChatHistoryApi,
  getFeedbackListApi,
  type UserProfile,
  type MyCourse,
  type MyTicket,
  type ChatSession,
  type FeedbackItem
} from "@/api/profile/index.ts";
import { getDashboardApi } from "@/api/home/index.ts";

const { t } = useI18n();
const loading = ref(false);
const tabLoading = ref(false);
const saving = ref(false);
const activeTab = ref("info");

const profile = reactive<UserProfile>({
  id: "",
  username: "",
  display_name: "",
  student_no: "",
  school_id: "",
  campus_id: "",
  college: "",
  major: "",
  grade: "",
  roles: []
});
/** 学校名不在 /me 响应中，由 /me/dashboard 的 profile.school_name 提供 */
const schoolName = ref("");

const form = reactive({ nickname: "" });
const formRef = ref<FormInstance>();
const rules: FormRules = {
  nickname: [{ required: true, message: t('views.profile.msg.reqNickname'), trigger: "blur" }]
};

const courses = ref<MyCourse[]>([]);
const tickets = ref<MyTicket[]>([]);
const chats = ref<ChatSession[]>([]);
const feedbacks = ref<FeedbackItem[]>([]);

const ticketStatusType = (s: string): "info" | "warning" | "success" => {
  if (s === "已完成") return "success";
  if (s === "处理中") return "warning";
  return "info";
};

const feedbackRatingType = (r: string): "success" | "warning" | "danger" => {
  if (r === "满意") return "success";
  if (r === "一般") return "warning";
  return "danger";
};

const loadProfile = async () => {
  loading.value = true;
  try {
    const [p, d] = await Promise.all([getProfileApi(), getDashboardApi()]);
    Object.assign(profile, p);
    schoolName.value = d.profile?.school_name ?? "";
    form.nickname = p.display_name;
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || t('views.profile.msg.loadFail'));
  } finally {
    loading.value = false;
  }
};

const loadTabData = async () => {
  tabLoading.value = true;
  try {
    if (activeTab.value === "course" && !courses.value.length) courses.value = await getMyCoursesApi();
    if (activeTab.value === "ticket" && !tickets.value.length) tickets.value = await getMyTicketsApi();
    if (activeTab.value === "chat" && !chats.value.length) chats.value = await getChatHistoryApi();
    if (activeTab.value === "feedback" && !feedbacks.value.length) feedbacks.value = await getFeedbackListApi();
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || t('views.profile.msg.loadDataFail'));
  } finally {
    tabLoading.value = false;
  }
};

const handleSave = async () => {
  if (!formRef.value) return;
  await formRef.value.validate(async (valid) => {
    if (!valid) return;
    saving.value = true;
    try {
      // 后端 PATCH /me 未实现（显式 404）；手机/邮箱字段后端无对应模型，暂不提交
      await updateProfileApi({ display_name: form.nickname });
      profile.display_name = form.nickname;
      ElMessage.success(t('views.profile.msg.saveSuccess'));
    } catch (e: unknown) {
      ElMessage.error((e instanceof Error && e.message) || t('views.profile.msg.saveFail'));
    } finally {
      saving.value = false;
    }
  });
};

onMounted(loadProfile);
</script>

<style lang="scss" scoped>
.profile-card { border-radius: 10px; }
.profile-name { font-size: 20px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); }
.profile-meta { font-size: 13px; color: var(--el-text-color-secondary); }
</style>