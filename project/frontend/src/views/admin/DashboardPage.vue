<template>
  <div class="p-16px">
    <!-- 顶部统计卡片 -->
    <el-row :gutter="16">
      <el-col v-for="(item, idx) in statCards" :key="idx" :xs="12" :sm="8" :md="4">
        <el-card shadow="never" class="m-b-16px">
          <div class="flex flex-items-center gap-12px">
            <el-icon :size="28" :color="item.color"><component :is="item.icon" /></el-icon>
            <div class="flex flex-col">
              <span class="text-22px font-700 text-[--el-text-color-primary]">{{ item.value }}</span>
              <span class="text-12px text-[--el-text-color-secondary]">{{ item.label }}</span>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- 左右两栏：最近文档任务 / 最近工单 -->
    <el-row :gutter="16">
      <el-col :xs="24" :md="14">
        <el-card shadow="never" class="m-b-16px">
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="text-15px font-600">最近文档处理任务</span>
              <el-link type="primary" :underline="false" @click="goDocument">查看全部 →</el-link>
            </div>
          </template>
          <el-table :data="docTasks" size="small" stripe>
            <el-table-column prop="name" label="文档名" min-width="180" show-overflow-tooltip />
            <el-table-column prop="status" label="状态" width="100">
              <template #default="{ row }">
                <el-tag size="small" :type="docStatusType(row.status)">{{ row.status }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="time" label="处理时间" width="160" />
          </el-table>
        </el-card>
      </el-col>
      <el-col :xs="24" :md="10">
        <el-card shadow="never" class="m-b-16px">
          <template #header>
            <div class="flex flex-items-center flex-justify-between">
              <span class="text-15px font-600">最近工单</span>
              <el-link type="primary" :underline="false" @click="goRepair">查看全部 →</el-link>
            </div>
          </template>
          <el-table :data="recentRepairs" size="small" stripe>
            <el-table-column prop="no" label="工单号" width="110" />
            <el-table-column prop="category" label="类别" width="90" />
            <el-table-column prop="status" label="状态" width="90">
              <template #default="{ row }">
                <el-tag size="small" :type="repairStatusType(row.status)">{{ row.status }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="time" label="提交时间" min-width="140" />
          </el-table>
        </el-card>
      </el-col>
    </el-row>

    <!-- 底部：AI 问答统计 -->
    <el-card shadow="never">
      <template #header>
        <span class="text-15px font-600">AI 问答统计</span>
      </template>
      <el-row :gutter="16">
        <el-col v-for="(item, idx) in aiStats" :key="idx" :xs="12" :sm="6">
          <div class="flex flex-col flex-items-center p-16px bg-[--el-fill-color-light] rounded-8px">
            <span class="text-28px font-700 text-[--el-color-primary]">{{ item.value }}</span>
            <span class="text-13px text-[--el-text-color-regular] m-t-8px">{{ item.label }}</span>
          </div>
        </el-col>
      </el-row>
      <div class="m-t-16px text-12px text-[--el-text-color-secondary]">
        统计周期：近 7 天 · 更新时间：{{ updateTime }}
      </div>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useRouter } from "vue-router";
import { Document, Files, DocumentChecked, ChatDotRound, Warning, Tools } from "@element-plus/icons-vue";

const router = useRouter();

const statCards = ref([
  { label: "文档总数", value: 128, icon: Document, color: "#409EFF" },
  { label: "知识片段数", value: 3680, icon: Files, color: "#67C23A" },
  { label: "待审核文档", value: 6, icon: DocumentChecked, color: "#E6A23C" },
  { label: "问答次数", value: 1520, icon: ChatDotRound, color: "#909399" },
  { label: "待受理工单", value: 4, icon: Warning, color: "#F56C6C" },
  { label: "处理中工单", value: 9, icon: Tools, color: "#9B59B6" }
]);

const docTasks = ref([
  { name: "2024年秋季学期校历.pdf", status: "处理中", time: "2024-09-10 14:23" },
  { name: "学生手册（修订版）.docx", status: "已完成", time: "2024-09-10 11:08" },
  { name: "实验室安全管理办法.pdf", status: "已完成", time: "2024-09-09 16:42" },
  { name: "奖学金评定通知.docx", status: "失败", time: "2024-09-09 09:15" },
  { name: "宿舍管理规程.pdf", status: "已完成", time: "2024-09-08 18:30" }
]);

const recentRepairs = ref([
  { no: "WX20240910001", category: "水电", status: "待受理", time: "2024-09-10 08:12" },
  { no: "WX20240910002", category: "网络", status: "处理中", time: "2024-09-10 09:35" },
  { no: "WX20240909007", category: "家具", status: "已完成", time: "2024-09-09 15:20" },
  { no: "WX20240908012", category: "门窗", status: "已派单", time: "2024-09-08 10:48" },
  { no: "WX20240907003", category: "其他", status: "已驳回", time: "2024-09-07 14:05" }
]);

const aiStats = ref([
  { label: "总问答次数", value: 1520 },
  { label: "日均问答", value: 217 },
  { label: "平均响应时长(ms)", value: 860 },
  { label: "用户满意度", value: "92%" }
]);

const updateTime = ref("2024-09-10 15:00");

const docStatusType = (s: string) => {
  return s === "已完成" ? "success" : s === "处理中" ? "warning" : s === "失败" ? "danger" : "info";
};

const repairStatusType = (s: string) => {
  const map: Record<string, any> = {
    待受理: "warning",
    处理中: "primary",
    已派单: "info",
    已完成: "success",
    已驳回: "danger"
  };
  return map[s] || "info";
};

const goDocument = () => router.push("/admin/documents");
const goRepair = () => router.push("/admin/repairs");

onMounted(() => {
  // TODO: 调用后端接口加载工作台统计数据
  // api.dashboard.getStats().then(res => { statCards.value = res.statCards; ... });
});
</script>