<template>
  <div class="jobs-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.jobs.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.jobs.subtitle", { n: jobs.length }) }}</p>
      </div>
      <div class="flex flex-items-center gap-8px">
        <el-input v-model="searchKey" size="small" style="width: 220px" :placeholder="$t('views.portal.jobs.search')" :prefix-icon="Search" clearable />
      </div>
    </header>

    <!-- 筛选条 -->
    <div class="filter-bar">
      <div class="cat-tabs">
        <button v-for="cat in categories" :key="cat.key" type="button" class="cat-tab" :class="{ active: activeCat === cat.key }" @click="activeCat = cat.key">
          {{ cat.label }} <span class="cat-count">{{ cat.count }}</span>
        </button>
      </div>
      <div class="flex flex-items-center gap-8px">
        <el-select v-model="cityFilter" size="small" style="width: 110px" :placeholder="$t('views.portal.jobs.filter.city')">
          <el-option :label="$t('views.portal.jobs.filter.allCity')" value="" />
          <el-option v-for="c in cities" :key="c" :label="c" :value="c" />
        </el-select>
        <el-select v-model="sortKey" size="small" style="width: 130px">
          <el-option :label="$t('views.portal.jobs.sort.match')" value="match" />
          <el-option :label="$t('views.portal.jobs.sort.salary')" value="salary" />
          <el-option :label="$t('views.portal.jobs.sort.newest')" value="newest" />
        </el-select>
      </div>
    </div>

    <!-- 职位卡片网格 -->
    <div class="jobs-grid">
      <article v-for="job in filteredJobs" :key="job.id" class="job-card">
        <div class="job-card-head">
          <el-avatar :size="40" shape="square">{{ job.company.charAt(0) }}</el-avatar>
          <div class="job-card-meta">
            <h3>{{ job.title }}</h3>
            <p>{{ job.company }} · {{ job.city }}</p>
          </div>
          <div class="match-badge" :class="matchClass(job.match)">{{ $t("views.portal.jobs.match") }} {{ job.match }}</div>
        </div>
        <div class="job-card-tags">
          <el-tag size="small" type="info" effect="plain">{{ job.salary }}</el-tag>
          <el-tag size="small" type="info" effect="plain">{{ job.education }}</el-tag>
          <el-tag size="small" type="info" effect="plain">{{ job.type }}</el-tag>
        </div>
        <div class="job-card-skills">
          <span v-for="s in job.skills" :key="s" class="skill-chip" :class="{ hit: job.hitSkills.includes(s) }">{{ s }}</span>
        </div>
        <p class="job-card-desc">{{ job.summary }}</p>
        <div class="job-card-foot">
          <span class="job-time">{{ job.time }}</span>
          <el-button type="primary" size="small" @click="handleApply(job)">{{ $t("views.portal.jobs.apply") }}</el-button>
        </div>
      </article>
    </div>

    <!-- 分页 -->
    <div class="jobs-pager">
      <el-pagination background layout="prev, pager, next" :total="38" :page-size="8" :current-page="1" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { Search } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

interface Job {
  id: string;
  title: string;
  company: string;
  city: string;
  salary: string;
  education: string;
  type: string;
  skills: string[];
  hitSkills: string[];
  match: number;
  summary: string;
  time: string;
  category: string;
}

const searchKey = ref("");
const activeCat = ref("all");
const cityFilter = ref("");
const sortKey = ref("match");

const cities = ["武汉", "北京", "上海", "深圳", "杭州", "广州"];

const jobs = ref<Job[]>([
  { id: "j01", title: "测试开发工程师", company: "网易", city: "武汉", salary: "3-8K", education: "本科", type: "日常实习", skills: ["Python", "Java", "Linux", "MySQL", "Git"], hitSkills: ["Python", "Java", "Linux", "MySQL", "Git"], match: 87, summary: "分析需求风险、设计自动化回归用例、维护测试数据、参与导师评审。", time: "10-22", category: "test" },
  { id: "j02", title: "Java后端开发工程师", company: "字节跳动", city: "北京", salary: "20-40K", education: "本科", type: "校招", skills: ["Java", "Spring", "MySQL", "Redis", "Kafka"], hitSkills: ["Java", "MySQL", "Redis"], match: 78, summary: "负责核心业务服务的设计与开发，支撑高并发场景。", time: "10-21", category: "backend" },
  { id: "j03", title: "算法研究工程师", company: "腾讯", city: "深圳", salary: "25-50K", education: "硕士", type: "日常", skills: ["Python", "PyTorch", "NLP", "LLM", "CUDA"], hitSkills: ["Python"], match: 59, summary: "探索大模型前沿算法，落地检索增强与推理优化。", time: "10-20", category: "algo" },
  { id: "j04", title: "数据分析师", company: "美团", city: "上海", salary: "15-25K", education: "本科", type: "日常实习", skills: ["SQL", "Python", "Pandas", "Tableau"], hitSkills: ["Python"], match: 48, summary: "基于海量交易数据建模分析，输出业务增长策略。", time: "10-19", category: "data" },
  { id: "j05", title: "前端开发工程师", company: "蚂蚁集团", city: "杭州", salary: "18-35K", education: "本科", type: "校招", skills: ["Vue", "React", "TypeScript", "Webpack"], hitSkills: [], match: 42, summary: "构建企业级中后台前端架构，沉淀通用组件库。", time: "10-18", category: "frontend" },
  { id: "j06", title: "大模型应用工程师", company: "百度", city: "北京", salary: "22-45K", education: "本科", type: "日常", skills: ["Python", "LangChain", "RAG", "FastAPI", "pgvector"], hitSkills: ["Python", "FastAPI", "RAG"], match: 82, summary: "设计 RAG 与 Agent 编排方案，对接业务知识库。", time: "10-17", category: "algo" },
  { id: "j07", title: "运维开发工程师", company: "小米", city: "武汉", salary: "12-22K", education: "本科", type: "校招", skills: ["Linux", "Docker", "K8s", "Python", "Ansible"], hitSkills: ["Linux", "Python"], match: 65, summary: "维护生产集群稳定性，建设自动化运维平台。", time: "10-16", category: "devops" },
  { id: "j08", title: "产品经理", company: "京东", city: "北京", salary: "15-30K", education: "本科", type: "日常", skills: ["需求分析", "Axure", "数据驱动"], hitSkills: [], match: 31, summary: "负责电商履约链路产品规划，协同研发推进迭代。", time: "10-15", category: "pm" }
]);

const categories = computed(() => [
  { key: "all", label: t("views.portal.jobs.cat.all"), count: jobs.value.length },
  { key: "backend", label: t("views.portal.jobs.cat.backend"), count: jobs.value.filter(j => j.category === "backend").length },
  { key: "frontend", label: t("views.portal.jobs.cat.frontend"), count: jobs.value.filter(j => j.category === "frontend").length },
  { key: "algo", label: t("views.portal.jobs.cat.algo"), count: jobs.value.filter(j => j.category === "algo").length },
  { key: "data", label: t("views.portal.jobs.cat.data"), count: jobs.value.filter(j => j.category === "data").length },
  { key: "test", label: t("views.portal.jobs.cat.test"), count: jobs.value.filter(j => j.category === "test").length },
  { key: "devops", label: t("views.portal.jobs.cat.devops"), count: jobs.value.filter(j => j.category === "devops").length },
  { key: "pm", label: t("views.portal.jobs.cat.pm"), count: jobs.value.filter(j => j.category === "pm").length }
]);

const filteredJobs = computed(() => {
  let list = jobs.value.slice();
  if (activeCat.value !== "all") list = list.filter(j => j.category === activeCat.value);
  if (cityFilter.value) list = list.filter(j => j.city === cityFilter.value);
  if (searchKey.value) {
    const k = searchKey.value.toLowerCase();
    list = list.filter(j => j.title.toLowerCase().includes(k) || j.company.toLowerCase().includes(k) || j.skills.some(s => s.toLowerCase().includes(k)));
  }
  if (sortKey.value === "match") list.sort((a, b) => b.match - a.match);
  else if (sortKey.value === "newest") list.sort((a, b) => b.time.localeCompare(a.time));
  else if (sortKey.value === "salary") list.sort((a, b) => parseInt(b.salary) - parseInt(a.salary));
  return list;
});

const matchClass = (m: number) => m >= 75 ? "high" : m >= 50 ? "mid" : "low";

const statusLabel = (s: string) => s === "approved" ? t("views.portal.resume.status.approved") : t("views.portal.resume.status.pending");
void statusLabel;

const handleApply = (job: Job) => {
  ElMessage.success(t("views.portal.jobs.applied", { title: job.title }));
};
</script>

<style lang="scss" scoped>
.jobs-page {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.board-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); }
  .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
}

.filter-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 14px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 12px;
  flex-wrap: wrap;
}

.cat-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.cat-tab {
  padding: 4px 12px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--el-text-color-regular);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
  transition: background 0.18s, color 0.18s;
  .cat-count { opacity: 0.6; font-size: 12px; margin-left: 2px; }
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); }
  &.active { background: var(--el-color-primary); color: #fff; .cat-count { opacity: 0.85; } }
}

.jobs-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
  gap: 14px;
}

.job-card {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 16px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-light);
  border-radius: 14px;
  transition: box-shadow 0.2s, transform 0.2s;
  &:hover { box-shadow: 0 6px 20px rgba(0, 0, 0, 0.08); transform: translateY(-2px); }
}

.job-card-head {
  display: flex;
  align-items: center;
  gap: 10px;
  .job-card-meta { flex: 1; min-width: 0; h3 { margin: 0; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); } p { margin: 2px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } }
}

.match-badge {
  flex-shrink: 0;
  padding: 3px 10px;
  border-radius: 20px;
  font-size: 12px;
  font-weight: 600;
  &.high { background: color-mix(in srgb, #67c23a 18%, transparent); color: #67c23a; }
  &.mid { background: color-mix(in srgb, #e6a23c 18%, transparent); color: #e6a23c; }
  &.low { background: color-mix(in srgb, #909399 16%, transparent); color: #909399; }
}

.job-card-tags {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.job-card-skills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.skill-chip {
  padding: 2px 8px;
  border-radius: 6px;
  font-size: 12px;
  background: color-mix(in srgb, var(--el-color-primary) 6%, transparent);
  color: var(--el-text-color-regular);
  &.hit { background: color-mix(in srgb, var(--el-color-primary) 16%, transparent); color: var(--el-color-primary); font-weight: 600; }
}

.job-card-desc {
  margin: 0;
  font-size: 13px;
  line-height: 1.6;
  color: var(--el-text-color-regular);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.job-card-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  .job-time { font-size: 12px; color: var(--el-text-color-secondary); }
}

.jobs-pager {
  display: flex;
  justify-content: center;
  margin-top: 6px;
}
</style>