<template>
  <el-popover placement="bottom-end" :width="340" trigger="click" popper-class="notification-popper">
    <template #reference>
      <div class="bell" :title="t('menu.portal.notification.title')">
        <el-badge :value="unread" :hidden="unread === 0" :max="99">
          <el-icon :size="18"><Bell /></el-icon>
        </el-badge>
      </div>
    </template>

    <div class="bell-panel">
      <header class="bell-head">
        <span class="bell-title">{{ t("menu.portal.notification.title") }}</span>
        <span class="bell-state" :class="{ on: connected }">
          {{ connected ? t("menu.portal.notification.connected") : t("menu.portal.notification.offline") }}
        </span>
      </header>

      <el-scrollbar max-height="320px">
        <p v-if="!items.length" class="bell-empty">{{ t("menu.portal.notification.empty") }}</p>
        <div
          v-for="item in items"
          :key="item.id"
          class="bell-item"
          :class="{ unread: !item.is_read }"
          @click="handleClick(item)"
        >
          <p class="item-title">{{ item.title }}</p>
          <p class="item-content">{{ item.content }}</p>
          <p class="item-time">{{ formatTime(item.created_at) }}</p>
        </div>
      </el-scrollbar>
    </div>
  </el-popover>
</template>

<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { Bell } from "@element-plus/icons-vue";
import { useRouter } from "vue-router";
import { useNotificationSocket } from "@/composables/useNotificationSocket.ts";
import type { NotificationItem } from "@/api/notification.ts";

const { t } = useI18n();
const router = useRouter();
const { items, unread, connected, markRead } = useNotificationSocket();

const formatTime = (iso: string) => {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "";
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
};

const handleClick = async (item: NotificationItem) => {
  await markRead(item);
  if (item.link) router.push(item.link);
};
</script>

<style lang="scss" scoped>
.bell {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border-radius: 10px;
  cursor: pointer;
  color: var(--el-text-color-regular);
  transition: background-color 0.18s;
}
.bell:hover { background: var(--el-fill-color-light); }

.bell-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--el-border-color-lighter);
}
.bell-title { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.bell-state { font-size: 11px; color: var(--el-text-color-placeholder); }
.bell-state.on { color: var(--el-color-success); }

.bell-empty { margin: 24px 0; text-align: center; font-size: 13px; color: var(--el-text-color-secondary); }

.bell-item {
  padding: 10px 4px;
  border-bottom: 1px solid var(--el-border-color-lighter);
  cursor: pointer;
}
.bell-item:last-child { border-bottom: none; }
.bell-item:hover { background: var(--el-fill-color-lighter); }
.item-title { margin: 0; font-size: 13px; font-weight: 600; color: var(--el-text-color-primary); }
.item-content {
  margin: 4px 0 0;
  font-size: 12px;
  line-height: 1.5;
  color: var(--el-text-color-regular);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.item-time { margin: 4px 0 0; font-size: 11px; color: var(--el-text-color-placeholder); }
.bell-item.unread .item-title::before {
  content: "";
  display: inline-block;
  width: 6px;
  height: 6px;
  margin-right: 6px;
  border-radius: 50%;
  background: var(--el-color-danger);
  vertical-align: middle;
}
</style>
