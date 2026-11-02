<template>
  <div class="p-16px">
    <el-card shadow="never">
      <template #header>
        <div class="flex flex-items-center flex-justify-between">
          <div class="flex flex-items-center gap-8px">
            <span class="font-600 text-15px">{{ t("menu.notification.title") }}</span>
            <el-badge v-if="unreadCount > 0" :value="unreadCount" :max="99" type="danger" />
          </div>
          <el-button :icon="Check" type="primary" plain :disabled="!unreadCount" @click="markAllRead">
            {{ t("menu.notification.readAll") }}
          </el-button>
        </div>
      </template>

      <!-- 类型筛选 -->
      <div class="flex gap-8px m-b-16px flex-wrap-wrap">
        <el-radio-group v-model="filterType" @change="handleSearch">
          <el-radio-button value="">{{ t("menu.notification.all") }}</el-radio-button>
          <el-radio-button value="repair">{{ t("menu.notification.typeRepair") }}</el-radio-button>
          <el-radio-button value="workflow">{{ t("menu.notification.typeWorkflow") }}</el-radio-button>
          <el-radio-button value="announcement">{{ t("menu.notification.typeAnnouncement") }}</el-radio-button>
          <el-radio-button value="schedule">{{ t("menu.notification.typeSchedule") }}</el-radio-button>
          <el-radio-button value="system">{{ t("menu.notification.typeSystem") }}</el-radio-button>
        </el-radio-group>
      </div>

      <!-- 通知列表 -->
      <div v-loading="loading" class="notification-list">
        <el-empty v-if="!list.length" :description="t('menu.notification.empty')" />
        <div
          v-for="item in list"
          :key="item.id"
          class="notification-item"
          :class="{ 'is-unread': !item.is_read }"
          @click="handleClick(item)"
        >
          <div class="notification-icon">
            <el-icon :size="20"><component :is="typeIcon(item.type)" /></el-icon>
          </div>
          <div class="notification-body">
            <div class="notification-title-row">
              <span class="notification-title">{{ item.title }}</span>
              <el-tag v-if="!item.is_read" size="small" type="danger" effect="light">{{ t("menu.notification.unread") }}</el-tag>
            </div>
            <div class="notification-content">{{ item.content }}</div>
            <div class="notification-time">{{ formatTime(item.created_at) }}</div>
          </div>
        </div>
      </div>

      <!-- 分页 -->
      <div v-if="total > 0" class="flex flex-justify-end m-t-16px">
        <el-pagination
          v-model:current-page="pagination.page"
          v-model:page-size="pagination.pageSize"
          :total="total"
          :page-sizes="[10, 20, 50]"
          layout="total, prev, pager, next"
          background
          @size-change="loadList"
          @current-change="loadList"
        />
      </div>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
import { Check, Tools, Document, Bell, Calendar, Setting } from "@element-plus/icons-vue";
import {
  getNotificationListApi,
  markNotificationReadApi,
  type NotificationItem,
  type NotificationType
} from "@/api/notification.ts";

const { t } = useI18n();
const loading = ref<boolean>(false);
const list = ref<NotificationItem[]>([]);
const total = ref<number>(0);
const unreadCount = ref<number>(0);
const filterType = ref<NotificationType | "">("");

const pagination = reactive<{ page: number; pageSize: number }>({ page: 1, pageSize: 10 });

/** 类型图标 */
const typeIcon = (type: NotificationType) => {
  const map: Record<NotificationType, typeof Tools> = {
    repair: Tools,
    workflow: Document,
    announcement: Bell,
    schedule: Calendar,
    system: Setting
  };
  return map[type] ?? Bell;
};

/** 格式化时间 */
const formatTime = (s: string): string => {
  if (!s) return "";
  return new Date(s).toLocaleString("zh-CN", { month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit" });
};

/** 加载列表 */
const loadList = async () => {
  loading.value = true;
  try {
    const res = await getNotificationListApi({
      page: pagination.page,
      page_size: pagination.pageSize,
      type: filterType.value || undefined
    });
    list.value = res.list;
    total.value = res.total;
    unreadCount.value = res.unread_count;
  } catch {
    ElMessage.error(t("menu.notification.loadFail"));
    list.value = [];
  } finally {
    loading.value = false;
  }
};

/** 搜索 */
const handleSearch = () => {
  pagination.page = 1;
  loadList();
};

/** 点击通知：标记已读 */
const handleClick = async (item: NotificationItem) => {
  if (item.is_read) return;
  try {
    await markNotificationReadApi(item.id);
    item.is_read = true;
    unreadCount.value = Math.max(0, unreadCount.value - 1);
  } catch {
    /* 忽略 */
  }
};

/** 全部已读 */
const markAllRead = async () => {
  const unread = list.value.filter(n => !n.is_read);
  if (!unread.length) return;
  try {
    await Promise.all(unread.map(n => markNotificationReadApi(n.id)));
    unread.forEach(n => { n.is_read = true; });
    unreadCount.value = 0;
    ElMessage.success(t("msg.success"));
  } catch {
    ElMessage.error(t("menu.notification.readFail"));
  }
};

onMounted(() => loadList());
</script>

<style lang="scss" scoped>
.notification-list {
  min-height: 200px;
}
.notification-item {
  display: flex;
  gap: 12px;
  padding: 12px 16px;
  border-radius: 8px;
  cursor: pointer;
  transition: background 0.2s;
  margin-bottom: 4px;
  &:hover {
    background: var(--el-fill-color-light);
  }
  &.is-unread {
    background: var(--el-color-primary-light-9);
  }
}
.notification-icon {
  flex-shrink: 0;
  width: 40px;
  height: 40px;
  border-radius: 50%;
  background: var(--el-fill-color);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--el-color-primary);
}
.notification-body {
  flex: 1;
  min-width: 0;
}
.notification-title-row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 4px;
}
.notification-title {
  font-weight: 600;
  font-size: 14px;
}
.notification-content {
  font-size: 13px;
  color: var(--el-text-color-regular);
  line-height: 1.5;
  margin-bottom: 4px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.notification-time {
  font-size: 12px;
  color: var(--el-text-color-placeholder);
}
</style>