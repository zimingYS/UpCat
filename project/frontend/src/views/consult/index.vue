<template>
  <div class="cs-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.consult.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.consult.subtitle") }}</p>
      </div>
    </header>

    <div class="cs-layout">
      <!-- 左侧：会话列表 -->
      <aside class="cs-list">
        <div class="cs-list-search">
          <el-input v-model="searchKey" size="small" :placeholder="$t('views.portal.consult.search')" :prefix-icon="Search" clearable />
        </div>
        <button v-for="c in filteredConvos" :key="c.id" type="button" class="cs-item" :class="{ active: selectedId === c.id }" @click="selectConvo(c.id)">
          <el-avatar :size="40">{{ c.name.charAt(0) }}</el-avatar>
          <div class="cs-item-body">
            <div class="cs-item-head">
              <span class="cs-name">{{ c.name }}</span>
              <span class="cs-time">{{ c.lastTime }}</span>
            </div>
            <div class="cs-item-foot">
              <span class="cs-preview">{{ c.lastMsg }}</span>
              <span v-if="c.unread" class="cs-badge">{{ c.unread }}</span>
            </div>
          </div>
        </button>
      </aside>

      <!-- 右侧：聊天窗口 -->
      <section class="cs-chat">
        <template v-if="current">
          <header class="cs-chat-head">
            <div>
              <h3>{{ current.name }}</h3>
              <p>{{ current.role }}</p>
            </div>
          </header>
          <div class="cs-chat-body" ref="chatBodyRef">
            <div v-for="msg in current.messages" :key="msg.id" class="cs-bubble-wrap" :class="{ mine: msg.mine }">
              <div class="cs-bubble">{{ msg.text }}</div>
              <span class="cs-bubble-time">{{ msg.time }}</span>
            </div>
          </div>
          <footer class="cs-chat-input">
            <el-input v-model="draft" type="textarea" :rows="2" resize="none" :placeholder="$t('views.portal.consult.inputPlaceholder')" @keydown.enter.prevent="send" />
            <el-button type="primary" :disabled="!draft.trim()" @click="send">{{ $t("views.portal.consult.send") }}</el-button>
          </footer>
        </template>
        <div v-else class="cs-empty">{{ $t("views.portal.consult.empty") }}</div>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, nextTick } from "vue";
import { Search } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

interface Msg { id: string; text: string; time: string; mine: boolean; }
interface Convo {
  id: string; name: string; role: string; lastMsg: string; lastTime: string; unread: number;
  messages: Msg[];
}

const searchKey = ref("");
const selectedId = ref("c1");
const draft = ref("");
const chatBodyRef = ref<HTMLDivElement>();

const convos = ref<Convo[]>([
  {
    id: "c1", name: "李文静", role: t("views.portal.consult.roleTeacher"), lastMsg: "你的简历项目经历可以再补充一些量化指标。", lastTime: "14:32", unread: 2,
    messages: [
      { id: "m1", text: "李老师好，我想请您帮我看看简历。", time: "14:20", mine: true },
      { id: "m2", text: "好的，发过来吧。", time: "14:22", mine: false },
      { id: "m3", text: "这是我的 Java 后端投递版简历，主要投字节和百度。", time: "14:25", mine: true },
      { id: "m4", text: "整体结构清晰，但项目经历可以再补充一些量化指标，比如 QPS、响应时间提升等。", time: "14:30", mine: false },
      { id: "m5", text: "你的简历项目经历可以再补充一些量化指标。", time: "14:32", mine: false }
    ]
  },
  {
    id: "c2", name: "王志远", role: t("views.portal.consult.roleCounselor"), lastMsg: "面试前建议重点复习 MySQL 索引和事务。", lastTime: "13:10", unread: 0,
    messages: [
      { id: "m1", text: "网易测试开发一面快到了，有什么建议吗？", time: "13:05", mine: true },
      { id: "m2", text: "面试前建议重点复习 MySQL 索引和事务。", time: "13:10", mine: false }
    ]
  },
  {
    id: "c3", name: "张明", role: t("views.portal.consult.roleAlumni"), lastMsg: "我当时也是投的 Java 后端，可以聊聊。", lastTime: "昨天", unread: 1,
    messages: [
      { id: "m1", text: "学长好，想请教一下字节校招的经验。", time: "昨天 20:15", mine: true },
      { id: "m2", text: "我当时也是投的 Java 后端，可以聊聊。", time: "昨天 20:30", mine: false }
    ]
  },
  {
    id: "c4", name: "赵雪", role: t("views.portal.consult.roleTeacher"), lastMsg: "升学规划可以参考这份院校对比表。", lastTime: "10-22", unread: 0,
    messages: [
      { id: "m1", text: "老师，我想了解 211 计算机方向的院校对比。", time: "10-22 09:00", mine: true },
      { id: "m2", text: "升学规划可以参考这份院校对比表。", time: "10-22 09:30", mine: false }
    ]
  }
]);

const current = computed(() => convos.value.find(c => c.id === selectedId.value));

const filteredConvos = computed(() => {
  if (!searchKey.value) return convos.value;
  const k = searchKey.value.toLowerCase();
  return convos.value.filter(c => c.name.toLowerCase().includes(k) || c.lastMsg.toLowerCase().includes(k));
});

const selectConvo = (id: string) => {
  selectedId.value = id;
  const c = convos.value.find(x => x.id === id);
  if (c) c.unread = 0;
};

const send = () => {
  const text = draft.value.trim();
  if (!text || !current.value) return;
  const now = new Date();
  const time = `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
  current.value.messages.push({ id: `m${Date.now()}`, text, time, mine: true });
  current.value.lastMsg = text;
  current.value.lastTime = time;
  draft.value = "";
  nextTick(() => { if (chatBodyRef.value) chatBodyRef.value.scrollTop = chatBodyRef.value.scrollHeight; });
};
</script>

<style lang="scss" scoped>
.cs-page { display: flex; flex-direction: column; gap: 14px; height: 100%; }
.board-head { h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }

.cs-layout { display: grid; grid-template-columns: 280px 1fr; gap: 14px; height: calc(100vh - 160px); min-height: 400px; }

.cs-list {
  display: flex; flex-direction: column; gap: 4px; padding: 10px;
  background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; overflow-y: auto;
}
.cs-list-search { margin-bottom: 6px; }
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
  display: flex; flex-direction: column; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; overflow: hidden;
}
.cs-chat-head { padding: 12px 16px; border-bottom: 1px solid var(--el-border-color-lighter); h3 { margin: 0; font-size: 15px; font-weight: 600; } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } }
.cs-chat-body { flex: 1; overflow-y: auto; padding: 16px; display: flex; flex-direction: column; gap: 12px; }
.cs-bubble-wrap { display: flex; flex-direction: column; align-items: flex-start; gap: 4px; .cs-bubble { max-width: 70%; padding: 8px 12px; border-radius: 12px 12px 12px 4px; background: var(--el-fill-color-light); font-size: 14px; line-height: 1.5; color: var(--el-text-color-primary); } .cs-bubble-time { font-size: 11px; color: var(--el-text-color-secondary); } &.mine { align-items: flex-end; .cs-bubble { border-radius: 12px 12px 4px 12px; background: var(--el-color-primary); color: #fff; } } }
.cs-chat-input { display: flex; gap: 8px; padding: 10px 12px; border-top: 1px solid var(--el-border-color-lighter); align-items: flex-end; .el-button { flex-shrink: 0; } }
.cs-empty { flex: 1; display: flex; align-items: center; justify-content: center; color: var(--el-text-color-secondary); font-size: 14px; }

@media (max-width: 900px) { .cs-layout { grid-template-columns: 1fr; height: auto; } }
</style>