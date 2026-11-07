<template>
  <div class="tc-page">
    <header class="board-head"><div><h1>{{ $t("views.teacher.chat.title") }}</h1><p class="board-sub">{{ $t("views.teacher.chat.subtitle") }}</p></div></header>
    <div class="tc-layout">
      <aside class="tc-list">
        <div class="tc-list-search"><el-input v-model="searchKey" size="small" :placeholder="$t('views.teacher.chat.search')" :prefix-icon="Search" clearable /></div>
        <button v-for="c in filteredConvos" :key="c.id" type="button" class="tc-item" :class="{ active: selectedId === c.id }" @click="selectConvo(c.id)">
          <el-avatar :size="36">{{ c.name.charAt(0) }}</el-avatar>
          <div class="tc-item-body"><div class="tc-item-head"><span class="tc-name">{{ c.name }}</span><span class="tc-time">{{ c.lastTime }}</span></div><div class="tc-item-foot"><span class="tc-preview">{{ c.lastMsg }}</span><span v-if="c.unread" class="tc-badge">{{ c.unread }}</span></div></div>
        </button>
      </aside>
      <section class="tc-chat">
        <template v-if="current">
          <header class="tc-chat-head"><div><h3>{{ current.name }}</h3><p>{{ current.role }}</p></div></header>
          <div class="tc-chat-body" ref="chatBodyRef"><div v-for="msg in current.messages" :key="msg.id" class="tc-bubble-wrap" :class="{ mine: msg.mine }"><div class="tc-bubble">{{ msg.text }}</div><span class="tc-bubble-time">{{ msg.time }}</span></div></div>
          <footer class="tc-chat-input"><el-input v-model="draft" type="textarea" :rows="2" resize="none" :placeholder="$t('views.teacher.chat.inputPlaceholder')" @keydown.enter.prevent="send" /><el-button type="primary" :disabled="!draft.trim()" @click="send">{{ $t("views.teacher.chat.send") }}</el-button></footer>
        </template>
      </section>
      <aside class="tc-info" v-if="current">
        <h3>{{ $t("views.teacher.chat.studentInfo") }}</h3>
        <div class="tc-info-item"><span>{{ $t("views.teacher.chat.name") }}</span><span>{{ current.name }}</span></div>
        <div class="tc-info-item"><span>{{ $t("views.teacher.chat.grade") }}</span><span>{{ current.grade }}</span></div>
        <div class="tc-info-item"><span>{{ $t("views.teacher.chat.major") }}</span><span>{{ current.major }}</span></div>
        <div class="tc-info-section"><h4>{{ $t("views.teacher.chat.suggestion") }}</h4><p>{{ current.suggestion }}</p></div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, nextTick } from "vue";
import { Search } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";
const { t } = useI18n();
interface Msg { id: string; text: string; time: string; mine: boolean; }
interface Convo { id: string; name: string; role: string; grade: string; major: string; suggestion: string; lastMsg: string; lastTime: string; unread: number; messages: Msg[]; }
const searchKey = ref(""); const selectedId = ref("c1"); const draft = ref(""); const chatBodyRef = ref<HTMLDivElement>();
const convos = ref<Convo[]>([
  { id: "c1", name: "许星河", role: t("views.teacher.chat.roleStudent"), grade: "2023级", major: "软件工程", suggestion: "项目经历有亮点，建议补充量化指标后投递大厂。", lastMsg: "李老师好，我想请您帮我看看简历。", lastTime: "14:32", unread: 2, messages: [{ id: "m1", text: "李老师好，我想请您帮我看看简历。", time: "14:20", mine: false }, { id: "m2", text: "好的，发过来吧。", time: "14:22", mine: true }, { id: "m3", text: "这是我的 Java 后端投递版简历。", time: "14:25", mine: false }, { id: "m4", text: "整体结构清晰，项目经历可以补充量化指标。", time: "14:30", mine: true }, { id: "m5", text: "谢谢老师，我马上修改。", time: "14:32", mine: false }] },
  { id: "c2", name: "林晓晴", role: t("views.teacher.chat.roleStudent"), grade: "2023级", major: "人工智能", suggestion: "背景优秀，建议重点准备大模型方向的面试。", lastMsg: "老师，大模型方向面试该怎么准备？", lastTime: "13:10", unread: 1, messages: [{ id: "m1", text: "老师，大模型方向面试该怎么准备？", time: "13:05", mine: false }, { id: "m2", text: "重点准备 RAG、Agent 编排和 prompt 工程。", time: "13:10", mine: true }] },
  { id: "c3", name: "陈宇轩", role: t("views.teacher.chat.roleStudent"), grade: "2023级", major: "软件工程", suggestion: "前端基础扎实，建议多积累项目经历。", lastMsg: "谢谢老师。", lastTime: "昨天", unread: 0, messages: [{ id: "m1", text: "老师，前端方向就业前景怎么样？", time: "昨天 20:15", mine: false }, { id: "m2", text: "前端需求稳定，建议深耕 Vue/React 生态。", time: "昨天 20:30", mine: true }, { id: "m3", text: "谢谢老师。", time: "昨天 20:32", mine: false }] }
]);
const current = computed(() => convos.value.find(c => c.id === selectedId.value) ?? null);
const filteredConvos = computed(() => { if (!searchKey.value) return convos.value; const k = searchKey.value.toLowerCase(); return convos.value.filter(c => c.name.toLowerCase().includes(k)); });
const selectConvo = (id: string) => { selectedId.value = id; const c = convos.value.find(x => x.id === id); if (c) c.unread = 0; };
const send = () => { const text = draft.value.trim(); if (!text || !current.value) return; const now = new Date(); const time = `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`; current.value.messages.push({ id: `m${Date.now()}`, text, time, mine: true }); current.value.lastMsg = text; current.value.lastTime = time; draft.value = ""; nextTick(() => { if (chatBodyRef.value) chatBodyRef.value.scrollTop = chatBodyRef.value.scrollHeight; }); };
</script>

<style lang="scss" scoped>
.tc-page { display: flex; flex-direction: column; gap: 14px; height: 100%; }
.board-head { h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.tc-layout { display: grid; grid-template-columns: 240px 1fr 240px; gap: 14px; height: calc(100vh - 160px); min-height: 400px; }
.tc-list { display: flex; flex-direction: column; gap: 4px; padding: 10px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; overflow-y: auto; }
.tc-list-search { margin-bottom: 6px; }
.tc-item { display: flex; align-items: center; gap: 8px; padding: 8px; border: 1px solid transparent; border-radius: 10px; background: transparent; text-align: left; cursor: pointer; .tc-item-body { flex: 1; min-width: 0; } .tc-item-head { display: flex; justify-content: space-between; .tc-name { font-size: 13px; font-weight: 600; } .tc-time { font-size: 11px; color: var(--el-text-color-secondary); } } .tc-item-foot { display: flex; justify-content: space-between; align-items: center; margin-top: 2px; .tc-preview { font-size: 12px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; } .tc-badge { background: var(--el-color-danger); color: #fff; font-size: 11px; border-radius: 10px; padding: 0 6px; margin-left: 4px; } } &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); } &.active { background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); border-color: var(--el-color-primary); } }
.tc-chat { display: flex; flex-direction: column; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; overflow: hidden; }
.tc-chat-head { padding: 10px 14px; border-bottom: 1px solid var(--el-border-color-lighter); h3 { margin: 0; font-size: 15px; font-weight: 600; } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } }
.tc-chat-body { flex: 1; overflow-y: auto; padding: 14px; display: flex; flex-direction: column; gap: 10px; }
.tc-bubble-wrap { display: flex; flex-direction: column; align-items: flex-start; gap: 2px; .tc-bubble { max-width: 70%; padding: 8px 12px; border-radius: 12px 12px 12px 4px; background: var(--el-fill-color-light); font-size: 13px; line-height: 1.5; } .tc-bubble-time { font-size: 11px; color: var(--el-text-color-secondary); } &.mine { align-items: flex-end; .tc-bubble { border-radius: 12px 12px 4px 12px; background: var(--el-color-primary); color: #fff; } } }
.tc-chat-input { display: flex; gap: 8px; padding: 10px; border-top: 1px solid var(--el-border-color-lighter); align-items: flex-end; .el-button { flex-shrink: 0; } }
.tc-info { padding: 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; overflow-y: auto; h3 { margin: 0 0 10px; font-size: 15px; font-weight: 600; } .tc-info-item { display: flex; justify-content: space-between; font-size: 13px; padding: 4px 0; span:first-child { color: var(--el-text-color-secondary); } } .tc-info-section { margin-top: 12px; h4 { margin: 0 0 6px; font-size: 13px; font-weight: 600; color: var(--el-text-color-secondary); } p { margin: 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); } } }
@media (max-width: 900px) { .tc-layout { grid-template-columns: 1fr; height: auto; } }
</style>