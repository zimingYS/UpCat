<template>
  <StudentRoster mode="admin" />
</template>

<script setup lang="ts">
/**
 * 管理端学生名单：与管理端同款两栏名单组件，额外提供「分配指导老师」。
 * 具体实现见 components/students/StudentRoster.vue（教师端复用同一组件，仅数据范围不同）。
 */
import StudentRoster from "@/components/students/StudentRoster.vue";
</script>
