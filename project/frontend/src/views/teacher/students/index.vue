<template>
  <div class="ts-page">
    <header class="board-head"><div><h1>{{ $t("views.teacher.students.title") }}</h1><p class="board-sub">{{ $t("views.teacher.students.subtitle") }}</p></div></header>
    <div class="ts-stats">
      <div class="ts-stat-card"><span class="ts-stat-num">{{ students.length }}</span><span class="ts-stat-label">{{ $t("views.teacher.students.total") }}</span></div>
      <div class="ts-stat-card"><span class="ts-stat-num text-success">{{ confirmedCount }}</span><span class="ts-stat-label">{{ $t("views.teacher.students.confirmed") }}</span></div>
      <div class="ts-stat-card"><span class="ts-stat-num text-warning">{{ students.length - confirmedCount }}</span><span class="ts-stat-label">{{ $t("views.teacher.students.unregistered") }}</span></div>
    </div>
    <div class="ts-filter"><el-input v-model="searchKey" size="small" style="width:200px" :placeholder="$t('views.teacher.students.search')" :prefix-icon="Search" clearable /><el-select v-model="statusFilter" size="small" style="width:120px"><el-option :label="$t('views.teacher.students.allStatus')" value="" /><el-option :label="$t('views.teacher.students.confirmed')" value="confirmed" /><el-option :label="$t('views.teacher.students.unregistered')" value="pending" /></el-select></div>
    <el-table :data="filteredStudents" stripe>
      <el-table-column :label="$t('views.teacher.students.t.name')" prop="name" width="80" />
      <el-table-column :label="$t('views.teacher.students.t.grade')" prop="grade" width="80" />
      <el-table-column :label="$t('views.teacher.students.t.major')" prop="major" />
      <el-table-column :label="$t('views.teacher.students.t.gpa')" prop="gpa" width="60" />
      <el-table-column :label="$t('views.teacher.students.t.destination')" width="120"><template #default="{ row }"><el-tag v-if="row.destination" :type="row.destType === 'job' ? 'primary' : 'success'" size="small" effect="light">{{ row.destination }}</el-tag><span v-else class="ts-empty">—</span></template></el-table-column>
      <el-table-column :label="$t('views.teacher.students.t.target')" prop="target" width="120" />
      <el-table-column :label="$t('views.teacher.students.t.status')" width="90"><template #default="{ row }"><el-tag :type="row.destination ? 'success' : 'warning'" size="small" effect="light">{{ row.destination ? $t('views.teacher.students.confirmed') : $t('views.teacher.students.unregistered') }}</el-tag></template></el-table-column>
    </el-table>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useI18n } from "vue-i18n";
import { Search } from "@element-plus/icons-vue";
const { t } = useI18n();
interface Student { id: string; name: string; grade: string; major: string; gpa: string; destination: string; destType: "job" | "study" | ""; target: string; }
const searchKey = ref(""); const statusFilter = ref("");
const students = ref<Student[]>([
  { id: "s1", name: "许星河", grade: "2023级", major: "软件工程", gpa: "3.41", destination: "字节跳动", destType: "job", target: "清华大学" },
  { id: "s2", name: "林晓晴", grade: "2023级", major: "人工智能", gpa: "3.65", destination: "保研北大", destType: "study", target: "北京大学" },
  { id: "s3", name: "陈宇轩", grade: "2023级", major: "软件工程", gpa: "3.28", destination: "蚂蚁集团", destType: "job", target: "浙江大学" },
  { id: "s4", name: "赵敏", grade: "2023级", major: "统计学", gpa: "3.52", destination: "", destType: "", target: "复旦大学" },
  { id: "s5", name: "张伟", grade: "2023级", major: "计算机科学", gpa: "3.48", destination: "字节跳动", destType: "job", target: "浙江大学" },
  { id: "s6", name: "王芳", grade: "2023级", major: "数据科学", gpa: "3.58", destination: "考研清华", destType: "study", target: "清华大学" },
  { id: "s7", name: "刘洋", grade: "2023级", major: "软件工程", gpa: "3.20", destination: "", destType: "", target: "华中科技大学" },
  { id: "s8", name: "孙琳", grade: "2023级", major: "信息工程", gpa: "3.45", destination: "腾讯", destType: "job", target: "电子科技大学" }
]);
const confirmedCount = computed(() => students.value.filter(s => s.destination).length);
const filteredStudents = computed(() => { let l = students.value.slice(); if (statusFilter.value === "confirmed") l = l.filter(s => s.destination); else if (statusFilter.value === "pending") l = l.filter(s => !s.destination); if (searchKey.value) { const k = searchKey.value.toLowerCase(); l = l.filter(s => s.name.toLowerCase().includes(k) || s.major.toLowerCase().includes(k)); } return l; });
</script>

<style lang="scss" scoped>
.ts-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.ts-stats { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; }
.ts-stat-card { display: flex; flex-direction: column; align-items: center; padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; .ts-stat-num { font-size: 28px; font-weight: 700; color: var(--el-color-primary); } .text-success { color: var(--el-color-success); } .text-warning { color: var(--el-color-warning); } .ts-stat-label { font-size: 13px; color: var(--el-text-color-secondary); margin-top: 4px; } }
.ts-filter { display: flex; gap: 8px; }
.ts-empty { color: var(--el-text-color-secondary); }
</style>