<template>
  <div class="tags-admin-page">
    <header class="board-head">
      <div>
        <h1>标签管理</h1>
        <p class="board-sub">
          维护院校标签（考研 / 保研 / 留学…），三端筛选栏与学生端院校卡片实时同步
        </p>
      </div>
      <el-button type="primary" size="small" @click="openCreate">
        <el-icon><Plus /></el-icon>新增标签
      </el-button>
    </header>

    <div class="filter-bar">
      <div class="flex flex-items-center gap-12px">
        <el-switch v-model="showDisabled" active-text="显示已停用" inline-prompt @change="fetchList" />
        <span class="total-tip">共 {{ items.length }} 个标签</span>
      </div>
      <span class="total-tip">停用的标签不参与三端筛选，但历史院校关联会保留</span>
    </div>

    <article class="table-card">
      <el-table :data="items" v-loading="loading" stripe style="width: 100%">
        <el-table-column label="标签" min-width="160">
          <template #default="{ row }">
            <span class="tag-dot" :style="{ background: row.color }" />
            <span class="tag-name">{{ row.name }}</span>
          </template>
        </el-table-column>
        <el-table-column label="标识（slug）" prop="slug" width="140">
          <template #default="{ row }">
            <code class="slug">{{ row.slug }}</code>
          </template>
        </el-table-column>
        <el-table-column label="颜色" width="110">
          <template #default="{ row }">
            <span class="color-chip" :style="{ background: row.color }">{{ row.color }}</span>
          </template>
        </el-table-column>
        <el-table-column label="排序" prop="sort" width="80" />
        <el-table-column label="关联院校" width="100">
          <template #default="{ row }">{{ row.usage }} 所</template>
        </el-table-column>
        <el-table-column label="备注" prop="remark" min-width="200" show-overflow-tooltip>
          <template #default="{ row }">{{ row.remark || "—" }}</template>
        </el-table-column>
        <el-table-column label="启用" width="90">
          <template #default="{ row }">
            <el-switch
              :model-value="row.enabled"
              size="small"
              @change="(v: boolean) => toggleEnabled(row, v)"
            />
          </template>
        </el-table-column>
        <el-table-column label="操作" width="130" fixed="right">
          <template #default="{ row }">
            <el-button size="small" link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-popconfirm
              :title="`删除「${row.name}」会解除 ${row.usage} 所院校的该标签，确认？`"
              width="280"
              @confirm="handleDelete(row)"
            >
              <template #reference>
                <el-button size="small" link type="danger">删除</el-button>
              </template>
            </el-popconfirm>
          </template>
        </el-table-column>
      </el-table>
    </article>

    <el-dialog v-model="dialogVisible" :title="editingId ? '编辑标签' : '新增标签'" width="480px" destroy-on-close>
      <el-form :model="form" label-width="96px">
        <el-form-item label="名称" required>
          <el-input v-model="form.name" placeholder="展示名，如：保研" maxlength="20" />
        </el-form-item>
        <el-form-item label="标识" required>
          <el-input v-model="form.slug" placeholder="英文标识，如：baoyan（筛选传参用）" maxlength="32" />
        </el-form-item>
        <el-form-item label="颜色">
          <el-color-picker v-model="form.color" />
          <span class="color-preview">{{ form.color }}</span>
        </el-form-item>
        <el-form-item label="排序">
          <el-input-number v-model="form.sort" :min="0" :max="999" controls-position="right" />
          <span class="hint">数值小的排前面</span>
        </el-form-item>
        <el-form-item label="备注">
          <el-input v-model="form.remark" type="textarea" :rows="2" maxlength="200" />
        </el-form-item>
        <el-form-item label="启用">
          <el-switch v-model="form.enabled" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" :loading="saving" @click="handleSave">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Plus } from "@element-plus/icons-vue";
import { ElMessage } from "element-plus";
import { tagApi, type Tag } from "@/api/tag.ts";

const items = ref<Tag[]>([]);
const loading = ref(false);
const showDisabled = ref(true);

const fetchList = async () => {
  loading.value = true;
  try {
    items.value = await tagApi.list(showDisabled.value);
  } catch (e) {
    console.error("标签列表加载失败", e);
  } finally {
    loading.value = false;
  }
};

const dialogVisible = ref(false);
const saving = ref(false);
const editingId = ref<string | null>(null);
const form = ref({
  name: "",
  slug: "",
  color: "#409EFF",
  sort: 0,
  enabled: true,
  remark: ""
});

const openCreate = () => {
  editingId.value = null;
  form.value = { name: "", slug: "", color: "#409EFF", sort: 100, enabled: true, remark: "" };
  dialogVisible.value = true;
};

const openEdit = (row: Tag) => {
  editingId.value = row.id;
  form.value = {
    name: row.name,
    slug: row.slug,
    color: row.color,
    sort: row.sort,
    enabled: row.enabled,
    remark: row.remark ?? ""
  };
  dialogVisible.value = true;
};

const handleSave = async () => {
  if (!form.value.name.trim() || !form.value.slug.trim()) {
    ElMessage.warning("请填写标签名称与标识");
    return;
  }
  saving.value = true;
  try {
    const payload = {
      name: form.value.name.trim(),
      slug: form.value.slug.trim().toLowerCase(),
      color: form.value.color || "#409EFF",
      sort: form.value.sort,
      enabled: form.value.enabled,
      remark: form.value.remark || null
    };
    if (editingId.value) {
      await tagApi.update(editingId.value, payload);
    } else {
      await tagApi.create(payload);
    }
    ElMessage.success("保存成功");
    dialogVisible.value = false;
    fetchList();
  } catch (e) {
    console.error("保存标签失败", e);
  } finally {
    saving.value = false;
  }
};

const toggleEnabled = async (row: Tag, enabled: boolean) => {
  try {
    await tagApi.update(row.id, {
      name: row.name,
      slug: row.slug,
      color: row.color,
      sort: row.sort,
      enabled,
      remark: row.remark
    });
    row.enabled = enabled;
    ElMessage.success(enabled ? "已启用" : "已停用");
  } catch (e) {
    console.error("切换标签状态失败", e);
  }
};

const handleDelete = async (row: Tag) => {
  try {
    await tagApi.remove(row.id);
    ElMessage.success("删除成功");
    fetchList();
  } catch (e) {
    console.error("删除标签失败", e);
  }
};

onMounted(fetchList);
</script>

<style lang="scss" scoped>
.tags-admin-page { display: flex; flex-direction: column; gap: 14px; }

.board-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; h1 { font-size: 22px; font-weight: 700; margin: 0; color: var(--el-text-color-primary); } .board-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }

.filter-bar { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 14px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; flex-wrap: wrap; .total-tip { font-size: 13px; color: var(--el-text-color-secondary); } }

.table-card { background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 12px; padding: 12px; }

.tag-dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 8px; vertical-align: middle; }
.tag-name { font-weight: 600; color: var(--el-text-color-primary); }
.slug { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; padding: 1px 6px; border-radius: 4px; background: var(--el-fill-color-light); color: var(--el-text-color-regular); }
.color-chip { font-size: 12px; color: #fff; padding: 1px 8px; border-radius: 10px; }
.color-preview { margin-left: 10px; font-size: 12px; color: var(--el-text-color-secondary); }
.hint { margin-left: 10px; font-size: 12px; color: var(--el-text-color-secondary); }
</style>
