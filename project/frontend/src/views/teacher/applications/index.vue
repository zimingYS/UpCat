<script setup lang="ts">
/**
 * 教师端「投递与面试」
 *
 * 与管理员同一套流转能力，数据范围由后端按登录人收窄到「本人发布的职位」：
 * 推进投递（待筛选 → 筛选中 → 面试中 → 发 Offer → 已接受 / 已结束）、
 * 查看面试与 Offer、处理学生的面试改期申请。
 */
import { computed, onMounted, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import FlowBoard from "@/components/jobs/FlowBoard.vue";
import {
  jobFlowApi,
  type FlowSummary,
  type InterviewItem
} from "@/api/admin/jobFlow.ts";

const route = useRoute();
const router = useRouter();

/** 从职位管理「查看投递」跳转时携带的职位过滤 */
const jobId = computed(() => (typeof route.query.job === "string" ? route.query.job : ""));

const clearJob = (): void => {
  void router.replace({ path: "/teacher/applications", query: {} });
};

const tabs = [
  { key: "applications", label: "投递处理" },
  { key: "interview", label: "面试与 Offer" }
] as const;
const tab = ref<"applications" | "interview">("applications");

const stats = ref<FlowSummary>({
  submitted: 0,
  screening: 0,
  interview: 0,
  offer: 0,
  accepted: 0,
  rejected: 0,
  withdrawn: 0
});
const interviews = ref<InterviewItem[]>([]);

/** 待处理改期：学生提交后尚未处理的面试 */
const reschedulePending = computed(
  () =>
    interviews.value.filter(
      (i) => !!i.reschedule_note && (i.status === "scheduled" || i.status === "confirmed")
    ).length
);

const loadStats = async (): Promise<void> => {
  try {
    const [summary, iv] = await Promise.all([
      jobFlowApi.summary("teacher"),
      jobFlowApi.listInterviews(200, "teacher")
    ]);
    stats.value = summary;
    interviews.value = iv;
  } catch {
    // 请求层已统一提示
  }
};

onMounted(loadStats);
</script>

<template>
  <div class="admin-shell">
    <AdminHero
      title="投递与面试"
      subtitle="跟进学生投递：推进面试、发出 Offer，并处理学生提交的改期申请"
    >
      <template #stats>
        <AdminStat :value="stats.submitted" label="待筛选" tone="warn" />
        <AdminStat :value="stats.screening + stats.interview" label="筛选中 / 面试中" />
        <AdminStat :value="stats.offer + stats.accepted" label="Offer" tone="ok" />
        <AdminStat :value="reschedulePending" label="待处理改期" tone="danger" />
        <AdminStat :value="stats.withdrawn" label="学生已撤回" tone="muted" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="t in tabs"
              :key="t.key"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': tab === t.key }"
              @click="tab = t.key"
            >
              {{ t.label }}
              <span v-if="t.key === 'interview' && reschedulePending" class="tab-dot">
                {{ reschedulePending }}
              </span>
            </button>
          </div>
        </div>
      </template>
    </AdminHero>

    <FlowBoard
      :scope="'teacher'"
      :view="tab === 'applications' ? 'applications' : 'interview'"
      :job-id="jobId"
      @changed="loadStats"
      @clear-job="clearJob"
    />
  </div>
</template>

<style scoped lang="scss">
.tab-dot {
  display: inline-flex; align-items: center; justify-content: center;
  min-width: 16px; height: 16px; margin-left: 5px; padding: 0 4px;
  border-radius: 999px; font-size: 10.5px; font-weight: 700; line-height: 1;
  color: #fff; background: var(--el-color-danger);
}
</style>
