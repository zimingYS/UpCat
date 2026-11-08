<template>
  <div class="job-detail-page" v-loading="loading">
    <div class="detail-toolbar">
      <button class="back-btn" @click="goBack">
        <el-icon><ArrowLeft /></el-icon>
        <span>{{ $t("views.portal.jobs.detail.back") }}</span>
      </button>
      <el-tooltip v-if="isStudent" :content="$t('views.portal.jobBoard.applyHint')" placement="bottom">
        <span class="apply-wrap">
          <el-button type="primary" size="small" disabled :icon="Promotion">
            {{ $t("views.portal.jobBoard.apply") }}
          </el-button>
        </span>
      </el-tooltip>
    </div>

    <el-empty v-if="!loading && !job" :description="$t('views.portal.jobBoard.notFound')" />

    <div v-else-if="job" class="detail-layout">
      <main class="detail-main">
        <section class="detail-card">
          <div class="job-head-top">
            <el-avatar :size="56" shape="square">{{ job.company.charAt(0) }}</el-avatar>
            <div class="job-head-info">
              <h1>{{ job.title }}</h1>
              <p>{{ job.company }}<template v-if="job.location"> · {{ job.location }}</template></p>
            </div>
            <span class="head-salary">{{ job.salary_text }}</span>
          </div>

          <div class="job-head-tags">
            <span
              v-for="tag in job.tags"
              :key="tag.id"
              class="cat-chip"
              :style="{ color: tag.color, borderColor: tag.color }"
            >{{ tag.name }}</span>
            <el-tag v-if="job.degree_required" size="small" type="info" effect="plain">{{ job.degree_required }}</el-tag>
            <el-tag v-if="job.employment_type" size="small" type="info" effect="plain">{{ job.employment_type }}</el-tag>
          </div>

          <p class="job-head-time">
            {{ $t("views.portal.jobBoard.publishedAt") }} {{ formatDate(job.published_at || job.created_at) }}
            <template v-if="job.deadline">· {{ $t("views.portal.jobBoard.deadline") }} {{ job.deadline }}</template>
          </p>
        </section>

        <section class="detail-card">
          <h2 class="section-title">{{ $t("views.portal.jobs.detail.desc") }}</h2>
          <p class="section-text pre">{{ job.description || $t("views.portal.jobBoard.noDesc") }}</p>
        </section>

        <section class="detail-card">
          <h2 class="section-title">{{ $t("views.portal.jobBoard.skills") }}</h2>
          <div class="skill-require">
            <span v-for="s in job.skills" :key="s" class="skill-chip">{{ s }}</span>
            <span v-if="!job.skills.length" class="muted">{{ $t("views.portal.jobBoard.noSkills") }}</span>
          </div>
        </section>
      </main>

      <aside class="detail-aside">
        <section class="detail-card">
          <h3 class="aside-title">{{ $t("views.portal.jobBoard.summary") }}</h3>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.salary") }}</span>
            <span class="info-val salary">{{ job.salary_text }}</span>
          </div>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.degree") }}</span>
            <span class="info-val">{{ job.degree_required || $t("views.portal.jobBoard.any") }}</span>
          </div>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.type") }}</span>
            <span class="info-val">{{ job.employment_type || "—" }}</span>
          </div>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.location") }}</span>
            <span class="info-val">{{ job.location || "—" }}</span>
          </div>
          <div class="info-row">
            <span>{{ $t("views.portal.jobBoard.deadline") }}</span>
            <span class="info-val">{{ job.deadline || $t("views.portal.jobBoard.longTerm") }}</span>
          </div>
        </section>

        <section class="detail-card">
          <h3 class="aside-title">{{ $t("views.portal.jobBoard.category") }}</h3>
          <div class="tag-list">
            <span
              v-for="tag in job.tags"
              :key="tag.id"
              class="cat-chip"
              :style="{ color: tag.color, borderColor: tag.color }"
            >{{ tag.name }}</span>
            <span v-if="!job.tags.length" class="muted">—</span>
          </div>
          <p v-if="isStudent" class="aside-hint">{{ $t("views.portal.jobBoard.applyHint") }}</p>
        </section>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { ArrowLeft, Promotion } from "@element-plus/icons-vue";
import { jobApi, type Job } from "@/api/job.ts";
import useUserStore from "@/stores/modules/user.ts";

const route = useRoute();
const router = useRouter();
const userStore = useUserStore();

const isStudent = computed(() => (userStore.roles || []).includes("student"));

/** 本端职位列表：按 URL 前缀判断，教师/管理端详情返回时不跨端 */
const listPath = computed(() => {
  if (route.path.startsWith("/teacher")) return "/teacher/jobs";
  if (route.path.startsWith("/admin")) return "/admin/jobs";
  return "/jobs";
});

const job = ref<Job | null>(null);
const loading = ref(false);

const formatDate = (iso: string | null) => (iso ? iso.slice(0, 10) : "—");

const goBack = () => {
  const from = (window.history.state as { back?: string } | null)?.back;
  // 有来源就回退（保留列表筛选与分页）；直接打开 / 刷新则回本端列表
  if (typeof from === "string" && from && from !== route.fullPath) router.back();
  else void router.push(listPath.value);
};

onMounted(async () => {
  const id = String(route.params.id ?? "");
  if (!id) return;
  loading.value = true;
  try {
    job.value = await jobApi.detail(id);
  } catch (e) {
    console.error("职位详情加载失败", e);
  } finally {
    loading.value = false;
  }
});
</script>

<style lang="scss" scoped>
.job-detail-page { display: flex; flex-direction: column; gap: 14px; }

.detail-toolbar { display: flex; align-items: center; justify-content: space-between; }
.apply-wrap { display: inline-flex; cursor: not-allowed; }

.back-btn {
  display: inline-flex; align-items: center; gap: 6px; padding: 6px 14px;
  border: 1px solid var(--el-border-color-light); border-radius: 8px;
  background: var(--el-bg-color); color: var(--el-text-color-regular);
  font: inherit; font-size: 13px; cursor: pointer;
  &:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
}

.detail-layout { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 14px; }
.detail-main, .detail-aside { display: flex; flex-direction: column; gap: 14px; }

.detail-card {
  padding: 16px; background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light); border-radius: 14px;
}

.job-head-top {
  display: flex; align-items: center; gap: 12px;
  .job-head-info { flex: 1; min-width: 0; h1 { margin: 0; font-size: 20px; font-weight: 700; color: var(--el-text-color-primary); } p { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
  .head-salary { font-size: 18px; font-weight: 700; color: var(--el-color-danger); }
}

.job-head-tags { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 12px; }
.job-head-time { margin: 10px 0 0; font-size: 12px; color: var(--el-text-color-secondary); }

.section-title { margin: 0 0 10px; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); }
.section-text { margin: 0; font-size: 13px; line-height: 1.8; color: var(--el-text-color-regular); }
.pre { white-space: pre-wrap; }

.skill-require { display: flex; flex-wrap: wrap; gap: 6px; }
.skill-chip {
  padding: 2px 8px; border-radius: 6px; font-size: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 8%, transparent);
  color: var(--el-text-color-regular);
}

.cat-chip { padding: 0 8px; border: 1px solid; border-radius: 10px; font-size: 12px; line-height: 20px; }
.tag-list { display: flex; flex-wrap: wrap; gap: 6px; }

.aside-title { margin: 0 0 10px; font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); }
.info-row {
  display: flex; align-items: center; justify-content: space-between;
  padding: 6px 0; font-size: 13px; color: var(--el-text-color-secondary);
  .info-val { color: var(--el-text-color-primary); font-weight: 500; }
  .salary { color: var(--el-color-danger); font-weight: 700; }
}
.aside-hint { margin: 12px 0 0; font-size: 12px; line-height: 1.6; color: var(--el-text-color-secondary); }
.muted { font-size: 12px; color: var(--el-text-color-secondary); }
</style>
