<template>
  <div class="admin-shell">
    <AdminHero
      title="用户管理"
      subtitle="平台账号与三角色权限的统一管理，支持角色调整、密码重置与教师账号开通"
    >
      <template #actions>
        <el-button type="primary" :icon="Plus" @click="openCreate('teacher')">新增教师账号</el-button>
        <el-button :icon="Plus" @click="openCreate('student')">新增学生账号</el-button>
      </template>

      <template #stats>
        <AdminStat :value="counts.student" label="学生" />
        <AdminStat :value="counts.teacher" label="教师" />
        <AdminStat :value="counts.admin" label="管理员" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left">
          <div class="admin-tabs">
            <button
              v-for="tab in roleTabs"
              :key="tab.value"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': roleFilter === tab.value }"
              @click="setRoleFilter(tab.value)"
            >
              {{ tab.label }}
              <span class="tab-count">{{ tab.value === "" ? counts.total : counts[tab.value as Role] }}</span>
            </button>
          </div>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-select v-model="statusFilter" class="admin-field" style="width: 126px" @change="onFilterChanged">
            <el-option label="全部状态" value="" />
            <el-option label="正常" value="active" />
            <el-option label="已禁用" value="disabled" />
          </el-select>
          <el-input
            v-model="keyword"
            placeholder="搜索用户名 / 姓名 / 邮箱"
            :prefix-icon="Search"
            clearable
            class="admin-field"
            style="width: 232px"
            @clear="onFilterChanged"
            @keyup.enter="onFilterChanged"
          />
          <el-button type="primary" plain @click="onFilterChanged">查询</el-button>
        </div>
      </template>
    </AdminHero>

    <div class="admin-surface table-card">
      <div class="table-head">
        <div class="table-title">
          <span class="title-main">账号列表</span>
          <span class="title-total">共 {{ total }} 条</span>
        </div>
        <el-button
          type="danger"
          plain
          size="small"
          :disabled="!selectedIds.length"
          @click="batchRemove"
        >
          批量注销{{ selectedIds.length ? `（${selectedIds.length}）` : "" }}
        </el-button>
      </div>

      <el-table
        v-loading="loading"
        :data="users"
        stripe
        @selection-change="onSelectionChange"
      >
        <el-table-column type="selection" width="44" :selectable="(row: UserItem) => row.id !== userStore.userId" />
        <el-table-column label="用户" min-width="200">
          <template #default="{ row }">
            <div class="user-cell">
              <UserAvatar :name="avatarText(row)" :avatar-url="row.avatar_url || ''" :size="34" />
              <div class="user-meta">
                <span class="user-name">{{ row.display_name || row.username }}</span>
                <span class="user-sub">{{ row.username }}</span>
              </div>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="角色" width="150">
          <template #default="{ row }">
            <el-tag v-if="row.id === userStore.userId" size="small" effect="plain" class="self-tag">当前账号</el-tag>
            <el-select
              v-else
              :model-value="roleOf(row)"
              size="small"
              class="role-select"
              @change="(role: Role) => changeRole(row, role)"
            >
              <el-option label="学生" value="student" />
              <el-option label="教师" value="teacher" />
              <el-option label="管理员" value="admin" />
            </el-select>
          </template>
        </el-table-column>
        <el-table-column label="联系方式" min-width="190">
          <template #default="{ row }">
            <div class="contact-cell">
              <span class="contact-line">{{ row.email || "—" }}</span>
              <span class="contact-line">{{ row.phone || "—" }}</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="状态" width="90">
          <template #default="{ row }">
            <el-switch
              :model-value="row.status === 'active'"
              :disabled="row.id === userStore.userId"
              @change="() => toggleStatus(row)"
            />
          </template>
        </el-table-column>
        <el-table-column label="注册时间" width="120">
          <template #default="{ row }">{{ formatDate(row.created_at) }}</template>
        </el-table-column>
        <el-table-column label="操作" width="190" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" size="small" @click="openEdit(row)">编辑</el-button>
            <el-button link type="primary" size="small" @click="resetPassword(row)">重置密码</el-button>
            <el-tooltip :disabled="row.id !== userStore.userId" content="不能注销当前登录账号" placement="top">
              <span>
                <el-button
                  link
                  type="danger"
                  size="small"
                  :disabled="row.id === userStore.userId"
                  @click="removeUser(row)"
                >
                  注销
                </el-button>
              </span>
            </el-tooltip>
          </template>
        </el-table-column>
      </el-table>

      <div class="pager">
        <el-pagination
          v-model:current-page="page"
          v-model:page-size="pageSize"
          :total="total"
          :page-sizes="[10, 20, 50]"
          layout="total, sizes, prev, pager, next"
          background
          @current-change="fetchList"
          @size-change="onSizeChange"
        />
      </div>
    </div>

    <!-- 新增账号弹窗（教师 / 学生按入口预置角色） -->
    <el-dialog v-model="createVisible" :title="createForm.role === 'teacher' ? '新增教师账号' : '新增学生账号'" width="460px" destroy-on-close>
      <el-form ref="createFormRef" :model="createForm" :rules="createRules" label-width="86px">
        <el-form-item label="用户名" prop="username">
          <el-input v-model="createForm.username" placeholder="仅字母和数字" maxlength="32" />
        </el-form-item>
        <el-form-item label="姓名" prop="display_name">
          <el-input v-model="createForm.display_name" placeholder="展示姓名" maxlength="32" />
        </el-form-item>
        <el-form-item label="初始密码" prop="password">
          <el-input v-model="createForm.password" type="password" show-password placeholder="至少 8 位" maxlength="64" />
        </el-form-item>
        <el-form-item label="邮箱">
          <el-input v-model="createForm.email" placeholder="选填" maxlength="100" />
        </el-form-item>
        <el-form-item label="手机号">
          <el-input v-model="createForm.phone" placeholder="选填" maxlength="20" />
        </el-form-item>
        <el-form-item v-if="createForm.role === 'student'" label="学号">
          <el-input v-model="createForm.student_no" placeholder="选填，如 2024001" maxlength="32" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="createVisible = false">取消</el-button>
        <el-button type="primary" :loading="saving" @click="handleCreate">创建</el-button>
      </template>
    </el-dialog>

    <!-- 编辑账号弹窗 -->
    <el-dialog v-model="editVisible" title="编辑账号" width="460px" destroy-on-close>
      <el-form ref="editFormRef" :model="editForm" label-width="86px">
        <el-form-item label="用户名">
          <el-input :model-value="editForm.username" disabled />
        </el-form-item>
        <el-form-item label="姓名">
          <el-input v-model="editForm.display_name" placeholder="展示姓名" maxlength="32" />
        </el-form-item>
        <el-form-item label="邮箱">
          <el-input v-model="editForm.email" placeholder="选填" maxlength="100" />
        </el-form-item>
        <el-form-item label="手机号">
          <el-input v-model="editForm.phone" placeholder="选填" maxlength="20" />
        </el-form-item>
        <el-form-item v-if="editForm.role === 'student'" label="学号">
          <el-input v-model="editForm.student_no" placeholder="学号" maxlength="32" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">取消</el-button>
        <el-button type="primary" :loading="saving" @click="handleEdit">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { Plus, Search } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from "element-plus";
import { userManageApi, type UserItem } from "@/api/admin/users.ts";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import UserAvatar from "@/components/user/UserAvatar.vue";
import useUserStore from "@/stores/modules/user.ts";

const userStore = useUserStore();

type Role = "student" | "teacher" | "admin";

const users = ref<UserItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = ref(10);
const loading = ref(false);

const keyword = ref("");
const roleFilter = ref<Role | "">("");
const statusFilter = ref<"active" | "disabled" | "">("");

/** 角色统计单独查询：列表分页只反映当前筛选，页头要的是全站口径 */
const counts = reactive({ total: 0, admin: 0, teacher: 0, student: 0 });

const roleTabs = computed(() => [
  { value: "", label: "全部" },
  { value: "student", label: "学生" },
  { value: "teacher", label: "教师" },
  { value: "admin", label: "管理员" }
]);

const selectedIds = ref<string[]>([]);

const roleOf = (row: UserItem): Role => (row.roles[0] as Role) || "student";

const avatarText = (row: UserItem) => (row.display_name || row.username).slice(0, 1).toUpperCase();

const formatDate = (iso: string) => {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
};

const fetchList = async () => {
  loading.value = true;
  try {
    const res = await userManageApi.list({
      search: keyword.value.trim() || undefined,
      role: roleFilter.value || undefined,
      status: statusFilter.value || undefined,
      page: page.value,
      page_size: pageSize.value
    });
    users.value = res.items;
    total.value = res.total;
  } catch (e) {
    console.error("用户列表加载失败", e);
  } finally {
    loading.value = false;
  }
};

/** 拉一次总数 + 三个角色数（page_size=1 只为拿 total，不拉数据） */
const fetchCounts = async () => {
  try {
    const [all, admin, teacher, student] = await Promise.all([
      userManageApi.list({ page: 1, page_size: 1 }),
      userManageApi.list({ page: 1, page_size: 1, role: "admin" }),
      userManageApi.list({ page: 1, page_size: 1, role: "teacher" }),
      userManageApi.list({ page: 1, page_size: 1, role: "student" })
    ]);
    counts.total = all.total;
    counts.admin = admin.total;
    counts.teacher = teacher.total;
    counts.student = student.total;
  } catch (e) {
    console.error("用户统计加载失败", e);
  }
};

const setRoleFilter = (value: string) => {
  roleFilter.value = value as Role | "";
  onFilterChanged();
};

const onFilterChanged = () => {
  page.value = 1;
  fetchList();
};

const onSizeChange = () => {
  page.value = 1;
  fetchList();
};

const onSelectionChange = (rows: UserItem[]) => {
  selectedIds.value = rows.filter((row) => row.id !== userStore.userId).map((row) => row.id);
};

// ---- 角色快速变更 ----
const changeRole = async (row: UserItem, role: Role) => {
  if (role === roleOf(row)) return;
  const roleText = { admin: "管理员", teacher: "教师", student: "学生" }[role];
  try {
    await ElMessageBox.confirm(
      `确定将「${row.display_name || row.username}」的角色调整为${roleText}吗？`,
      "角色调整确认",
      { type: "warning", confirmButtonText: "确定", cancelButtonText: "取消" }
    );
  } catch {
    return;
  }
  try {
    const updated = await userManageApi.update(row.id, { roles: [role] });
    const idx = users.value.findIndex((u) => u.id === row.id);
    if (idx >= 0) users.value[idx] = updated;
    ElMessage.success(`角色已调整为${roleText}`);
    fetchCounts();
  } catch (e) {
    console.error("角色调整失败", e);
  }
};

// ---- 新增 ----
const createVisible = ref(false);
const saving = ref(false);
const createFormRef = ref<FormInstance>();

const createForm = reactive({
  role: "student" as Role,
  username: "",
  display_name: "",
  password: "",
  email: "",
  phone: "",
  student_no: ""
});

const createRules: FormRules = {
  username: [
    { required: true, message: "请填写用户名", trigger: "blur" },
    { pattern: /^[A-Za-z0-9]+$/, message: "用户名只允许字母和数字", trigger: "blur" }
  ],
  password: [
    { required: true, message: "请填写初始密码", trigger: "blur" },
    { min: 8, max: 64, message: "密码长度 8-64 位", trigger: "blur" }
  ]
};

const openCreate = (role: Role) => {
  Object.assign(createForm, {
    role,
    username: "",
    display_name: "",
    password: "",
    email: "",
    phone: "",
    student_no: ""
  });
  createVisible.value = true;
};

const handleCreate = async () => {
  if (!createFormRef.value) return;
  const ok = await createFormRef.value.validate().catch(() => false);
  if (!ok) return;

  saving.value = true;
  try {
    await userManageApi.create({
      username: createForm.username.trim(),
      display_name: createForm.display_name.trim() || undefined,
      password: createForm.password,
      roles: [createForm.role],
      student_no: createForm.role === "student" ? createForm.student_no.trim() || undefined : undefined,
      email: createForm.email.trim() || undefined,
      phone: createForm.phone.trim() || undefined
    });
    ElMessage.success("创建成功");
    createVisible.value = false;
    page.value = 1;
    await Promise.all([fetchList(), fetchCounts()]);
  } catch (e) {
    console.error("创建用户失败", e);
  } finally {
    saving.value = false;
  }
};

// ---- 编辑 ----
const editVisible = ref(false);
const editFormRef = ref<FormInstance>();
const editingId = ref<string | null>(null);

const editForm = reactive({
  username: "",
  display_name: "",
  email: "",
  phone: "",
  student_no: "",
  role: "student" as Role
});

const openEdit = (row: UserItem) => {
  editingId.value = row.id;
  Object.assign(editForm, {
    username: row.username,
    display_name: row.display_name ?? "",
    email: row.email ?? "",
    phone: row.phone ?? "",
    student_no: row.student_no ?? "",
    role: roleOf(row)
  });
  editVisible.value = true;
};

const handleEdit = async () => {
  if (!editFormRef.value || !editingId.value) return;
  saving.value = true;
  try {
    await userManageApi.update(editingId.value, {
      display_name: editForm.display_name.trim() || undefined,
      email: editForm.email.trim() || undefined,
      phone: editForm.phone.trim() || undefined,
      student_no: editForm.role === "student" ? editForm.student_no.trim() || undefined : undefined
    });
    ElMessage.success("已保存");
    editVisible.value = false;
    await fetchList();
  } catch (e) {
    console.error("保存用户失败", e);
  } finally {
    saving.value = false;
  }
};

// ---- 重置密码 ----
const resetPassword = async (row: UserItem) => {
  let password = "";
  try {
    const result = await ElMessageBox.prompt(
      `为「${row.display_name || row.username}」设置新密码（至少 8 位）`,
      "重置密码",
      {
        confirmButtonText: "重置",
        cancelButtonText: "取消",
        inputPlaceholder: "新密码，至少 8 位",
        inputPattern: /^.{8,64}$/,
        inputErrorMessage: "密码长度 8-64 位"
      }
    );
    password = result.value;
  } catch {
    return;
  }
  try {
    await userManageApi.update(row.id, { password });
    ElMessage.success("密码已重置");
  } catch (e) {
    console.error("重置密码失败", e);
  }
};

// ---- 启停 / 注销 ----
const toggleStatus = async (row: UserItem) => {
  const next = row.status === "active" ? "禁用" : "启用";
  try {
    await ElMessageBox.confirm(`确定要${next}账号「${row.display_name || row.username}」吗？`, `${next}确认`, {
      type: "warning",
      confirmButtonText: "确定",
      cancelButtonText: "取消"
    });
  } catch {
    return;
  }
  try {
    const updated = await userManageApi.toggleStatus(row.id);
    const idx = users.value.findIndex((u) => u.id === row.id);
    if (idx >= 0) users.value[idx] = updated;
    ElMessage.success(`已${next}`);
    fetchCounts();
  } catch (e) {
    console.error("切换账号状态失败", e);
  }
};

const removeUser = async (row: UserItem) => {
  try {
    await ElMessageBox.confirm(
      `注销后该账号将无法登录，且不可恢复。确定注销「${row.display_name || row.username}」吗？`,
      "注销确认",
      { type: "warning", confirmButtonText: "注销", cancelButtonText: "取消", confirmButtonClass: "el-button--danger" }
    );
  } catch {
    return;
  }
  try {
    await userManageApi.delete(row.id);
    ElMessage.success("已注销");
    if (users.value.length === 1 && page.value > 1) page.value -= 1;
    await Promise.all([fetchList(), fetchCounts()]);
  } catch (e) {
    console.error("注销用户失败", e);
  }
};

const batchRemove = async () => {
  if (!selectedIds.value.length) return;
  try {
    await ElMessageBox.confirm(
      `将注销选中的 ${selectedIds.value.length} 个账号，注销后无法恢复。确定继续吗？`,
      "批量注销确认",
      { type: "warning", confirmButtonText: "注销", cancelButtonText: "取消", confirmButtonClass: "el-button--danger" }
    );
  } catch {
    return;
  }
  let success = 0;
  for (const id of selectedIds.value) {
    try {
      await userManageApi.delete(id);
      success += 1;
    } catch (e) {
      console.error("批量注销失败", id, e);
    }
  }
  ElMessage.success(`已注销 ${success} 个账号`);
  if (users.value.length === selectedIds.value.length && page.value > 1) page.value -= 1;
  await Promise.all([fetchList(), fetchCounts()]);
};

onMounted(() => {
  fetchList();
  fetchCounts();
});
</script>

<style lang="scss" scoped>
.table-card { padding: 0;
  .table-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 12px;
    .table-title { display: flex; align-items: baseline; gap: 8px;
      .title-main { font-size: 15px; font-weight: 600; letter-spacing: -0.01em; color: var(--el-text-color-primary); }
      .title-total { font-size: 12px; color: var(--el-text-color-secondary); }
    }
  }
  :deep(.el-table) { flex: 1; min-height: 0; background: transparent; }
  :deep(.el-table tr) { background: transparent; }
  :deep(.el-table th.el-table__cell) { background: transparent; }
}
.user-cell { display: flex; align-items: center; gap: 10px;
  .avatar { display: inline-flex; align-items: center; justify-content: center; width: 34px; height: 34px; font-size: 14px; font-weight: 600; color: var(--el-color-white); background: var(--el-color-primary); border-radius: 50%; flex-shrink: 0; }
  .user-meta { display: flex; flex-direction: column; min-width: 0;
    .user-name { font-size: 14px; font-weight: 600; color: var(--el-text-color-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .user-sub { font-size: 12px; color: var(--el-text-color-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  }
}
.self-tag { color: var(--el-text-color-secondary); }
.role-select { width: 104px; }
.contact-cell { display: flex; flex-direction: column;
  .contact-line { font-size: 13px; color: var(--el-text-color-regular); line-height: 1.6; }
}
.pager { flex: 0 0 auto; display: flex; justify-content: flex-end; margin-top: 10px; }
</style>
