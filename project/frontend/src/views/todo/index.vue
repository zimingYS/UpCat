<template>
  <div class="p-16px">
    <!-- 顶部统计 -->
    <el-row :gutter="16">
      <el-col :xs="24" :sm="8">
        <el-card shadow="never" class="todo-stat-card">
          <div class="todo-stat">
            <span class="todo-stat-num text-[--el-color-primary]">{{ stats.today }}</span>
            <span class="todo-stat-label">今日待办</span>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="8">
        <el-card shadow="never" class="todo-stat-card">
          <div class="todo-stat">
            <span class="todo-stat-num text-[--el-color-warning]">{{ stats.week }}</span>
            <span class="todo-stat-label">本周待办</span>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="8">
        <el-card shadow="never" class="todo-stat-card">
          <div class="todo-stat">
            <span class="todo-stat-num text-[--el-color-success]">{{ stats.done }}</span>
            <span class="todo-stat-label">已完成</span>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- 待办清单 -->
    <el-card shadow="never" class="m-t-16px" v-loading="loading">
      <template #header>
        <div class="flex flex-items-center flex-justify-between">
          <span class="todo-title">待办清单</span>
          <el-button type="primary" :icon="Plus" @click="handleAdd">新增待办</el-button>
        </div>
      </template>

      <el-empty v-if="!todoList.length" description="暂无待办" />

      <el-collapse v-else v-model="activeGroups">
        <el-collapse-item title="办事清单" name="checklist">
          <el-table :data="groupedList.checklist" stripe style="width: 100%">
            <el-table-column prop="title" label="标题" min-width="200" show-overflow-tooltip />
            <el-table-column label="来源" width="120">
              <template #default>办事清单</template>
            </el-table-column>
            <el-table-column prop="deadline" label="截止日期" width="140" />
            <el-table-column label="状态" width="100">
              <template #default="{ row }">
                <el-tag :type="row.status === 'done' ? 'success' : 'warning'" effect="light">
                  {{ row.status === 'done' ? '已完成' : '待完成' }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column label="操作" width="160" fixed="right">
              <template #default="{ row }">
                <el-button v-if="row.status === 'pending'" type="primary" link @click="handleComplete(row.id)">完成</el-button>
                <el-button type="danger" link @click="handleDelete(row.id)">删除</el-button>
              </template>
            </el-table-column>
            <template #empty><el-empty description="暂无办事清单待办" :image-size="60" /></template>
          </el-table>
        </el-collapse-item>
        <el-collapse-item title="手动添加" name="manual">
          <el-table :data="groupedList.manual" stripe style="width: 100%">
            <el-table-column prop="title" label="标题" min-width="200" show-overflow-tooltip />
            <el-table-column label="来源" width="120">
              <template #default>手动添加</template>
            </el-table-column>
            <el-table-column prop="deadline" label="截止日期" width="140" />
            <el-table-column label="状态" width="100">
              <template #default="{ row }">
                <el-tag :type="row.status === 'done' ? 'success' : 'warning'" effect="light">
                  {{ row.status === 'done' ? '已完成' : '待完成' }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column label="操作" width="160" fixed="right">
              <template #default="{ row }">
                <el-button v-if="row.status === 'pending'" type="primary" link @click="handleComplete(row.id)">完成</el-button>
                <el-button type="danger" link @click="handleDelete(row.id)">删除</el-button>
              </template>
            </el-table-column>
            <template #empty><el-empty description="暂无手动添加待办" :image-size="60" /></template>
          </el-table>
        </el-collapse-item>
      </el-collapse>
    </el-card>

    <!-- 新增待办对话框 -->
    <el-dialog v-model="addVisible" title="新增待办" width="460px" destroy-on-close>
      <el-form ref="addFormRef" :model="addForm" :rules="addRules" label-width="80px">
        <el-form-item label="标题" prop="title">
          <el-input v-model="addForm.title" placeholder="请输入待办标题" />
        </el-form-item>
        <el-form-item label="截止日期" prop="deadline">
          <el-date-picker
            v-model="addForm.deadline"
            type="date"
            value-format="YYYY-MM-DD"
            placeholder="请选择截止日期"
            style="width: 100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="addVisible = false">取消</el-button>
        <el-button type="primary" :loading="adding" @click="handleAddSubmit">确定</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted } from "vue";
import type { FormInstance, FormRules } from "element-plus";
import { ElMessage, ElMessageBox } from "element-plus";
import { Plus } from "@element-plus/icons-vue";
import {
  getTodoStatsApi,
  getTodoListApi,
  addTodoApi,
  completeTodoApi,
  deleteTodoApi,
  type TodoItem,
  type TodoStats
} from "@/api/todo/index.ts";

const loading = ref(false);
const adding = ref(false);
const todoList = ref<TodoItem[]>([]);
const stats = reactive<TodoStats>({ today: 0, week: 0, done: 0 });
const activeGroups = ref(["checklist", "manual"]);

const groupedList = computed(() => ({
  checklist: todoList.value.filter((i) => i.source === "checklist"),
  manual: todoList.value.filter((i) => i.source === "manual")
}));

const addVisible = ref(false);
const addForm = reactive({ title: "", deadline: "" });
const addFormRef = ref<FormInstance>();
const addRules: FormRules = {
  title: [{ required: true, message: "请输入待办标题", trigger: "blur" }],
  deadline: [{ required: true, message: "请选择截止日期", trigger: "change" }]
};

const loadAll = async () => {
  loading.value = true;
  try {
    const [s, list] = await Promise.all([getTodoStatsApi(), getTodoListApi()]);
    Object.assign(stats, s);
    todoList.value = list;
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || "加载待办失败");
  } finally {
    loading.value = false;
  }
};

const handleAdd = () => {
  addForm.title = "";
  addForm.deadline = "";
  addVisible.value = true;
};

const handleAddSubmit = async () => {
  if (!addFormRef.value) return;
  await addFormRef.value.validate(async (valid) => {
    if (!valid) return;
    adding.value = true;
    try {
      const item = await addTodoApi({ title: addForm.title, deadline: addForm.deadline });
      todoList.value.push(item);
      addVisible.value = false;
      ElMessage.success("新增成功");
    } catch (e: unknown) {
      ElMessage.error((e instanceof Error && e.message) || "新增失败");
    } finally {
      adding.value = false;
    }
  });
};

const handleComplete = async (id: string) => {
  try {
    await completeTodoApi(id);
    const item = todoList.value.find((i) => i.id === id);
    if (item) item.status = "done";
    ElMessage.success("已完成");
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || "操作失败");
  }
};

const handleDelete = (id: string) => {
  ElMessageBox.confirm("确认删除该待办吗？", "提示", { type: "warning" })
    .then(async () => {
      try {
        await deleteTodoApi(id);
        todoList.value = todoList.value.filter((i) => i.id !== id);
        ElMessage.success("删除成功");
      } catch (e: unknown) {
        ElMessage.error((e instanceof Error && e.message) || "删除失败");
      }
    })
    .catch(() => {});
};

onMounted(loadAll);
</script>

<style lang="scss" scoped>
.todo-stat-card { border-radius: 10px; }
.todo-stat { display: flex; flex-direction: column; align-items: center; padding: 8px 0; }
.todo-stat-num { font-size: 30px; font-weight: 700; }
.todo-stat-label { font-size: 13px; color: var(--el-text-color-secondary); margin-top: 6px; }
.todo-title { font-size: 16px; font-weight: 600; color: var(--el-text-color-primary); }
</style>