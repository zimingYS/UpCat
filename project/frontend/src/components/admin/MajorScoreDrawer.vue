<template>
  <el-drawer
    :model-value="visible"
    :with-header="false"
    destroy-on-close
    size="1080px"
    class="msd-drawer"
    @update:model-value="(v: boolean) => emit('update:visible', v)"
  >
    <div v-if="inst" class="msd">
      <!-- 抽屉头 -->
      <header class="msd-head">
        <div class="msd-head-main">
          <h2>{{ inst.name }} · 专业与分数线</h2>
          <p>专业列表左侧维护，选中后在右侧编辑信息与历年分数线</p>
        </div>
        <i class="level-chip">{{ levelLabel(inst.level) }}</i>
        <button type="button" class="msd-close" @click="emit('update:visible', false)">
          <el-icon><Close /></el-icon>
        </button>
      </header>

      <div class="msd-body">
        <!-- 左：专业列表 -->
        <aside class="major-side">
          <div class="major-side-head">
            <b>招生专业 {{ majors.length }}</b>
            <el-button size="small" type="primary" plain @click="createVisible = true">新增专业</el-button>
          </div>
          <div v-if="!majors.length" class="major-side-empty">还没有专业，点击右上角新增</div>
          <button
            v-for="m in majors"
            :key="m.id"
            type="button"
            class="major-card"
            :class="{ active: m.id === currentMajorId }"
            @click="selectMajor(m.id)"
          >
            <b class="mc-name">{{ m.name }}</b>
            <span class="mc-chips">
              <i v-if="m.category" class="chip cat">{{ m.category }}</i>
              <i v-if="m.degree_type" class="chip deg">{{ m.degree_type }}</i>
            </span>
            <span class="mc-count">{{ m.admission_count }} 条分数线</span>
          </button>
        </aside>

        <!-- 右：专业编辑 + 分数线 -->
        <section class="major-editor" v-loading="lineLoading">
          <template v-if="current">
            <div class="me-title-row">
              <h3>{{ current.name }}</h3>
              <span class="me-chips">
                <i v-if="form.category" class="chip cat">{{ form.category }}</i>
                <i v-if="form.degree_type" class="chip deg">{{ form.degree_type }}</i>
              </span>
              <el-popconfirm title="删除该专业会级联删除其分数线记录，确认？" width="250" @confirm="removeMajor">
                <template #reference>
                  <el-button class="me-delete" link type="danger">删除专业</el-button>
                </template>
              </el-popconfirm>
            </div>

            <el-form class="me-form" label-position="top">
              <div class="me-grid">
                <el-form-item>
                  <template #label><span class="req">专业名称</span></template>
                  <el-input v-model="form.name" maxlength="50" show-word-limit placeholder="专业全称" />
                </el-form-item>
                <el-form-item label="学科门类">
                  <el-select v-model="form.category" clearable placeholder="选择门类" style="width: 100%">
                    <el-option v-for="c in CATEGORIES" :key="c" :label="c" :value="c" />
                  </el-select>
                </el-form-item>
              </div>
              <div class="me-grid me-grid-half">
                <el-form-item label="学位类型">
                  <el-select v-model="form.degree_type" clearable placeholder="选择类型" style="width: 100%">
                    <el-option v-for="d in DEGREES" :key="d" :label="d" :value="d" />
                  </el-select>
                </el-form-item>
              </div>
              <el-form-item label="专业方向简介">
                <el-input
                  v-model="form.intro"
                  type="textarea"
                  :rows="3"
                  maxlength="200"
                  show-word-limit
                  placeholder="一句话说明该专业的培养方向与特色"
                />
              </el-form-item>
              <div class="me-form-foot">
                <span class="me-updated">更新于 {{ current.updated_at || "—" }}</span>
                <el-button type="primary" :loading="majorSaving" @click="saveMajor">保存专业信息</el-button>
              </div>
            </el-form>

            <!-- 历年分数线 -->
            <div class="line-section">
              <div class="line-head">
                <div class="line-head-titles">
                  <b>历年分数线</b>
                  <p>按年份与升学类型维护，报录比自动按 报名/录取 计算</p>
                </div>
                <div class="line-head-actions">
                  <span class="line-count">{{ lines.length }} 条记录</span>
                  <el-button size="small" type="primary" plain @click="addLine">添加一行</el-button>
                </div>
              </div>

              <div v-if="!lines.length" class="line-empty">还没有分数线记录，点击「添加一行」开始维护</div>
              <div v-else class="line-table">
                <div class="lt-head">
                  <span>年份</span><span>升学类型</span><span>复试线</span>
                  <span>报名</span><span>录取</span><span>报录比</span><span>备注（海外记 GPA / 语言要求）</span><span />
                </div>
                <div v-for="(row, idx) in lines" :key="idx" class="lt-row">
                  <el-input-number v-model="row.year" :min="1990" :max="2100" :controls="false" class="lt-num lt-year" />
                  <el-select v-model="row.exam_type" class="lt-select">
                    <el-option label="考研" value="kaoyan" />
                    <el-option label="保研" value="baoyan" />
                    <el-option label="留学" value="liuxue" />
                  </el-select>
                  <el-input-number v-model="row.min_score" :min="0" :max="1000" :controls="false" class="lt-num" placeholder="—" />
                  <el-input-number v-model="row.applied_count" :min="0" :controls="false" class="lt-num" placeholder="—" />
                  <el-input-number v-model="row.admitted_count" :min="0" :controls="false" class="lt-num" placeholder="—" />
                  <span class="lt-ratio">{{ ratioText(row) }}</span>
                  <el-input v-model="row.note" class="lt-note" placeholder="选填" maxlength="120" />
                  <button type="button" class="lt-del" @click="lines.splice(idx, 1)">删除</button>
                </div>
              </div>

              <div class="line-foot">
                <p class="line-tip">整组提交：保存时将替换该专业全部分数线记录</p>
                <el-button type="primary" :loading="lineSaving" :disabled="!lines.length" @click="saveLines">保存分数线</el-button>
              </div>
            </div>
          </template>

          <div v-else class="major-editor-empty">左侧选择专业后编辑</div>
        </section>
      </div>
    </div>

    <!-- 新增专业 -->
    <el-dialog v-model="createVisible" title="新增专业" width="440px" append-to-body destroy-on-close>
      <el-form :model="createForm" label-width="80px">
        <el-form-item label="名称" required>
          <el-input v-model="createForm.name" maxlength="50" placeholder="专业全称" />
        </el-form-item>
        <el-form-item label="学科门类">
          <el-select v-model="createForm.category" clearable style="width: 100%">
            <el-option v-for="c in CATEGORIES" :key="c" :label="c" :value="c" />
          </el-select>
        </el-form-item>
        <el-form-item label="学位类型">
          <el-select v-model="createForm.degree_type" clearable style="width: 100%">
            <el-option v-for="d in DEGREES" :key="d" :label="d" :value="d" />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="createVisible = false">取消</el-button>
        <el-button type="primary" :loading="creating" @click="submitCreate">创建</el-button>
      </template>
    </el-dialog>
  </el-drawer>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import { Close } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import {
  institutionApi,
  type AdmissionLinePayload,
  type InstitutionDetail,
  type MajorSummary
} from "@/api/school.ts";

const props = defineProps<{
  visible: boolean;
  /** 打开抽屉时传入院校摘要（id/name/level 足够），详情在内部拉取 */
  institution: { id: string; name: string; level: string } | null;
}>();

const emit = defineEmits<{
  (e: "update:visible", v: boolean): void;
  (e: "changed"): void;
}>();

const LEVELS: Record<string, string> = {
  "985": "985",
  "211": "211",
  double_first_class: "双一流",
  undergraduate: "本科",
  vocational: "专科",
  overseas: "海外"
};
const levelLabel = (l: string) => LEVELS[l] ?? l;

const CATEGORIES = [
  "哲学", "经济学", "法学", "教育学", "文学", "历史学", "理学", "工学",
  "农学", "医学", "军事学", "管理学", "艺术学", "交叉学科"
];
const DEGREES = ["学硕", "专硕", "职业本科", "海外硕士"];

const inst = ref<InstitutionDetail | null>(null);
const majors = ref<MajorSummary[]>([]);
const currentMajorId = ref<string>("");
const current = computed(() => majors.value.find((m) => m.id === currentMajorId.value) ?? null);

interface LineRow {
  year: number;
  exam_type: string;
  min_score: number | null;
  applied_count: number | null;
  admitted_count: number | null;
  note: string;
}
const lines = ref<LineRow[]>([]);
const lineLoading = ref(false);
const lineSaving = ref(false);
const majorSaving = ref(false);

const form = reactive({ name: "", category: "", degree_type: "", intro: "" });

const syncForm = () => {
  const m = current.value;
  if (!m) return;
  form.name = m.name;
  form.category = m.category ?? "";
  form.degree_type = m.degree_type ?? "";
  form.intro = m.intro ?? "";
};

const selectMajor = async (id: string) => {
  currentMajorId.value = id;
  syncForm();
  lineLoading.value = true;
  try {
    const records = await institutionApi.admissions(id);
    lines.value = records.map((r) => ({
      year: r.year,
      exam_type: r.exam_type,
      min_score: r.min_score,
      applied_count: r.applied_count,
      admitted_count: r.admitted_count,
      note: r.note ?? ""
    }));
  } catch (e) {
    console.error("分数线加载失败", e);
    lines.value = [];
  } finally {
    lineLoading.value = false;
  }
};

const loadAll = async () => {
  if (!props.institution) return;
  const detail = await institutionApi.detail(props.institution.id);
  inst.value = detail;
  majors.value = detail.majors;
  if (detail.majors.length) {
    await selectMajor(detail.majors[0]!.id);
  } else {
    currentMajorId.value = "";
    lines.value = [];
  }
};

watch(
  () => [props.visible, props.institution?.id] as const,
  async ([visible, id]) => {
    if (visible && id) {
      try {
        await loadAll();
      } catch (e) {
        console.error("院校详情加载失败", e);
      }
    }
  },
  { immediate: true }
);

// ---- 专业信息保存 / 删除 ----

const saveMajor = async () => {
  if (!current.value) return;
  if (!form.name.trim()) {
    ElMessage.warning("请填写专业名称");
    return;
  }
  majorSaving.value = true;
  try {
    await institutionApi.updateMajor(current.value.id, {
      name: form.name.trim(),
      category: form.category || null,
      degree_type: form.degree_type || null,
      keywords: current.value.keywords,
      intro: form.intro || null
    });
    ElMessage.success("专业信息已保存");
    emit("changed");
    const detail = await institutionApi.detail(props.institution!.id);
    majors.value = detail.majors;
    syncForm();
  } catch (e) {
    console.error("保存专业失败", e);
  } finally {
    majorSaving.value = false;
  }
};

const removeMajor = async () => {
  if (!current.value) return;
  try {
    await institutionApi.removeMajor(current.value.id);
    ElMessage.success("专业已删除");
    emit("changed");
    await loadAll();
  } catch (e) {
    console.error("删除专业失败", e);
  }
};

// ---- 分数线 ----

const ratioText = (row: LineRow): string => {
  if (!row.applied_count || !row.admitted_count || row.admitted_count === 0) return "—";
  return (row.applied_count / row.admitted_count).toFixed(2);
};

const addLine = () => {
  const lastYear = lines.value[0]?.year ?? new Date().getFullYear();
  lines.value.unshift({
    year: lastYear - 1,
    exam_type: "kaoyan",
    min_score: null,
    applied_count: null,
    admitted_count: null,
    note: ""
  });
};

const saveLines = async () => {
  if (!current.value) return;
  // 与后端校验一致：同年同类型不允许重复
  const seen = new Set<string>();
  for (const r of lines.value) {
    const key = `${r.year}|${r.exam_type}`;
    if (seen.has(key)) {
      ElMessage.warning(`${r.year} 年的同一升学类型存在重复记录`);
      return;
    }
    seen.add(key);
  }
  lineSaving.value = true;
  try {
    const payload: AdmissionLinePayload[] = lines.value.map((r) => ({
      year: r.year,
      exam_type: r.exam_type,
      min_score: r.min_score,
      applied_count: r.applied_count,
      admitted_count: r.admitted_count,
      note: r.note || null
    }));
    await institutionApi.replaceAdmissions(current.value.id, payload);
    ElMessage.success("分数线已保存");
    emit("changed");
    await selectMajor(current.value.id);
    const detail = await institutionApi.detail(props.institution!.id);
    majors.value = detail.majors;
    syncForm();
  } catch (e) {
    console.error("保存分数线失败", e);
  } finally {
    lineSaving.value = false;
  }
};

// ---- 新增专业 ----

const createVisible = ref(false);
const creating = ref(false);
const createForm = reactive({ name: "", category: "", degree_type: "" });

const submitCreate = async () => {
  if (!props.institution) return;
  if (!createForm.name.trim()) {
    ElMessage.warning("请填写专业名称");
    return;
  }
  creating.value = true;
  try {
    await institutionApi.createMajor({
      institution_id: props.institution.id,
      name: createForm.name.trim(),
      category: createForm.category || undefined,
      degree_type: createForm.degree_type || undefined
    });
    ElMessage.success("专业已新增");
    createVisible.value = false;
    createForm.name = "";
    createForm.category = "";
    createForm.degree_type = "";
    emit("changed");
    await loadAll();
  } catch (e) {
    console.error("新增专业失败", e);
  } finally {
    creating.value = false;
  }
};
</script>

<style lang="scss" scoped>
.msd { display: flex; flex-direction: column; height: 100%; }

.msd-head {
  display: flex; align-items: flex-start; gap: 12px; flex: 0 0 auto;
  padding: 20px 24px 14px; border-bottom: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent);
  .msd-head-main { flex: 1; min-width: 0;
    h2 { margin: 0; font-size: 18px; color: var(--el-text-color-primary); }
    p { margin: 4px 0 0; font-size: 12.5px; color: var(--el-text-color-secondary); } }
  .level-chip { padding: 2px 10px; border-radius: 8px; font-size: 12px; font-weight: 700; font-style: normal;
    color: var(--el-color-primary); background: var(--el-color-primary-light-9); }
  .msd-close { display: grid; place-items: center; width: 30px; height: 30px; border: none; cursor: pointer;
    border-radius: 9px; background: transparent; color: var(--el-text-color-secondary); font-size: 16px;
    &:hover { background: var(--el-fill-color); color: var(--el-text-color-primary); } }
}

.msd-body { flex: 1; min-height: 0; display: grid; grid-template-columns: 248px minmax(0, 1fr); gap: 14px; padding: 16px 24px 20px; }

// ---- 左侧专业列表 ----
.major-side { min-height: 0; overflow-y: auto;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); } }
.major-side-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 10px;
  b { font-size: 14px; color: var(--el-text-color-primary); } }
.major-side-empty { padding: 26px 0; text-align: center; font-size: 12.5px; color: var(--el-text-color-placeholder); }
.major-card {
  display: flex; flex-direction: column; gap: 6px; width: 100%; text-align: left; cursor: pointer;
  padding: 12px 14px; margin-bottom: 8px; border: 1px solid transparent; border-radius: 14px;
  background: color-mix(in srgb, var(--el-fill-color-light) 55%, transparent);
  transition: background 0.15s, border-color 0.15s;
  &:hover { background: color-mix(in srgb, var(--el-color-primary) 5%, transparent); }
  &.active { background: color-mix(in srgb, var(--el-color-primary) 9%, transparent);
    border-color: color-mix(in srgb, var(--el-color-primary) 30%, transparent); }
  .mc-name { font-size: 13.5px; color: var(--el-text-color-primary); }
  .mc-chips { display: flex; gap: 6px; flex-wrap: wrap; }
  .mc-count { font-size: 11.5px; color: var(--el-text-color-secondary); }
}
.chip { padding: 1px 8px; border-radius: 6px; font-size: 11px; font-weight: 600; font-style: normal;
  &.cat { color: var(--el-color-warning); background: var(--el-color-warning-light-9); }
  &.deg { color: var(--el-color-primary); background: var(--el-color-primary-light-9); } }

// ---- 右侧编辑区 ----
.major-editor { min-height: 0; overflow-y: auto;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); } }
.major-editor-empty { padding: 80px 0; text-align: center; font-size: 13px; color: var(--el-text-color-placeholder); }

.me-title-row { display: flex; align-items: center; gap: 10px;
  h3 { margin: 0; font-size: 16px; color: var(--el-text-color-primary); }
  .me-chips { display: flex; gap: 6px; }
  .me-delete { margin-left: auto; } }

.me-form { margin-top: 14px; }
.me-grid { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 16px;
  &.me-grid-half { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    :deep(.el-form-item:last-child) { grid-column: 1; } } }
.req { position: relative;
  &::before { content: "*"; margin-right: 4px; color: var(--el-color-danger); } }
.me-form-foot { display: flex; align-items: center; justify-content: space-between; margin-top: 4px;
  .me-updated { font-size: 12px; color: var(--el-text-color-placeholder); } }

// ---- 历年分数线 ----
.line-section { margin-top: 22px; padding-top: 16px; border-top: 1px dashed var(--el-border-color); }
.line-head { display: flex; align-items: flex-start; justify-content: space-between; margin-bottom: 12px;
  .line-head-titles { b { font-size: 14.5px; color: var(--el-text-color-primary); }
    p { margin: 3px 0 0; font-size: 12px; color: var(--el-text-color-secondary); } }
  .line-head-actions { display: flex; align-items: center; gap: 10px;
    .line-count { font-size: 12px; color: var(--el-text-color-secondary); white-space: nowrap; } } }
.line-empty { padding: 30px 0; text-align: center; font-size: 12.5px; color: var(--el-text-color-placeholder); }

.line-table {
  --lt-cell: 74px;
  .lt-head, .lt-row { display: grid; grid-template-columns:
      var(--lt-cell) 108px var(--lt-cell) var(--lt-cell) var(--lt-cell) 62px minmax(0, 1fr) 44px;
    gap: 8px; align-items: center; }
  .lt-head { padding: 0 4px 8px; font-size: 12px; color: var(--el-text-color-secondary); }
  .lt-row { padding: 4px; margin-bottom: 6px; border-radius: 12px;
    background: color-mix(in srgb, var(--el-fill-color-light) 45%, transparent); }
  .lt-num, .lt-select, .lt-note { width: 100%; }
  :deep(.lt-num .el-input__inner) { text-align: center; }
  .lt-year :deep(.el-input__inner) { text-align: center; font-weight: 600; }
  .lt-ratio { text-align: center; font-size: 12.5px; font-weight: 600; color: var(--el-text-color-regular); }
  .lt-del { border: none; background: none; cursor: pointer; font-size: 12px;
    color: var(--el-color-danger); &:hover { opacity: 0.8; } }
}

.line-foot { display: flex; align-items: center; justify-content: space-between; margin-top: 10px;
  .line-tip { margin: 0; font-size: 12px; color: var(--el-text-color-placeholder); } }

@media (max-width: 1200px) {
  .msd-body { grid-template-columns: 200px minmax(0, 1fr); }
  .me-grid { grid-template-columns: 1fr; }
}
</style>

<style lang="scss">
/* el-drawer body 内边距在 scoped 外覆写 */
.msd-drawer .el-drawer__body { padding: 0; }
</style>
