<template>
  <StudentRoster mode="teacher" />
</template>

<script setup lang="ts">
/**
 * 教师端「我的学生」：与管理端学生名单同一套 UI，数据接口换成 /teacher/students，
 * 只显示 advisor_id = 当前登录教师 的学生，并可在详情里确认 / 退回去向登记。
 */
import StudentRoster from "@/components/students/StudentRoster.vue";
</script>
