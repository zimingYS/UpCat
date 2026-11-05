<template>
  <div class="p-16px">
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-button type="primary" :icon="Plus" @click="openEdit(null)">{{ $t('views.admin.user.add') }}</el-button>
        <el-input v-model="searchKey" :placeholder="$t('views.admin.user.searchPlaceholder')" :prefix-icon="Search" clearable class="w-240px" @keyup.enter="handleSearch" />
        <el-select v-model="roleFilter" :placeholder="$t('views.admin.user.roleFilter')" clearable class="w-160px" @change="handleSearch">
          <el-option v-for="opt in USER_ROLE_OPTIONS" :key="opt.value" :label="opt.label" :value="opt.value" />
        </el-select>
        <el-button :icon="Refresh" @click="handleSearch">{{ $t('common.btn.refresh') }}</el-button>
      </div>
    </el-card>

    <el-card shadow="never">
      <el-table :data="userList" stripe border v-loading="loading">
        <el-table-column prop="username" :label="$t('views.admin.user.table.username')" width="120" />
        <el-table-column :label="$t('views.admin.user.table.displayName')" width="100">
          <template #default="{ row }">{{ row.display_name || row.username }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.user.table.studentNo')" width="140">
          <template #default="{ row }">{{ row.student_no || "—" }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.user.table.role')" width="220">
          <template #default="{ row }">
            <el-tag v-for="r in row.roles" :key="r" class="m-r-4px" :type="roleTagType(r)">{{ roleLabel(r) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.user.table.school')" width="120">
          <template #default="{ row }">{{ row.school_name || "—" }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.user.table.status')" width="80">
          <template #default="{ row }">
            <el-tag :type="USER_STATUS_DICT[row.status as UserStatus]?.tagType || 'info'">{{ USER_STATUS_DICT[row.status as UserStatus]?.label || row.status }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="created_at" :label="$t('views.admin.user.table.createdAt')" width="180">
          <template #default="{ row }">{{ formatTime(row.created_at) }}</template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.user.table.operation')" width="200" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openEdit(row)">{{ $t('common.btn.edit') }}</el-button>
            <el-button link :type="row.status === USER_STATUS_KEY.ACTIVE ? 'danger' : 'success'" @click="toggleStatus(row)">{{ row.status === USER_STATUS_KEY.ACTIVE ? $t('common.btn.disable') : $t('common.btn.enable') }}</el-button>
            <el-button link type="danger" @click="handleDelete(row)">{{ $t('common.btn.delete') }}</el-button>
          </template>
        </el-table-column>
      </el-table>
      <div class="flex flex-justify-end m-t-16px">
        <el-pagination
          v-model:current-page="page.current"
          v-model:page-size="page.size"
          :total="page.total"
          :page-sizes="[10, 20, 50]"
          layout="total, sizes, prev, pager, next, jumper"
          @size-change="loadList"
          @current-change="loadList"
        />
      </div>
    </el-card>

    <el-dialog v-model="editVisible" :title="editForm.id ? $t('views.admin.user.dialog.edit') : $t('views.admin.user.dialog.add')" width="640px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item :label="$t('views.admin.user.form.username')" prop="username">
          <el-input v-model="editForm.username" :disabled="!!editForm.id" :placeholder="$t('views.admin.user.placeholder.username')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.user.form.displayName')" prop="display_name">
          <el-input v-model="editForm.display_name" :placeholder="$t('views.admin.user.placeholder.displayName')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.user.form.studentNo')" prop="student_no">
          <el-input v-model="editForm.student_no" :placeholder="$t('views.admin.user.placeholder.studentNo')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.user.form.role')" prop="roles">
          <el-checkbox-group v-model="editForm.roles">
            <el-checkbox v-for="opt in USER_ROLE_OPTIONS" :key="opt.value" :value="opt.value">{{ opt.label }}</el-checkbox>
          </el-checkbox-group>
        </el-form-item>
        <el-form-item :label="$t('views.admin.user.form.school')" prop="school_id">
          <el-select v-model="editForm.school_id" clearable :placeholder="$t('views.admin.user.placeholder.school')" class="w-100%">
            <el-option v-for="s in schoolList" :key="s.id" :label="s.name" :value="s.id" />
          </el-select>
        </el-form-item>
        <el-form-item :label="$t('views.admin.user.form.password')" prop="password">
          <el-input v-model="editForm.password" type="password" show-password :placeholder="editForm.id ? $t('views.admin.user.placeholder.passwordEdit') : $t('views.admin.user.placeholder.passwordAdd')" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" :loading="submitting" @click="handleSubmit">{{ $t('common.btn.confirm') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Search, Refresh } from "@element-plus/icons-vue";
import { USER_ROLE_DICT, USER_ROLE_OPTIONS } from "@/dict/user-role.ts";
import { USER_STATUS_DICT, USER_STATUS_KEY, type UserStatus } from "@/dict/user-status.ts";
import { userManageApi, type UserItem } from "@/api/admin/users.ts";
import { schoolApi, type SchoolItem } from "@/api/school.ts";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

const searchKey = ref("");
const roleFilter = ref("");
const page = reactive({ current: 1, size: 10, total: 0 });
const loading = ref(false);
const submitting = ref(false);

const userList = ref<UserItem[]>([]);
const schoolList = ref<SchoolItem[]>([]);

const roleLabel = (r: string) => USER_ROLE_DICT[r as keyof typeof USER_ROLE_DICT]?.label ?? r;
const roleTagType = (r: string) => USER_ROLE_DICT[r as keyof typeof USER_ROLE_DICT]?.tagType ?? "info";
const formatTime = (iso: string) => {
  if (!iso) return "—";
  try { return new Date(iso).toLocaleString("zh-CN"); } catch { return iso; }
};

const handleSearch = () => { page.current = 1; loadList(); };
const loadList = async () => {
  loading.value = true;
  try {
    const res = await userManageApi.list({
      search: searchKey.value || undefined,
      role: roleFilter.value || undefined,
      page: page.current,
      page_size: page.size,
    });
    userList.value = res.items;
    page.total = res.total;
  } catch (e: any) {
    ElMessage.error(e?.message || "加载失败");
  } finally {
    loading.value = false;
  }
};

const editVisible = ref(false);
const editFormRef = ref<FormInstance>();
const editForm = reactive({
  id: "",
  username: "",
  display_name: "",
  student_no: "",
  roles: [] as string[],
  school_id: "",
  status: USER_STATUS_KEY.ACTIVE as string,
  password: "",
});
const editRules = {
  username: [{ required: true, message: t('views.admin.user.msg.reqUsername'), trigger: "blur" }],
  roles: [{ required: true, type: "array" as const, min: 1, message: t('views.admin.user.msg.reqRole'), trigger: "change" }],
};

const openEdit = (row: UserItem | null) => {
  if (row) {
    Object.assign(editForm, {
      id: row.id,
      username: row.username,
      display_name: row.display_name || "",
      student_no: row.student_no || "",
      roles: [...row.roles],
      school_id: row.school_id || "",
      status: row.status,
      password: "",
    });
  } else {
    Object.assign(editForm, {
      id: "", username: "", display_name: "", student_no: "",
      roles: ["student"], school_id: "", status: USER_STATUS_KEY.ACTIVE, password: "",
    });
  }
  editVisible.value = true;
};

const handleSubmit = async () => {
  if (!editFormRef.value) return;
  await editFormRef.value.validate();
  submitting.value = true;
  try {
    if (editForm.id) {
      await ElMessageBox.confirm(t('views.admin.user.msg.confirmEdit', { username: editForm.username }), t('views.admin.user.msg.editConfirm'), { type: "warning" });
      await userManageApi.update(editForm.id, {
        display_name: editForm.display_name || undefined,
        password: editForm.password || undefined,
        roles: editForm.roles,
        student_no: editForm.student_no || undefined,
        school_id: editForm.school_id || undefined,
      });
      ElMessage.success(t('views.admin.user.msg.editSuccess'));
    } else {
      await ElMessageBox.confirm(t('views.admin.user.msg.confirmAdd', { username: editForm.username }), t('views.admin.user.msg.addConfirm'), { type: "warning" });
      await userManageApi.create({
        username: editForm.username,
        display_name: editForm.display_name || undefined,
        password: editForm.password,
        roles: editForm.roles,
        student_no: editForm.student_no || undefined,
        school_id: editForm.school_id || undefined,
      });
      ElMessage.success(t('views.admin.user.msg.addSuccess'));
    }
    editVisible.value = false;
    loadList();
  } catch (e: any) {
    if (e !== "cancel" && e !== "close") {
      ElMessage.error(e?.message || "操作失败");
    }
  } finally {
    submitting.value = false;
  }
};

const toggleStatus = async (row: UserItem) => {
  const action = row.status === USER_STATUS_KEY.ACTIVE ? t('common.btn.disable') : t('common.btn.enable');
  try {
    await ElMessageBox.confirm(t('views.admin.user.msg.confirmToggle', { action, username: row.username }), t('views.admin.user.msg.accountStatus'), { type: "warning" });
    await userManageApi.toggleStatus(row.id);
    ElMessage.success(t('views.admin.user.msg.toggleSuccess', { action }));
    loadList();
  } catch (e: any) {
    if (e !== "cancel" && e !== "close") {
      ElMessage.error(e?.message || "操作失败");
    }
  }
};

const handleDelete = async (row: UserItem) => {
  try {
    await ElMessageBox.confirm(t('views.admin.user.msg.confirmDelete', { username: row.username, displayName: row.display_name || row.username }), t('common.msg.dangerTitle'), { type: "error" });
    await userManageApi.delete(row.id);
    ElMessage.success(t('common.msg.deleteSuccess'));
    loadList();
  } catch (e: any) {
    if (e !== "cancel" && e !== "close") {
      ElMessage.error(e?.message || "删除失败");
    }
  }
};

onMounted(() => {
  loadList();
  schoolApi.list().then(res => { schoolList.value = res.items; }).catch(() => {});
});
</script>