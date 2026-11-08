<template>
  <div class="schools-admin-page">
    <header class="board-head">
      <div>
        <h1>院校专业库管理</h1>
        <p class="board-sub">维护全国院校、专业与历年录取数据，数据实时同步学生端与教师端</p>
      </div>
      <el-button type="primary" size="small" @click="openCreate">
        <el-icon><Plus /></el-icon>新增院校
      </el-button>
    </header>

    <!-- 筛选栏 -->
    <div class="filter-bar">
      <div class="flex flex-items-center gap-8px">
        <el-select v-model="levelFilter" size="small" style="width: 120px" placeholder="全部层次" clearable @change="reload">
          <el-option label="全部层次" value="" />
          <el-option v-for="lv in LEVELS" :key="lv.value" :label="lv.label" :value="lv.value" />
        </el-select>
        <el-input v-model="searchKey" size="small" style="width: 220px" placeholder="搜索院校名称" :prefix-icon="Search" clearable @input="onSearchInput" />
      </div>
      <span class="total-tip">共 {{ total }} 所院校</span>
    </div>

    <!-- 院校表格 -->
    <article class="table-card">
      <el-table :data="items" v-loading="loading" stripe style="width: 100%">
        <el-table-column label="院校" min-width="200">
          <template #default="{ row }">
            <span class="inst-name">{{ row.name }}</span>
          </template>
        </el-table-column>
        <el-table-column label="省份" prop="province" width="90" />
        <el-table-column label="城市" prop="city" width="90" />
        <el-table-column label="层次" width="110">
          <template #default="{ row }">
            <el-tag size="small" effect="plain">{{ levelLabel(row.level) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="标签" width="170">
          <template #default="{ row }">
            <el-tag
              v-for="tg in row.tags"
              :key="tg.id"
              size="small"
              effect="dark"
              class="row-tag"
              :style="{ background: tg.color, borderColor: tg.color }"
            >{{ tg.name }}</el-tag>
            <span v-if="!row.tags || row.tags.length === 0" class="muted">未打标</span>
          </template>
        </el-table-column>
        <el-table-column label="官网" width="180">
          <template #default="{ row }">
            <a v-if="row.website" :href="row.website" target="_blank" rel="noopener" class="site-link">
              {{ prettyHost(row.website) }}
            </a>
            <span v-else class="muted">未填写</span>
          </template>
        </el-table-column>
        <el-table-column label="简介" prop="intro" min-width="240" show-overflow-tooltip />
        <el-table-column label="操作" width="230" fixed="right">
          <template #default="{ row }">
            <el-button size="small" link type="primary" @click="toggleExpand(row)">
              专业（{{ majorCounts[row.id] ?? "…" }}）
            </el-button>
            <el-button size="small" link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-popconfirm title="删除院校会级联删除其专业与分数线，确认？" width="260" @confirm="handleDelete(row)">
              <template #reference>
                <el-button size="small" link type="danger">删除</el-button>
              </template>
            </el-popconfirm>
          </template>
        </el-table-column>
      </el-table>

      <!-- 专业管理展开区 -->
      <div v-if="expandedId" class="major-panel">
        <div class="major-panel-head">
          <b>「{{ expandedName }}」专业管理</b>
          <el-button size="small" type="primary" @click="openMajorCreate">
            <el-icon><Plus /></el-icon>新增专业
          </el-button>
        </div>
        <el-table :data="expandedMajors" v-loading="majorLoading" size="small" border>
          <el-table-column label="专业名称" prop="name" min-width="160" />
          <el-table-column label="学科门类" prop="category" width="110" />
          <el-table-column label="关键词" min-width="160">
            <template #default="{ row }">
              <el-tag v-for="k in row.keywords" :key="k" size="small" effect="plain" class="kw">{{ k }}</el-tag>
            </template>
          </el-table-column>
          <el-table-column label="最近最好位次" width="120">
            <template #default="{ row }">{{ row.latest_min_rank ?? "—" }}</template>
          </el-table-column>
          <el-table-column label="操作" width="80">
            <template #default="{ row }">
              <el-popconfirm title="删除该专业？" @confirm="handleDeleteMajor(row)">
                <template #reference>
                  <el-button size="small" link type="danger">删除</el-button>
                </template>
              </el-popconfirm>
            </template>
          </el-table-column>
        </el-table>
      </div>
    </article>

    <!-- 分页 -->
    <div class="pager">
      <el-pagination
        layout="prev, pager, next, total"
        :total="total"
        :page-size="pageSize"
        :current-page="page"
        @current-change="onPageChange"
      />
    </div>

    <!-- 院校新增/编辑对话框 -->
    <el-dialog v-model="dialogVisible" :title="editingId ? '编辑院校' : '新增院校'" width="520px" destroy-on-close>
      <el-form :model="form" label-width="80px">
        <el-form-item label="名称" required>
          <el-input v-model="form.name" placeholder="院校全称" maxlength="100" />
        </el-form-item>
        <el-form-item label="层次" required>
          <el-select v-model="form.level" style="width: 100%">
            <el-option v-for="lv in LEVELS" :key="lv.value" :label="lv.label" :value="lv.value" />
          </el-select>
        </el-form-item>
        <el-form-item label="省份">
          <el-input v-model="form.province" placeholder="如：北京" maxlength="30" />
        </el-form-item>
        <el-form-item label="城市">
          <el-input v-model="form.city" placeholder="如：北京" maxlength="30" />
        </el-form-item>
        <el-form-item label="官网">
          <el-input v-model="form.website" placeholder="https://…" />
        </el-form-item>
        <el-form-item label="标签">
          <el-select
            v-model="selectedTagIds"
            multiple
            filterable
            placeholder="选择升学方向标签（可多选）"
            style="width: 100%"
          >
            <el-option v-for="tg in allTags" :key="tg.id" :label="tg.name" :value="tg.id">
              <span class="opt-dot" :style="{ background: tg.color }" />
              {{ tg.name }}
              <span v-if="!tg.enabled" class="muted">（已停用）</span>
            </el-option>
          </el-select>
        </el-form-item>
        <el-form-item label="简介">
          <el-input v-model="form.intro" type="textarea" :rows="3" maxlength="500" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" :loading="saving" @click="handleSave">保存</el-button>
      </template>
    </el-dialog>

    <!-- 专业新增对话框 -->
    <el-dialog v-model="majorDialogVisible" title="新增专业" width="480px" destroy-on-close>
      <el-form :model="majorForm" label-width="80px">
        <el-form-item label="名称" required>
          <el-input v-model="majorForm.name" placeholder="专业全称" maxlength="100" />
        </el-form-item>
        <el-form-item label="学科门类">
          <el-input v-model="majorForm.category" placeholder="如：工学" maxlength="30" />
        </el-form-item>
        <el-form-item label="关键词">
          <el-select v-model="majorForm.keywords" multiple filterable allow-create default-first-option placeholder="输入后回车添加" style="width: 100%" />
        </el-form-item>
        <el-form-item label="介绍">
          <el-input v-model="majorForm.intro" type="textarea" :rows="3" maxlength="500" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="majorDialogVisible = false">取消</el-button>
        <el-button type="primary" :loading="majorSaving" @click="handleSaveMajor">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { Search, Plus } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import {
  institutionApi,
  type InstitutionSummary,
  type MajorSummary
} from "@/api/school.ts";
import { tagApi, type Tag } from "@/api/tag.ts";

const LEVELS = [
  { value: "985", label: "985" },
  { value: "211", label: "211" },
  { value: "double_first_class", label: "双一流" },
  { value: "undergraduate", label: "本科" },
  { value: "vocational", label: "专科" },
  { value: "overseas", label: "海外" }
];

const levelLabel = (level: string) =>
  LEVELS.find((l) => l.value === level)?.label ?? level;

/** 官网地址只展示主机名（表格列窄，避免长 URL 撑开） */
const prettyHost = (url: string) => url.replace(/^https?:\/\//, "").replace(/\/$/, "");

// ---- 列表 ----
const items = ref<InstitutionSummary[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = 10;
const loading = ref(false);
const searchKey = ref("");
const levelFilter = ref("");

let requestSeq = 0;
const fetchList = async () => {
  const seq = ++requestSeq;
  loading.value = true;
  try {
    const res = await institutionApi.list({
      keyword: searchKey.value || undefined,
      level: levelFilter.value || undefined,
      page: page.value,
      page_size: pageSize
    });
    if (seq !== requestSeq) return;
    items.value = res.items;
    total.value = res.total;
    if (expandedId.value) refreshExpandedMajors();
  } catch (e) {
    if (seq !== requestSeq) return;
    console.error("院校列表加载失败", e);
  } finally {
    if (seq === requestSeq) loading.value = false;
  }
};

const reload = () => {
  page.value = 1;
  fetchList();
};

let searchTimer: ReturnType<typeof setTimeout> | undefined;
const onSearchInput = () => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(reload, 400);
};

const onPageChange = (p: number) => {
  page.value = p;
  fetchList();
};

// ---- 院校新增 / 编辑 ----
const dialogVisible = ref(false);
const saving = ref(false);
const editingId = ref<string | null>(null);
const form = ref({ name: "", level: "undergraduate", province: "", city: "", website: "", intro: "" });

// ---- 标签（管理端可见全部，含已停用） ----
const allTags = ref<Tag[]>([]);
const selectedTagIds = ref<string[]>([]);

const fetchTags = async () => {
  try {
    allTags.value = await tagApi.list(true);
  } catch (e) {
    console.error("标签列表加载失败", e);
  }
};

const openCreate = () => {
  editingId.value = null;
  selectedTagIds.value = [];
  form.value = { name: "", level: "undergraduate", province: "", city: "", website: "", intro: "" };
  dialogVisible.value = true;
};

const openEdit = (row: InstitutionSummary) => {
  editingId.value = row.id;
  selectedTagIds.value = (row.tags || []).map((t) => t.id);
  form.value = {
    name: row.name,
    level: row.level,
    province: row.province ?? "",
    city: row.city ?? "",
    website: row.website ?? "",
    intro: row.intro ?? ""
  };
  dialogVisible.value = true;
};

const handleSave = async () => {
  if (!form.value.name.trim()) {
    ElMessage.warning("请填写院校名称");
    return;
  }
  saving.value = true;
  try {
    const payload = {
      name: form.value.name.trim(),
      level: form.value.level,
      province: form.value.province || null,
      city: form.value.city || null,
      website: form.value.website || null,
      intro: form.value.intro || null
    };
    let institutionId = editingId.value;
    if (institutionId) {
      await institutionApi.update(institutionId, payload);
    } else {
      institutionId = await institutionApi.create(payload);
    }
    // 标签为独立关联表，保存院校后同步（覆盖式）
    await tagApi.setInstitutionTags(institutionId as string, selectedTagIds.value);
    ElMessage.success("保存成功");
    dialogVisible.value = false;
    fetchList();
  } catch (e) {
    console.error("保存院校失败", e);
  } finally {
    saving.value = false;
  }
};

const handleDelete = async (row: InstitutionSummary) => {
  try {
    await institutionApi.remove(row.id);
    ElMessage.success("删除成功");
    if (expandedId.value === row.id) expandedId.value = null;
    fetchList();
  } catch (e) {
    console.error("删除院校失败", e);
  }
};

// ---- 专业管理 ----
const expandedId = ref<string | null>(null);
const expandedName = ref("");
const expandedMajors = ref<MajorSummary[]>([]);
const majorLoading = ref(false);
const majorCounts = reactive<Record<string, number>>({});

const toggleExpand = async (row: InstitutionSummary) => {
  if (expandedId.value === row.id) {
    expandedId.value = null;
    return;
  }
  expandedId.value = row.id;
  expandedName.value = row.name;
  await refreshExpandedMajors();
};

const refreshExpandedMajors = async () => {
  if (!expandedId.value) return;
  majorLoading.value = true;
  try {
    const detail = await institutionApi.detail(expandedId.value);
    expandedMajors.value = detail.majors;
    majorCounts[expandedId.value] = detail.majors.length;
  } catch (e) {
    console.error("专业列表加载失败", e);
    expandedMajors.value = [];
  } finally {
    majorLoading.value = false;
  }
};

const handleDeleteMajor = async (row: MajorSummary) => {
  try {
    await institutionApi.removeMajor(row.id);
    ElMessage.success("删除成功");
    refreshExpandedMajors();
  } catch (e) {
    console.error("删除专业失败", e);
  }
};

// ---- 专业新增 ----
const majorDialogVisible = ref(false);
const majorSaving = ref(false);
const majorForm = ref({ name: "", category: "", intro: "", keywords: [] as string[] });

const openMajorCreate = () => {
  majorForm.value = { name: "", category: "", intro: "", keywords: [] };
  majorDialogVisible.value = true;
};

const handleSaveMajor = async () => {
  if (!majorForm.value.name.trim() || !expandedId.value) {
    ElMessage.warning("请填写专业名称");
    return;
  }
  majorSaving.value = true;
  try {
    await institutionApi.createMajor({
      institution_id: expandedId.value,
      name: majorForm.value.name.trim(),
      category: majorForm.value.category || undefined,
      keywords: majorForm.value.keywords,
      intro: majorForm.value.intro || undefined
    });
    ElMessage.success("专业已新增");
    majorDialogVisible.value = false;
    refreshExpandedMajors();
  } catch (e) {
    console.error("新增专业失败", e);
  } finally {
    majorSaving.value = false;
  }
};

onMounted(() => {
  fetchList();
  fetchTags();
});
</script>

<style lang="scss" scoped>
.schools-admin-page { display: flex; flex-direction: column; gap: 14px; }

.board-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }

.filter-bar { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; flex-wrap: wrap; .total-tip { font-size: 13px; color: var(--el-text-color-secondary); } }

.table-card { background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; padding: 12px; }
.inst-name { font-weight: 600; color: var(--el-text-color-primary); }
.site-link { color: var(--el-color-primary); text-decoration: none; font-size: 13px; &:hover { text-decoration: underline; } }
.muted { color: var(--el-text-color-placeholder); font-size: 13px; }
.row-tag { margin-right: 4px; color: #fff; }
.opt-dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 6px; vertical-align: middle; }

.major-panel { margin-top: 12px; padding: 12px; background: var(--el-bg-color-page); border: 1px solid var(--el-border-color-lighter); border-radius: 10px; }
.major-panel-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 10px; b { font-size: 14px; color: var(--el-text-color-primary); } }
.kw { margin-right: 4px; }

.pager { display: flex; justify-content: center; }
</style>
