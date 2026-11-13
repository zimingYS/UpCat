<template>
  <div class="admin-shell">
    <AdminHero :title="$t('views.teacher.chat.title')" :subtitle="$t('views.teacher.chat.subtitle')">
      <template #stats>
        <AdminStat :value="sessions.length" label="会话总数" />
        <AdminStat :value="openCount" label="进行中" tone="primary" />
        <AdminStat :value="unreadCount" label="未读消息" tone="warn" />
      </template>
      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <span class="hero-count">共 {{ filteredSessions.length }} 位学生</span>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-input v-model="searchKey" class="admin-field" style="width: 240px" :placeholder="$t('views.teacher.chat.search')" :prefix-icon="Search" clearable />
        </div>
      </template>
    </AdminHero>

    <div class="tc-layout">
      <!-- 左侧：学生会话列表（真实数据 GET /chat/sessions） -->
      <aside class="tc-list" v-loading="listLoading">
        <div v-if="filteredSessions.length === 0 && !listLoading" class="tc-list-empty">
          {{ $t("views.teacher.chat.noSessions") }}
        </div>
        <button
          v-for="c in filteredSessions"
          :key="c.id"
          type="button"
          class="tc-item"
          :class="{ active: activeId === c.id }"
          @click="selectSession(c.id)"
        >
          <UserAvatar :name="c.student_name" :avatar-url="c.student_avatar || ''" :size="36" />
          <div class="tc-item-body">
            <div class="tc-item-head">
              <span class="tc-name">{{ c.student_name }}</span>
              <span class="tc-time">{{ formatChatTime(c.last_message_at) }}</span>
            </div>
            <div class="tc-item-foot">
              <span class="tc-preview">{{ c.last_message_preview || c.subject }}</span>
              <span v-if="c.unread" class="tc-badge">{{ c.unread }}</span>
            </div>
          </div>
        </button>
      </aside>

      <!-- 中间：聊天窗口 -->
      <section class="tc-chat" v-loading="messageLoading">
        <template v-if="activeSession">
          <header class="tc-chat-head">
            <UserAvatar :name="activeSession.student_name" :avatar-url="activeSession.student_avatar || ''" :size="34" />
            <div class="tc-head-main">
              <h3>{{ activeSession.student_name }}</h3>
              <p>{{ activeSession.subject }} · {{ statusText(activeSession.status) }}</p>
            </div>
            <el-button
              v-if="activeSession.status === 'open'"
              text
              type="danger"
              size="small"
              @click="handleClose"
            >
              {{ $t("views.teacher.chat.close") }}
            </el-button>
          </header>
          <div class="tc-chat-body" ref="chatBodyRef">
            <div v-if="messages.length === 0" class="tc-empty-inline">
              {{ $t("views.teacher.chat.sayHello") }}
            </div>
            <div
              v-for="msg in messages"
              :key="msg.id"
              class="tc-bubble-wrap"
              :class="{ mine: isMine(msg) }"
            >
              <UserAvatar :name="msg.sender_name" :avatar-url="msg.sender_avatar || ''" :size="30" />
              <div class="tc-bubble-body">
                <div class="tc-bubble">{{ msg.body }}</div>
                <span class="tc-bubble-time">{{ formatChatTime(msg.created_at) }}</span>
              </div>
            </div>
          </div>
          <footer v-if="activeSession.status === 'open'" class="tc-chat-input">
            <el-input
              v-model="draft"
              type="textarea"
              :rows="2"
              resize="none"
              :placeholder="$t('views.teacher.chat.inputPlaceholder')"
              @keydown.enter.exact.prevent="handleSend"
            />
            <el-button type="primary" :loading="sending" :disabled="!draft.trim()" @click="handleSend">
              {{ $t("views.teacher.chat.send") }}
            </el-button>
          </footer>
          <div v-else class="tc-closed">{{ $t("views.teacher.chat.closed") }}</div>
        </template>
        <div v-else class="tc-empty">{{ $t("views.teacher.chat.empty") }}</div>
      </section>

      <!-- 右侧：学生资料（会话接口一并返回，无需二次请求） -->
      <aside class="tc-info" v-if="activeSession">
        <h3>{{ $t("views.teacher.chat.studentInfo") }}</h3>
        <div class="tc-info-item"><span>{{ $t("views.teacher.chat.name") }}</span><span>{{ activeSession.student_name }}</span></div>
        <div class="tc-info-item"><span>{{ $t("views.teacher.chat.studentNo") }}</span><span>{{ activeSession.student_no || "—" }}</span></div>
        <div class="tc-info-item"><span>{{ $t("views.teacher.chat.grade") }}</span><span>{{ activeSession.grade || "—" }}</span></div>
        <div class="tc-info-item"><span>{{ $t("views.teacher.chat.major") }}</span><span>{{ activeSession.major || "—" }}</span></div>
        <div class="tc-info-item"><span>{{ $t("views.teacher.chat.college") }}</span><span>{{ activeSession.college || "—" }}</span></div>
        <div class="tc-info-section">
          <h4>{{ $t("views.teacher.chat.suggestion") }}</h4>
          <p>{{ activeSession.latest_review_comment || $t("views.teacher.chat.noSuggestion") }}</p>
        </div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { Search } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import { formatChatTime, useConsultChat } from "@/composables/useConsultChat.ts";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import UserAvatar from "@/components/user/UserAvatar.vue";

const { t } = useI18n();

const {
  sessions,
  activeId,
  activeSession,
  messages,
  draft,
  listLoading,
  messageLoading,
  sending,
  isMine,
  init,
  selectSession,
  send,
  closeSession
} = useConsultChat();

const searchKey = ref("");
const chatBodyRef = ref<HTMLDivElement>();

const filteredSessions = computed(() => {
  if (!searchKey.value) return sessions.value;
  const key = searchKey.value.toLowerCase();
  return sessions.value.filter(
    (item) =>
      item.student_name.toLowerCase().includes(key) ||
      item.subject.toLowerCase().includes(key) ||
      item.last_message_preview.toLowerCase().includes(key)
  );
});

const openCount = computed(() => sessions.value.filter((item) => item.status === "open").length);
const unreadCount = computed(() => sessions.value.reduce((sum, item) => sum + (item.unread || 0), 0));

const statusText = (status: string): string =>
  status === "open" ? t("views.teacher.chat.statusOpen") : t("views.teacher.chat.statusClosed");

const scrollToBottom = () => {
  nextTick(() => {
    if (chatBodyRef.value) chatBodyRef.value.scrollTop = chatBodyRef.value.scrollHeight;
  });
};

const handleSend = async () => {
  await send();
  scrollToBottom();
};

const handleClose = async () => {
  try {
    await ElMessageBox.confirm(
      t("views.teacher.chat.closeConfirm"),
      t("views.teacher.chat.close"),
      { type: "warning", confirmButtonText: t("views.teacher.chat.confirm"), cancelButtonText: t("views.teacher.chat.cancel") }
    );
  } catch {
    return;
  }
  if (await closeSession()) {
    ElMessage.success(t("views.teacher.chat.closed"));
  }
};

watch(() => messages.value.length, scrollToBottom);
watch(activeId, scrollToBottom);

onMounted(async () => {
  await init();
  scrollToBottom();
});
</script>

<style lang="scss" scoped>
.hero-count { font-size: 12px; color: var(--el-text-color-secondary); }
.tc-layout { flex: 1; min-height: 0; display: grid; grid-template-columns: 260px minmax(0, 1fr) 240px; gap: 12px; }
.tc-list {
  display: flex; flex-direction: column; gap: 4px; padding: 10px; min-height: 0; overflow-y: auto;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px);
}
.tc-list-empty { padding: 24px 8px; text-align: center; font-size: 12px; line-height: 1.7; color: var(--el-text-color-secondary); }
.tc-item { display: flex; align-items: center; gap: 8px; padding: 8px; border: 1px solid transparent; border-radius: 10px; background: transparent; text-align: left; cursor: pointer; .tc-item-body { flex: 1; min-width: 0; } .tc-item-head { display: flex; justify-content: space-between; .tc-name { font-size: 13px; font-weight: 600; } .tc-time { font-size: 11px; color: var(--el-text-color-secondary); } } .tc-item-foot { display: flex; justify-content: space-between; align-items: center; margin-top: 2px; .tc-preview { font-size: 12px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; } .tc-badge { background: var(--el-color-danger); color: #fff; font-size: 11px; border-radius: 10px; padding: 0 6px; margin-left: 4px; } } &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); } &.active { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); border-color: var(--el-color-primary); } }
.tc-chat {
  display: flex; flex-direction: column; min-height: 0; overflow: hidden;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.24);
  backdrop-filter: saturate(180%) blur(18px);
}
.tc-chat-head { display: flex; align-items: center; gap: 10px; padding: 10px 14px; border-bottom: 1px solid var(--el-border-color-lighter); .tc-head-main { flex: 1; min-width: 0; } h3 { margin: 0; font-size: 15px; font-weight: 600; } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } }
.tc-chat-body { flex: 1; overflow-y: auto; padding: 14px; display: flex; flex-direction: column; gap: 10px; }
.tc-empty-inline { margin: auto; font-size: 13px; color: var(--el-text-color-secondary); }
.tc-bubble-wrap { display: flex; align-items: flex-start; gap: 8px; .tc-bubble-body { display: flex; flex-direction: column; gap: 2px; max-width: 70%; } .tc-bubble { padding: 8px 12px; border-radius: 12px 12px 12px 4px; background: var(--el-fill-color-light); font-size: 13px; line-height: 1.5; white-space: pre-wrap; word-break: break-word; } .tc-bubble-time { font-size: 11px; color: var(--el-text-color-secondary); } &.mine { flex-direction: row-reverse; .tc-bubble-body { align-items: flex-end; } .tc-bubble { border-radius: 12px 12px 4px 12px; background: var(--el-color-primary); color: #fff; } } }
.tc-chat-input { display: flex; gap: 8px; padding: 10px; border-top: 1px solid var(--el-border-color-lighter); align-items: flex-end; .el-button { flex-shrink: 0; } }
.tc-closed { padding: 12px; text-align: center; font-size: 12px; color: var(--el-text-color-secondary); border-top: 1px solid var(--el-border-color-lighter); background: var(--el-fill-color-lighter); }
.tc-empty { flex: 1; display: flex; align-items: center; justify-content: center; font-size: 14px; color: var(--el-text-color-secondary); }
.tc-info { padding: 14px; min-height: 0; overflow-y: auto; background: color-mix(in srgb, var(--el-bg-color) 76%, transparent); border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent); border-radius: 20px; box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.24); backdrop-filter: saturate(180%) blur(18px); h3 { margin: 0 0 10px; font-size: 15px; font-weight: 600; } .tc-info-item { display: flex; justify-content: space-between; font-size: 13px; padding: 4px 0; span:first-child { color: var(--el-text-color-secondary); } } .tc-info-section { margin-top: 12px; h4 { margin: 0 0 6px; font-size: 13px; font-weight: 600; color: var(--el-text-color-secondary); } p { margin: 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); } } }
@media (max-width: 1200px) { .tc-layout { grid-template-columns: 1fr; } }
</style>
