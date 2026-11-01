<template>
  <div class="p-16px">
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-button type="primary" :icon="Plus" @click="openEdit(null)">新增用户</el-button>
        <el-input v-model="searchKey" placeholder="用户名/显示名/学号" :prefix-icon="Search" clearable class="w-240px" @keyup.enter="handleSearch" />
        <el-select v-model="roleFilter" placeholder="角色筛选" clearable class="w-160px" @change="handleSearch">
          <el-option label="学生" value="student" />
          <el-option label="服务管理员" value="service_admin" />
          <el-option label="知识库管理员" value="knowledge_admin" />
          <el-option label="系统管理员" value="system_admin" />
        </el-select>
        <el-button :icon="Refresh" @click="handleSearch">刷新</el-button>
      </div>
    </el-card>

    <el-card shadow="never">
      <el-table :data="userList" stripe border>
        <el-table-column prop="username" label="用户名" width="120" />
        <el-table-column prop="display_name" label="显示名" width="100" />
        <el-table-column label="学号" width="140">
          <template #default="{ row }">{{ row.student_no || "—" }}</template>
        </el-table-column>
        <el-table-column label="角色" width="220">
          <template #default="{ row }">
            <el-tag v-for="r in row.roles" :key="r" class="m-r-4px" :type="roleTagType(r)">{{ roleLabel(r) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="school" label="学校" width="120" />
        <el-table-column prop="campus" label="校区" width="100" />
        <el-table-column label="状态" width="80">
          <template #default="{ row }">
            <el-tag :type="row.status === 'active' ? 'success' : 'danger'">{{ row.status === 'active' ? '正常' : '禁用' }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="created_at" label="创建时间" width="150" />
        <el-table-column label="操作" width="200" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-button link :type="row.status === 'active' ? 'danger' : 'success'" @click="toggleStatus(row)">{{ row.status === 'active' ? '禁用' : '启用' }}</el-button>
            <el-button link type="danger" @click="handleDelete(row)">删除</el-button>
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

    <el-dialog v-model="editVisible" :title="editForm.id ? '编辑用户' : '新增用户'" width="640px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item label="用户名" prop="username">
          <el-input v-model="editForm.username" :disabled="!!editForm.id" placeholder="登录用户名" />
        </el-form-item>
        <el-form-item label="显示名" prop="display_name">
          <el-input v-model="editForm.display_name" placeholder="真实姓名" />
        </el-form-item>
        <el-form-item label="学号" prop="student_no">
          <el-input v-model="editForm.student_no" placeholder="仅学生需填写" />
        </el-form-item>
        <el-form-item label="角色" prop="roles">
          <el-checkbox-group v-model="editForm.roles">
            <el-checkbox value="student">学生</el-checkbox>
            <el-checkbox value="service_admin">服务管理员</el-checkbox>
            <el-checkbox value="knowledge_admin">知识库管理员</el-checkbox>
            <el-checkbox value="system_admin">系统管理员</el-checkbox>
          </el-checkbox-group>
        </el-form-item>
        <el-form-item label="学校" prop="school">
          <el-input v-model="editForm.school" />
        </el-form-item>
        <el-form-item label="校区" prop="campus">
          <el-input v-model="editForm.campus" />
        </el-form-item>
        <el-form-item label="密码" prop="password">
          <el-input v-model="editForm.password" type="password" show-password :placeholder="editForm.id ? '留空则不修改' : '必填'" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">取消</el-button>
        <el-button type="primary" @click="handleSubmit">确认</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Search, Refresh } from "@element-plus/icons-vue";

interface UserRow {
  id: string;
  username: string;
  display_name: string;
  student_no: string;
  roles: string[];
  school: string;
  campus: string;
  status: string;
  created_at: string;
  password?: string;
}

const searchKey = ref("");
const roleFilter = ref("");
const page = reactive({ current: 1, size: 10, total: 0 });

const userList = ref<UserRow[]>([
  { id: "u001", username: "student", display_name: "陈思远", student_no: "2026010001", roles: ["student"], school: "示例大学", campus: "主校区", status: "active", created_at: "2026-09-01 10:00" },
  { id: "u002", username: "service", display_name: "李服务", student_no: "", roles: ["service_admin"], school: "示例大学", campus: "主校区", status: "active", created_at: "2026-09-01 10:05" },
  { id: "u003", username: "knowledge", display_name: "王知识", student_no: "", roles: ["knowledge_admin"], school: "示例大学", campus: "主校区", status: "active", created_at: "2026-09-01 10:08" },
  { id: "u004", username: "admin", display_name: "张系统", student_no: "", roles: ["system_admin"], school: "示例大学", campus: "主校区", status: "active", created_at: "2026-09-01 10:10" },
  { id: "u005", username: "stu002", display_name: "林晓彤", student_no: "2026010002", roles: ["student"], school: "示例大学", campus: "分校区", status: "active", created_at: "2026-09-02 14:20" },
  { id: "u006", username: "stu003", display_name: "赵宇轩", student_no: "2026010003", roles: ["student"], school: "示例大学", campus: "主校区", status: "disabled", created_at: "2026-09-03 09:15" }
]);

const roleLabel = (r: string) => ({ student: "学生", service_admin: "服务管理员", knowledge_admin: "知识库管理员", system_admin: "系统管理员" }[r] || r);
const roleTagType = (r: string) => ({ student: "info", service_admin: "warning", knowledge_admin: "success", system_admin: "danger" }[r] || "info");

const handleSearch = () => { page.current = 1; loadList(); };
const loadList = () => { page.total = userList.value.length; };

const editVisible = ref(false);
const editFormRef = ref<FormInstance>();
const editForm = reactive<UserRow>({
  id: "", username: "", display_name: "", student_no: "", roles: [], school: "示例大学", campus: "主校区", status: "active", created_at: "", password: ""
});
const editRules = {
  username: [{ required: true, message: "请输入用户名", trigger: "blur" }],
  display_name: [{ required: true, message: "请输入显示名", trigger: "blur" }],
  roles: [{ required: true, type: "array" as const, min: 1, message: "请至少选择一个角色", trigger: "change" }]
};

const openEdit = (row: UserRow | null) => {
  if (row) {
    Object.assign(editForm, { ...row, password: "" });
  } else {
    Object.assign(editForm, { id: "", username: "", display_name: "", student_no: "", roles: ["student"], school: "示例大学", campus: "主校区", status: "active", created_at: "", password: "" });
  }
  editVisible.value = true;
};

const handleSubmit = async () => {
  if (!editFormRef.value) return;
  await editFormRef.value.validate();
  if (editForm.id) {
    await ElMessageBox.confirm(`确认编辑用户 ${editForm.username} 的信息？`, "编辑确认", { type: "warning" });
    const idx = userList.value.findIndex(u => u.id === editForm.id);
    if (idx > -1) {
      const { password, ...rest } = editForm;
      Object.assign(userList.value[idx]!, rest);
    }
    ElMessage.success("编辑成功");
  } else {
    await ElMessageBox.confirm(`确认新增用户 ${editForm.username}？`, "新增确认", { type: "warning" });
    userList.value.unshift({ ...editForm, id: "u" + Date.now(), created_at: new Date().toLocaleString(), status: "active" });
    ElMessage.success("新增成功");
  }
  editVisible.value = false;
};

const toggleStatus = async (row: UserRow) => {
  const action = row.status === "active" ? "禁用" : "启用";
  await ElMessageBox.confirm(`确认${action}账号 ${row.username}？`, "账号状态", { type: "warning" });
  row.status = row.status === "active" ? "disabled" : "active";
  ElMessage.success(`${action}成功`);
};

const handleDelete = async (row: UserRow) => {
  await ElMessageBox.confirm(`确认删除账号 ${row.username}（${row.display_name}）？此操作不可恢复，将记入审计日志。`, "危险操作", { type: "error" });
  userList.value = userList.value.filter(u => u.id !== row.id);
  ElMessage.success("删除成功");
};

onMounted(() => { loadList(); });
</script>