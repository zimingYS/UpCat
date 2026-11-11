<template>
  <Teleport to="body">
    <!-- 收起态：可拖拽圆形浮动按钮 -->
    <button
      v-if="!open"
      type="button"
      class="fab"
      :style="fabStyle"
      :title="$t('views.ai.studio.name')"
      :aria-label="$t('views.ai.studio.name')"
      @mousedown.left="onFabDown"
    >
      <img :src="logo" class="fab-img" alt="AI" />
      <i v-if="loading" class="fab-pulse" aria-hidden="true" />
    </button>

    <!-- 展开态：可拖拽窗口 -->
    <div v-else class="panel" :style="panelStyle">
      <!-- 标题栏（可拖拽） -->
      <header class="panel-head" :class="{ dragging }" @mousedown.left="onDragStart">
        <img :src="logo" class="head-logo" alt="AI" />
        <div class="head-title">
          <strong>{{ $t("views.ai.studio.name") }}</strong>
          <em class="head-state" :class="{ busy: loading }">{{ stateText }}</em>
        </div>
        <button type="button" class="head-close" :title="$t('views.ai.studio.back')" @click="open = false">
          <el-icon><Close /></el-icon>
        </button>
      </header>

      <!-- 消息列表 -->
      <div ref="msgBox" class="panel-body" @scroll.passive="onMsgScroll">
        <div v-if="!messages.length" class="empty">
          <img :src="logo" class="empty-logo" alt="AI" />
          <p>{{ $t("views.ai.studio.lead") }}</p>
          <div class="quick">
            <button v-for="prompt in quickPrompts" :key="prompt" type="button" @click="ask(prompt)">
              {{ prompt }}
            </button>
          </div>
        </div>
        <template v-else>
          <article v-for="msg in messages" :key="msg.id" class="msg" :class="msg.role">
            <!-- 执行过程入口按钮（代替内联 TraceCard，避免小窗溢出） -->
            <button
              v-if="msg.role === 'assistant' && msg.trace?.nodes?.length"
              type="button"
              class="trace-btn"
              :class="{ running: msg.phase === 'thinking' }"
              @click="openTrace(msg)"
            >
              <span class="trace-btn-icon"><el-icon><Share /></el-icon></span>
              <span class="trace-btn-text">
                <b>{{ $t("views.ai.studio.en") }}</b>
                <small>{{ $t("views.ai.studio.trace.nodeCount", { n: msg.trace.nodes.length }) }}</small>
              </span>
              <el-icon class="trace-btn-arrow"><ArrowRight /></el-icon>
            </button>
            <div class="bubble" :class="{ typing: msg.phase === 'typing' }">
              <ChatMarkdown v-if="msg.role === 'assistant'" :text="msg.content" :typing="msg.phase === 'typing'" />
              <p v-else class="plain">{{ msg.content }}</p>
            </div>
          </article>
        </template>
      </div>

      <!-- 输入区 -->
      <form class="panel-foot" @submit.prevent="ask()">
        <textarea
          v-model="draft"
          :placeholder="$t('views.ai.studio.placeholder')"
          rows="2"
          @keydown="onKey"
        />
        <button type="submit" :disabled="loading || !draft.trim()" :title="$t('views.ai.studio.send')">
          <el-icon><Promotion /></el-icon>
        </button>
      </form>
    </div>

    <!-- 执行轨迹抽屉：给 TraceCard 足够宽度展示拓扑图 + 实时轨迹 -->
    <el-drawer
      v-model="traceDrawer"
      size="520px"
      :title="$t('views.ai.studio.en')"
      direction="rtl"
    >
      <div v-if="traceMsg" class="trace-drawer-body">
        <TraceCard
          :trace="traceMsg.trace!"
          :running="traceMsg.phase === 'thinking'"
        />
      </div>
    </el-drawer>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from "vue";
import { useI18n } from "vue-i18n";
import { ArrowRight, Close, Promotion, Share } from "@element-plus/icons-vue";
import ChatMarkdown from "@/views/ai/components/ChatMarkdown.vue";
import TraceCard from "@/views/ai/components/TraceCard.vue";
import { useChatSession } from "@/views/ai/composables/useChatSession";
import { useSseStream } from "@/views/ai/composables/useSseStream";
import type { ChatMessage } from "@/api/ai.ts";
import logo from "@/assets/images/logo/UpCat.jpg";

const { tm } = useI18n();

const open = ref(false);
const draft = ref("");
const msgBox = ref<HTMLElement | null>(null);

const {
  sessions,
  activeSessionId,
  messages,
  pendingSet,
  loadSessions,
  createSession
} = useChatSession();
const { loading, sendMessage } = useSseStream();

// ---------- 浮动按钮拖拽 ----------
const fabPos = reactive({
  x: typeof window !== "undefined" ? window.innerWidth - 84 : 100,
  y: typeof window !== "undefined" ? window.innerHeight - 84 : 100
});
const fabStyle = computed(() => ({ left: `${fabPos.x}px`, top: `${fabPos.y}px` }));
let fabDown = { mouseX: 0, mouseY: 0, posX: 0, posY: 0, moved: false };

const onFabDown = (e: MouseEvent) => {
  fabDown = { mouseX: e.clientX, mouseY: e.clientY, posX: fabPos.x, posY: fabPos.y, moved: false };
  window.addEventListener("mousemove", onFabMove);
  window.addEventListener("mouseup", onFabUp);
};
const onFabMove = (e: MouseEvent) => {
  const dx = e.clientX - fabDown.mouseX;
  const dy = e.clientY - fabDown.mouseY;
  if (Math.abs(dx) > 4 || Math.abs(dy) > 4) fabDown.moved = true;
  if (!fabDown.moved) return;
  const newX = fabDown.posX + dx;
  const newY = fabDown.posY + dy;
  fabPos.x = Math.max(8, Math.min(newX, window.innerWidth - 64));
  fabPos.y = Math.max(8, Math.min(newY, window.innerHeight - 64));
};
const onFabUp = () => {
  window.removeEventListener("mousemove", onFabMove);
  window.removeEventListener("mouseup", onFabUp);
  if (!fabDown.moved) openPanel();
};

// ---------- 面板拖拽 ----------
const position = reactive({
  x: typeof window !== "undefined" ? window.innerWidth - 404 : 100,
  y: typeof window !== "undefined" ? window.innerHeight - 600 : 100
});
const dragging = ref(false);
let dragStart = { mouseX: 0, mouseY: 0, posX: 0, posY: 0 };

const onDragStart = (e: MouseEvent) => {
  dragging.value = true;
  dragStart = { mouseX: e.clientX, mouseY: e.clientY, posX: position.x, posY: position.y };
  window.addEventListener("mousemove", onDragMove);
  window.addEventListener("mouseup", onDragEnd);
};
const onDragMove = (e: MouseEvent) => {
  if (!dragging.value) return;
  const newX = dragStart.posX + (e.clientX - dragStart.mouseX);
  const newY = dragStart.posY + (e.clientY - dragStart.mouseY);
  const maxX = window.innerWidth - 380;
  const maxY = window.innerHeight - 120;
  position.x = Math.max(8, Math.min(newX, maxX));
  position.y = Math.max(8, Math.min(newY, maxY));
};
const onDragEnd = () => {
  dragging.value = false;
  window.removeEventListener("mousemove", onDragMove);
  window.removeEventListener("mouseup", onDragEnd);
};

onBeforeUnmount(() => {
  window.removeEventListener("mousemove", onFabMove);
  window.removeEventListener("mouseup", onFabUp);
  window.removeEventListener("mousemove", onDragMove);
  window.removeEventListener("mouseup", onDragEnd);
  if (scrollRaf) cancelAnimationFrame(scrollRaf);
  scrollRaf = 0;
});

const panelStyle = computed(() => ({
  left: `${position.x}px`,
  top: `${position.y}px`
}));

// ---------- 执行轨迹抽屉 ----------
const traceDrawer = ref(false);
const traceMsg = ref<ChatMessage | null>(null);

const openTrace = (msg: ChatMessage) => {
  traceMsg.value = msg;
  traceDrawer.value = true;
};

// ---------- 快捷提问 ----------
const asList = (key: string) => {
  const value = tm(key);
  return Array.isArray(value) ? value.map((item) => String(item)) : [];
};
const quickPrompts = computed(() => asList("views.ai.studio.prompts").slice(0, 4));

// ---------- 状态文案 ----------
const labelOf = (key: string) => {
  const label = tm(key);
  return typeof label === "string" ? label : key;
};
const stateText = computed(() => {
  if (!loading.value) return labelOf("views.ai.studio.idle");
  const last = messages.value[messages.value.length - 1];
  if (last?.streaming) return labelOf("views.ai.studio.writing");
  return labelOf("views.ai.studio.thinking");
});

// ---------- 滚动 ----------
// rAF 合并 + 贴底判断：打字时每秒 30+ 次滚动请求合并为一帧一次，
// 避免每次读 scrollHeight 触发强制同步布局（长回答越写越卡的根源）。
let stickBottom = true;
let scrollRaf = 0;

const onMsgScroll = () => {
  const box = msgBox.value;
  if (!box) return;
  stickBottom = box.scrollHeight - box.scrollTop - box.clientHeight < 80;
};

const scrollToBottom = () => {
  if (scrollRaf) return;
  scrollRaf = requestAnimationFrame(() => {
    scrollRaf = 0;
    const box = msgBox.value;
    if (!box || !stickBottom) return;
    box.scrollTop = box.scrollHeight;
  });
};

// ---------- 打开面板 ----------
const openPanel = () => {
  open.value = true;
  stickBottom = true;
  scrollToBottom();
};

// ---------- 发送 ----------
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
    onScroll: scrollToBottom,
    onStreamStart: scrollToBottom,
    onTypingDone: scrollToBottom,
    onFinish: loadSessions
  });
};

const onKey = (event: KeyboardEvent) => {
  if (event.key === "Enter" && !event.shiftKey) {
    event.preventDefault();
    ask();
  }
};

onMounted(async () => {
  await loadSessions();
});

void sessions;
</script>

<style lang="scss" scoped>
/* 收起态：可拖拽圆形浮动按钮 */
.fab {
  position: fixed;
  width: 56px;
  height: 56px;
  border: 0;
  border-radius: 50%;
  cursor: grab;
  outline: none;
  z-index: 2000;
  display: grid;
  place-items: center;
  overflow: hidden;
  background: linear-gradient(160deg, color-mix(in srgb, var(--el-color-primary) 88%, #fff), var(--el-color-primary));
  box-shadow: 0 2px 8px rgba(16, 24, 40, 0.12), 0 12px 32px -10px rgba(16, 24, 40, 0.28);
  transition: transform 0.22s ease, box-shadow 0.22s ease;
}
.fab:hover {
  transform: scale(1.06);
  box-shadow: 0 4px 12px rgba(16, 24, 40, 0.16), 0 16px 40px -10px rgba(16, 24, 40, 0.32);
}
.fab:active { cursor: grabbing; transform: scale(0.96); }
.fab-img {
  width: 38px;
  height: 38px;
  border-radius: 50%;
  object-fit: cover;
  pointer-events: none;
}
.fab-pulse {
  position: absolute;
  inset: -4px;
  border-radius: 50%;
  border: 2px solid var(--el-color-primary);
  animation: fab-pulse 1.4s ease-out infinite;
  pointer-events: none;
}
@keyframes fab-pulse {
  0% { opacity: 0.8; transform: scale(1); }
  100% { opacity: 0; transform: scale(1.35); }
}

/* 展开态：可拖拽窗口 */
.panel {
  position: fixed;
  z-index: 2000;
  width: 380px;
  height: 520px;
  display: flex;
  flex-direction: column;
  border-radius: 20px;
  overflow: hidden;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 50%, transparent);
  box-shadow: 0 2px 8px rgba(16, 24, 40, 0.08), 0 24px 60px -20px rgba(16, 24, 40, 0.38);
  backdrop-filter: saturate(180%) blur(20px);
  animation: panel-in 0.24s cubic-bezier(0.22, 1, 0.36, 1) both;
}
@keyframes panel-in {
  from { opacity: 0; transform: translateY(12px) scale(0.97); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}

/* 标题栏 */
.panel-head {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 14px;
  cursor: grab;
  user-select: none;
  border-bottom: 1px solid color-mix(in srgb, var(--el-border-color) 40%, transparent);
  background: color-mix(in srgb, var(--el-bg-color) 70%, transparent);
}
.panel-head.dragging { cursor: grabbing; }
.head-logo {
  flex: none;
  width: 32px;
  height: 32px;
  border-radius: 10px;
  object-fit: cover;
  box-shadow: 0 4px 12px -6px color-mix(in srgb, var(--el-color-primary) 70%, transparent);
  pointer-events: none;
}
.head-title { flex: 1; min-width: 0; }
.head-title strong {
  display: block;
  font-size: 14px;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--el-text-color-primary);
}
.head-state {
  display: inline-flex;
  align-items: center;
  font-style: normal;
  font-size: 11.5px;
  color: var(--el-text-color-secondary);
  margin-top: 2px;
}
.head-state::before {
  content: "";
  display: inline-block;
  width: 5px;
  height: 5px;
  margin-right: 5px;
  border-radius: 50%;
  background: var(--el-color-info);
}
.head-state.busy { color: var(--el-color-primary); }
.head-state.busy::before {
  background: var(--el-color-primary);
  animation: breathe 1.2s ease-in-out infinite;
}
.head-close {
  display: grid;
  place-items: center;
  flex: none;
  width: 28px;
  height: 28px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--el-text-color-secondary);
  font-size: 15px;
  cursor: pointer;
  transition: color 0.18s ease, background 0.18s ease;
}
.head-close:hover {
  color: var(--el-color-danger);
  background: color-mix(in srgb, var(--el-color-danger) 10%, transparent);
}

/* 消息列表 */
.panel-body {
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
  padding: 10px 10px 4px;
  min-height: 0;
}
.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding: 24px 10px 8px;
}
.empty-logo {
  width: 48px;
  height: 48px;
  margin-bottom: 12px;
  border-radius: 14px;
  object-fit: cover;
  box-shadow: 0 6px 18px -8px color-mix(in srgb, var(--el-color-primary) 70%, transparent);
}
.empty p {
  margin: 0 0 14px;
  font-size: 13px;
  line-height: 1.6;
  color: var(--el-text-color-secondary);
}
.quick {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  justify-content: center;
}
.quick button {
  border: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent);
  border-radius: 999px;
  background: color-mix(in srgb, var(--el-bg-color) 80%, transparent);
  color: var(--el-text-color-regular);
  font: inherit;
  font-size: 12px;
  padding: 5px 11px;
  cursor: pointer;
  transition: border-color 0.18s ease, color 0.18s ease, transform 0.18s ease;
}
.quick button:hover {
  border-color: color-mix(in srgb, var(--el-color-primary) 50%, transparent);
  color: var(--el-color-primary);
  transform: translateY(-1px);
}

/* 执行过程入口按钮 */
.trace-btn {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 9px 12px;
  margin-bottom: 6px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent);
  border-radius: 14px;
  background: color-mix(in srgb, var(--el-bg-color) 80%, transparent);
  color: var(--el-text-color-regular);
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition: border-color 0.18s ease, transform 0.18s ease, box-shadow 0.18s ease;
}
.trace-btn:hover {
  border-color: color-mix(in srgb, var(--el-color-primary) 45%, transparent);
  transform: translateY(-1px);
  box-shadow: 0 6px 18px -12px rgba(16, 24, 40, 0.3);
}
.trace-btn.running {
  border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent);
  background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
}
.trace-btn-icon {
  display: grid;
  place-items: center;
  flex: none;
  width: 28px;
  height: 28px;
  border-radius: 8px;
  color: #fff;
  font-size: 15px;
  background: linear-gradient(160deg, color-mix(in srgb, var(--el-color-primary) 88%, #fff), var(--el-color-primary));
}
.trace-btn-text { flex: 1; min-width: 0; }
.trace-btn-text b { display: block; font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }
.trace-btn-text small { display: block; font-size: 11.5px; color: var(--el-text-color-secondary); margin-top: 1px; }
.trace-btn-arrow { color: var(--el-text-color-secondary); font-size: 14px; }

/* 消息气泡 */
.msg {
  margin: 8px 0;
  animation: msg-in 0.26s cubic-bezier(0.22, 1, 0.36, 1) both;
}
.msg.user {
  width: fit-content;
  max-width: 88%;
  margin-left: auto;
}
.msg.user .bubble {
  background: linear-gradient(180deg, color-mix(in srgb, var(--el-color-primary) 92%, #fff), var(--el-color-primary));
  color: #fff;
  border-bottom-right-radius: 7px;
}
.msg.assistant {
  width: 100%;
  min-width: 0;
}
.msg.assistant .bubble {
  width: fit-content;
  max-width: 92%;
  background: color-mix(in srgb, var(--el-fill-color-light) 88%, transparent);
  border-bottom-left-radius: 7px;
}
.bubble {
  padding: 10px 14px;
  border-radius: 16px;
  min-width: 0;
  overflow-wrap: anywhere;
}
.bubble .plain {
  margin: 0;
  font-size: 13.5px;
  line-height: 1.65;
  white-space: pre-wrap;
}

/* 输入区 */
.panel-foot {
  display: flex;
  align-items: flex-end;
  gap: 8px;
  padding: 8px 10px 10px;
  border-top: 1px solid color-mix(in srgb, var(--el-border-color) 40%, transparent);
  background: color-mix(in srgb, var(--el-bg-color) 75%, transparent);
}
.panel-foot textarea {
  flex: 1;
  min-width: 0;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 50%, transparent);
  border-radius: 14px;
  padding: 8px 12px;
  resize: none;
  outline: none;
  background: color-mix(in srgb, var(--el-bg-color) 80%, transparent);
  color: inherit;
  font: inherit;
  font-size: 13.5px;
  line-height: 1.55;
  transition: border-color 0.2s ease, box-shadow 0.2s ease;
}
.panel-foot textarea:focus {
  border-color: color-mix(in srgb, var(--el-color-primary) 50%, transparent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--el-color-primary) 10%, transparent);
}
.panel-foot button {
  display: grid;
  place-items: center;
  flex: none;
  width: 38px;
  height: 38px;
  border: 0;
  border-radius: 12px;
  background: var(--el-color-primary);
  color: #fff;
  font-size: 17px;
  cursor: pointer;
  transition: opacity 0.2s ease, transform 0.2s ease;
}
.panel-foot button:hover:not(:disabled) { transform: translateY(-1px); }
.panel-foot button:disabled { opacity: 0.45; cursor: default; }

/* 轨迹抽屉 */
.trace-drawer-body { padding: 4px; }

@keyframes msg-in {
  from { opacity: 0; transform: translateY(6px) scale(0.99); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}
@keyframes blink {
  0%, 49% { opacity: 1; }
  50%, 100% { opacity: 0; }
}
@keyframes breathe {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.35; }
}

@media (prefers-reduced-motion: reduce) {
  .fab, .panel, .msg, .head-state.busy::before { animation: none; transition: none; }
}

@media (max-width: 480px) {
  .panel { width: calc(100vw - 16px); height: calc(100vh - 80px); }
}
</style>