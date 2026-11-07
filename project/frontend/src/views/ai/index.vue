<template>
  <div class="agent">
    <aside class="history">
      <header class="history-head">
        <span class="mark" aria-hidden="true"><el-icon><Opportunity /></el-icon></span>
        <div>
          <strong>{{ $t("views.ai.studio.name") }}</strong>
          <small>{{ $t("views.ai.studio.en") }}</small>
        </div>
      </header>
      <button type="button" class="new-chat" @click="createSession">
        <el-icon><Plus /></el-icon>
        <span>{{ $t("views.ai.studio.newChat") }}</span>
      </button>
      <div class="threads">
        <button
          v-for="item in sessions"
          :key="item.id"
          type="button"
          class="thread"
          :class="{ on: item.id === activeSessionId }"
          @click="switchSession(item.id)"
        >
          <b>{{ item.title }}</b>
          <small>{{ threadWhen(item) }} · {{ $t("views.ai.studio.count", { n: item.message_count }) }}</small>
        </button>
      </div>
      <footer class="history-foot">
        <el-avatar :size="32" :src="avatar">{{ displayName.slice(0, 1) }}</el-avatar>
        <div>
          <b>{{ displayName }}</b>
          <small>{{ $t("views.ai.studio.role") }}</small>
        </div>
      </footer>
      <button type="button" class="back" @click="router.push('/home')">
        <el-icon><ArrowLeft /></el-icon>
        <span>{{ $t("views.ai.studio.back") }}</span>
      </button>
    </aside>

    <section class="stage">
      <header class="stage-bar">
        <span class="mark" aria-hidden="true"><el-icon><Opportunity /></el-icon></span>
        <div class="stage-title">
          <strong>{{ $t("views.ai.studio.name") }}</strong>
          <small>{{ $t("views.ai.studio.route") }}</small>
        </div>
        <em class="state">{{ loading ? $t("views.ai.studio.busy") : $t("views.ai.studio.idle") }}</em>
      </header>

      <div v-if="!messages.length" class="hero">
        <span class="hero-mark" aria-hidden="true"><el-icon><Opportunity /></el-icon></span>
        <h1>{{ $t("views.ai.studio.name") }}</h1>
        <p>{{ $t("views.ai.studio.lead") }}</p>
        <div class="cards">
          <button v-for="prompt in prompts" :key="prompt" type="button" @click="ask(prompt)">
            <span>{{ prompt }}</span>
            <el-icon><ArrowRight /></el-icon>
          </button>
        </div>
        <p class="tags">{{ tags.join(" · ") }}</p>
        <div class="chips">
          <button v-for="prompt in prompts" :key="`chip-${prompt}`" type="button" @click="ask(prompt)">{{ prompt }}</button>
        </div>
      </div>

      <div v-else ref="threadBox" class="thread-box">
        <article v-for="msg in messages" :key="msg.id" class="bubble" :class="msg.role">
          <p>{{ msg.content }}</p>
          <div v-if="msg.pending_action && !confirmedMap[msg.id]" class="pending">
            <b>{{ msg.pending_action.summary }}</b>
            <button type="button" @click="confirmAction(msg, true)">{{ msg.pending_action.action_label }}</button>
            <button type="button" class="ghost" @click="confirmAction(msg, false)">{{ $t("button.cancel") }}</button>
          </div>
        </article>
      </div>

      <form class="composer" @submit.prevent="ask()">
        <textarea
          v-model="draft"
          :placeholder="$t('views.ai.studio.placeholder')"
          rows="2"
          @keydown="onComposerKey"
        />
        <div class="composer-bar">
          <small>{{ $t("views.ai.studio.sendHint") }}</small>
          <button type="submit" :disabled="loading || !draft.trim()">{{ $t("views.ai.studio.send") }}</button>
        </div>
      </form>
      <p class="notice">{{ $t("views.ai.studio.notice") }}</p>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import { ArrowLeft, ArrowRight, Opportunity, Plus } from "@element-plus/icons-vue";
import useUserStore from "@/stores/modules/user.ts";
import avatar from "@/assets/images/logo/UpCat.jpg";
import { formatTime, useChatSession } from "./composables/useChatSession";
import { useSseStream } from "./composables/useSseStream";

const { tm } = useI18n();
const router = useRouter();
const userStore = useUserStore();
const draft = ref("");
const threadBox = ref<HTMLElement | null>(null);
const {
  sessions,
  activeSessionId,
  messages,
  confirmedMap,
  pendingSet,
  loadSessions,
  createSession,
  switchSession,
  confirmAction
} = useChatSession();
const { loading, sendMessage } = useSseStream();

const displayName = computed(() => userStore.displayName || userStore.loginName || "student");
const asList = (key: string) => {
  const value = tm(key);
  return Array.isArray(value) ? value.map((item) => String(item)) : [];
};
const prompts = computed(() => asList("views.ai.studio.prompts"));
const tags = computed(() => asList("views.ai.studio.tags"));
const whens = computed(() => asList("views.ai.studio.when"));
const threadWhen = (item: { id: string; updated_at: string }) => {
  const match = /^s(\d+)$/.exec(item.id);
  const label = match ? whens.value[Number(match[1]) - 1] : "";
  return label || formatTime(item.updated_at);
};

const scrollToBottom = () => {
  nextTick(() => {
    if (threadBox.value) threadBox.value.scrollTop = threadBox.value.scrollHeight;
  });
};

const ask = (text?: string) => {
  const value = (text ?? draft.value).trim();
  if (!value || loading.value) return;
  draft.value = "";
  sendMessage(value, {
    messages,
    pendingSet,
    activeSessionId,
    ensureSession: createSession,
    onScroll: scrollToBottom
  });
};

const onComposerKey = (event: KeyboardEvent) => {
  if (event.key === "Enter" && !event.shiftKey) {
    event.preventDefault();
    ask();
  }
};

onMounted(async () => {
  await loadSessions();
  const titles = asList("views.ai.studio.history");
  const ages = [20 * 60000, 4 * 3600000, 86400000, 2 * 86400000, 3 * 86400000];
  const counts = [6, 4, 4, 4, 4];
  if (titles.length) {
    sessions.value = titles.map((title, index) => ({
      id: `s${index + 1}`,
      title,
      updated_at: new Date(Date.now() - (ages[index] ?? 86400000)).toISOString(),
      message_count: counts[index] ?? 4
    }));
  }
});
</script>

<style lang="scss" scoped>
.agent {
  display: grid;
  grid-template-columns: 280px minmax(0, 1fr);
  gap: 12px;
  height: calc(100vh - 88px);
  color: var(--el-text-color-primary);
}
.history, .stage {
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.history { display: flex; flex-direction: column; padding: 14px 12px 10px; min-height: 0; }
.history-head, .stage-bar, .history-foot, .back { display: flex; align-items: center; gap: 10px; }
.history-head strong, .stage-title strong { display: block; font-size: 15px; font-weight: 600; }
.history-head small, .stage-title small, .thread small, .history-foot small { display: block; color: var(--el-text-color-secondary); font-size: 12px; }
.mark, .hero-mark {
  display: grid; place-items: center; flex: none; color: #fff;
  background: var(--el-color-primary);
}
.mark { width: 32px; height: 32px; border-radius: 10px; }
.new-chat, .thread, .cards button, .chips button, .back, .composer button, .pending button {
  border: 0; cursor: pointer; font: inherit; text-align: left;
}
.new-chat {
  display: flex; align-items: center; justify-content: center; gap: 6px;
  height: 36px; margin: 14px 0 8px; border-radius: 10px;
  background: color-mix(in srgb, var(--el-color-primary) 14%, var(--el-bg-color));
  color: var(--el-color-primary); font-weight: 600;
}
.threads { flex: 1; overflow: auto; min-height: 0; }
.thread { display: block; width: 100%; padding: 10px 8px; border-radius: 10px; background: transparent; color: inherit; }
.thread.on, .thread:hover { background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); }
.thread b { display: block; font-size: 14px; font-weight: 600; line-height: 1.4; }
.history-foot { padding: 10px 4px 4px; }
.history-foot b { display: block; font-size: 14px; }
.back {
  height: 32px; padding: 0 4px; background: transparent; color: var(--el-text-color-secondary);
}
.stage { display: flex; flex-direction: column; min-width: 0; min-height: 0; padding: 8px 18px 12px; }
.stage-bar { min-height: 52px; }
.stage-title { flex: 1; }
.state {
  font-style: normal; font-size: 12px; color: var(--el-text-color-secondary);
}
.state::before { content: ""; display: inline-block; width: 6px; height: 6px; margin-right: 6px; border-radius: 50%; background: var(--el-color-primary); }
.hero { flex: 1; overflow: auto; text-align: center; padding: 28px 8% 8px; }
.hero-mark { width: 56px; height: 56px; margin: 0 auto 14px; border-radius: 16px; font-size: 26px; }
.hero h1 { margin: 0; font-size: 28px; font-weight: 600; letter-spacing: -0.02em; }
.hero p { margin: 8px auto 0; max-width: 560px; color: var(--el-text-color-secondary); font-size: 14px; line-height: 1.6; }
.cards { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-top: 22px; text-align: left; }
.cards button, .chips button {
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  color: inherit;
}
.cards button {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  min-height: 64px; padding: 12px 14px; border-radius: 12px; font-size: 14px;
}
.cards button:hover, .chips button:hover { border-color: var(--el-color-primary); }
.tags { margin-top: 16px; font-size: 12px; }
.chips { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; margin-top: 14px; }
.chips button { border-radius: 999px; padding: 6px 12px; font-size: 13px; }
.thread-box { flex: 1; overflow: auto; padding: 12px 4px; }
.bubble { max-width: 72%; margin: 8px 0; padding: 10px 12px; border-radius: 14px; }
.bubble p { margin: 0; font-size: 14px; line-height: 1.6; white-space: pre-wrap; }
.bubble.user { margin-left: auto; background: var(--el-color-primary); color: #fff; }
.bubble.assistant { background: color-mix(in srgb, var(--el-fill-color) 80%, var(--el-bg-color)); }
.pending { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px; }
.pending b { flex: 1 1 100%; font-size: 13px; }
.pending button { height: 30px; padding: 0 10px; border-radius: 8px; background: var(--el-color-primary); color: #fff; }
.pending .ghost { background: transparent; color: inherit; border: 1px solid var(--el-border-color); }
.composer { border: 1px solid var(--el-border-color); border-radius: 14px; padding: 8px 10px; background: var(--el-bg-color); }
.composer textarea {
  width: 100%; border: 0; resize: none; outline: none; background: transparent;
  color: inherit; font: inherit; font-size: 14px; line-height: 1.5;
}
.composer-bar { display: flex; align-items: center; justify-content: space-between; }
.composer-bar small { color: var(--el-text-color-secondary); }
.composer-bar button {
  height: 30px; padding: 0 12px; border-radius: 999px; background: var(--el-color-primary); color: #fff;
}
.composer-bar button:disabled { opacity: 0.45; cursor: default; }
.notice { margin: 8px 0 0; text-align: center; color: var(--el-text-color-secondary); font-size: 12px; }
.new-chat:focus-visible, .thread:focus-visible, .cards button:focus-visible, .chips button:focus-visible, .back:focus-visible, .composer button:focus-visible {
  outline: 2px solid var(--el-color-primary); outline-offset: 1px;
}
@media (max-width: 900px) { .agent { grid-template-columns: 1fr; height: auto; } .history { max-height: 320px; } }
@media (prefers-reduced-motion: reduce) { .new-chat, .thread, .cards button { transition: none; } }
</style>
