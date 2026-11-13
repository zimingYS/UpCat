<template>
  <div class="admin-shell">
    <AdminHero title="院校库管理" subtitle="院校、专业与历年分数线的统一维护，数据实时用于学生端检索与 AI 智能匹配">
      <template #actions>
        <span class="hero-stats">
          <b>985 {{ stats.l985 }}</b>
          <b>211 {{ stats.l211 }}</b>
          <b>双一流 {{ stats.double_first_class }}</b>
          <b>双非 {{ stats.double_non }}</b>
          <b>海外 {{ stats.overseas }}</b>
        </span>
        <el-button type="primary" @click="openCreate">
          <el-icon><Plus /></el-icon>新增院校
        </el-button>
      </template>
    </AdminHero>

    <div class="school-grid">
      <!-- 左：页签 + 过滤 + 院校列表 -->
      <section class="list-panel">
        <div class="seg-tabs">
          <button
            v-for="tab in levelTabs"
            :key="tab.value"
            type="button"
            class="seg-tab"
            :class="{ active: levelFilter === tab.value }"
            @click="switchLevel(tab.value)"
          >
            {{ tab.label }} <b>{{ tabCount(tab.value) }}</b>
          </button>
        </div>

        <div class="filter-row">
          <el-select v-model="provinceFilter" class="admin-field" style="width: 150px" placeholder="全部地区" clearable @change="reload">
            <el-option label="全部地区" value="" />
            <el-option v-for="p in provinces" :key="p" :label="p" :value="p" />
          </el-select>
          <el-input
            v-model="searchKey"
            class="admin-field"
            style="flex: 1"
            placeholder="搜索院校名称"
            :prefix-icon="Search"
            clearable
            @input="onSearchInput"
          />
        </div>

        <div class="list-head">
          <span class="col-name">院校</span>
          <span class="col-level">层次</span>
          <span class="col-region">地区</span>
          <span class="col-num">专业</span>
          <span class="col-num">分数线</span>
          <span class="col-ops">操作</span>
        </div>

        <div v-loading="loading" class="list-body">
          <div v-if="!loading && !items.length" class="list-empty">没有符合条件的院校</div>
          <button
            v-for="row in items"
            :key="row.id"
            type="button"
            class="inst-row"
            :class="{ active: row.id === selectedId }"
            @click="selectInst(row)"
          >
            <span class="col-name">
              <el-avatar :size="38" shape="square" :src="row.logo_url || undefined" class="inst-avatar">
                {{ row.name.slice(0, 1) }}
              </el-avatar>
              <span class="inst-id">
                <b>{{ row.name }}</b>
                <small>{{ row.level === "overseas" ? "海外" : "中国" }}</small>
              </span>
            </span>
            <span class="col-level"><i class="level-badge">{{ levelLabel(row.level) }}</i></span>
            <span class="col-region">{{ regionText(row) }}</span>
            <span class="col-num">{{ row.major_count }}</span>
            <span class="col-num">{{ row.line_groups }} 组</span>
            <span class="col-ops">
              <el-button size="small" link type="primary" @click.stop="openDrawer(row)">专业与分数线</el-button>
              <el-popconfirm title="删除院校会级联删除其专业与分数线，确认？" width="260" @confirm="handleDelete(row)">
                <template #reference>
                  <el-button size="small" link type="danger" @click.stop>删除</el-button>
                </template>
              </el-popconfirm>
            </span>
          </button>
        </div>
      </section>

      <!-- 右：院校编辑 / 空态 -->
      <aside class="detail-panel">
        <template v-if="selected">
          <div class="dp-head">
            <div class="dp-id">
              <el-avatar :size="46" shape="square" :src="selected.logo_url || undefined" class="inst-avatar lg">
                {{ selected.name.slice(0, 1) }}
              </el-avatar>
              <div>
                <b>{{ selected.name }}</b>
                <small>{{ regionText(selected) }} · {{ levelLabel(selected.level) }}</small>
              </div>
            </div>
          </div>
          <el-form class="dp-form" label-position="top">
            <div class="dp-grid">
              <el-form-item label="院校名称" required>
                <el-input v-model="form.name" maxlength="100" placeholder="院校全称" />
              </el-form-item>
              <el-form-item label="层次">
                <el-select v-model="form.level" style="width: 100%">
                  <el-option v-for="lv in LEVELS" :key="lv.value" :label="lv.label" :value="lv.value" />
                </el-select>
              </el-form-item>
            </div>
            <div class="dp-grid">
              <el-form-item label="省份">
                <el-input v-model="form.province" maxlength="30" placeholder="如：北京" />
              </el-form-item>
              <el-form-item label="城市">
                <el-input v-model="form.city" maxlength="30" placeholder="如：杭州" />
              </el-form-item>
            </div>
            <el-form-item label="校徽地址">
              <div class="logo-field">
                <el-avatar :size="44" shape="square" :src="form.logo_url || undefined" class="logo-preview">
                  {{ selected.name.slice(0, 1) }}
                </el-avatar>
                <el-input v-model="form.logo_url" placeholder="/school-logos/pku.jpg 或图片 URL" />
              </div>
              <p class="logo-hint">留空显示首字占位；可填写站内 /school-logos/ 路径或外链图片。</p>
            </el-form-item>
            <el-form-item label="官网">
              <el-input v-model="form.website" placeholder="https://…" />
            </el-form-item>
            <el-form-item label="升学路径标签">
              <el-select
                v-model="selectedTagIds"
                multiple
                filterable
                placeholder="选择标签（可多选）"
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
              <el-input v-model="form.intro" type="textarea" :rows="3" maxlength="500" show-word-limit />
            </el-form-item>
            <div class="dp-foot">
              <el-button type="primary" :loading="saving" @click="handleSave">保存院校信息</el-button>
            </div>
          </el-form>
        </template>

        <div v-else class="dp-empty">
          <svg class="dp-folder" viewBox="0 0 48 48" fill="none">
            <path d="M6 14a4 4 0 0 1 4-4h9l4 5h15a4 4 0 0 1 4 4v17a4 4 0 0 1-4 4H10a4 4 0 0 1-4-4V14Z"
              stroke="currentColor" stroke-width="2.4" stroke-linejoin="round" />
          </svg>
          <p>从左侧选择院校查看与编辑，或直接新增</p>
          <el-button type="primary" @click="openCreate">新增院校</el-button>
        </div>
      </aside>
    </div>

    <!-- 院校新增对话框 -->
    <el-dialog v-model="dialogVisible" title="新增院校" width="520px" destroy-on-close>
      <el-form :model="addForm" label-width="80px">
        <el-form-item label="名称" required>
          <el-input v-model="addForm.name" placeholder="院校全称" maxlength="100" />
        </el-form-item>
        <el-form-item label="层次" required>
          <el-select v-model="addForm.level" style="width: 100%">
            <el-option v-for="lv in LEVELS" :key="lv.value" :label="lv.label" :value="lv.value" />
          </el-select>
        </el-form-item>
        <el-form-item label="省份">
          <el-input v-model="addForm.province" placeholder="如：北京" maxlength="30" />
        </el-form-item>
        <el-form-item label="城市">
          <el-input v-model="addForm.city" placeholder="如：北京" maxlength="30" />
        </el-form-item>
        <el-form-item label="校徽地址">
          <el-input v-model="addForm.logo_url" placeholder="/school-logos/pku.jpg 或图片 URL（可留空）" />
        </el-form-item>
        <el-form-item label="官网">
          <el-input v-model="addForm.website" placeholder="https://…" />
        </el-form-item>
        <el-form-item label="简介">
          <el-input v-model="addForm.intro" type="textarea" :rows="3" maxlength="500" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" :loading="creating" @click="handleCreate">创建</el-button>
      </template>
    </el-dialog>

    <!-- 专业与分数线抽屉 -->
    <MajorScoreDrawer
      v-model:visible="drawerVisible"
      :institution="drawerInst"
      @changed="onDrawerChanged"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { Search, Plus } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import {
  institutionApi,
  type InstitutionAdminStats,
  type InstitutionSummary
} from "@/api/school.ts";
import { tagApi, type Tag } from "@/api/tag.ts";
import AdminHero from "@/components/admin/AdminHero.vue";
import MajorScoreDrawer from "@/components/admin/MajorScoreDrawer.vue";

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

const regionText = (row: InstitutionSummary) => {
  if (row.province && row.city && row.province !== row.city) return `${row.province} · ${row.city}`;
  return row.province || row.city || "—";
};

// ---- 页头统计 ----
const stats = ref<InstitutionAdminStats>({
  total: 0, l985: 0, l211: 0, double_first_class: 0, double_non: 0, overseas: 0, provinces: []
});
const provinces = ref<string[]>([]);

const fetchStats = async () => {
  try {
    stats.value = await institutionApi.adminStats();
    provinces.value = stats.value.provinces;
  } catch (e) {
    console.error("院校统计加载失败", e);
  }
};

// ---- 页签 ----
const levelTabs = [
  { value: "", param: "", label: "全部" },
  { value: "985", param: "985", label: "985" },
  { value: "211", param: "211", label: "211" },
  { value: "double_first_class", param: "double_first_class", label: "双一流" },
  { value: "double_non", param: "undergraduate,vocational", label: "双非" },
  { value: "overseas", param: "overseas", label: "海外" }
] as const;

const tabCount = (value: string): number => {
  const s = stats.value;
  switch (value) {
    case "": return s.total;
    case "985": return s.l985;
    case "211": return s.l211;
    case "double_first_class": return s.double_first_class;
    case "double_non": return s.double_non;
    case "overseas": return s.overseas;
    default: return 0;
  }
};

// ---- 列表 ----
const items = ref<InstitutionSummary[]>([]);
const loading = ref(false);
const searchKey = ref("");
const provinceFilter = ref("");
/** 双非 = 本科 + 专科，走逗号分隔多值 */
const levelFilter = ref("");

let requestSeq = 0;
const fetchList = async () => {
  const seq = ++requestSeq;
  loading.value = true;
  try {
    const res = await institutionApi.list({
      keyword: searchKey.value || undefined,
      province: provinceFilter.value || undefined,
      level: levelFilter.value || undefined,
      page: 1,
      page_size: 100
    });
    if (seq !== requestSeq) return;
    items.value = res.items;
  } catch (e) {
    if (seq !== requestSeq) return;
    console.error("院校列表加载失败", e);
  } finally {
    if (seq === requestSeq) loading.value = false;
  }
};

const reload = () => fetchList();

const switchLevel = (v: string) => {
  const tab = levelTabs.find((t) => t.value === v);
  levelFilter.value = tab?.param ?? "";
  fetchList();
};

let searchTimer: ReturnType<typeof setTimeout> | undefined;
const onSearchInput = () => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(reload, 400);
};

// ---- 右侧院校编辑 ----
const selected = ref<InstitutionSummary | null>(null);
const selectedId = ref("");
const form = reactive({
  name: "", logo_url: "", level: "undergraduate", province: "", city: "", website: "", intro: ""
});
const allTags = ref<Tag[]>([]);
const selectedTagIds = ref<string[]>([]);
const saving = ref(false);

const selectInst = (row: InstitutionSummary) => {
  selected.value = row;
  selectedId.value = row.id;
  form.name = row.name;
  form.logo_url = row.logo_url ?? "";
  form.level = row.level;
  form.province = row.province ?? "";
  form.city = row.city ?? "";
  form.website = row.website ?? "";
  form.intro = row.intro ?? "";
  selectedTagIds.value = (row.tags || []).map((t) => t.id);
};

const fetchTags = async () => {
  try {
    allTags.value = await tagApi.list(true);
  } catch (e) {
    console.error("标签列表加载失败", e);
  }
};

const handleSave = async () => {
  if (!selected.value) return;
  if (!form.name.trim()) {
    ElMessage.warning("请填写院校名称");
    return;
  }
  saving.value = true;
  try {
    const payload = {
      name: form.name.trim(),
      logo_url: form.logo_url.trim() || null,
      level: form.level,
      province: form.province || null,
      city: form.city || null,
      website: form.website || null,
      intro: form.intro || null
    };
    await institutionApi.update(selected.value.id, payload);
    await tagApi.setInstitutionTags(selected.value.id, selectedTagIds.value);
    ElMessage.success("保存成功");
    await fetchList();
    await fetchStats();
    const fresh = items.value.find((i) => i.id === selected.value!.id);
    if (fresh) selectInst(fresh);
  } catch (e) {
    console.error("保存院校失败", e);
  } finally {
    saving.value = false;
  }
};

// ---- 新增院校 ----
const dialogVisible = ref(false);
const creating = ref(false);
const addForm = ref({ name: "", logo_url: "", level: "undergraduate", province: "", city: "", website: "", intro: "" });

const openCreate = () => {
  addForm.value = { name: "", logo_url: "", level: "undergraduate", province: "", city: "", website: "", intro: "" };
  dialogVisible.value = true;
};

const handleCreate = async () => {
  if (!addForm.value.name.trim()) {
    ElMessage.warning("请填写院校名称");
    return;
  }
  creating.value = true;
  try {
    await institutionApi.create({
      name: addForm.value.name.trim(),
      logo_url: addForm.value.logo_url.trim() || null,
      level: addForm.value.level,
      province: addForm.value.province || null,
      city: addForm.value.city || null,
      website: addForm.value.website || null,
      intro: addForm.value.intro || null
    });
    ElMessage.success("院校已创建");
    dialogVisible.value = false;
    await fetchList();
    await fetchStats();
  } catch (e) {
    console.error("创建院校失败", e);
  } finally {
    creating.value = false;
  }
};

// ---- 删除院校 ----
const handleDelete = async (row: InstitutionSummary) => {
  try {
    await institutionApi.remove(row.id);
    ElMessage.success("删除成功");
    if (selectedId.value === row.id) {
      selected.value = null;
      selectedId.value = "";
    }
    await fetchList();
    await fetchStats();
  } catch (e) {
    console.error("删除院校失败", e);
  }
};

// ---- 专业与分数线抽屉 ----
const drawerVisible = ref(false);
const drawerInst = ref<{ id: string; name: string; level: string } | null>(null);

const openDrawer = (row: InstitutionSummary) => {
  drawerInst.value = { id: row.id, name: row.name, level: row.level };
  drawerVisible.value = true;
};

const onDrawerChanged = async () => {
  await fetchList();
  await fetchStats();
  if (selected.value) {
    const fresh = items.value.find((i) => i.id === selected.value!.id);
    if (fresh) {
      selected.value = fresh;
      selectedTagIds.value = (fresh.tags || []).map((t) => t.id);
    }
  }
};

onMounted(() => {
  fetchList();
  fetchStats();
  fetchTags();
});
</script>

<style lang="scss" scoped>
.hero-stats { display: flex; gap: 14px; margin-right: 8px; white-space: nowrap;
  b { font-size: 13px; color: var(--el-text-color-secondary); font-weight: 600; } }

.school-grid {
  flex: 1; min-height: 0;
  display: grid; grid-template-columns: minmax(0, 1.55fr) minmax(340px, 1fr); gap: 12px;
}

.list-panel, .detail-panel {
  display: flex; flex-direction: column; min-height: 0;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px; padding: 14px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}

// ---- 页签 ----
.seg-tabs { display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 12px; }
.seg-tab {
  display: inline-flex; align-items: center; gap: 6px; cursor: pointer;
  padding: 6px 14px; border-radius: 999px; font-size: 13px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 50%, transparent);
  background: transparent; color: var(--el-text-color-regular);
  transition: background 0.15s, color 0.15s, border-color 0.15s;
  b { font-weight: 700; color: var(--el-text-color-secondary); }
  &:hover { background: var(--el-fill-color-light); }
  &.active {
    color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 45%, transparent);
    background: var(--el-color-primary-light-9);
    b { color: var(--el-color-primary); }
  }
}

.filter-row { display: flex; gap: 10px; margin-bottom: 12px; }

// ---- 列表 ----
.list-head, .inst-row {
  display: grid;
  grid-template-columns: minmax(0, 1.6fr) 88px minmax(0, 1fr) 64px 84px 176px;
  gap: 10px; align-items: center;
}
.list-head { padding: 0 6px 10px; font-size: 12px; color: var(--el-text-color-secondary); border-bottom: 1px solid color-mix(in srgb, var(--el-border-color) 55%, transparent); }
.list-body { flex: 1; min-height: 0; overflow-y: auto; padding-top: 6px;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); } }
.list-empty { padding: 60px 0; text-align: center; font-size: 13px; color: var(--el-text-color-placeholder); }

.inst-row {
  width: 100%; text-align: left; cursor: pointer; border: none; background: none;
  padding: 10px 6px; border-radius: 14px;
  transition: background 0.15s;
  &:hover { background: color-mix(in srgb, var(--el-fill-color-light) 70%, transparent); }
  &.active { background: color-mix(in srgb, var(--el-color-primary) 8%, transparent); }
}

.inst-avatar {
  display: inline-grid; place-items: center; flex: 0 0 auto;
  width: 34px; height: 34px; border-radius: 11px;
  font-size: 14px; font-weight: 700; font-style: normal;
  color: #fff; background: linear-gradient(135deg, var(--el-color-primary), var(--el-color-primary-light-3));
  &.lg { width: 44px; height: 44px; border-radius: 13px; font-size: 17px; }
  /* 有真实校徽时由图片填充，占位时保留渐变底 */
  &.el-avatar img { width: 100%; height: 100%; object-fit: cover; border-radius: inherit; }
}
.logo-field { display: flex; align-items: center; gap: 10px; width: 100%;
  .logo-preview { flex: 0 0 auto; border: 1px solid var(--el-border-color-lighter); font-weight: 700; }
  .el-input { flex: 1; } }
.logo-hint { margin: 4px 0 0; font-size: 12px; line-height: 1.5; color: var(--el-text-color-secondary); }
.col-name { display: flex; align-items: center; gap: 10px; min-width: 0;
  .inst-id { display: flex; flex-direction: column; min-width: 0;
    b { font-size: 13.5px; color: var(--el-text-color-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    small { font-size: 11px; color: var(--el-text-color-secondary); } } }
.level-badge { padding: 2px 9px; border-radius: 7px; font-size: 11.5px; font-weight: 700; font-style: normal;
  color: var(--el-color-primary); background: var(--el-color-primary-light-9); }
.col-region, .col-num { font-size: 13px; color: var(--el-text-color-regular);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.col-ops { display: flex; align-items: center; gap: 2px; justify-content: flex-end; }

// ---- 右侧 ----
.detail-panel { overflow-y: auto;
  &::-webkit-scrollbar { width: 6px; }
  &::-webkit-scrollbar-thumb { border-radius: 3px; background: var(--el-border-color); } }
.dp-head { margin-bottom: 14px; }
.dp-id { display: flex; align-items: center; gap: 12px;
  b { display: block; font-size: 15px; color: var(--el-text-color-primary); }
  small { font-size: 12px; color: var(--el-text-color-secondary); } }
.dp-grid { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 14px; }
.dp-foot { display: flex; justify-content: flex-end; margin-top: 6px; }

.dp-empty { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px;
  .dp-folder { width: 44px; height: 44px; color: var(--el-text-color-placeholder); }
  p { margin: 0; font-size: 13px; color: var(--el-text-color-secondary); } }

.opt-dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 6px; vertical-align: middle; }
.muted { color: var(--el-text-color-placeholder); font-size: 12px; }

@media (max-width: 1200px) {
  .school-grid { grid-template-columns: 1fr; }
  .dp-grid { grid-template-columns: 1fr; }
}
</style>
