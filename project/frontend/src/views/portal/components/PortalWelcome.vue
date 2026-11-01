<template>
  <div class="portal-welcome">
    <div class="portal-welcome-content">
      <h2 class="portal-welcome-title">{{ $t("menu.portal.welcome.greeting") }}，{{ userStore.loginName || "同学" }}</h2>
      <p class="portal-welcome-sub">{{ $t("menu.portal.welcome.dateWeather") }}</p>
      <p class="portal-welcome-desc">{{ $t("menu.portal.welcome.summary") }}</p>
      <div class="flex flex-items-center gap-24px m-t-16px flex-wrap-wrap">
        <div class="portal-stat">
          <span class="portal-stat-num">9</span>
          <span class="portal-stat-label">{{ $t("menu.portal.welcome.stats.processing") }}</span>
        </div>
        <div class="portal-stat">
          <span class="portal-stat-num">5</span>
          <span class="portal-stat-label">{{ $t("menu.portal.welcome.stats.todoToday") }}</span>
        </div>
        <div class="portal-stat">
          <span class="portal-stat-num">7</span>
          <span class="portal-stat-label">{{ $t("menu.portal.welcome.stats.unreadNotice") }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import useUserStore from "@/stores/modules/user.ts";

const userStore = useUserStore();
</script>

<style lang="scss" scoped>
.portal-welcome {
  border-radius: 12px;
  padding: 24px;
  color: #fff;
  background:
    linear-gradient(135deg, rgba(var(--el-color-primary-rgb), 0.92), rgba(var(--el-color-primary-rgb), 0.72)),
    radial-gradient(400px circle at 90% 10%, rgba(255, 255, 255, 0.25), transparent 70%);
}
.portal-welcome-title {
  font-size: 22px;
  font-weight: 700;
  margin: 0;
}
.portal-welcome-sub {
  font-size: 13px;
  opacity: 0.9;
  margin: 6px 0 0;
}
.portal-welcome-desc {
  font-size: 14px;
  opacity: 0.95;
  margin: 8px 0 0;
}
.portal-stat {
  display: flex;
  flex-direction: column;
}
.portal-stat-num {
  font-size: 22px;
  font-weight: 700;
}
.portal-stat-label {
  font-size: 12px;
  opacity: 0.9;
}
</style>