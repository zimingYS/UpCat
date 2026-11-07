<template>
  <div class="settings-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.admin.settings.title") }}</h1>
        <p class="board-sub">{{ $t("views.admin.settings.subtitle") }}</p>
      </div>
    </header>

    <div class="settings-layout">
      <!-- 左侧二级菜单 -->
      <nav class="sub-menu">
        <button
          v-for="tab in tabs"
          :key="tab.key"
          type="button"
          class="sub-tab"
          :class="{ active: activeTab === tab.key }"
          @click="activeTab = tab.key"
        >
          <span class="sub-tab-title">{{ tab.title }}</span>
          <span class="sub-tab-desc">{{ tab.desc }}</span>
        </button>
      </nav>

      <!-- 右侧内容 -->
      <div class="sub-content">
        <!-- 服务状态 -->
        <template v-if="activeTab === 'service'">
          <div class="card-head-row">
            <h2>{{ $t("views.admin.settings.service.title") }}</h2>
            <el-button size="small" @click="refresh">
              <el-icon><Refresh /></el-icon>{{ $t("views.admin.settings.service.refresh") }}
            </el-button>
          </div>
          <p class="card-tip">{{ $t("views.admin.settings.service.tip") }}</p>
          <div class="service-list">
            <div v-for="svc in services" :key="svc.name" class="service-row">
              <div class="svc-info">
                <span class="svc-name">{{ svc.name }}</span>
                <span class="svc-desc">{{ svc.desc }}</span>
              </div>
              <el-tag size="small" :type="svc.status === 'ok' ? 'success' : 'warning'" effect="light">
                {{ svc.status === 'ok' ? $t('views.admin.settings.service.ok') : $t('views.admin.settings.service.loading') }}
              </el-tag>
            </div>
          </div>
          <div class="stat-cards">
            <article v-for="stat in jvmStats" :key="stat.label" class="mini-card">
              <span class="mini-label">{{ stat.label }}</span>
              <span class="mini-value">{{ stat.value }}</span>
            </article>
          </div>
        </template>

        <!-- 缓存管理 -->
        <template v-if="activeTab === 'cache'">
          <h2>{{ $t("views.admin.settings.cache.title") }}</h2>
          <p class="card-tip">{{ $t("views.admin.settings.cache.tip") }}</p>
          <div class="cache-list">
            <div v-for="cache in caches" :key="cache.name" class="cache-row">
              <div class="svc-info">
                <span class="svc-name">{{ cache.name }}</span>
                <span class="svc-desc">{{ cache.desc }}</span>
              </div>
              <div class="flex flex-items-center gap-8px">
                <span class="text-12px text-[--el-text-color-secondary]">{{ cache.size }}</span>
                <el-button text size="small" type="primary">{{ $t("views.admin.settings.cache.clear") }}</el-button>
              </div>
            </div>
          </div>
        </template>

        <!-- 系统信息 -->
        <template v-if="activeTab === 'info'">
          <h2>{{ $t("views.admin.settings.info.title") }}</h2>
          <p class="card-tip">{{ $t("views.admin.settings.info.tip") }}</p>
          <div class="info-grid">
            <article v-for="info in systemInfo" :key="info.label" class="info-card">
              <span class="info-label">{{ info.label }}</span>
              <span class="info-value">{{ info.value }}</span>
            </article>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { Refresh } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

const tabs = computed(() => [
  { key: "service", title: t("views.admin.settings.service.title"), desc: t("views.admin.settings.service.desc") },
  { key: "cache", title: t("views.admin.settings.cache.title"), desc: t("views.admin.settings.cache.desc") },
  { key: "info", title: t("views.admin.settings.info.title"), desc: t("views.admin.settings.info.desc") }
]);

const activeTab = ref("service");

const services = ref([
  { name: "任务队列 (agent_queue)", desc: "智能体任务调度队列", status: "ok" },
  { name: "Redis 缓存服务", desc: "会话/验证码/限流缓存", status: "ok" },
  { name: "向量库引擎 (weaviate / milvus)", desc: "知识库向量检索", status: "loading" },
  { name: "关系数据库 (PostgreSQL)", desc: "核心业务数据", status: "ok" },
  { name: "对象存储 (阿里云 OSS)", desc: "文档/图片存储", status: "ok" }
]);

const jvmStats = computed(() => [
  { label: t("views.admin.settings.service.jvmUsed"), value: "256 MB" },
  { label: t("views.admin.settings.service.jvmFree"), value: "128 MB" },
  { label: t("views.admin.settings.service.jvmTotal"), value: "384 MB" },
  { label: t("views.admin.settings.service.users"), value: "28" },
  { label: t("views.admin.settings.service.storage"), value: "1.2 GB" }
]);

const caches = ref([
  { name: "会话缓存", desc: "用户登录态", size: "12 条" },
  { name: "验证码缓存", desc: "图形验证码", size: "3 条" },
  { name: "字典缓存", desc: "全局字典", size: "48 条" },
  { name: "知识库缓存", desc: "文档元数据", size: "101 条" },
  { name: "限流缓存", desc: "API 限流计数", size: "0 条" }
]);

const systemInfo = computed(() => [
  { label: t("views.admin.settings.info.version"), value: "v1.0.0" },
  { label: t("views.admin.settings.info.env"), value: "development" },
  { label: t("views.admin.settings.info.rust"), value: "1.82.0" },
  { label: t("views.admin.settings.info.db"), value: "PostgreSQL 16" },
  { label: t("views.admin.settings.info.demoAccounts"), value: "student / teacher / admin" },
  { label: t("views.admin.settings.info.demoPassword"), value: "abc123456" }
]);

const refresh = () => { services.value = [...services.value]; };
</script>

<style lang="scss" scoped>
.settings-page { color: var(--el-text-color-primary); }

.board-head { margin-bottom: 16px; }
.board-head h1 { margin: 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }
.board-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }

.settings-layout {
  display: grid;
  grid-template-columns: 220px 1fr;
  gap: 16px;
}

.sub-menu { display: flex; flex-direction: column; gap: 6px; }
.sub-tab {
  display: flex; flex-direction: column; gap: 2px;
  padding: 12px 14px; border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 12px; background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  color: var(--el-text-color-regular); font: inherit; text-align: left; cursor: pointer;
  transition: all 0.18s ease;
}
.sub-tab:hover { color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent); }
.sub-tab.active {
  background: color-mix(in srgb, var(--el-color-primary) 16%, var(--el-bg-color));
  color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent);
}
.sub-tab-title { font-size: 14px; font-weight: 600; }
.sub-tab-desc { font-size: 12px; opacity: 0.7; }

.sub-content {
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
  min-height: 400px;
}
.card-head-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.sub-content h2 { margin: 0 0 4px; font-size: 16px; font-weight: 600; }
.card-tip { margin: 0 0 14px; font-size: 12px; color: var(--el-text-color-secondary); }

.service-list, .cache-list { display: flex; flex-direction: column; gap: 8px; margin-bottom: 16px; }
.service-row, .cache-row {
  display: flex; align-items: center; justify-content: space-between; gap: 8px;
  padding: 10px 14px; border-radius: 10px;
  background: color-mix(in srgb, var(--el-bg-color-page) 60%, transparent);
}
.svc-info { display: flex; flex-direction: column; gap: 2px; }
.svc-name { font-size: 13px; font-weight: 500; }
.svc-desc { font-size: 12px; color: var(--el-text-color-secondary); }

.stat-cards { display: grid; grid-template-columns: repeat(5, 1fr); gap: 10px; }
.mini-card {
  display: flex; flex-direction: column; gap: 4px; padding: 12px;
  border-radius: 10px; background: color-mix(in srgb, var(--el-bg-color-page) 60%, transparent);
}
.mini-label { font-size: 12px; color: var(--el-text-color-secondary); }
.mini-value { font-size: 18px; font-weight: 700; color: var(--el-color-primary); }

.info-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 10px; }
.info-card {
  display: flex; flex-direction: column; gap: 4px; padding: 12px 14px;
  border-radius: 10px; background: color-mix(in srgb, var(--el-bg-color-page) 60%, transparent);
}
.info-label { font-size: 12px; color: var(--el-text-color-secondary); }
.info-value { font-size: 14px; font-weight: 500; }

@media (max-width: 960px) {
  .settings-layout { grid-template-columns: 1fr; }
  .stat-cards { grid-template-columns: repeat(2, 1fr); }
  .info-grid { grid-template-columns: 1fr; }
}
</style>