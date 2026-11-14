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
      <div class="history-tools">
        <button type="button" class="new-chat" @click="createSession">
          <el-icon><Plus /></el-icon>
          <span>{{ $t("views.ai.studio.newChat") }}</span>
        </button>
        <button
          v-if="sessions.length"
          type="button"
          class="clear-all"
          :title="$t('views.ai.studio.clearAll')"
          :aria-label="$t('views.ai.studio.clearAll')"
          :disabled="loading"
          @click="clearAllSessions"
        >
          <el-icon><Delete /></el-icon>
        </button>
      </div>
      <div class="threads">
        <div
          v-for="item in sessions"
          :key="item.id"
          class="thread"
          :class="{ on: item.id === activeSessionId }"
          role="button"
          tabindex="0"
          @click="switchSession(item.id)"
          @keydown.enter.prevent="switchSession(item.id)"
          @keydown.space.prevent="switchSession(item.id)"
        >
          <span class="thread-text">
            <b>{{ item.title }}</b>
            <small>{{ threadWhen(item) }} · {{ $t("views.ai.studio.count", { n: item.message_count }) }}</small>
          </span>
          <button
            type="button"
            class="thread-del"
            :title="$t('views.ai.studio.deleteSession')"
            :aria-label="$t('views.ai.studio.deleteSession')"
            :disabled="deletingId === item.id || loading"
            @click.stop="deleteSession(item.id)"
          >
            <el-icon :class="{ spin: deletingId === item.id }"><Delete /></el-icon>
          </button>
        </div>
        <p v-if="!sessions.length" class="thread-empty">{{ $t("views.ai.studio.empty") }}</p>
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
        <em class="state" :class="{ busy: loading }">
          {{ stateText }}
        </em>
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
        <div class="hero-meta">
          <span class="tags">{{ tags.join(" · ") }}</span>
          <button
            type="button"
            class="reroll"
            :disabled="suggestionsLoading"
            :title="$t('views.ai.studio.rerollHint')"
            @click="loadSuggestions(true)"
          >
            <el-icon :class="{ rolling: suggestionsLoading }"><RefreshRight /></el-icon>
            <span>{{ $t("views.ai.studio.reroll") }}</span>
          </button>
        </div>
        <div class="chips">
          <button v-for="prompt in chips" :key="`chip-${prompt}`" type="button" @click="ask(prompt)">{{ prompt }}</button>
        </div>
      </div>

      <div v-else ref="threadBox" class="thread-box" @scroll.passive="onThreadScroll">
        <article v-for="msg in messages" :key="msg.id" class="msg" :class="msg.role">
          <TraceCard
            v-if="msg.role === 'assistant' && msg.trace?.nodes?.length"
            :trace="msg.trace"
            :running="msg.phase === 'thinking'"
            :instant="!msg.phase"
            @open="openCitation($event, msg.trace?.intent)"
            @navigate="router.push($event)"
          />
          <div class="bubble" :class="{ typing: msg.phase === 'typing' }">
            <!-- 助手回答走 Markdown 排版；用户输入保持纯文本换行 -->
            <ChatMarkdown v-if="msg.role === 'assistant'" :text="msg.content" :typing="msg.phase === 'typing'" />
            <p v-else class="plain">{{ msg.content }}</p>
            <template v-if="msg.role === 'assistant'">
              <!-- 历史消息没有实时轨迹，退化为来源标签 -->
              <div v-if="!msg.trace?.nodes?.length && msg.sources?.length" class="source-chips">
                <button
                  v-for="(source, index) in msg.sources"
                  :key="`${msg.id}-src-${index}`"
                  type="button"
                  @click="openSource(source)"
                >
                  <el-icon><Document /></el-icon>
                  <span>{{ source.doc_name }}</span>
                </button>
              </div>
              <!-- 聊天尾巴：这一条到底由谁答的（对话供应商可能与检索向量供应商不同） -->
              <div v-if="msg.model || webCountOf(msg)" class="msg-tail">
                <span v-if="webCountOf(msg)" class="tail-chip web" :title="$t('views.ai.studio.webToggleTip')">
                  <el-icon><Search /></el-icon>
                  <b>{{ $t("views.ai.studio.webTail", { n: webCountOf(msg) }) }}</b>
                </span>
                <span v-if="msg.model" class="tail-chip" :title="tailTitle(msg.model)">
                  <i aria-hidden="true" />
                  <b>{{ msg.model.provider }}</b>
                  <span class="tail-dot">·</span>
                  <span>{{ msg.model.name }}</span>
                </span>
              </div>
            </template>
            <div v-if="msg.pending_action && !confirmedMap[msg.id]" class="pending">
              <b>{{ msg.pending_action.summary }}</b>
              <button type="button" @click="confirmAction(msg, true)">{{ msg.pending_action.action_label }}</button>
              <button type="button" class="ghost" @click="confirmAction(msg, false)">{{ $t("button.cancel") }}</button>
            </div>
          </div>
        </article>
      </div>

      <form class="composer" @submit.prevent="ask()">
        <!-- 联网开关状态气泡：切换后短暂弹出，让开关状态一目了然 -->
        <transition name="bubble-pop">
          <span v-if="webBubble.visible" class="web-bubble" :class="{ off: !webSearch }">
            <el-icon>
              <CircleCheck v-if="webSearch" />
              <CircleClose v-else />
            </el-icon>
            <b>{{ webBubble.text }}</b>
          </span>
        </transition>
        <textarea
          v-model="draft"
          :placeholder="$t('views.ai.studio.placeholder')"
          rows="2"
          @keydown="onComposerKey"
        />
        <div class="composer-bar">
          <button
            type="button"
            class="web-toggle"
            :class="{ on: webSearch }"
            :title="$t('views.ai.studio.webToggleTip')"
            @click="toggleWebSearch"
          >
            <el-icon><Search /></el-icon>
            <span>{{ $t("views.ai.studio.webToggle") }}</span>
          </button>
          <small>{{ $t("views.ai.studio.sendHint") }}</small>
          <button type="submit" :disabled="loading || !draft.trim()">{{ $t("views.ai.studio.send") }}</button>
        </div>
      </form>
      <p class="notice">{{ $t("views.ai.studio.notice") }}</p>
    </section>

    <!-- 知识溯源抽屉：引用片段全文 + 相似度 + 联动入口 -->
    <el-drawer v-model="drawerVisible" size="440px" :title="$t('views.ai.studio.drawer.title')">
      <div v-if="activeCitation" class="drawer-body">
        <p class="drawer-title">
          <b>{{ activeCitation.title }}</b>
          <small v-if="activeCitation.heading_path">{{ activeCitation.heading_path }}</small>
        </p>
        <p v-if="activeCitation.score != null" class="drawer-score">
          {{ $t("views.ai.studio.drawer.score") }}
          <b>{{ Math.round(activeCitation.score * 100) }}%</b>
          <span class="drawer-score-bar">
            <i :style="{ width: Math.round(activeCitation.score * 100) + '%' }" />
          </span>
        </p>
        <p class="drawer-snippet">{{ activeCitation.snippet }}</p>
        <p class="drawer-links-label">{{ $t("views.ai.studio.drawer.links") }}</p>
        <div class="drawer-links">
          <button v-for="action in drawerLinks" :key="action.path" type="button" @click="goLink(action.path)">
            {{ action.label }}
            <el-icon><ArrowRight /></el-icon>
          </button>
        </div>
      </div>
    </el-drawer>

 </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { useI18n } from "vue-i18n";
import { ArrowLeft, ArrowRight, CircleCheck, CircleClose, Delete, Document, Opportunity, Plus, RefreshRight, Search } from "@element-plus/icons-vue";
import useUserStore from "@/stores/modules/user.ts";
import avatar from "@/assets/images/logo/UpCat.jpg";
import ChatMarkdown from "./components/ChatMarkdown.vue";
import TraceCard from "./components/TraceCard.vue";
import { formatTime, useChatSession } from "./composables/useChatSession";
import { useSseStream } from "./composables/useSseStream";
import { getSuggestionsApi } from "@/api/ai.ts";
import type { ChatCitation, ChatMessage, ChatSource, ModelBadge } from "@/api/ai.ts";

const { tm } = useI18n();
const router = useRouter();
const userStore = useUserStore();
const draft = ref("");
const threadBox = ref<HTMLElement | null>(null);
const {
  sessions,
  activeSessionId,
  deletingId,
  messages,
  confirmedMap,
  pendingSet,
  loadSessions,
  createSession,
  switchSession,
  deleteSession,
  clearAllSessions,
  confirmAction
} = useChatSession();
const { loading, sendMessage } = useSseStream();

const displayName = computed(() => userStore.displayName || userStore.loginName || "student");
/** 智能联网搜索开关：开启时回答前先抓取最新网页信息（时效性问题更准） */
const webSearch = ref(true);

/** 开关状态气泡：切换后弹出 2.2s，让"联网是否生效"一眼可见 */
const webBubble = ref({ visible: false, text: "" });
let webBubbleTimer: number | null = null;
const toggleWebSearch = () => {
  webSearch.value = !webSearch.value;
  webBubble.value.text = labelOf(webSearch.value ? "views.ai.studio.webOn" : "views.ai.studio.webOff");
  webBubble.value.visible = true;
  if (webBubbleTimer !== null) window.clearTimeout(webBubbleTimer);
  webBubbleTimer = window.setTimeout(() => {
    webBubble.value.visible = false;
    webBubbleTimer = null;
  }, 2200);
};
const asList = (key: string) => {
  const value = tm(key);
  return Array.isArray(value) ? value.map((item) => String(item)) : [];
};
/** AI 推荐的候选问题：接口返回前/失败时用 i18n 静态候选兜底，页面永不空白 */
const liveSuggestions = ref<string[]>([]);
const suggestionsLoading = ref(false);
/** 静态兜底候选（同时也是接口不可用时的降级内容） */
const fallbackPrompts = computed(() => asList("views.ai.studio.prompts"));
/** 4 张卡片取前一半 */
const prompts = computed(() =>
  liveSuggestions.value.length >= 4 ? liveSuggestions.value.slice(0, 4) : fallbackPrompts.value
);
/** 4 个胶囊取后一半：与卡片不重复，一屏能看到 8 个不同方向 */
const chips = computed(() =>
  liveSuggestions.value.length > 4 ? liveSuggestions.value.slice(4, 8) : fallbackPrompts.value
);
/**
 * 拉取候选问题。`refresh=true` 跳过服务端缓存（「换一批」）。
 * 失败静默：保持当前内容（或静态兜底），不打断空态页。
 */
const loadSuggestions = async (refresh = false) => {
  if (suggestionsLoading.value) return;
  suggestionsLoading.value = true;
  try {
    const data = await getSuggestionsApi(refresh);
    const items = Array.isArray(data?.items)
      ? data.items.map((item) => String(item).trim()).filter(Boolean)
      : [];
    if (items.length >= 4) liveSuggestions.value = items.slice(0, 8);
  } catch {
    /* 推荐是锦上添花：失败保留现有候选 */
  } finally {
    suggestionsLoading.value = false;
  }
};
const tags = computed(() => asList("views.ai.studio.tags"));
const threadWhen = (item: { updated_at: string }) => formatTime(item.updated_at);

/** 取一条文案（i18n 值可能是字符串或对象，这里只接受字符串） */
const labelOf = (key: string) => {
  const label = tm(key);
  return typeof label === "string" ? label : key;
};

/** 顶栏实时状态：当前正在执行的节点名（实时轨迹的一句话摘要） */
const currentStage = computed(() => {
  for (let i = messages.value.length - 1; i >= 0; i -= 1) {
    const msg = messages.value[i];
    if (msg?.role !== "assistant" || msg.phase !== "thinking") continue;
    const nodes = msg.trace?.nodes ?? [];
    for (let j = nodes.length - 1; j >= 0; j -= 1) {
      const node = nodes[j];
      if (node?.status === "start") return node.label;
    }
    return "";
  }
  return "";
});

/** 顶栏状态文案：思考（执行轨迹播放中）→ 输出（打字机）→ 空闲 */
const stateText = computed(() => {
  if (!loading.value) return labelOf("views.ai.studio.idle");
  const last = messages.value[messages.value.length - 1];
  if (last?.streaming) return labelOf("views.ai.studio.writing");
  return currentStage.value || labelOf("views.ai.studio.thinking");
});

/** 模型尾巴的悬浮说明：回答与检索可能由两家不同供应商完成 */
const tailTitle = (model: ModelBadge) => {
  const lines = [`${labelOf("views.ai.studio.tail.answer")}：${model.provider} · ${model.name}`];
  if (model.embedding) {
    lines.push(`${labelOf("views.ai.studio.tail.embedding")}：${model.embedding.provider} · ${model.embedding.name}`);
  }
  return lines.join("\n");
};

// ---------- 消息区滚动 ----------
/** 是否贴底：用户在底部附近才自动跟随；往上翻历史时不再强行拉回 */
let stickBottom = true;
let scrollRaf = 0;

const onThreadScroll = () => {
  const box = threadBox.value;
  if (!box) return;
  stickBottom = box.scrollHeight - box.scrollTop - box.clientHeight < 96;
};

/**
 * 滚动到底：用 rAF 合并，一帧最多读写一次。
 * 原先每次调用都 nextTick + 读 scrollHeight —— 这是强制同步布局，
 * 打字时每秒触发 30+ 次，回答越长（DOM 越大）单次越贵，于是越写越卡。
 */
const scrollToBottom = () => {
  if (scrollRaf) return;
  scrollRaf = requestAnimationFrame(() => {
    scrollRaf = 0;
    const box = threadBox.value;
    if (!box || !stickBottom) return;
    box.scrollTop = box.scrollHeight;
  });
};

onBeforeUnmount(() => {
  if (scrollRaf) cancelAnimationFrame(scrollRaf);
  scrollRaf = 0;
});

const ask = (text?: string) => {
  const value = (text ?? draft.value).trim();
  if (!value || loading.value) return;
  draft.value = "";
  stickBottom = true;
  sendMessage(value, {
    messages,
    pendingSet,
    activeSessionId,
    ensureSession: createSession,
    webSearch: webSearch.value,
    onScroll: scrollToBottom,
    onStreamStart: scrollToBottom,
    onTypingDone: scrollToBottom,
    onFinish: loadSessions
  });
};

const onComposerKey = (event: KeyboardEvent) => {
  if (event.key === "Enter" && !event.shiftKey) {
    event.preventDefault();
    ask();
  }
};

// ---------- 引用抽屉与联动跳转 ----------

const drawerVisible = ref(false);
/** 抽屉当前展示的引用（来源统一归一成 ChatCitation 形状） */
const activeCitation = ref<ChatCitation | null>(null);
/** 打开抽屉时的会话意图（决定联动入口） */
const activeIntent = ref("general");

const openCitation = (citation: ChatCitation, intent?: string) => {
  activeCitation.value = citation;
  activeIntent.value = intent || "general";
  drawerVisible.value = true;
};

const openSource = (source: ChatSource) => {
  // 网页来源直接新开标签页；知识库片段进溯源抽屉
  if (source.url) {
    window.open(source.url, "_blank", "noopener");
    return;
  }
  activeCitation.value = {
    title: source.doc_name,
    snippet: source.snippet,
    heading_path: source.clause
  };
  activeIntent.value = "general";
  drawerVisible.value = true;
};

/** 意图 → 学生端子页面的联动入口；顺序即展示顺序 */
const ACTION_LINKS: Record<string, { path: string; i18nKey: string }[]> = {
  job: [
    { path: "/jobs", i18nKey: "views.ai.studio.actions.jobs" },
    { path: "/resume", i18nKey: "views.ai.studio.actions.resume" }
  ],
  profile: [
    { path: "/profile", i18nKey: "views.ai.studio.actions.profile" },
    { path: "/resume", i18nKey: "views.ai.studio.actions.resume" }
  ],
  career: [
    { path: "/jobs", i18nKey: "views.ai.studio.actions.jobs" },
    { path: "/resume", i18nKey: "views.ai.studio.actions.resume" },
    { path: "/interview", i18nKey: "views.ai.studio.actions.interview" }
  ],
  study: [
    { path: "/schools", i18nKey: "views.ai.studio.actions.schools" },
    { path: "/plan", i18nKey: "views.ai.studio.actions.plan" },
    { path: "/direction", i18nKey: "views.ai.studio.actions.direction" }
  ],
  general: [
    { path: "/news", i18nKey: "views.ai.studio.actions.news" },
    { path: "/consult", i18nKey: "views.ai.studio.actions.consult" }
  ]
};

/** 本条回答的网页来源数（联网搜索命中） */
const webCountOf = (msg: ChatMessage): number =>
  (msg.trace?.citations ?? []).filter((item) => item.category === "web" && item.url).length;

/** 抽屉里的联动：沿用打开抽屉那条消息的意图 */
const drawerLinks = computed(() => {
  return (ACTION_LINKS[activeIntent.value] ?? ACTION_LINKS.general ?? []).map((item) => ({
    path: item.path,
    label: labelOf(item.i18nKey)
  }));
});

const goLink = (path: string) => {
  drawerVisible.value = false;
  router.push(path);
};

onMounted(async () => {
  await loadSessions();
  // 空态才需要候选问题；已有对话时用户直接看历史，不必多打一次接口
  if (!messages.value.length) void loadSuggestions();
});
</script>

<style lang="scss" scoped>
/* Apple 风：大圆角、毛玻璃、低对比描边、柔和投影；颜色全部走主题变量，深浅色一致 */
.agent {
  display: grid;
  grid-template-columns: 272px minmax(0, 1fr);
  gap: 16px;
  height: calc(100vh - 88px);
  color: var(--el-text-color-primary);
}
.history, .stage {
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 22px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.28);
  backdrop-filter: saturate(180%) blur(18px);
}
.history { display: flex; flex-direction: column; padding: 16px 12px 10px; min-height: 0; }
.history-head, .stage-bar, .history-foot, .back { display: flex; align-items: center; gap: 10px; }
.history-head strong, .stage-title strong { display: block; font-size: 15px; font-weight: 600; letter-spacing: -0.01em; }
.history-head small, .stage-title small, .thread small, .history-foot small { display: block; color: var(--el-text-color-secondary); font-size: 12px; }
.mark, .hero-mark {
  display: grid; place-items: center; flex: none; color: #fff;
  background: linear-gradient(160deg, color-mix(in srgb, var(--el-color-primary) 88%, #fff), var(--el-color-primary));
  box-shadow: 0 6px 16px -8px color-mix(in srgb, var(--el-color-primary) 80%, transparent);
}
.mark { width: 34px; height: 34px; border-radius: 11px; }
.new-chat, .thread, .cards button, .chips button, .back, .composer button, .pending button {
  border: 0; cursor: pointer; font: inherit; text-align: left;
}
.history-tools { display: flex; gap: 8px; margin: 14px 0 8px; }
.new-chat {
  display: flex; align-items: center; justify-content: center; gap: 6px;
  flex: 1; min-width: 0;
  height: 36px; border-radius: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
  color: var(--el-color-primary); font-weight: 600;
  transition: background 0.2s ease;
}
.new-chat:hover { background: color-mix(in srgb, var(--el-color-primary) 16%, transparent); }
/* 清空全部会话：与新建对话同高，图标按钮降低视觉权重 */
.clear-all {
  display: grid; place-items: center; flex: none;
  width: 36px; height: 36px; padding: 0;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 70%, transparent);
  border-radius: 12px;
  background: transparent; color: var(--el-text-color-secondary);
  font-size: 15px; cursor: pointer;
  transition: color 0.2s ease, border-color 0.2s ease, background 0.2s ease;
}
.clear-all:disabled { opacity: 0.45; cursor: not-allowed; }
.clear-all:hover:not(:disabled) {
  color: var(--el-color-danger);
  border-color: color-mix(in srgb, var(--el-color-danger) 45%, transparent);
  background: color-mix(in srgb, var(--el-color-danger) 8%, transparent);
}
.threads { flex: 1; overflow: auto; min-height: 0; }
.thread {
  display: flex; align-items: center; gap: 4px;
  width: 100%; padding: 8px 6px 8px 10px;
  border-radius: 12px; background: transparent; color: inherit;
  cursor: pointer; transition: background 0.18s ease;
}
.thread.on, .thread:hover { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); }
.thread-text { flex: 1; min-width: 0; }
.thread b { display: block; font-size: 13.5px; font-weight: 600; line-height: 1.45; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.thread small { margin-top: 2px; }
/* 单条删除：平时隐形，悬停/选中/聚焦时出现，避免列表变花 */
.thread-del {
  display: grid; place-items: center; flex: none;
  width: 26px; height: 26px; padding: 0;
  border: 0; border-radius: 8px;
  background: transparent; color: var(--el-text-color-secondary);
  font-size: 14px; cursor: pointer; opacity: 0;
  transition: opacity 0.16s ease, color 0.16s ease, background 0.16s ease;
}
.thread:hover .thread-del, .thread.on .thread-del, .thread-del:focus-visible { opacity: 1; }
.thread-del:disabled { cursor: not-allowed; opacity: 0.55; }
.thread-del:hover:not(:disabled) {
  color: var(--el-color-danger);
  background: color-mix(in srgb, var(--el-color-danger) 12%, transparent);
}
.thread-empty { margin: 20px 0 0; text-align: center; color: var(--el-text-color-secondary); font-size: 12px; }
.spin { animation: spin 0.9s linear infinite; }
@keyframes spin { to { transform: rotate(360deg); } }
.history-foot { padding: 10px 4px 4px; }
.history-foot b { display: block; font-size: 13.5px; }
.back {
  height: 32px; padding: 0 4px; background: transparent; color: var(--el-text-color-secondary);
}
.stage { display: flex; flex-direction: column; min-width: 0; min-height: 0; padding: 10px 20px 14px; }
.stage-bar { min-height: 54px; }
.stage-title { flex: 1; }
.state {
  display: inline-flex; align-items: center;
  font-style: normal; font-size: 12px; color: var(--el-text-color-secondary);
  padding: 4px 10px; border-radius: 999px;
  background: color-mix(in srgb, var(--el-fill-color-light) 80%, transparent);
}
.state::before {
  content: ""; display: inline-block; width: 6px; height: 6px; margin-right: 6px; border-radius: 50%;
  background: var(--el-color-info);
}
.state.busy { color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 9%, transparent); }
.state.busy::before { background: var(--el-color-primary); animation: breathe 1.2s ease-in-out infinite; }
.hero { flex: 1; overflow: auto; text-align: center; padding: 32px 8% 8px; }
.hero-mark { width: 60px; height: 60px; margin: 0 auto 16px; border-radius: 18px; font-size: 28px; }
.hero h1 { margin: 0; font-size: 29px; font-weight: 600; letter-spacing: -0.025em; }
.hero p { margin: 10px auto 0; max-width: 560px; color: var(--el-text-color-secondary); font-size: 14px; line-height: 1.65; }
.cards { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-top: 24px; text-align: left; }
.cards button, .chips button {
  background: color-mix(in srgb, var(--el-bg-color) 86%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent);
  color: inherit;
  transition: border-color 0.2s ease, transform 0.2s ease, box-shadow 0.2s ease;
}
.cards button {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  min-height: 64px; padding: 13px 15px; border-radius: 16px; font-size: 14px;
}
.cards button:hover, .chips button:hover {
  border-color: color-mix(in srgb, var(--el-color-primary) 55%, transparent);
  transform: translateY(-1px);
  box-shadow: 0 10px 24px -18px rgba(16, 24, 40, 0.4);
}
.tags { margin-top: 16px; font-size: 12px; }
/* 候选问题：标签行 + 「换一批」并排，居中不打断视觉节奏 */
.hero-meta { display: flex; align-items: center; justify-content: center; gap: 10px; margin-top: 16px; }
.hero-meta .tags { margin-top: 0; }
.reroll {
  display: inline-flex; align-items: center; gap: 4px;
  padding: 3px 9px; border-radius: 999px;
  border: 1px dashed color-mix(in srgb, var(--el-border-color) 70%, transparent);
  background: transparent; color: var(--el-text-color-secondary);
  font: inherit; font-size: 12px; cursor: pointer;
  transition: color 0.2s ease, border-color 0.2s ease;
}
.reroll:hover:not(:disabled) {
  color: var(--el-color-primary);
  border-color: color-mix(in srgb, var(--el-color-primary) 45%, transparent);
}
.reroll:disabled { opacity: 0.55; cursor: default; }
.reroll .rolling { animation: reroll 0.9s linear infinite; }
@keyframes reroll { to { transform: rotate(360deg); } }
.chips { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; margin-top: 14px; }
.chips button { border-radius: 999px; padding: 6px 13px; font-size: 13px; }
.thread-box { flex: 1; overflow: auto; padding: 14px 6px 6px; }

/* 消息：宽度随内容自适应，长文本才撑到上限 */
.msg {
  width: fit-content;
  max-width: min(84%, 800px);
  margin: 12px 0;
  animation: msg-in 0.28s cubic-bezier(0.22, 1, 0.36, 1) both;
}
.msg.user { margin-left: auto; display: flex; justify-content: flex-end; }
.msg.user .bubble {
  background: linear-gradient(180deg, color-mix(in srgb, var(--el-color-primary) 92%, #fff), var(--el-color-primary));
  color: #fff;
  border-bottom-right-radius: 7px;
}
.msg.assistant .bubble {
  background: color-mix(in srgb, var(--el-fill-color-light) 88%, transparent);
  border-bottom-left-radius: 7px;
}
.bubble {
  padding: 12px 16px;
  border-radius: 20px;
  max-width: 100%;
  min-width: 0;
  transition: box-shadow 0.2s ease;
}
.bubble .plain {
  margin: 0;
  font-size: 14.5px;
  line-height: 1.68;
  letter-spacing: -0.005em;
  white-space: pre-wrap;
}
/* 回答排版交给 Markdown 组件，气泡只负责底色与圆角；打字光标内联在正文末尾 */

/* 聊天尾巴：这条回答由哪个供应商/模型产出 */
.msg-tail {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 10px;
  padding-top: 9px;
  border-top: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
}
.tail-chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 3px 10px 3px 8px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 50%, transparent);
  border-radius: 999px;
  background: color-mix(in srgb, var(--el-bg-color) 72%, transparent);
  color: var(--el-text-color-secondary);
  font-size: 11.5px;
  line-height: 1.5;
  cursor: default;
  transition: color 0.2s ease, border-color 0.2s ease;

  b { font-weight: 600; color: var(--el-text-color-regular); }
  i {
    width: 5px;
    height: 5px;
    flex: none;
    border-radius: 50%;
    background: var(--el-color-success);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--el-color-success) 16%, transparent);
  }
  &:hover {
    color: var(--el-color-primary);
    border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent);
    b { color: var(--el-color-primary); }
  }
}
.tail-dot { opacity: 0.55; }
/* 联网搜索徽标：这条回答引用了网页来源 */
.tail-chip.web {
  .el-icon { font-size: 12px; color: var(--el-color-primary); }
  b { color: var(--el-color-primary); font-weight: 600; }
  &:hover { border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent); }
}
.source-chips { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 9px; }
.source-chips button {
  display: inline-flex; align-items: center; gap: 4px;
  max-width: 100%; padding: 4px 11px; border: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);
  border-radius: 999px; background: color-mix(in srgb, var(--el-bg-color) 70%, transparent); color: inherit;
  font: inherit; font-size: 12px; cursor: pointer;
}
.source-chips button span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.source-chips button:hover { border-color: color-mix(in srgb, var(--el-color-primary) 55%, transparent); color: var(--el-color-primary); }
.pending { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px; }
.pending b { flex: 1 1 100%; font-size: 13px; }
.pending button { height: 30px; padding: 0 12px; border-radius: 9px; background: var(--el-color-primary); color: #fff; }
.pending .ghost { background: transparent; color: inherit; border: 1px solid var(--el-border-color); }

/* 输入区：悬浮玻璃卡片，聚焦时出现柔和光环 */
.composer {
  position: relative;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent);
  border-radius: 20px;
  padding: 10px 12px;
  background: color-mix(in srgb, var(--el-bg-color) 80%, transparent);
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 12px 30px -24px rgba(16, 24, 40, 0.35);
  backdrop-filter: saturate(180%) blur(14px);
  transition: border-color 0.2s ease, box-shadow 0.2s ease;
}
.composer:focus-within {
  border-color: color-mix(in srgb, var(--el-color-primary) 55%, transparent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--el-color-primary) 12%, transparent);
}
.composer textarea {
  width: 100%; border: 0; resize: none; outline: none; background: transparent;
  color: inherit; font: inherit; font-size: 14.5px; line-height: 1.6;
}
.composer-bar { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.composer-bar small { color: var(--el-text-color-secondary); font-size: 11.5px; }

/* 联网搜索开关：输入区左侧的胶囊按钮。开启=浅蓝（有联网），关闭=灰色（仅知识库） */
.web-toggle {
  display: inline-flex; align-items: center; gap: 5px;
  height: 26px; padding: 0 11px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 70%, transparent);
  border-radius: 999px;
  background: color-mix(in srgb, var(--el-fill-color-light) 60%, transparent);
  color: var(--el-text-color-secondary);
  font: inherit; font-size: 12px; cursor: pointer;
  transition: color 0.2s ease, border-color 0.2s ease, background 0.2s ease;

  .el-icon { font-size: 13px; }
  &:hover { color: var(--el-text-color-primary); border-color: color-mix(in srgb, var(--el-border-color-darker) 80%, transparent); }
  &.on {
    color: var(--el-color-primary);
    border-color: color-mix(in srgb, var(--el-color-primary) 35%, transparent);
    background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);
    &:hover { color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 45%, transparent); }
  }
}
/* 联网开关状态气泡：开关上方浮出的轻提示 */
.web-bubble {
  position: absolute;
  left: 14px;
  bottom: calc(100% - 2px);
  z-index: 20;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  max-width: 92%;
  padding: 7px 13px;
  border: 1px solid color-mix(in srgb, var(--el-color-primary) 35%, transparent);
  border-radius: 13px;
  background: color-mix(in srgb, var(--el-bg-color) 92%, transparent);
  color: var(--el-color-primary);
  font-size: 12.5px;
  line-height: 1.5;
  box-shadow: 0 8px 26px -14px rgba(16, 24, 40, 0.4);
  backdrop-filter: saturate(180%) blur(14px);
  pointer-events: none;

  .el-icon { font-size: 14px; flex: none; }
  b { font-weight: 600; }
  &.off {
    color: var(--el-text-color-secondary);
    border-color: color-mix(in srgb, var(--el-border-color) 60%, transparent);
    .el-icon { color: var(--el-text-color-secondary); }
  }
}
.bubble-pop-enter-active, .bubble-pop-leave-active { transition: opacity 0.22s ease, transform 0.22s cubic-bezier(0.22, 1, 0.36, 1); }
.bubble-pop-enter-from, .bubble-pop-leave-to { opacity: 0; transform: translateY(6px) scale(0.96); }
.composer-bar small { flex: 1; text-align: right; }
.composer-bar button[type="submit"] {
  height: 30px; padding: 0 14px; border-radius: 999px; background: var(--el-color-primary); color: #fff;
  transition: opacity 0.2s ease, transform 0.2s ease;
}
.composer-bar button[type="submit"]:hover:not(:disabled) { transform: translateY(-1px); }
.composer-bar button[type="submit"]:disabled { opacity: 0.45; cursor: default; }

/* 抽屉 */
.drawer-body { font-size: 14px; }
.drawer-title b { display: block; font-size: 16px; font-weight: 600; }
.drawer-title small { color: var(--el-text-color-secondary); }
.drawer-score { display: flex; align-items: center; gap: 8px; margin: 12px 0; color: var(--el-text-color-secondary); }
.drawer-score b { color: var(--el-color-primary); }
.drawer-score-bar {
  position: relative; flex: 1; max-width: 180px; height: 8px;
  border-radius: 999px; background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); overflow: hidden;
}
.drawer-score-bar i {
  position: absolute; inset: 0 auto 0 0;
  background: color-mix(in srgb, var(--el-color-primary) 55%, transparent);
}
.drawer-snippet {
  margin: 0; padding: 14px; border-radius: 14px;
  background: var(--el-fill-color-lighter); line-height: 1.75; white-space: pre-wrap;
}
.drawer-links-label { margin: 18px 0 8px; color: var(--el-text-color-secondary); font-size: 12.5px; }
.drawer-links { display: flex; flex-wrap: wrap; gap: 8px; }
.drawer-links button {
  display: inline-flex; align-items: center; gap: 4px;
  height: 32px; padding: 0 14px; border: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);
  border-radius: 999px; background: color-mix(in srgb, var(--el-bg-color) 80%, transparent); color: inherit;
  font: inherit; font-size: 13px; cursor: pointer;
}
.drawer-links button:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }

/* 院校检索结果抽屉：卡片列表（原消息流内联卡片已收进抽屉） */
.notice { margin: 9px 0 0; text-align: center; color: var(--el-text-color-secondary); font-size: 11.5px; }
.new-chat:focus-visible, .thread:focus-visible, .clear-all:focus-visible, .thread-del:focus-visible, .cards button:focus-visible, .chips button:focus-visible, .back:focus-visible, .composer button:focus-visible {
  outline: 2px solid var(--el-color-primary); outline-offset: 1px;
}

@keyframes msg-in {
  from { opacity: 0; transform: translateY(8px) scale(0.995); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}
@keyframes breathe {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.35; }
}

@media (max-width: 900px) {
  .agent { grid-template-columns: 1fr; height: auto; }
  .history { max-height: 320px; }
  .msg { max-width: 88%; }
}
@media (prefers-reduced-motion: reduce) {
  .msg, .state.busy::before { animation: none; }
  .new-chat, .thread, .cards button, .chips button, .composer { transition: none; }
}
</style>
