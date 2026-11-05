<template>
  <div class="p-16px">
    <el-card shadow="never">
      <div class="flex flex-items-center flex-justify-center h-200px">
        <el-icon class="m-r-8px" :size="20"><Loading /></el-icon>
        <span class="text-14px text-[--el-text-color-regular]">{{ $t('views.adminIndex.loading') }}</span>
      </div>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from "vue";
import { useRouter } from "vue-router";
import { Loading } from "@element-plus/icons-vue";

const router = useRouter();

onMounted(() => {
  // 管理端入口：直接重定向到工作台
  router.replace("/admin/dashboard");
});
</script>