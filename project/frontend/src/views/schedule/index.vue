<template>
  <div class="p-16px">
    <el-card shadow="never">
      <template #header>
        <div class="flex flex-items-center flex-justify-between">
          <span class="font-600 text-15px">{{ t("menu.schedule.title") }}</span>
          <div class="flex gap-8px">
            <el-upload
              :show-file-list="false"
              :before-upload="handleImport"
              accept=".csv,.xlsx,.xls"
            >
              <el-button :icon="Upload" type="primary" plain>{{ t("menu.schedule.import") }}</el-button>
            </el-upload>
            <el-button :icon="Refresh" @click="loadData">{{ t("menu.schedule.refresh") }}</el-button>
          </div>
        </div>
      </template>

      <el-tabs v-model="activeTab" @tab-change="loadData">
        <!-- 今日课表 -->
        <el-tab-pane :label="t('menu.schedule.today')" name="today">
          <div v-loading="loading" class="schedule-today">
            <div class="schedule-date">{{ todayLabel }}</div>
            <el-empty v-if="!todayCourses.length && !todayEvents.length" :description="t('menu.schedule.empty')" />
            <template v-else>
              <div v-if="todayCourses.length" class="schedule-section">
                <div class="schedule-section-title">{{ t("menu.schedule.courses") }}</div>
                <div
                  v-for="c in todayCourses"
                  :key="c.id"
                  class="course-card"
                  :style="{ borderLeftColor: c.color || 'var(--el-color-primary)' }"
                >
                  <div class="course-card-header">
                    <span class="course-title">{{ c.title }}</span>
                    <el-tag size="small" effect="light">{{ periodText(c.start_period, c.end_period) }}</el-tag>
                  </div>
                  <div class="course-card-meta">
                    <span><el-icon><Location /></el-icon>{{ c.location }}</span>
                    <span><el-icon><User /></el-icon>{{ c.teacher }}</span>
                  </div>
                </div>
              </div>
              <div v-if="todayEvents.length" class="schedule-section">
                <div class="schedule-section-title">{{ t("menu.schedule.events") }}</div>
                <div v-for="e in todayEvents" :key="e.id" class="event-card">
                  <div class="event-title">{{ e.title }}</div>
                  <div class="event-meta">
                    <span><el-icon><Clock /></el-icon>{{ formatTime(e.start_at) }} - {{ formatTime(e.end_at) }}</span>
                    <span v-if="e.location"><el-icon><Location /></el-icon>{{ e.location }}</span>
                  </div>
                </div>
              </div>
            </template>
          </div>
        </el-tab-pane>

        <!-- 周课表 -->
        <el-tab-pane :label="t('menu.schedule.week')" name="week">
          <div v-loading="loading" class="schedule-week">
            <div class="flex flex-items-center flex-justify-center gap-12px m-b-16px">
              <el-button :icon="ArrowLeft" text :disabled="weekLoading" @click="changeWeek(-1)" />
              <span class="week-label">{{ t("menu.schedule.weekNum", { n: weekData?.week ?? 1 }) }}</span>
              <el-button :icon="ArrowRight" text :disabled="weekLoading" @click="changeWeek(1)" />
            </div>
            <el-empty v-if="!weekCourses.length && !weekEvents.length" :description="t('menu.schedule.empty')" />
            <el-row v-else :gutter="12">
              <el-col v-for="d in 7" :key="d" :xs="24" :sm="12" :md="8" :lg="6" :xl="6">
                <div class="week-day-col">
                  <div class="week-day-header">{{ weekdayText(d - 1) }}</div>
                  <div class="week-day-body">
                    <div
                      v-for="c in coursesByDay(d - 1)"
                      :key="c.id"
                      class="week-course-card"
                      :style="{ borderLeftColor: c.color || 'var(--el-color-primary)' }"
                    >
                      <div class="week-course-title">{{ c.title }}</div>
                      <div class="week-course-period">{{ periodText(c.start_period, c.end_period) }}</div>
                      <div class="week-course-meta">@{{ c.location }}</div>
                    </div>
                    <div v-if="!coursesByDay(d - 1).length" class="week-day-empty">{{ t("menu.schedule.noCourse") }}</div>
                  </div>
                </div>
              </el-col>
            </el-row>
          </div>
        </el-tab-pane>
      </el-tabs>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
import { Upload, Refresh, Location, User, Clock, ArrowLeft, ArrowRight } from "@element-plus/icons-vue";
import {
  getTodayScheduleApi,
  getWeekScheduleApi,
  importScheduleApi,
  type CourseItem,
  type ScheduleEvent,
  type TodayScheduleResult,
  type WeekScheduleResult
} from "@/api/schedule.ts";

const { t } = useI18n();
const activeTab = ref<"today" | "week">("today");
const loading = ref<boolean>(false);
const weekLoading = ref<boolean>(false);

const todayData = ref<TodayScheduleResult | null>(null);
const weekData = ref<WeekScheduleResult | null>(null);
const currentWeek = ref<number>(1);

const todayCourses = computed<CourseItem[]>(() => todayData.value?.courses ?? []);
const todayEvents = computed<ScheduleEvent[]>(() => todayData.value?.events ?? []);
const weekCourses = computed<CourseItem[]>(() => weekData.value?.courses ?? []);
const weekEvents = computed<ScheduleEvent[]>(() => weekData.value?.events ?? []);

const todayLabel = computed<string>(() => {
  const d = todayData.value?.date;
  if (!d) return t("menu.schedule.today");
  return new Date(d).toLocaleDateString("zh-CN", { year: "numeric", month: "long", day: "numeric", weekday: "long" });
});

/** 节次文本 */
const periodText = (start: number, end: number): string => {
  return start === end ? `第${start}节` : `第${start}-${end}节`;
};

/** 周几文本 */
const weekdayText = (day: number): string => {
  const names = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
  return names[day] ?? "";
};

/** 格式化时间 */
const formatTime = (s: string): string => {
  if (!s) return "";
  return new Date(s).toLocaleTimeString("zh-CN", { hour: "2-digit", minute: "2-digit" });
};

/** 按天筛选课程 */
const coursesByDay = (day: number): CourseItem[] => {
  return weekCourses.value.filter(c => c.weekday === day);
};

/** 加载今日 */
const loadToday = async () => {
  loading.value = true;
  try {
    todayData.value = await getTodayScheduleApi();
  } catch {
    ElMessage.error(t("menu.schedule.loadFail"));
    todayData.value = null;
  } finally {
    loading.value = false;
  }
};

/** 加载周 */
const loadWeek = async () => {
  weekLoading.value = true;
  loading.value = true;
  try {
    weekData.value = await getWeekScheduleApi({ week: currentWeek.value });
  } catch {
    ElMessage.error(t("menu.schedule.loadFail"));
    weekData.value = null;
  } finally {
    weekLoading.value = false;
    loading.value = false;
  }
};

/** 切换周 */
const changeWeek = (delta: number): void => {
  currentWeek.value = Math.max(1, currentWeek.value + delta);
  loadWeek();
};

/** 加载数据 */
const loadData = (): void => {
  if (activeTab.value === "today") loadToday();
  else loadWeek();
};

/** 导入课表 */
const handleImport = (file: File): boolean => {
  const reader = new FileReader();
  reader.onload = async () => {
    try {
      const ext = file.name.split(".").pop()?.toLowerCase() ?? "";
      const source = ext === "csv" ? "excel" : "excel";
      await importScheduleApi({ source, content: String(reader.result) });
      ElMessage.success(t("menu.schedule.importSuccess"));
      loadData();
    } catch {
      ElMessage.error(t("menu.schedule.importFail"));
    }
  };
  reader.readAsText(file);
  return false;
};

onMounted(() => loadToday());
</script>

<style lang="scss" scoped>
.schedule-date {
  font-size: 15px;
  font-weight: 600;
  color: var(--el-text-color-primary);
  margin-bottom: 16px;
}
.schedule-section {
  margin-bottom: 24px;
}
.schedule-section-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--el-text-color-secondary);
  margin-bottom: 12px;
}
.course-card {
  border-left: 3px solid var(--el-color-primary);
  padding: 12px 16px;
  background: var(--el-fill-color-light);
  border-radius: 6px;
  margin-bottom: 8px;
}
.course-card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
}
.course-title {
  font-weight: 600;
  font-size: 14px;
}
.course-card-meta {
  display: flex;
  gap: 16px;
  font-size: 12px;
  color: var(--el-text-color-secondary);
  span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
}
.event-card {
  padding: 10px 16px;
  background: var(--el-fill-color-lighter);
  border-radius: 6px;
  margin-bottom: 8px;
}
.event-title {
  font-weight: 600;
  font-size: 13px;
  margin-bottom: 4px;
}
.event-meta {
  display: flex;
  gap: 16px;
  font-size: 12px;
  color: var(--el-text-color-secondary);
  span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
}
.week-label {
  font-size: 15px;
  font-weight: 600;
  min-width: 80px;
  text-align: center;
}
.week-day-col {
  margin-bottom: 16px;
}
.week-day-header {
  font-size: 13px;
  font-weight: 600;
  text-align: center;
  padding: 6px 0;
  background: var(--el-fill-color);
  border-radius: 4px;
  margin-bottom: 8px;
}
.week-day-body {
  min-height: 60px;
}
.week-course-card {
  border-left: 3px solid var(--el-color-primary);
  padding: 8px 10px;
  background: var(--el-fill-color-light);
  border-radius: 4px;
  margin-bottom: 6px;
}
.week-course-title {
  font-size: 13px;
  font-weight: 600;
  margin-bottom: 2px;
}
.week-course-period {
  font-size: 11px;
  color: var(--el-color-primary);
}
.week-course-meta {
  font-size: 11px;
  color: var(--el-text-color-secondary);
}
.week-day-empty {
  font-size: 12px;
  color: var(--el-text-color-placeholder);
  text-align: center;
  padding: 12px 0;
}
</style>