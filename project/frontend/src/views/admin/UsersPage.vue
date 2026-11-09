<template>
  <div class="admin-page">
    <header class="page-head">
      <div>
        <h1>用户管理</h1>
        <p class="page-sub">管理平台所有账号，包括管理员、教师和学生</p>
      </div>
      <el-button type="primary" :icon="Plus" @click="openCreate">新建账号</el-button>
    </header>

    <div class="stat-cards">
      <div class="stat-card">
        <span class="stat-num">{{ counts.total }}</span><span class="stat-label">总账号数</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ counts.admin }}</span><span class="stat-label">管理员</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ counts.teacher }}</span><span class="stat-label">教师</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ counts.student }}</span><span class="stat-label">学生</span>
      </div>
    </div>

    <div class="filter-bar">
      <el-input
        v-model="keyword"
        placeholder="搜索用户名 / 昵称"
        :prefix-icon="Search"
        clearable
        class="filter-search"
        @input="onSearchInput"
        @clear="onSearchClear"
        @keyup.enter="onSearchEnter"
      />
      <el-select v-model="roleFilter" clearable placeholder="角色筛选" @change="onRoleChange">
        <el-option label="管理员" value="admin" />
        <el-option label="教师" value="teacher" />
        <el-option label="学生" value="student" />
      </el-select>
      <el-button :loading="loading" @click="fetchList">刷新</el-button>
    </div>

    <div class="table-card">
      <el-table v-loading="loading" :data="users" stripe>
        <el-table-column prop="username" label="用户名" min-width="120" />
        <el-table-column label="姓名" min-width="110">
          <template #default="{ row }">{{ row.display_name || "—" }}</template>
        </el-table-column>
        <el-table-column label="角色" width="100">
          <template #default="{ row }">
            <el-tag :type="roleTagType(row)" size="small" effect="light">{{ roleText(row) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="学号" min-width="120">
          <template #default="{ row }">{{ row.student_no || "—" }}</template>
        </el-table-column>
        <el-table-column label="院校" min-width="150">
          <template #default="{ row }">{{ row.school_name || "—" }}</template>
        </el-table-column>
        <el-table-column label="状态" width="90">
          <template #default="{ row }">
            <el-tag :type="row.status === 'active' ? 'success' : 'danger'" size="small">
              {{ row.status === "active" ? "正常" : "已禁用" }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="创建时间" width="140">
          <template #default="{ row }">{{ formatTime(row.created_at) }}</template>
        </el-table-column>
        <el-table-column label="操作" width="180" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" size="small" @click="openEdit(row)">编辑</el-button>
            <el-tooltip :disabled="row.id !== userStore.userId" content="不能禁用当前登录账号" placement="top">
              <span>
                <el-button
                  link
                  :type="row.status === 'active' ? 'warning' : 'success'"
                  size="small"
                  :disabled="row.id === userStore.userId"
                  @click="toggleStatus(row)"
                >
                  {{ row.status === "active" ? "禁用" : "启用" }}
                </el-button>
              </span>
            </el-tooltip>
            <el-tooltip :disabled="row.id !== userStore.userId" content="不能删除当前登录账号" placement="top">
              <span>
                <el-button
                  link
                  type="danger"
                  size="small"
                  :disabled="row.id === userStore.userId"
                  @click="removeUser(row)"
                >
                  删除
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

    <!-- 新建 / 编辑共用弹窗 -->
    <el-dialog v-model="dialogVisible" :title="editingId ? '编辑账号' : '新建账号'" width="460px" destroy-on-close>
      <el-form ref="formRef" :model="form" :rules="rules" label-width="86px">
        <el-form-item label="用户名" prop="username">
          <el-input v-model="form.username" :disabled="!!editingId" placeholder="仅字母和数字" maxlength="32" />
        </el-form-item>
        <el-form-item label="姓名" prop="display_name">
          <el-input v-model="form.display_name" placeholder="展示姓名" maxlength="32" />
        </el-form-item>
        <el-form-item :label="editingId ? '重置密码' : '密码'" prop="password">
          <el-input
            v-model="form.password"
            type="password"
            show-password
            :placeholder="editingId ? '留空表示不修改' : '至少 8 位'"
            maxlength="64"
          />
        </el-form-item>
        <el-form-item label="角色" prop="role">
          <el-radio-group v-model="form.role">
            <el-radio-button label="student">学生</el-radio-button>
            <el-radio-button label="teacher">教师</el-radio-button>
            <el-radio-button label="admin">管理员</el-radio-button>
          </el-radio-group>
        </el-form-item>
        <template v-if="form.role === 'student'">
          <el-form-item label="学号">
            <el-input v-model="form.student_no" placeholder="选填，如 2024001" maxlength="32" />
          </el-form-item>
          <el-form-item label="院校">
            <el-select v-model="form.school_id" clearable filterable placeholder="选填" style="width: 100%">
              <el-option v-for="s in schools" :key="s.id" :label="s.name" :value="s.id" />
            </el-select>
          </el-form-item>
        </template>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" :loading="saving" @click="handleSave">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { Plus, Search } from "@element-plus/icons-vue";
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from "element-plus";
import { userManageApi, type UserItem } from "@/api/admin/users.ts";
import { listSchools } from "@/api/knowledge.ts";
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

/** 角色统计单独查询：列表分页只反映当前筛选，卡片要的是全站口径 */
const counts = reactive({ total: 0, admin: 0, teacher: 0, student: 0 });

const roleOf = (row: UserItem): Role => (row.roles[0] as Role) || "student";
const roleText = (row: UserItem) => ({ admin: "管理员", teacher: "教师", student: "学生" })[roleOf(row)];
const roleTagType = (row: UserItem) => (roleOf(row) === "admin" ? "danger" : roleOf(row) === "teacher" ? "warning" : "info");

const formatTime = (iso: string) => {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
};

const fetchList = async () => {
  loading.value = true;
  try {
    const res = await userManageApi.list({
      search: keyword.value.trim() || undefined,
      role: roleFilter.value || undefined,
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

let searchTimer: ReturnType<typeof setTimeout> | undefined;
const onSearchInput = () => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    page.value = 1;
    fetchList();
  }, 300);
};
const onSearchClear = () => {
  clearTimeout(searchTimer);
  page.value = 1;
  fetchList();
};
const onSearchEnter = () => {
  clearTimeout(searchTimer);
  page.value = 1;
  fetchList();
};
const onRoleChange = () => {
  page.value = 1;
  fetchList();
};
const onSizeChange = () => {
  page.value = 1;
  fetchList();
};

// ---- 新建 / 编辑 ----
const dialogVisible = ref(false);
const saving = ref(false);
const editingId = ref<string | null>(null);
const formRef = ref<FormInstance>();

const form = reactive({
  username: "",
  display_name: "",
  password: "",
  role: "student" as Role,
  student_no: "",
  school_id: ""
});

const rules = computed<FormRules>(() => ({
  username: [
    { required: true, message: "请填写用户名", trigger: "blur" },
    { pattern: /^[A-Za-z0-9]+$/, message: "用户名只允许字母和数字", trigger: "blur" }
  ],
  password: editingId.value
    ? [{ min: 8, max: 64, message: "密码长度 8-64 位", trigger: "blur" }]
    : [
        { required: true, message: "请填写密码", trigger: "blur" },
        { min: 8, max: 64, message: "密码长度 8-64 位", trigger: "blur" }
      ]
}));

const schools = ref<{ id: string; name: string }[]>([]);
const fetchSchools = async () => {
  try {
    const res = await listSchools();
    schools.value = res.items;
  } catch (e) {
    console.error("院校列表加载失败", e);
  }
};

const openCreate = () => {
  editingId.value = null;
  Object.assign(form, {
    username: "",
    display_name: "",
    password: "",
    role: "student" as Role,
    student_no: "",
    school_id: ""
  });
  dialogVisible.value = true;
};

const openEdit = (row: UserItem) => {
  editingId.value = row.id;
  Object.assign(form, {
    username: row.username,
    display_name: row.display_name ?? "",
    password: "",
    role: roleOf(row),
    student_no: row.student_no ?? "",
    school_id: row.school_id ?? ""
  });
  dialogVisible.value = true;
};

const handleSave = async () => {
  if (!formRef.value) return;
  const ok = await formRef.value.validate().catch(() => false);
  if (!ok) return;

  saving.value = true;
  try {
    if (editingId.value) {
      await userManageApi.update(editingId.value, {
        display_name: form.display_name.trim() || undefined,
        password: form.password || undefined,
        roles: [form.role],
        student_no: form.role === "student" ? form.student_no.trim() || undefined : undefined,
        school_id: form.role === "student" ? form.school_id || undefined : undefined
      });
      ElMessage.success("已保存");
    } else {
      await userManageApi.create({
        username: form.username.trim(),
        display_name: form.display_name.trim() || undefined,
        password: form.password,
        roles: [form.role],
        student_no: form.role === "student" ? form.student_no.trim() || undefined : undefined,
        school_id: form.role === "student" ? form.school_id || undefined : undefined
      });
      ElMessage.success("创建成功");
      page.value = 1;
    }
    dialogVisible.value = false;
    await Promise.all([fetchList(), fetchCounts()]);
  } catch (e) {
    console.error("保存用户失败", e);
  } finally {
    saving.value = false;
  }
};

// ---- 启停 / 删除 ----
const toggleStatus = async (row: UserItem) => {
  const next = row.status === "active" ? "禁用" : "启用";
  try {
    await ElMessageBox.confirm(`确定要${next}账号「${row.username}」吗？`, `${next}确认`, {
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
      `删除后该账号将无法登录，且不可恢复。确定删除「${row.username}」吗？`,
      "删除确认",
      { type: "warning", confirmButtonText: "删除", cancelButtonText: "取消", confirmButtonClass: "el-button--danger" }
    );
  } catch {
    return;
  }
  try {
    await userManageApi.delete(row.id);
    ElMessage.success("已删除");
    if (users.value.length === 1 && page.value > 1) page.value -= 1;
    await Promise.all([fetchList(), fetchCounts()]);
  } catch (e) {
    console.error("删除用户失败", e);
  }
};

onMounted(() => {
  fetchList();
  fetchCounts();
  fetchSchools();
});
</script>

<style lang="scss" scoped>
.admin-page { display: flex; flex-direction: column; gap: 12px; }
.page-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; h1 { margin: 0; font-size: 22px; font-weight: 700; color: var(--el-text-color-primary); } .page-sub { margin: 4px 0 0; font-size: 13px; color: var(--el-text-color-secondary); } }
.stat-cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 12px; }
.stat-card { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; box-shadow: 0 1px 3px rgba(0,0,0,0.03); .stat-num { display: block; font-size: 28px; font-weight: 700; color: var(--el-text-color-primary); } .stat-label { display: block; margin-top: 4px; font-size: 13px; color: var(--el-text-color-secondary); } }
.filter-bar { display: flex; align-items: center; gap: 12px; padding: 12px 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 14px; .filter-search { width: 260px; } }
.table-card { padding: 16px; background: var(--el-bg-color); border: 1px solid var(--el-border-color-light); border-radius: 16px; box-shadow: 0 1px 3px rgba(0,0,0,0.03); }
.pager { display: flex; justify-content: flex-end; margin-top: 12px; }
</style>
