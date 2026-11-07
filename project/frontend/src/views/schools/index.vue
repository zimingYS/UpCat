<template>
  <div class="schools">
    <!-- 顶部院校信息头 -->
    <header class="school-head">
      <div class="head-main">
        <el-avatar :size="56" shape="square" :src="logo" class="logo">{{ school.short }}</el-avatar>
        <div class="head-info">
          <div class="head-title">
            <h1>{{ school.name }}</h1>
            <el-tag v-for="t in school.tags" :key="t" size="small" round effect="plain">{{ t }}</el-tag>
          </div>
          <div class="head-meta">
            <span><el-icon><Location /></el-icon>{{ $t("views.schools.location") }}</span>
            <span>{{ $t("views.schools.majors", { n: school.majorCount }) }}</span>
            <span>{{ $t("views.schools.scores", { n: school.scoreCount }) }}</span>
            <span class="min-line">{{ $t("views.schools.minLine", { n: school.minLine, year: school.minYear }) }}</span>
          </div>
        </div>
      </div>
      <div class="head-actions">
        <button type="button" class="ghost" @click="router.back()">
          <el-icon><ArrowLeft /></el-icon>{{ $t("views.schools.back") }}
        </button>
        <button type="button" class="fav" :class="{ on: favorited }" @click="favorited = !favorited">
          <el-icon><Star /></el-icon>{{ favorited ? $t("views.schools.favorited") : $t("views.schools.favorite") }}
        </button>
      </div>
    </header>

    <!-- 左右分栏 -->
    <div class="school-body">
      <section class="col-left">
        <article class="card intro">
          <h2>{{ $t("views.schools.intro") }}</h2>
          <p>{{ school.intro }}</p>
        </article>
        <article class="card majors">
          <h2>{{ $t("views.schools.majorList") }}</h2>
          <small class="tip">{{ $t("views.schools.majorTip") }}</small>
          <button
            v-for="m in majors"
            :key="m.id"
            type="button"
            class="major"
            :class="{ on: m.id === activeMajor }"
            @click="activeMajor = m.id"
          >
            <div class="major-head">
              <b>{{ m.name }}</b>
              <el-tag size="small" round effect="plain">{{ m.tag }}</el-tag>
            </div>
            <p>{{ m.desc }}</p>
            <small class="major-meta">
              {{ $t("views.schools.majorLine", { n: m.line, year: m.year }) }} · {{ $t("views.schools.majorCount", { n: m.count }) }}
            </small>
          </button>
        </article>
      </section>

      <section class="col-right">
        <article class="card scores">
          <h2>{{ $t("views.schools.scoreHistory") }}</h2>
          <small class="sub">{{ $t("views.schools.scoreSub", { major: activeMajorName, range: scoreRange }) }}</small>
          <div class="chart">
            <ChartCard :option="lineOption" height="160px" />
          </div>
          <el-table :data="rows" stripe class="score-table">
            <el-table-column :label="$t('views.schools.year')" prop="year" width="72" />
            <el-table-column :label="$t('views.schools.type')" prop="type" width="72" />
            <el-table-column :label="$t('views.schools.line')" prop="line" width="72" />
            <el-table-column :label="$t('views.schools.apply')" prop="apply" width="72" />
            <el-table-column :label="$t('views.schools.admit')" prop="admit" width="72" />
            <el-table-column :label="$t('views.schools.ratio')" prop="ratio" width="96" />
            <el-table-column :label="$t('views.schools.remark')" prop="remark" />
          </el-table>
        </article>
      </section>
    </div>

    <!-- 悬浮操作 -->
    <button type="button" class="float-target" @click="setTarget">
      <el-icon><Promotion /></el-icon>{{ $t("views.schools.setTarget", { major: activeMajorName }) }}
    </button>
    <button type="button" class="float-service" :title="$t('views.schools.service')" @click="contact">
      <el-icon><ChatDotRound /></el-icon>
    </button>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useI18n } from "vue-i18n";
import { ArrowLeft, ChatDotRound, Location, Promotion, Star } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import logo from "@/assets/images/logo/UpCat.jpg";
import * as echarts from "echarts";
import ChartCard from "@/components/ChartCard.vue";

const router = useRouter();
const route = useRoute();
const { t } = useI18n();

const schoolId = computed(() => (route.params.id as string) || "bupt");

interface Major { id: string; name: string; tag: string; desc: string; line: number; year: number; count: number; }
interface Row { year: number; type: string; line: number; apply: number; admit: number; ratio: string; remark: string; }
interface SchoolData {
  name: string; short: string; tags: string[]; region: string; minLine: number; minYear: number;
  intro: string; majors: Major[]; rows: Row[];
}

const schoolDataMap: Record<string, SchoolData> = {
  bupt: {
    name: "北京邮电大学", short: "北邮", tags: ["211"], region: "北京", minLine: 337, minYear: 2025,
    intro: "信息科技特色鲜明，通信与计算机学科业内认可度极高，运营商与互联网大厂校招重点院校。",
    majors: [
      { id: "cs", name: "计算机科学与技术", tag: "工学·学硕", desc: "网络与交换技术全国领先，大厂校招重点目标。", line: 337, year: 2025, count: 3 },
      { id: "ei", name: "电子信息", tag: "工学·专硕", desc: "通信工程与人工智能应用方向招生规模大。", line: 343, year: 2025, count: 3 },
      { id: "ice", name: "信息与通信工程", tag: "工学·学硕", desc: "聚焦通信系统与信号处理，5G/6G 与信息网络方向优势明显。", line: 340, year: 2025, count: 3 }
    ],
    rows: [
      { year: 2025, type: "考研", line: 337, apply: 229, admit: 21, ratio: "10.9 : 1", remark: "-" },
      { year: 2024, type: "考研", line: 336, apply: 383, admit: 38, ratio: "10.1 : 1", remark: "-" },
      { year: 2023, type: "考研", line: 332, apply: 467, admit: 41, ratio: "11.4 : 1", remark: "-" }
    ]
  },
  thu: {
    name: "清华大学", short: "清华", tags: ["985", "双一流"], region: "北京", minLine: 349, minYear: 2025,
    intro: "国内顶尖综合研究型大学，计算机科学与技术学科评估 A+，科研资源与师资力量雄厚。",
    majors: [
      { id: "cs", name: "计算机科学与技术", tag: "工学·学硕", desc: "国内顶尖，AI 与系统方向并重，科研产出领先。", line: 349, year: 2025, count: 3 },
      { id: "ai", name: "人工智能", tag: "工学·交叉", desc: "交叉信息院与智能产业研究院联合培养。", line: 352, year: 2025, count: 2 },
      { id: "se", name: "软件工程", tag: "工学·专硕", desc: "软件学院培养工程型人才，就业去向覆盖头部大厂。", line: 345, year: 2025, count: 2 }
    ],
    rows: [
      { year: 2025, type: "考研", line: 349, apply: 180, admit: 18, ratio: "10.0 : 1", remark: "-" },
      { year: 2024, type: "考研", line: 348, apply: 210, admit: 20, ratio: "10.5 : 1", remark: "-" },
      { year: 2023, type: "考研", line: 346, apply: 240, admit: 22, ratio: "10.9 : 1", remark: "-" }
    ]
  },
  xidian: {
    name: "西安电子科技大学", short: "西电", tags: ["211"], region: "西安", minLine: 337, minYear: 2025,
    intro: "电子信息领域王牌院校，雷达与信号处理全国领先，大厂就业率高。",
    majors: [
      { id: "cs", name: "计算机科学与技术", tag: "工学·学硕", desc: "密码与网络安全方向特色鲜明。", line: 337, year: 2025, count: 3 },
      { id: "ei", name: "电子科学与技术", tag: "工学·学硕", desc: "微波与天线方向全国领先。", line: 340, year: 2025, count: 3 },
      { id: "ice", name: "信息与通信工程", tag: "工学·学硕", desc: "通信与信号处理实力强劲。", line: 338, year: 2025, count: 3 }
    ],
    rows: [
      { year: 2025, type: "考研", line: 337, apply: 310, admit: 28, ratio: "11.1 : 1", remark: "-" },
      { year: 2024, type: "考研", line: 335, apply: 360, admit: 32, ratio: "11.3 : 1", remark: "-" },
      { year: 2023, type: "考研", line: 333, apply: 420, admit: 35, ratio: "12.0 : 1", remark: "-" }
    ]
  },
  zju: {
    name: "浙江大学", short: "浙大", tags: ["985", "双一流"], region: "杭州", minLine: 344, minYear: 2025,
    intro: "综合实力稳居前三，计算机学院规模大、方向全，杭州互联网就业地利优势。",
    majors: [
      { id: "cs", name: "计算机科学与技术", tag: "工学·学硕", desc: "CAD&CG 国家重点实验室支撑图形学方向。", line: 344, year: 2025, count: 3 },
      { id: "ai", name: "人工智能", tag: "工学·交叉", desc: "浙大 AI 学院交叉培养，机器人与视觉方向强。", line: 347, year: 2025, count: 2 },
      { id: "se", name: "软件工程", tag: "工学·专硕", desc: "软件学院产教融合，实训资源丰富。", line: 341, year: 2025, count: 2 }
    ],
    rows: [
      { year: 2025, type: "考研", line: 344, apply: 280, admit: 25, ratio: "11.2 : 1", remark: "-" },
      { year: 2024, type: "考研", line: 342, apply: 320, admit: 28, ratio: "11.4 : 1", remark: "-" },
      { year: 2023, type: "考研", line: 340, apply: 380, admit: 30, ratio: "12.7 : 1", remark: "-" }
    ]
  }
};

const fallback: SchoolData = {
  name: "院校详情", short: "校", tags: ["211"], region: "—", minLine: 335, minYear: 2025,
  intro: "院校详细信息加载中。",
  majors: [{ id: "cs", name: "计算机科学与技术", tag: "工学·学硕", desc: "—", line: 335, year: 2025, count: 3 }],
  rows: [{ year: 2025, type: "考研", line: 335, apply: 200, admit: 20, ratio: "10.0 : 1", remark: "-" }]
};

const schoolData = computed(() => schoolDataMap[schoolId.value] ?? fallback);

const favorited = ref(true);
const activeMajor = ref("cs");

const school = computed(() => ({
  name: schoolData.value.name,
  short: schoolData.value.short,
  tags: schoolData.value.tags,
  majorCount: schoolData.value.majors.length,
  scoreCount: schoolData.value.rows.length,
  minLine: schoolData.value.minLine,
  minYear: schoolData.value.minYear,
  intro: schoolData.value.intro
}));

const majors = computed(() => schoolData.value.majors);
const rows = computed(() => schoolData.value.rows);

const activeMajorName = computed(() => majors.value.find((m) => m.id === activeMajor.value)?.name ?? "");
const scoreRange = computed(() => `${Math.min(...rows.value.map((r) => r.year))}-${Math.max(...rows.value.map((r) => r.year))}`);

const lineOption = computed<echarts.EChartsOption>(() => ({
  tooltip: { trigger: "axis" },
  grid: { left: 44, right: 16, top: 16, bottom: 28 },
  xAxis: { type: "category", boundaryGap: false, data: rows.value.map(r => String(r.year)) },
  yAxis: { type: "value", scale: true },
  series: [{
    type: "line",
    smooth: true,
    symbolSize: 6,
    data: rows.value.map(r => r.line),
    label: { show: true, position: "top", formatter: "{c}" }
  }]
}));

const setTarget = () => {
  ElMessage({ type: "success", message: t("views.schools.targetSet", { major: activeMajorName.value }) });
};
const contact = () => {
  ElMessage({ type: "info", message: t("views.schools.serviceHint") });
};
</script>


<style lang="scss" scoped>
.schools {
  position: relative;
  min-height: calc(100vh - 88px);
  color: var(--el-text-color-primary);
}

/* 顶部信息头 */
.school-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 18px 20px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.head-main { display: flex; align-items: center; gap: 16px; }
.logo { flex: none; border-radius: 12px; }
.head-title { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.head-title h1 { margin: 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }
.head-meta { display: flex; flex-wrap: wrap; gap: 14px; margin-top: 6px; font-size: 13px; color: var(--el-text-color-secondary); }
.head-meta span { display: inline-flex; align-items: center; gap: 4px; }
.head-meta .min-line { color: var(--el-color-primary); font-weight: 600; }
.head-actions { display: flex; gap: 10px; flex: none; }
.ghost, .fav {
  display: inline-flex; align-items: center; gap: 6px; height: 36px; padding: 0 14px;
  border: 1px solid var(--el-border-color); border-radius: 10px; background: transparent;
  color: inherit; font: inherit; font-size: 13px; cursor: pointer;
}
.ghost:hover, .fav:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }
.fav.on { border-color: var(--el-color-primary); color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 10%, transparent); }

/* 左右分栏 */
.school-body {
  display: grid;
  grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr);
  gap: 16px;
  margin-top: 16px;
}
.card {
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
  padding: 18px 20px;
}
.card h2 { margin: 0 0 10px; font-size: 16px; font-weight: 600; letter-spacing: -0.01em; }
.card .tip { display: block; margin: -6px 0 12px; color: var(--el-text-color-secondary); font-size: 12px; }
.card .sub { display: block; margin: -6px 0 12px; color: var(--el-text-color-secondary); font-size: 13px; }
.intro p { margin: 0; color: var(--el-text-color-regular); font-size: 14px; line-height: 1.7; }

/* 专业卡片 */
.majors { margin-top: 16px; }
.major {
  display: block; width: 100%; margin-top: 10px; padding: 12px 14px;
  border: 1px solid var(--el-border-color-lighter); border-radius: 12px;
  background: var(--el-bg-color); color: inherit; font: inherit; text-align: left; cursor: pointer;
  transition: border-color 0.15s, background 0.15s;
}
.major:hover { border-color: var(--el-color-primary); }
.major.on { border-color: var(--el-color-primary); background: color-mix(in srgb, var(--el-color-primary) 8%, var(--el-bg-color)); }
.major-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.major-head b { font-size: 15px; font-weight: 600; }
.major p { margin: 6px 0 0; font-size: 13px; line-height: 1.6; color: var(--el-text-color-regular); }
.major-meta { display: block; margin-top: 8px; font-size: 12px; color: var(--el-text-color-secondary); }

/* 折线图 */
.chart { margin: 4px 0 16px; }


/* 表格 */
.score-table { border-radius: 10px; }

/* 悬浮按钮 */
.float-target {
  position: fixed; right: 32px; bottom: 32px; z-index: 10;
  display: inline-flex; align-items: center; gap: 8px; height: 44px; padding: 0 20px;
  border: 0; border-radius: 999px; background: var(--el-color-primary); color: #fff;
  font: inherit; font-size: 14px; font-weight: 600; cursor: pointer;
  box-shadow: 0 6px 18px color-mix(in srgb, var(--el-color-primary) 40%, transparent);
}
.float-target:hover { filter: brightness(1.08); }
.float-service {
  position: fixed; right: 32px; bottom: 92px; z-index: 10;
  display: inline-flex; align-items: center; justify-content: center; width: 44px; height: 44px;
  border: 1px solid var(--el-border-color); border-radius: 50%; background: var(--el-bg-color);
  color: var(--el-text-color-regular); font-size: 18px; cursor: pointer;
}
.float-service:hover { border-color: var(--el-color-primary); color: var(--el-color-primary); }

/* 焦点可见 */
.ghost:focus-visible, .fav:focus-visible, .major:focus-visible, .float-target:focus-visible, .float-service:focus-visible {
  outline: 2px solid var(--el-color-primary); outline-offset: 2px;
}

/* 响应式 */
@media (max-width: 960px) {
  .school-head { flex-direction: column; align-items: flex-start; }
  .school-body { grid-template-columns: 1fr; }
}
@media (prefers-reduced-motion: reduce) {
  .major, .float-target, .float-service { transition: none; }
}
</style>