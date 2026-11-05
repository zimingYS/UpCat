<template>
  <div class="p-16px">
    <!-- 欢迎横幅 -->
    <div class="home-welcome">
      <h2 class="home-welcome-title">{{ $t('views.home.welcome') }}{{ userStore.loginName || $t('views.home.student') }}</h2>
      <p class="home-welcome-sub">{{ welcome.date }} · {{ welcome.semester }} · {{ welcome.week }}</p>
    </div>

    <!-- 快捷入口 -->
    <el-row :gutter="12" class="m-t-16px">
      <el-col v-for="entry in quickEntries" :key="entry.key" :xs="12" :sm="6" :md="6" :lg="6">
        <el-card class="home-quick-card" shadow="hover" @click="entry.action">
          <div class="flex flex-items-center gap-12px">
            <el-icon class="home-quick-icon" :size="24"><component :is="entry.icon" /></el-icon>
            <span class="home-quick-text">{{ entry.label }}</span>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- 数据卡片 -->
    <el-row :gutter="16" class="m-t-16px">
      <!-- 今日课表 -->
      <el-col :xs="24" :md="12" :lg="8">
        <el-card class="home-card" shadow="never" v-loading="loading">
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="home-card-title">{{ $t('views.home.card.schedule') }}</span>
              <el-link type="primary" :underline="false" @click="router.push('/profile')">{{ $t('common.btn.more') }}</el-link>
            </div>
          </template>
          <el-empty v-if="!schedule.length" :description="$t('views.home.empty.noClass')" :image-size="60" />
          <div v-else>
            <div v-for="c in schedule" :key="c.id" class="home-schedule">
              <div class="flex-1 overflow-hidden">
                <div class="home-schedule-name">{{ c.course_name }}</div>
                <div class="home-schedule-meta">{{ $t('views.home.label.section', { start: c.start_section, end: c.end_section }) }} · {{ c.classroom || "—" }} · {{ c.teacher || "—" }}</div>
              </div>
              <el-tag size="small" type="info" effect="light">{{ c.start_time }}-{{ c.end_time }}</el-tag>
            </div>
          </div>
        </el-card>
      </el-col>

      <!-- 我的待办 -->
      <el-col :xs="24" :md="12" :lg="8">
        <el-card class="home-card" shadow="never" v-loading="loading">
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="home-card-title">{{ $t('views.home.card.todo') }}</span>
              <el-link type="primary" :underline="false" @click="router.push('/todo')">{{ $t('common.btn.more') }}</el-link>
            </div>
          </template>
          <div class="home-todo-stat">
            <div class="home-todo-stat-item">
              <span class="home-todo-stat-num">{{ todoCount.checklist_pending }}</span>
              <span class="home-todo-stat-label">{{ $t('views.home.todo.uncompleted') }}</span>
            </div>
            <div class="home-todo-stat-item">
              <span class="home-todo-stat-num">{{ todoCount.ticket_pending_confirm }}</span>
              <span class="home-todo-stat-label">{{ $t('views.home.todo.pendingConfirm') }}</span>
            </div>
          </div>
        </el-card>
      </el-col>

      <!-- 报修概览 -->
      <el-col :xs="24" :md="12" :lg="8">
        <el-card class="home-card" shadow="never" v-loading="loading">
          <template #header><span class="home-card-title">{{ $t('views.home.card.repair') }}</span></template>
          <div class="home-repair">
            <div class="home-repair-item">
              <span class="home-repair-num text-[--el-color-warning]">{{ repair.pending }}</span>
              <span class="home-repair-label">{{ $t('views.home.repair.pending') }}</span>
            </div>
            <div class="home-repair-item">
              <span class="home-repair-num text-[--el-color-primary]">{{ repair.processing }}</span>
              <span class="home-repair-label">{{ $t('views.home.repair.processing') }}</span>
            </div>
            <div class="home-repair-item">
              <span class="home-repair-num text-[--el-color-success]">{{ repair.wait_confirm }}</span>
              <span class="home-repair-label">{{ $t('views.home.repair.pendingConfirm') }}</span>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- 校园通知 -->
    <el-row :gutter="16" class="m-t-16px">
      <el-col :span="24">
        <el-card class="home-card" shadow="never" v-loading="loading">
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="home-card-title">{{ $t('views.home.card.notice') }}</span>
              <el-link type="primary" :underline="false">{{ $t('common.btn.more') }}</el-link>
            </div>
          </template>
          <el-empty v-if="!notices.length" :description="$t('views.home.empty.noNotice')" :image-size="60" />
          <div v-else>
            <div v-for="n in notices" :key="n.id" class="home-notice">
              <span class="home-notice-title">{{ n.title }}</span>
              <span class="home-notice-time">{{ n.published_at }}</span>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { useRouter } from "vue-router";
import { ElMessage } from "element-plus";
import { ChatDotRound, Calendar, Tools, OfficeBuilding } from "@element-plus/icons-vue";
import useUserStore from "@/stores/modules/user.ts";
import {
  getDashboardApi,
  getWelcomeInfoApi,
  type ScheduleCourse,
  type DashboardData,
  type WelcomeInfo
} from "@/api/home/index.ts";

const { t } = useI18n();
const userStore = useUserStore();
const router = useRouter();

const loading = ref(false);
const welcome = reactive<WelcomeInfo>({ date: "", semester: "", week: "" });
const schedule = ref<ScheduleCourse[]>([]);
const todoCount = reactive({ checklist_pending: 0, ticket_pending_confirm: 0 });
const repair = reactive({ pending: 0, processing: 0, wait_confirm: 0 });
/** 公告模块未实现，后端 recent_announcements 固定为空数组，保持空状态展示 */
const notices = ref<Array<{ id: string; title: string; published_at: string }>>([]);

const quickEntries = [
  { key: "ai", label: t('views.home.quick.ai'), icon: ChatDotRound, action: () => router.push("/hall") },
  { key: "schedule", label: t('views.home.quick.schedule'), icon: Calendar, action: () => router.push("/profile") },
  { key: "repair", label: t('views.home.quick.repair'), icon: Tools, action: () => router.push("/repair") },
  { key: "hall", label: t('views.home.quick.hall'), icon: OfficeBuilding, action: () => router.push("/hall") }
];

const loadData = async () => {
  loading.value = true;
  try {
    const [w, d] = await Promise.all([getWelcomeInfoApi(), getDashboardApi()]);
    Object.assign(welcome, w);
    schedule.value = d.today_schedule ?? [];
    todoCount.checklist_pending = d.todo_summary?.incomplete_checklist_items ?? 0;
    todoCount.ticket_pending_confirm = d.repair_summary?.pending_confirmation ?? 0;
    repair.pending = d.repair_summary?.submitted ?? 0;
    repair.processing = d.repair_summary?.processing ?? 0;
    repair.wait_confirm = d.repair_summary?.pending_confirmation ?? 0;
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || t('views.home.msg.loadFail'));
  } finally {
    loading.value = false;
  }
};

onMounted(loadData);
</script>

<style lang="scss" scoped>
.home-welcome {
  border-radius: 12px;
  padding: 24px;
  color: #fff;
  background:
    linear-gradient(135deg, rgba(var(--el-color-primary-rgb), 0.92), rgba(var(--el-color-primary-rgb), 0.72)),
    radial-gradient(400px circle at 90% 10%, rgba(255, 255, 255, 0.25), transparent 70%);
}
.home-welcome-title { font-size: 22px; font-weight: 700; margin: 0; }
.home-welcome-sub { font-size: 13px; opacity: 0.9; margin: 6px 0 0; }
.home-quick-card { border-radius: 10px; cursor: pointer; }
.home-quick-icon { color: var(--el-color-primary); }
.home-quick-text { font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
.home-card { border-radius: 10px; }
.home-card-title { font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
.home-schedule {
  display: flex; align-items: center; gap: 12px;
  padding: 9px 0; border-bottom: 1px dashed var(--el-border-color-lighter);
  &:last-child { border-bottom: none; }
}
.home-schedule-name { font-size: 14px; color: var(--el-text-color-primary); }
.home-schedule-meta { font-size: 12px; color: var(--el-text-color-secondary); margin-top: 2px; }
.home-todo-stat { display: flex; gap: 32px; padding: 8px 0; }
.home-todo-stat-item { display: flex; flex-direction: column; }
.home-todo-stat-num { font-size: 28px; font-weight: 700; color: var(--el-color-primary); }
.home-todo-stat-label { font-size: 13px; color: var(--el-text-color-secondary); margin-top: 4px; }
.home-repair { display: flex; gap: 24px; padding: 8px 0; }
.home-repair-item { display: flex; flex-direction: column; flex: 1; align-items: center; }
.home-repair-num { font-size: 26px; font-weight: 700; }
.home-repair-label { font-size: 13px; color: var(--el-text-color-secondary); margin-top: 4px; }
.home-notice {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  padding: 10px 0; border-bottom: 1px dashed var(--el-border-color-lighter);
  &:last-child { border-bottom: none; }
}
.home-notice-title { font-size: 14px; color: var(--el-text-color-primary); flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.home-notice-time { font-size: 12px; color: var(--el-text-color-secondary); }
</style>