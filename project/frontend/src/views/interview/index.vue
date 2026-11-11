<template>
  <div class="admin-shell is-flow">
    <AdminHero :title="$t('views.portal.interview.title')" :subtitle="$t('views.portal.interview.subtitle')">
      <template #stats>
        <AdminStat :value="interviews.length" :label="$t('views.portal.interview.tab.all')" />
        <AdminStat :value="countOf('pending')" :label="$t('views.portal.interview.tab.pending')" tone="warn" />
        <AdminStat :value="countOf('confirmed')" :label="$t('views.portal.interview.tab.confirmed')" tone="primary" />
        <AdminStat :value="offers.length" :label="$t('views.portal.interview.offerRecord')" tone="ok" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="tab in tabs"
              :key="tab.key"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': activeTab === tab.key }"
              @click="activeTab = tab.key"
            >
              {{ tab.label }}<span class="tab-count">{{ tab.count }}</span>
            </button>
          </div>
        </div>
      </template>
    </AdminHero>

    <div class="iv-layout">
      <!-- 左侧：面试安排 -->
      <section class="iv-main">
        <div class="iv-list">
          <article v-for="iv in filteredInterviews" :key="iv.id" class="iv-card">
            <div class="iv-card-head">
              <div class="iv-card-title">
                <h3>{{ iv.company }} · {{ iv.position }}</h3>
                <p>{{ iv.time }} · {{ iv.mode === "online" ? $t("views.portal.interview.online") : $t("views.portal.interview.onsite") }}{{ iv.location ? " · " + iv.location : "" }}</p>
              </div>
              <el-tag :type="statusType(iv.status)" effect="light">{{ statusLabel(iv.status) }}</el-tag>
            </div>
            <div class="iv-card-foot">
              <span class="iv-round">{{ iv.round }}</span>
              <div class="iv-actions">
                <el-button v-if="iv.status === 'pending'" type="primary" size="small" @click="confirmInterview(iv)">{{ $t("views.portal.interview.confirm") }}</el-button>
                <el-button v-if="iv.status === 'done'" size="small" @click="feedbackInterview(iv)">{{ $t("views.portal.interview.feedback") }}</el-button>
              </div>
            </div>
          </article>
        </div>
      </section>

      <!-- 右侧：Offer 记录 -->
      <aside class="iv-side">
        <header><h3>{{ $t("views.portal.interview.offerRecord") }}</h3></header>
        <div class="offer-list">
          <article v-for="of in offers" :key="of.id" class="offer-card">
            <div class="offer-head">
              <el-avatar :size="36" shape="square">{{ of.company.charAt(0) }}</el-avatar>
              <div class="offer-meta">
                <h4>{{ of.company }}</h4>
                <p>{{ of.position }} · {{ of.salary }}</p>
              </div>
            </div>
            <div class="offer-info">
              <span>{{ $t("views.portal.interview.deadline") }}：{{ of.deadline }}</span>
            </div>
            <div class="offer-actions" v-if="of.status === 'pending'">
              <el-button type="success" size="small" @click="handleOffer(of, 'accept')">{{ $t("views.portal.interview.accept") }}</el-button>
              <el-button size="small" @click="handleOffer(of, 'reject')">{{ $t("views.portal.interview.reject") }}</el-button>
            </div>
            <div class="offer-result" v-else>
              <el-tag :type="of.status === 'accept' ? 'success' : 'info'" effect="plain" size="small">{{ of.status === 'accept' ? $t("views.portal.interview.accepted") : $t("views.portal.interview.rejected") }}</el-tag>
            </div>
          </article>
        </div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage } from "element-plus";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";

const { t } = useI18n();

interface Interview {
  id: string; company: string; position: string; time: string; mode: "online" | "onsite";
  location: string; round: string; status: "pending" | "confirmed" | "done" | "cancelled";
}
interface Offer { id: string; company: string; position: string; salary: string; deadline: string; status: "pending" | "accept" | "reject"; }

const activeTab = ref("all");

const interviews = ref<Interview[]>([
  { id: "i1", company: "网易", position: "测试开发工程师", time: "10-25 14:00", mode: "online", location: "", round: "技术一面", status: "pending" },
  { id: "i2", company: "字节跳动", position: "Java后端开发工程师", time: "10-26 10:30", mode: "online", location: "", round: "HR 面", status: "confirmed" },
  { id: "i3", company: "百度", position: "大模型应用工程师", time: "10-24 16:00", mode: "onsite", location: "北京·西二旗", round: "技术二面", status: "done" },
  { id: "i4", company: "腾讯", position: "算法研究工程师", time: "10-22 19:00", mode: "online", location: "", round: "技术一面", status: "cancelled" },
  { id: "i5", company: "蚂蚁集团", position: "前端开发工程师", time: "10-28 15:00", mode: "online", location: "", round: "技术一面", status: "confirmed" }
]);

const offers = ref<Offer[]>([
  { id: "o1", company: "字节跳动", position: "Java后端开发工程师", salary: "22-40K", deadline: "10-30", status: "pending" },
  { id: "o2", company: "百度", position: "大模型应用工程师", salary: "25-45K", deadline: "10-25", status: "pending" },
  { id: "o3", company: "网易", position: "测试开发工程师", salary: "3-8K", deadline: "10-20", status: "accept" },
  { id: "o4", company: "美团", position: "数据分析师", salary: "15-25K", deadline: "10-15", status: "reject" }
]);

const tabs = computed(() => [
  { key: "all", label: t("views.portal.interview.tab.all"), count: interviews.value.length },
  { key: "pending", label: t("views.portal.interview.tab.pending"), count: interviews.value.filter(i => i.status === "pending").length },
  { key: "confirmed", label: t("views.portal.interview.tab.confirmed"), count: interviews.value.filter(i => i.status === "confirmed").length },
  { key: "done", label: t("views.portal.interview.tab.done"), count: interviews.value.filter(i => i.status === "done").length },
  { key: "cancelled", label: t("views.portal.interview.tab.cancelled"), count: interviews.value.filter(i => i.status === "cancelled").length }
]);

const countOf = (status: string) => interviews.value.filter(i => i.status === status).length;

const filteredInterviews = computed(() => activeTab.value === "all" ? interviews.value : interviews.value.filter(i => i.status === activeTab.value));

const statusType = (s: string) => s === "pending" ? "warning" : s === "confirmed" ? "primary" : s === "done" ? "success" : "info";
const statusLabel = (s: string) => {
  const map: Record<string, string> = { pending: t("views.portal.interview.st.pending"), confirmed: t("views.portal.interview.st.confirmed"), done: t("views.portal.interview.st.done"), cancelled: t("views.portal.interview.st.cancelled") };
  return map[s] ?? s;
};

const confirmInterview = (iv: Interview) => { iv.status = "confirmed"; ElMessage.success(t("views.portal.interview.confirmedMsg", { c: iv.company })); };
const feedbackInterview = (iv: Interview) => ElMessage.info(t("views.portal.interview.feedbackMsg", { c: iv.company }));
const handleOffer = (of: Offer, action: "accept" | "reject") => {
  of.status = action;
  ElMessage.success(action === "accept" ? t("views.portal.interview.acceptMsg", { c: of.company }) : t("views.portal.interview.rejectMsg", { c: of.company }));
};
</script>

<style lang="scss" scoped>
.iv-layout { display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 12px; flex: 1; min-height: 0; }
.iv-side { align-self: start; position: sticky; top: 0; }

.iv-main { display: flex; flex-direction: column; gap: 12px; min-width: 0; }

.iv-list { display: flex; flex-direction: column; gap: 10px; }
.iv-card {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 18px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  .iv-card-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; .iv-card-title { h3 { margin: 0; font-size: 15px; font-weight: 600; } p { margin: 4px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } } }
  .iv-card-foot { display: flex; align-items: center; justify-content: space-between; margin-top: 10px; .iv-round { font-size: 12px; color: var(--el-text-color-secondary); } }
}

.iv-side {
  padding: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
  header h3 { margin: 0 0 12px; font-size: 14px; font-weight: 600; letter-spacing: -0.01em; }
}
.offer-list { display: flex; flex-direction: column; gap: 10px; }
.offer-card {
  padding: 12px; border-radius: 14px; background: color-mix(in srgb, var(--el-fill-color-light) 55%, transparent); border: 1px solid color-mix(in srgb, var(--el-border-color) 35%, transparent);
  .offer-head { display: flex; align-items: center; gap: 10px; .offer-meta { h4 { margin: 0; font-size: 14px; font-weight: 600; } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } } }
  .offer-info { margin: 8px 0; font-size: 12px; color: var(--el-text-color-secondary); }
  .offer-actions { display: flex; gap: 8px; }
  .offer-result { display: flex; }
}

@media (max-width: 1100px) { .iv-layout { grid-template-columns: 1fr; } }
</style>