<template>
  <div class="p-16px">
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-button type="primary" :icon="Plus" @click="openCategoryDialog(null)">{{ $t('views.admin.dictionary.addCategory') }}</el-button>
        <el-button :icon="Plus" @click="openItemDialog(null)" :disabled="!currentCategory">{{ $t('views.admin.dictionary.addItem') }}</el-button>
        <el-button :icon="Refresh" @click="loadAll">{{ $t('common.btn.refresh') }}</el-button>
      </div>
    </el-card>

    <div class="flex gap-16px" style="height: calc(100vh - 220px)">
      <el-card shadow="never" class="flex-shrink-0" style="width: 260px">
        <template #header><span>{{ $t('views.admin.dictionary.cardCategory') }}</span></template>
        <el-table :data="categories" highlight-current-row @current-change="handleCategorySelect" height="100%">
          <el-table-column prop="name" :label="$t('views.admin.dictionary.table.name')" />
          <el-table-column prop="code" :label="$t('views.admin.dictionary.table.code')" width="120" />
          <el-table-column :label="$t('views.admin.dictionary.table.system')" width="60">
            <template #default="{ row }">
              <el-tag v-if="row.is_system" type="info" size="small">{{ $t('common.tag.system') }}</el-tag>
            </template>
          </el-table-column>
        </el-table>
      </el-card>

      <el-card shadow="never" class="flex-1">
        <template #header>
          <span>{{ currentCategory ? `${currentCategory.name}（${currentCategory.code}）条目` : $t('views.admin.dictionary.cardItem') }}</span>
        </template>
        <el-table :data="items" stripe border height="100%">
          <el-table-column prop="value" label="value" width="160" />
          <el-table-column prop="label" :label="$t('views.admin.dictionary.table.label')" width="160" />
          <el-table-column prop="sort_order" :label="$t('views.admin.dictionary.table.sortOrder')" width="80" />
          <el-table-column :label="$t('views.admin.dictionary.table.status')" width="80">
            <template #default="{ row }">
              <el-tag :type="row.is_enabled ? 'success' : 'danger'">{{ row.is_enabled ? $t('common.tag.enabled') : $t('common.tag.disabled') }}</el-tag>
            </template>
          </el-table-column>
          <el-table-column :label="$t('views.admin.dictionary.table.operation')" width="160" fixed="right">
            <template #default="{ row }">
              <el-button link type="primary" @click="openItemDialog(row)">{{ $t('common.btn.edit') }}</el-button>
              <el-button link type="danger" @click="handleDeleteItem(row)">{{ $t('common.btn.delete') }}</el-button>
            </template>
          </el-table-column>
        </el-table>
      </el-card>
    </div>

    <el-dialog v-model="categoryDialogVisible" :title="categoryForm.id ? $t('views.admin.dictionary.dialog.editCategory') : $t('views.admin.dictionary.dialog.addCategory')" width="480px">
      <el-form ref="categoryFormRef" :model="categoryForm" :rules="categoryRules" label-width="80px">
        <el-form-item :label="$t('views.admin.dictionary.form.code')" prop="code">
          <el-input v-model="categoryForm.code" :disabled="!!categoryForm.id" :placeholder="$t('views.admin.dictionary.placeholder.code')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.dictionary.form.name')" prop="name">
          <el-input v-model="categoryForm.name" :placeholder="$t('views.admin.dictionary.placeholder.name')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.dictionary.form.description')">
          <el-input v-model="categoryForm.description" type="textarea" :placeholder="$t('views.admin.dictionary.placeholder.description')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.dictionary.form.sortOrder')">
          <el-input-number v-model="categoryForm.sort_order" :min="0" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="categoryDialogVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" :loading="submitting" @click="handleCategorySubmit">{{ $t('common.btn.confirm') }}</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="itemDialogVisible" :title="itemForm.id ? $t('views.admin.dictionary.dialog.editItem') : $t('views.admin.dictionary.dialog.addItem')" width="480px">
      <el-form ref="itemFormRef" :model="itemForm" :rules="itemRules" label-width="80px">
        <el-form-item label="value" prop="value">
          <el-input v-model="itemForm.value" :disabled="!!itemForm.id" :placeholder="$t('views.admin.dictionary.placeholder.value')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.dictionary.form.label')" prop="label">
          <el-input v-model="itemForm.label" :placeholder="$t('views.admin.dictionary.placeholder.label')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.dictionary.form.sortOrder')">
          <el-input-number v-model="itemForm.sort_order" :min="0" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.dictionary.form.enabled')">
          <el-switch v-model="itemForm.is_enabled" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="itemDialogVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" :loading="submitting" @click="handleItemSubmit">{{ $t('common.btn.confirm') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Refresh } from "@element-plus/icons-vue";
import {
  listDicts, adminListCategories, adminListItems,
  createCategory, createItem, updateItem, deleteItem,
  type DictCategoryDto, type DictItemDto,
} from "@/api/dictionary/index.ts";

const { t } = useI18n();

const categories = ref<DictCategoryDto[]>([]);
const items = ref<DictItemDto[]>([]);
const currentCategory = ref<DictCategoryDto | null>(null);
const submitting = ref(false);

const loadAll = async () => {
  try {
    const bundle = await listDicts();
    const codes = bundle.categories.map(c => c.code);
    const cats = await adminListCategories();
    categories.value = cats.items.sort((a, b) => a.sort_order - b.sort_order);
    if (currentCategory.value && codes.includes(currentCategory.value.code)) {
      await loadItems(currentCategory.value.code);
    } else {
      currentCategory.value = null;
      items.value = [];
    }
  } catch {
    ElMessage.error(t('views.admin.dictionary.msg.loadFail'));
  }
};

const loadItems = async (code: string) => {
  try {
    const res = await adminListItems(code);
    items.value = res.items.sort((a, b) => a.sort_order - b.sort_order);
  } catch {
    ElMessage.error(t('views.admin.dictionary.msg.loadItemFail'));
  }
};

const handleCategorySelect = async (row: DictCategoryDto | null) => {
  if (!row) return;
  currentCategory.value = row;
  await loadItems(row.code);
};

// ---- 分类对话框 ----
const categoryDialogVisible = ref(false);
const categoryFormRef = ref<FormInstance>();
const categoryForm = reactive<{ id: string; code: string; name: string; description: string; sort_order: number }>({
  id: "", code: "", name: "", description: "", sort_order: 0,
});
const categoryRules = {
  code: [{ required: true, message: t('views.admin.dictionary.msg.reqCode'), trigger: "blur" }],
  name: [{ required: true, message: t('views.admin.dictionary.msg.reqName'), trigger: "blur" }],
};

const openCategoryDialog = (row: DictCategoryDto | null) => {
  if (row) {
    Object.assign(categoryForm, { id: row.id, code: row.code, name: row.name, description: row.description || "", sort_order: row.sort_order });
  } else {
    Object.assign(categoryForm, { id: "", code: "", name: "", description: "", sort_order: 0 });
  }
  categoryDialogVisible.value = true;
};

const handleCategorySubmit = async () => {
  if (!categoryFormRef.value) return;
  await categoryFormRef.value.validate();
  submitting.value = true;
  try {
    if (categoryForm.id) {
      ElMessage.info(t('views.admin.dictionary.msg.categoryProtected'));
    } else {
      await createCategory({
        code: categoryForm.code,
        name: categoryForm.name,
        description: categoryForm.description || null,
        sort_order: categoryForm.sort_order,
      });
      ElMessage.success(t('views.admin.dictionary.msg.createSuccess'));
    }
    categoryDialogVisible.value = false;
    await loadAll();
  } catch {
    ElMessage.error(t('common.msg.operationFail'));
  } finally {
    submitting.value = false;
  }
};

// ---- 条目对话框 ----
const itemDialogVisible = ref(false);
const itemFormRef = ref<FormInstance>();
const itemForm = reactive<{ id: string; value: string; label: string; sort_order: number; is_enabled: boolean }>({
  id: "", value: "", label: "", sort_order: 0, is_enabled: true,
});
const itemRules = {
  value: [{ required: true, message: t('views.admin.dictionary.msg.reqValue'), trigger: "blur" }],
  label: [{ required: true, message: t('views.admin.dictionary.msg.reqLabel'), trigger: "blur" }],
};

const openItemDialog = (row: DictItemDto | null) => {
  if (row) {
    Object.assign(itemForm, { id: row.id, value: row.value, label: row.label, sort_order: row.sort_order, is_enabled: row.is_enabled });
  } else {
    Object.assign(itemForm, { id: "", value: "", label: "", sort_order: 0, is_enabled: true });
  }
  itemDialogVisible.value = true;
};

const handleItemSubmit = async () => {
  if (!itemFormRef.value || !currentCategory.value) return;
  await itemFormRef.value.validate();
  submitting.value = true;
  try {
    if (itemForm.id) {
      await updateItem(itemForm.id, {
        label: itemForm.label,
        sort_order: itemForm.sort_order,
        is_enabled: itemForm.is_enabled,
      });
      ElMessage.success(t('views.admin.dictionary.msg.updateSuccess'));
    } else {
      await createItem({
        category_code: currentCategory.value.code,
        value: itemForm.value,
        label: itemForm.label,
        sort_order: itemForm.sort_order,
      });
      ElMessage.success(t('views.admin.dictionary.msg.createSuccess'));
    }
    itemDialogVisible.value = false;
    await loadItems(currentCategory.value.code);
  } catch {
    ElMessage.error(t('common.msg.operationFail'));
  } finally {
    submitting.value = false;
  }
};

const handleDeleteItem = async (row: DictItemDto) => {
  await ElMessageBox.confirm(t('views.admin.dictionary.msg.confirmDelete', { value: row.value, label: row.label }), t('common.msg.dangerTitle'), { type: "error" });
  try {
    await deleteItem(row.id);
    ElMessage.success(t('views.admin.dictionary.msg.deleteSuccess'));
    if (currentCategory.value) await loadItems(currentCategory.value.code);
  } catch {
    ElMessage.error(t('views.admin.dictionary.msg.deleteFail'));
  }
};

onMounted(() => { loadAll(); });
</script>