<template>
  <div class="news-page">
    <header class="board-head">
      <div>
        <h1>{{ $t("views.portal.news.title") }}</h1>
        <p class="board-sub">{{ $t("views.portal.news.subtitle") }}</p>
      </div>
      <el-input v-model="searchKey" size="small" style="width: 220px" :placeholder="$t('views.portal.news.search')" :prefix-icon="Search" clearable />
    </header>

    <div class="news-layout">
      <!-- 主区：分类 + 文章列表 -->
      <section class="news-main">
        <div class="news-tabs">
          <button v-for="cat in categories" :key="cat.key" type="button" class="news-tab" :class="{ active: activeCat === cat.key }" @click="activeCat = cat.key">
            {{ cat.label }} <span class="news-count">{{ cat.count }}</span>
          </button>
        </div>
        <div class="news-list">
          <article v-for="a in filteredArticles" :key="a.id" class="news-card" @click="selectArticle(a)">
            <div class="news-card-body">
              <h3>{{ a.title }}</h3>
              <p class="news-summary">{{ a.summary }}</p>
              <div class="news-card-foot">
                <el-tag size="small" type="info" effect="plain">{{ catLabel(a.category) }}</el-tag>
                <span class="news-meta">{{ a.author }} · {{ a.publishedAt }} · {{ a.reads }} {{ $t("views.portal.news.readsUnit") }}</span>
              </div>
            </div>
            <div v-if="a.cover" class="news-card-cover">{{ a.cover }}</div>
          </article>
        </div>
      </section>

      <!-- 右侧：热门排行 + 当前文章详情 -->
      <aside class="news-side">
        <section class="hot-box">
          <header><h3>{{ $t("views.portal.news.hotRank") }}</h3></header>
          <ol class="hot-list">
            <li v-for="(h, idx) in hotList" :key="h.id" class="hot-item" @click="selectArticle(h)">
              <span class="hot-idx" :class="{ top: idx < 3 }">{{ idx + 1 }}</span>
              <span class="hot-title">{{ h.title }}</span>
              <span class="hot-reads">{{ h.reads }}</span>
            </li>
          </ol>
        </section>
        <section v-if="selected" class="detail-box">
          <header><h3>{{ selected.title }}</h3></header>
          <p class="detail-meta">{{ selected.author }} · {{ selected.publishedAt }}</p>
          <p class="detail-body">{{ selected.content }}</p>
          <div class="detail-related" v-if="related.length">
            <h4>{{ $t("views.portal.news.related") }}</h4>
            <button v-for="r in related" :key="r.id" type="button" class="related-item" @click="selectArticle(r)">{{ r.title }}</button>
          </div>
        </section>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue";
import { Search } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

interface Article { id: string; title: string; summary: string; category: string; author: string; publishedAt: string; reads: number; cover?: string; content: string; }

const searchKey = ref("");
const activeCat = ref("all");
const selectedId = ref<string | null>(null);

const articles = ref<Article[]>([
  { id: "a1", title: "2027 考研计算机方向院校难度梯队与报考建议", summary: "按录取分数线、报录比、学科评估将 985/211 院校分为五个梯队，结合就业去向给出报考策略。", category: "kaoyan", author: "升学规划组", publishedAt: "10-22", reads: 3280, content: "本文按近三年录取分数线、报录比与学科评估结果，将计算机方向 985/211 院校划分为五个梯队……第一梯队以清北交浙为代表，建议初试 380+；第二梯队包含南大、复旦、中科大等……", },
  { id: "a2", title: "秋招 Java 后端高频面试题汇总（含答案要点）", summary: "整理字节、腾讯、美团等大厂秋招 Java 后端面试真题，覆盖并发、JVM、MySQL、Spring、Redis。", category: "jiuye", author: "就业指导中心", publishedAt: "10-21", reads: 5120, content: "本文整理了字节跳动、腾讯、美团等大厂 2026 秋招 Java 后端面试真题……并发部分重点考察线程池参数、AQS、volatile；JVM 部分考察内存模型与 GC 调优……" },
  { id: "a3", title: "英国 CS 硕士申请指南：G5 院校偏好与文书要点", summary: "梳理 IC、UCL、Edinburgh 等院校 CS 项目申请要求，给出 PS 写作框架与推荐信建议。", category: "liuxue", author: "留学工作室", publishedAt: "10-20", reads: 1860, content: "英国 G5 院校 CS 硕士申请中，IC 偏好强数理背景，UCL 接受跨申……PS 建议围绕研究兴趣展开，控制在 3000 字以内……" },
  { id: "a4", title: "简历项目经历怎么写才能通过大厂初筛", summary: "从量化指标、技术深度、业务价值三个维度拆解项目经历写法，附 3 份真实简历对比。", category: "jiuye", author: "就业指导中心", publishedAt: "10-19", reads: 4250, content: "大厂初筛简历平均用时 30 秒，项目经历是核心关注点……建议用「背景 + 动作 + 量化结果」结构……" },
  { id: "a5", title: "考研复试英语自我介绍模板与高频问答", summary: "提供 5 套针对计算机专业的英语自我介绍模板，附 20 个高频问答与参考回答。", category: "kaoyan", author: "升学规划组", publishedAt: "10-18", reads: 2640, content: "复试英语自我介绍建议控制在 2-3 分钟……模板一适合有项目经历的同学，模板二适合有科研经历的同学……" },
  { id: "a6", title: "大模型方向校招岗位画像与技能图谱", summary: "汇总 2026 秋招大模型应用工程师岗位 JD，提炼核心技能树与加分项。", category: "jiuye", author: "就业指导中心", publishedAt: "10-17", reads: 3890, content: "大模型应用工程师岗位核心技能：Python + LangChain + RAG + 向量数据库……加分项包括 Agent 编排、推理优化……" },
  { id: "a7", title: "香港高校 CS 申请时间线与材料清单", summary: "港大、港中文、港科大 CS 项目 2027 Fall 申请时间节点与材料准备清单。", category: "liuxue", author: "留学工作室", publishedAt: "10-16", reads: 1520, content: "香港三校 CS 项目 2027 Fall 申请将于 2026 年 11 月陆续开放……建议 10 月前完成语言考试……" },
  { id: "a8", title: "模拟面试复盘方法论：如何从每次面试中提取改进项", summary: "提供结构化复盘模板，从技术、表达、应变三个维度建立持续改进闭环。", category: "jiuye", author: "就业指导中心", publishedAt: "10-15", reads: 2980, content: "面试复盘建议在 24 小时内完成……技术维度记录未答出的知识点，表达维度记录卡壳点，应变维度记录压力题应对……" }
]);

const categories = computed(() => [
  { key: "all", label: t("views.portal.news.cat.all"), count: articles.value.length },
  { key: "kaoyan", label: t("views.portal.news.cat.kaoyan"), count: articles.value.filter(a => a.category === "kaoyan").length },
  { key: "jiuye", label: t("views.portal.news.cat.jiuye"), count: articles.value.filter(a => a.category === "jiuye").length },
  { key: "liuxue", label: t("views.portal.news.cat.liuxue"), count: articles.value.filter(a => a.category === "liuxue").length }
]);

const filteredArticles = computed(() => {
  let list = articles.value.slice();
  if (activeCat.value !== "all") list = list.filter(a => a.category === activeCat.value);
  if (searchKey.value) { const k = searchKey.value.toLowerCase(); list = list.filter(a => a.title.toLowerCase().includes(k) || a.summary.toLowerCase().includes(k)); }
  return list.sort((a, b) => b.publishedAt.localeCompare(a.publishedAt));
});

const hotList = computed(() => articles.value.slice().sort((a, b) => b.reads - a.reads).slice(0, 6));

const selected = computed(() => articles.value.find(a => a.id === selectedId.value) ?? null);
const related = computed(() => {
  if (!selected.value) return [];
  return articles.value.filter(a => a.id !== selected.value!.id && a.category === selected.value!.category).slice(0, 3);
});

const catLabel = (c: string) => categories.value.find(x => x.key === c)?.label ?? c;

const selectArticle = (a: Article) => { selectedId.value = a.id; };
</script>

<style lang="scss" scoped>
.news-page { display: flex; flex-direction: column; gap: 14px; }
.board-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }

.news-layout { display: grid; grid-template-columns: 1fr 300px; gap: 14px; align-items: start; }

.news-main { display: flex; flex-direction: column; gap: 10px; }
.news-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.news-tab {
  padding: 4px 12px; border: 0; border-radius: 8px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light);
  color: var(--el-text-color-regular); font: inherit; font-size: 13px; cursor: pointer;
  .news-count { opacity: 0.6; margin-left: 2px; }
  &.active { background: var(--el-color-primary); color: #fff; border-color: var(--el-color-primary); }
}

.news-list { display: flex; flex-direction: column; gap: 10px; }
.news-card {
  display: flex; gap: 14px; padding: 14px 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; cursor: pointer; transition: box-shadow 0.2s;
  &:hover { box-shadow: 0 4px 14px rgba(0, 0, 0, 0.07); }
  .news-card-body { flex: 1; h3 { margin: 0 0 6px; font-size: 15px; font-weight: 600; color: var(--el-text-color-primary); } .news-summary { margin: 0 0 8px; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; } .news-card-foot { display: flex; align-items: center; gap: 8px; .news-meta { font-size: 12px; color: var(--el-text-color-secondary); } } }
  .news-card-cover { width: 80px; height: 80px; border-radius: 8px; background: color-mix(in srgb, var(--el-color-primary) 12%, transparent); display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
}

.news-side { display: flex; flex-direction: column; gap: 14px; }
.hot-box {
  padding: 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px;
  header h3 { margin: 0 0 10px; font-size: 15px; font-weight: 600; }
}
.hot-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
.hot-item {
  display: flex; align-items: center; gap: 8px; padding: 6px 4px; border-radius: 6px; cursor: pointer;
  .hot-idx { width: 20px; height: 20px; display: flex; align-items: center; justify-content: center; border-radius: 4px; font-size: 12px; font-weight: 600; background: var(--el-fill-color); color: var(--el-text-color-secondary); &.top { background: var(--el-color-danger); color: #fff; } }
  .hot-title { flex: 1; font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hot-reads { font-size: 11px; color: var(--el-text-color-secondary); }
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 6%, transparent); }
}

.detail-box {
  padding: 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px;
  header h3 { margin: 0 0 4px; font-size: 15px; font-weight: 600; line-height: 1.4; }
  .detail-meta { margin: 0 0 10px; font-size: 12px; color: var(--el-text-color-secondary); }
  .detail-body { margin: 0 0 12px; font-size: 13px; line-height: 1.7; color: var(--el-text-color-regular); }
  .detail-related { h4 { margin: 0 0 8px; font-size: 13px; font-weight: 600; color: var(--el-text-color-secondary); } .related-item { display: block; width: 100%; text-align: left; padding: 6px 8px; border: 0; border-radius: 6px; background: var(--el-fill-color-light); font: inherit; font-size: 13px; cursor: pointer; margin-bottom: 4px; &:hover { background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); } } }
}

@media (max-width: 900px) { .news-layout { grid-template-columns: 1fr; } }
</style>