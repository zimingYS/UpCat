<template>
  <div class="p-16px">
    <!-- 用户信息卡片 -->
    <el-card shadow="never" class="profile-card" v-loading="loading">
      <div class="flex flex-items-center gap-24px flex-wrap-wrap">
        <el-avatar :size="72" :src="profile.avatar">{{ profile.name?.charAt(0) }}</el-avatar>
        <div class="flex-1">
          <h2 class="profile-name">{{ profile.name }}</h2>
          <div class="flex flex-wrap-wrap gap-24px m-t-8px">
            <span class="profile-meta">学号：{{ profile.student_no }}</span>
            <span class="profile-meta">{{ profile.school }}</span>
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
        <el-tab-pane label="基本资料" name="info">
          <el-form
            ref="formRef"
            :model="form"
            :rules="rules"
            label-width="80px"
            class="m-t-8px"
            style="max-width: 480px"
          >
            <el-form-item label="昵称" prop="nickname">
              <el-input v-model="form.nickname" placeholder="请输入昵称" />
            </el-form-item>
            <el-form-item label="手机" prop="phone">
              <el-input v-model="form.phone" placeholder="请输入手机号" />
            </el-form-item>
            <el-form-item label="邮箱" prop="email">
              <el-input v-model="form.email" placeholder="请输入邮箱" />
            </el-form-item>
            <el-form-item>
              <el-button type="primary" :loading="saving" @click="handleSave">保存</el-button>
            </el-form-item>
          </el-form>
        </el-tab-pane>

        <!-- 我的课程 -->
        <el-tab-pane label="我的课程" name="course">
          <el-table :data="courses" v-loading="tabLoading" stripe style="width: 100%">
            <el-table-column type="index" label="序号" width="70" />
            <el-table-column prop="name" label="课程名称" min-width="160" />
            <el-table-column prop="teacher" label="任课教师" width="120" />
            <el-table-column prop="credit" label="学分" width="80" />
            <el-table-column prop="classroom" label="上课地点" width="120" />
            <el-table-column prop="schedule" label="上课时间" min-width="180" />
            <template #empty><el-empty description="暂无课程" /></template>
          </el-table>
        </el-tab-pane>

        <!-- 我的工单 -->
        <el-tab-pane label="我的工单" name="ticket">
          <el-table :data="tickets" v-loading="tabLoading" stripe style="width: 100%">
            <el-table-column prop="id" label="工单号" width="160" />
            <el-table-column prop="title" label="标题" min-width="160" show-overflow-tooltip />
            <el-table-column prop="type" label="类型" width="120" />
            <el-table-column label="状态" width="100">
              <template #default="{ row }">
                <el-tag :type="ticketStatusType(row.status)" effect="light">{{ row.status }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="created_at" label="创建时间" width="170" />
            <template #empty><el-empty description="暂无工单" /></template>
          </el-table>
        </el-tab-pane>

        <!-- 对话历史 -->
        <el-tab-pane label="对话历史" name="chat">
          <el-table :data="chats" v-loading="tabLoading" stripe style="width: 100%">
            <el-table-column type="index" label="序号" width="70" />
            <el-table-column prop="title" label="会话主题" min-width="200" show-overflow-tooltip />
            <el-table-column prop="message_count" label="消息数" width="100" />
            <el-table-column prop="last_time" label="最近时间" width="170" />
            <template #empty><el-empty description="暂无对话记录" /></template>
          </el-table>
        </el-tab-pane>

        <!-- 反馈记录 -->
        <el-tab-pane label="反馈记录" name="feedback">
          <el-table :data="feedbacks" v-loading="tabLoading" stripe style="width: 100%">
            <el-table-column type="index" label="序号" width="70" />
            <el-table-column prop="question" label="问题" min-width="200" show-overflow-tooltip />
            <el-table-column label="评分" width="100">
              <template #default="{ row }">
                <el-tag :type="feedbackRatingType(row.rating)" effect="light">{{ row.rating }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="remark" label="备注" min-width="160" show-overflow-tooltip />
            <el-table-column prop="time" label="时间" width="170" />
            <template #empty><el-empty description="暂无反馈记录" /></template>
          </el-table>
        </el-tab-pane>
      </el-tabs>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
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

const loading = ref(false);
const tabLoading = ref(false);
const saving = ref(false);
const activeTab = ref("info");

const profile = reactive<UserProfile>({
  id: "",
  avatar: "",
  name: "",
  student_no: "",
  school: "",
  college: "",
  major: "",
  grade: "",
  nickname: "",
  phone: "",
  email: ""
});

const form = reactive({ nickname: "", phone: "", email: "" });
const formRef = ref<FormInstance>();
const rules: FormRules = {
  nickname: [{ required: true, message: "请输入昵称", trigger: "blur" }],
  phone: [{ pattern: /^1\d{10}$|^\d{3}\*+\d+$/, message: "请输入正确的手机号", trigger: "blur" }],
  email: [{ type: "email", message: "请输入正确的邮箱", trigger: "blur" }]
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
    const p = await getProfileApi();
    Object.assign(profile, p);
    form.nickname = p.nickname;
    form.phone = p.phone;
    form.email = p.email;
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || "加载资料失败");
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
    ElMessage.error((e instanceof Error && e.message) || "加载数据失败");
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
      await updateProfileApi({ nickname: form.nickname, phone: form.phone, email: form.email });
      profile.nickname = form.nickname;
      profile.phone = form.phone;
      profile.email = form.email;
      ElMessage.success("保存成功");
    } catch (e: unknown) {
      ElMessage.error((e instanceof Error && e.message) || "保存失败");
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