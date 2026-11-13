<template>
  <!-- 空态：未选中简历时占位，保持三栏等高不塌陷 -->
  <aside v-if="!name" class="profile-card is-empty">
    <span class="pc-empty-text">选择左侧简历查看学生档案</span>
  </aside>

  <aside v-else class="profile-card">
    <!-- 身份区：头像 + 姓名 + 学号年级 -->
    <header class="pc-identity">
      <span class="pc-avatar">
        <UserAvatar :name="name" :avatar-url="avatarUrl || ''" :size="56" />
      </span>
      <div class="pc-id-main">
        <p class="pc-name">{{ name }}</p>
        <p class="pc-sub">
          <template v-if="studentNo || grade">
            <span v-if="studentNo">{{ studentNo }}</span>
            <span v-if="studentNo && grade" class="pc-dot">·</span>
            <span v-if="grade">{{ grade }}</span>
          </template>
          <span v-else>学籍信息待完善</span>
        </p>
      </div>
    </header>

    <!-- 关键指标：GPA / 专业 / 班级 / 目标方向 -->
    <dl class="pc-metrics">
      <div class="pc-cell">
        <dt>GPA</dt>
        <dd class="is-num">{{ gpa ?? "—" }}</dd>
      </div>
      <div class="pc-cell">
        <dt>专业</dt>
        <dd :title="major || ''">{{ major || "—" }}</dd>
      </div>
      <div class="pc-cell">
        <dt>班级</dt>
        <dd :title="className || ''">{{ className || "—" }}</dd>
      </div>
      <div class="pc-cell">
        <dt>目标方向</dt>
        <dd :title="goalDirection || ''">
          <i v-if="goalDirection" class="pc-tag">{{ goalDirection }}</i>
          <template v-else>—</template>
        </dd>
      </div>
    </dl>

    <!-- 技能标签 -->
    <section class="pc-block">
      <p class="pc-block-title">技能标签</p>
      <div class="pc-tags">
        <template v-if="visibleSkills.length">
          <span v-for="tag in visibleSkills" :key="tag" class="pc-skill">{{ tag }}</span>
          <span v-if="restSkillCount" class="pc-skill is-more">+{{ restSkillCount }}</span>
        </template>
        <span v-else class="pc-none">未填写</span>
      </div>
    </section>

    <!-- 霍兰德测评 -->
    <section class="pc-block">
      <p class="pc-block-title">职业测评</p>
      <div v-if="hollandLetters.length" class="pc-holland">
        <span v-for="(letter, i) in hollandLetters" :key="`${letter}-${i}`" class="pc-letter">{{ letter }}</span>
        <small>霍兰德代码</small>
      </div>
      <p v-else class="pc-none">尚未完成测评</p>
    </section>

    <!-- 简历体量 -->
    <section class="pc-block">
      <p class="pc-block-title">简历概览</p>
      <div class="pc-figures">
        <div class="pc-figure">
          <b>v{{ version || 1 }}</b>
          <small>版本</small>
        </div>
        <div class="pc-figure">
          <b>{{ sectionCount }}</b>
          <small>章节</small>
        </div>
        <div class="pc-figure">
          <b>{{ projectCount }}</b>
          <small>项目</small>
        </div>
        <div class="pc-figure">
          <b>{{ reviewRound ? `第 ${reviewRound} 轮` : "未审核" }}</b>
          <small>审核</small>
        </div>
      </div>
    </section>

    <!-- 最近审核意见 -->
    <section v-if="reviewComment" class="pc-block is-note">
      <p class="pc-block-title">最近审核意见</p>
      <p class="pc-note-text">{{ reviewComment }}</p>
      <p class="pc-note-meta">{{ reviewerName || "管理员" }} · {{ formatTime(reviewedAt || "") }}</p>
    </section>
  </aside>
</template>

<script setup lang="ts">
/**
 * 学生档案卡片 —— 简历审核页右侧栏（管理端 / 教师端共用）。
 *
 * 只承载「学生是谁、学得怎样、想做什么、简历写到什么程度」这类档案信息，
 * 简历状态、提交时间等结论性信息留给中间预览区，避免同一数字两处出现。
 */
import { computed } from "vue";
import UserAvatar from "@/components/user/UserAvatar.vue";

interface ResumeSectionLike {
  title: string;
  items: string[];
}

const props = withDefaults(
  defineProps<{
    name?: string;
    avatarUrl?: string | null;
    studentNo?: string | null;
    grade?: string | null;
    className?: string | null;
    major?: string | null;
    gpa?: number | null;
    goalDirection?: string | null;
    skillTags?: string[] | null;
    hollandCode?: string | null;
    version?: number | null;
    sections?: ResumeSectionLike[] | null;
    reviewRound?: number | null;
    reviewComment?: string | null;
    reviewerName?: string | null;
    reviewedAt?: string | null;
  }>(),
  {
    name: "",
    avatarUrl: null,
    studentNo: null,
    grade: null,
    className: null,
    major: null,
    gpa: null,
    goalDirection: null,
    skillTags: () => [],
    hollandCode: null,
    version: 1,
    sections: () => [],
    reviewRound: null,
    reviewComment: null,
    reviewerName: null,
    reviewedAt: null,
  }
);

/** 技能标签最多展示 8 个，其余折叠为 +N */
const visibleSkills = computed(() => (props.skillTags ?? []).slice(0, 8));
const restSkillCount = computed(() => Math.max((props.skillTags ?? []).length - 8, 0));

/** 霍兰德代码逐字母拆块，兼容 "IRC" / "I-R-C" 两种写法 */
const hollandLetters = computed(() =>
  (props.hollandCode ?? "")
    .toUpperCase()
    .replace(/[^A-Z]/g, "")
    .split("")
    .slice(0, 3)
);

const sectionCount = computed(() => (props.sections ?? []).length);

/** 项目数：取章节标题命中「项目 / project」的那一节条目数 */
const projectCount = computed(() => {
  const hit = (props.sections ?? []).find((s) => /项目|project/i.test(s.title));
  return hit?.items?.length ?? 0;
});

const formatTime = (iso: string): string => {
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) || !iso
    ? "—"
    : `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")} ${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
};
</script>

<style scoped lang="scss">
/* 卡片本体：与队列 / 预览面板同一套毛玻璃材质，宽度由父级栅格决定 */
.profile-card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-height: 0;
  padding: 16px;
  overflow-y: auto;
  overscroll-behavior: contain;
  border-radius: 20px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  box-shadow:
    0 1px 2px rgba(16, 24, 40, 0.03),
    0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);

  &::-webkit-scrollbar {
    width: 6px;
  }
  &::-webkit-scrollbar-thumb {
    border-radius: 3px;
    background: var(--el-border-color);
  }
}

.profile-card.is-empty {
  align-items: center;
  justify-content: center;
}

.pc-empty-text {
  font-size: 12.5px;
  color: var(--el-text-color-placeholder);
}

/* ---- 身份区 ---- */
.pc-identity {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.pc-avatar {
  display: inline-flex;
  flex: none;
  border-radius: 50%;
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--el-color-primary) 10%, transparent);
}

.pc-id-main {
  min-width: 0;
}

.pc-name {
  margin: 0;
  font-size: 17px;
  font-weight: 600;
  letter-spacing: -0.02em;
  color: var(--el-text-color-primary);
}

.pc-sub {
  margin: 3px 0 0;
  font-size: 12px;
  color: var(--el-text-color-secondary);
  font-variant-numeric: tabular-nums;
}

.pc-dot {
  margin: 0 4px;
}

/* ---- 指标格 ---- */
.pc-metrics {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
  margin: 0;
}

.pc-cell {
  min-width: 0;
  padding: 9px 11px;
  border-radius: 14px;
  background: color-mix(in srgb, var(--el-fill-color-light) 62%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 26%, transparent);

  dt {
    font-size: 11px;
    color: var(--el-text-color-secondary);
    letter-spacing: 0.01em;
  }

  dd {
    margin: 4px 0 0;
    font-size: 13px;
    font-weight: 600;
    color: var(--el-text-color-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  dd.is-num {
    font-variant-numeric: tabular-nums;
  }
}

.pc-tag {
  display: inline-block;
  max-width: 100%;
  padding: 1px 7px;
  border-radius: 6px;
  font-size: 11px;
  font-style: normal;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  vertical-align: bottom;
  color: var(--el-color-primary);
  background: var(--el-color-primary-light-9);
}

/* ---- 通用小节 ---- */
.pc-block {
  padding-top: 12px;
  border-top: 1px dashed color-mix(in srgb, var(--el-border-color) 70%, transparent);
}

.pc-block-title {
  margin: 0 0 8px;
  font-size: 11.5px;
  font-weight: 600;
  letter-spacing: 0.02em;
  color: var(--el-text-color-secondary);
}

.pc-none {
  margin: 0;
  font-size: 12px;
  color: var(--el-text-color-placeholder);
}

/* ---- 技能标签 ---- */
.pc-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.pc-skill {
  padding: 2px 8px;
  border-radius: 7px;
  font-size: 11px;
  font-weight: 500;
  color: var(--el-color-primary);
  background: color-mix(in srgb, var(--el-color-primary) 10%, transparent);

  &.is-more {
    color: var(--el-text-color-secondary);
    background: var(--el-fill-color);
  }
}

/* ---- 霍兰德 ---- */
.pc-holland {
  display: flex;
  align-items: center;
  gap: 6px;

  small {
    margin-left: 2px;
    font-size: 11px;
    color: var(--el-text-color-placeholder);
  }
}

.pc-letter {
  display: grid;
  place-items: center;
  width: 26px;
  height: 26px;
  border-radius: 9px;
  font-size: 13px;
  font-weight: 700;
  color: var(--el-color-primary);
  background: color-mix(in srgb, var(--el-color-primary) 12%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-color-primary) 26%, transparent);
}

/* ---- 简历体量 ---- */
.pc-figures {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.pc-figure {
  padding: 8px 10px;
  border-radius: 14px;
  background: color-mix(in srgb, var(--el-fill-color-light) 62%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 26%, transparent);

  b {
    display: block;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
    font-variant-numeric: tabular-nums;
    color: var(--el-text-color-primary);
  }

  small {
    display: block;
    margin-top: 1px;
    font-size: 11px;
    color: var(--el-text-color-secondary);
  }
}

/* ---- 审核意见 ---- */
.pc-block.is-note {
  padding: 10px 12px;
  border-top: none;
  border-radius: 14px;
  background: color-mix(in srgb, var(--el-color-warning) 7%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-color-warning) 20%, transparent);

  .pc-block-title {
    margin-bottom: 6px;
    color: var(--el-color-warning);
  }
}

.pc-note-text {
  margin: 0;
  font-size: 12.5px;
  line-height: 1.6;
  color: var(--el-text-color-regular);
}

.pc-note-meta {
  margin: 6px 0 0;
  font-size: 11px;
  color: var(--el-text-color-placeholder);
}
</style>
