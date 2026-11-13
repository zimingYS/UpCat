<template>
  <div class="admin-shell">
    <AdminHero :title="$t('views.portal.consult.title')" :subtitle="$t('views.portal.consult.subtitle')">
      <template #actions>
        <el-button type="primary" :icon="Plus" @click="openCreate">{{ $t("views.portal.consult.newChat") }}</el-button>
      </template>
      <template #stats>
        <AdminStat :value="sessions.length" label="会话总数" />
        <AdminStat :value="openCount" label="进行中" tone="primary" />
      </template>
      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <span class="hero-count">共 {{ filteredSessions.length }} 位老师</span>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-input v-model="searchKey" class="admin-field" style="width: 240px" :placeholder="$t('views.portal.consult.search')" :prefix-icon="Search" clearable />
        </div>
      </template>
    </AdminHero>

    <div class="cs-layout">
      <!-- 左侧：会话列表（真实数据 GET /chat/sessions） -->
      <aside class="cs-list" v-loading="listLoading">
        <div v-if="filteredSessions.length === 0 && !listLoading" class="cs-list-empty">
          {{ $t("views.portal.consult.noSessions") }}
        </div>
        <button
          v-for="c in filteredSessions"
          :key="c.id"
          type="button"
          class="cs-item"
          :class="{ active: activeId === c.id }"
          @click="selectSession(c.id)"
        >
          <UserAvatar :name="c.teacher_name" :avatar-url="c.teacher_avatar || ''" :size="40" />
          <div class="cs-item-body">
            <div class="cs-item-head">
              <span class="cs-name">{{ c.teacher_name }}</span>
              <span class="cs-time">{{ formatChatTime(c.last_message_at) }}</span>
            </div>
            <div class="cs-item-foot">
              <span class="cs-preview">{{ c.last_message_preview || c.subject }}</span>
              <span v-if="c.unread" class="cs-badge">{{ c.unread }}</span>
            </div>
          </div>
        </button>
      </aside>

      <!-- 右侧：聊天窗口 -->
      <section class="cs-chat" v-loading="messageLoading">
        <template v-if="activeSession">
          <header class="cs-chat-head">
            <UserAvatar :name="activeSession.teacher_name" :avatar-url="activeSession.teacher_avatar || ''" :size="34" />
            <div class="cs-head-main">
              <h3>{{ activeSession.teacher_name }}</h3>
              <p>{{ activeSession.subject }} · {{ statusText(activeSession.status) }}</p>
            </div>
            <el-button
              v-if="activeSession.status === 'open'"
              text
              type="danger"
              size="small"
              @click="handleClose"
            >
              {{ $t("views.portal.consult.close") }}
            </el-button>
          </header>
          <div class="cs-chat-body" ref="chatBodyRef">
            <div v-if="messages.length === 0" class="cs-empty-inline">
              {{ $t("views.portal.consult.sayHello") }}
            </div>
            <div
              v-for="msg in messages"
              :key="msg.id"
              class="cs-bubble-wrap"
              :class="{ mine: isMine(msg) }"
            >
              <UserAvatar :name="msg.sender_name" :avatar-url="msg.sender_avatar || ''" :size="30" />
              <div class="cs-bubble-body">
                <div class="cs-bubble">{{ msg.body }}</div>
                <span class="cs-bubble-time">{{ formatChatTime(msg.created_at) }}</span>
              </div>
            </div>
          </div>
          <footer v-if="activeSession.status === 'open'" class="cs-chat-input">
            <el-input
              v-model="draft"
              type="textarea"
              :rows="2"
              resize="none"
              :placeholder="$t('views.portal.consult.inputPlaceholder')"
              @keydown.enter.exact.prevent="handleSend"
            />
            <el-button type="primary" :loading="sending" :disabled="!draft.trim()" @click="handleSend">
              {{ $t("views.portal.consult.send") }}
            </el-button>
          </footer>
          <div v-else class="cs-closed">{{ $t("views.portal.consult.closed") }}</div>
        </template>
        <div v-else class="cs-empty">{{ $t("views.portal.consult.empty") }}</div>
      </section>
    </div>

    <!-- 发起咨询：选教师 + 主题 -->
    <el-dialog v-model="createVisible" :title="$t('views.portal.consult.newChat')" width="420px">
      <el-form label-position="top">
        <el-form-item :label="$t('views.portal.consult.selectTeacher')">
          <el-select v-model="teacherId" style="width: 100%" :placeholder="$t('views.portal.consult.selectTeacher')" filterable>
            <el-option-group v-if="advisorTeacher" label="我的指导老师">
              <el-option :label="advisorTeacher.name" :value="advisorTeacher.id">
                <span class="opt-name">{{ advisorTeacher.name }}</span>
                <span class="opt-tag">指导老师</span>
              </el-option>
            </el-option-group>
            <el-option-group :label="advisorTeacher ? '其他教师' : '可选教师'">
              <el-option v-for="item in otherTeachers" :key="item.id" :label="item.name" :value="item.id" />
            </el-option-group>
          </el-select>
          <p class="pick-hint">可以向任意教师发起咨询；指导老师会同步看到你的学籍与去向记录。</p>
        </el-form-item>
        <el-form-item :label="$t('views.portal.consult.subject')">
          <el-input
            v-model="subjectInput"
            maxlength="60"
            show-word-limit
            :placeholder="$t('views.portal.consult.subjectPlaceholder')"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="createVisible = false">{{ $t("views.portal.consult.cancel") }}</el-button>
        <el-button type="primary" :disabled="!teacherId" :loading="creating" @click="handleCreate">
          {{ $t("views.portal.consult.start") }}
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { Search, Plus } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { formatChatTime, useConsultChat } from "@/composables/useConsultChat.ts";
import UserAvatar from "@/components/user/UserAvatar.vue";

const { t } = useI18n();

const {
  sessions,
  teachers,
  activeId,
  activeSession,
  messages,
  draft,
  listLoading,
  messageLoading,
  sending,
  isMine,
  init,
  loadTeachers,
  selectSession,
  send,
  createSession,
  closeSession
} = useConsultChat();

const searchKey = ref("");
const chatBodyRef = ref<HTMLDivElement>();
const createVisible = ref(false);
const creating = ref(false);
const teacherId = ref("");
const subjectInput = ref("");

const openCount = computed(() => sessions.value.filter((item) => item.status === "open").length);

/** 指导老师置顶，其他教师平铺（是否可咨询非导师：允许，但会标注来源） */
const advisorTeacher = computed(() => teachers.value.find((t) => t.is_advisor) ?? null);
const otherTeachers = computed(() => teachers.value.filter((t) => !t.is_advisor));


const filteredSessions = computed(() => {
  if (!searchKey.value) return sessions.value;
  const key = searchKey.value.toLowerCase();
  return sessions.value.filter(
    (item) =>
      item.teacher_name.toLowerCase().includes(key) ||
      item.subject.toLowerCase().includes(key) ||
      item.last_message_preview.toLowerCase().includes(key)
  );
});

const statusText = (status: string): string =>
  status === "open" ? t("views.portal.consult.statusOpen") : t("views.portal.consult.statusClosed");

const scrollToBottom = () => {
  nextTick(() => {
    if (chatBodyRef.value) chatBodyRef.value.scrollTop = chatBodyRef.value.scrollHeight;
  });
};

const handleSend = async () => {
  await send();
  scrollToBottom();
};

const openCreate = async () => {
  teacherId.value = "";
  subjectInput.value = "";
  createVisible.value = true;
  if (teachers.value.length === 0) await loadTeachers();
};

const handleCreate = async () => {
  if (!teacherId.value) return;
  creating.value = true;
  const ok = await createSession(teacherId.value, subjectInput.value.trim() || undefined);
  creating.value = false;
  if (ok) {
    createVisible.value = false;
    scrollToBottom();
  }
};

const handleClose = async () => {
  try {
    await ElMessageBox.confirm(
      t("views.portal.consult.closeConfirm"),
      t("views.portal.consult.close"),
      { type: "warning", confirmButtonText: t("views.portal.consult.confirm"), cancelButtonText: t("views.portal.consult.cancel") }
    );
  } catch {
    return;
  }
  if (await closeSession()) {
    ElMessage.success(t("views.portal.consult.closed"));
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
.cs-layout { flex: 1; min-height: 0; display: grid; grid-template-columns: 280px minmax(0, 1fr); gap: 12px; }

.cs-list {
  display: flex; flex-direction: column; gap: 4px; padding: 10px; min-height: 0; overflow-y: auto;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.cs-list-empty { padding: 24px 8px; text-align: center; font-size: 12px; line-height: 1.7; color: var(--el-text-color-secondary); }
.cs-item {
  display: flex; align-items: center; gap: 10px; padding: 10px; border: 1px solid transparent; border-radius: 10px;
  background: transparent; text-align: left; cursor: pointer; transition: background 0.18s;
  .cs-item-body { flex: 1; min-width: 0; }
  .cs-item-head { display: flex; justify-content: space-between; align-items: center; .cs-name { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); } .cs-time { font-size: 11px; color: var(--el-text-color-secondary); } }
  .cs-item-foot { display: flex; justify-content: space-between; align-items: center; margin-top: 2px; .cs-preview { font-size: 12px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; } .cs-badge { background: var(--el-color-danger); color: #fff; font-size: 11px; border-radius: 10px; padding: 0 6px; margin-left: 6px; } }
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); }
  &.active { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); border-color: var(--el-color-primary); }
}

.cs-chat {
  display: flex; flex-direction: column; min-height: 0; overflow: hidden;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.cs-chat-head { display: flex; align-items: center; gap: 10px; padding: 12px 16px; border-bottom: 1px solid var(--el-border-color-lighter); .cs-head-main { flex: 1; min-width: 0; } h3 { margin: 0; font-size: 15px; font-weight: 600; } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } }
.opt-name { margin-right: 8px; }
.opt-tag { font-size: 11px; color: var(--el-color-primary); }
.pick-hint { margin: 6px 0 0; font-size: 12px; line-height: 1.5; color: var(--el-text-color-secondary); }
.cs-chat-body { flex: 1; overflow-y: auto; padding: 16px; display: flex; flex-direction: column; gap: 12px; }
.cs-empty-inline { margin: auto; font-size: 13px; color: var(--el-text-color-secondary); }
.cs-bubble-wrap { display: flex; align-items: flex-start; gap: 8px; .cs-bubble-body { display: flex; flex-direction: column; gap: 4px; max-width: 70%; } .cs-bubble { padding: 8px 12px; border-radius: 12px 12px 12px 4px; background: var(--el-fill-color-light); font-size: 14px; line-height: 1.5; color: var(--el-text-color-primary); white-space: pre-wrap; word-break: break-word; } .cs-bubble-time { font-size: 11px; color: var(--el-text-color-secondary); } &.mine { flex-direction: row-reverse; .cs-bubble-body { align-items: flex-end; } .cs-bubble { border-radius: 12px 12px 4px 12px; background: var(--el-color-primary); color: #fff; } } }
.cs-chat-input { display: flex; gap: 8px; padding: 10px 12px; border-top: 1px solid var(--el-border-color-lighter); align-items: flex-end; .el-button { flex-shrink: 0; } }
.cs-closed { padding: 12px; text-align: center; font-size: 12px; color: var(--el-text-color-secondary); border-top: 1px solid var(--el-border-color-lighter); background: var(--el-fill-color-lighter); }
.cs-empty { flex: 1; display: flex; align-items: center; justify-content: center; color: var(--el-text-color-secondary); font-size: 14px; }

@media (max-width: 900px) { .cs-layout { grid-template-columns: 1fr; height: auto; } }
</style>
