<template>
  <div class="p-16px">
    <!-- 顶部统计 -->
    <el-row :gutter="16">
      <el-col :xs="24" :sm="8">
        <el-card shadow="never" class="todo-stat-card">
          <div class="todo-stat">
            <span class="todo-stat-num text-[--el-color-primary]">{{ stats.today }}</span>
            <span class="todo-stat-label">{{ $t('views.todo.tab.today') }}</span>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="8">
        <el-card shadow="never" class="todo-stat-card">
          <div class="todo-stat">
            <span class="todo-stat-num text-[--el-color-warning]">{{ stats.week }}</span>
            <span class="todo-stat-label">{{ $t('views.todo.tab.week') }}</span>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="8">
        <el-card shadow="never" class="todo-stat-card">
          <div class="todo-stat">
            <span class="todo-stat-num text-[--el-color-success]">{{ stats.done }}</span>
            <span class="todo-stat-label">{{ $t('views.todo.tab.done') }}</span>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- 待办清单 -->
    <el-card shadow="never" class="m-t-16px" v-loading="loading">
      <template #header>
        <div class="flex flex-items-center flex-justify-between">
          <span class="todo-title">{{ $t('views.todo.title') }}</span>
          <el-button type="primary" :icon="Plus" @click="handleAdd">{{ $t('views.todo.add') }}</el-button>
        </div>
      </template>

      <el-empty v-if="!todoList.length" :description="$t('views.todo.empty')" />

      <el-collapse v-else v-model="activeGroups">
        <el-collapse-item :title="$t('views.todo.collapse.affairs')" name="checklist">
          <el-table :data="groupedList.checklist" stripe style="width: 100%">
            <el-table-column prop="title" :label="$t('views.todo.table.title')" min-width="200" show-overflow-tooltip />
            <el-table-column :label="$t('views.todo.table.source')" width="120">
              <template #default>{{ $t('views.todo.source.affairs') }}</template>
            </el-table-column>
            <el-table-column prop="deadline" :label="$t('views.todo.table.deadline')" width="140" />
            <el-table-column :label="$t('views.todo.table.status')" width="100">
              <template #default="{ row }">
                <el-tag :type="row.status === 'done' ? 'success' : 'warning'" effect="light">
                  {{ row.status === 'done' ? $t('views.todo.tag.done') : $t('views.todo.tag.pending') }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column :label="$t('views.todo.table.operation')" width="160" fixed="right">
              <template #default="{ row }">
                <el-button v-if="row.status === 'pending'" type="primary" link @click="handleComplete(row.id)">完成</el-button>
                <el-button type="danger" link @click="handleDelete(row.id)">{{ $t('common.btn.delete') }}</el-button>
              </template>
            </el-table-column>
            <template #empty><el-empty :description="$t('views.todo.emptyAffairs')" :image-size="60" /></template>
          </el-table>
        </el-collapse-item>
        <el-collapse-item :title="$t('views.todo.collapse.manual')" name="manual">
          <el-table :data="groupedList.manual" stripe style="width: 100%">
            <el-table-column prop="title" :label="$t('views.todo.table.title')" min-width="200" show-overflow-tooltip />
            <el-table-column :label="$t('views.todo.table.source')" width="120">
              <template #default>{{ $t('views.todo.source.manual') }}</template>
            </el-table-column>
            <el-table-column prop="deadline" :label="$t('views.todo.table.deadline')" width="140" />
            <el-table-column :label="$t('views.todo.table.status')" width="100">
              <template #default="{ row }">
                <el-tag :type="row.status === 'done' ? 'success' : 'warning'" effect="light">
                  {{ row.status === 'done' ? $t('views.todo.tag.done') : $t('views.todo.tag.pending') }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column :label="$t('views.todo.table.operation')" width="160" fixed="right">
              <template #default="{ row }">
                <el-button v-if="row.status === 'pending'" type="primary" link @click="handleComplete(row.id)">完成</el-button>
                <el-button type="danger" link @click="handleDelete(row.id)">{{ $t('common.btn.delete') }}</el-button>
              </template>
            </el-table-column>
            <template #empty><el-empty :description="$t('views.todo.emptyManual')" :image-size="60" /></template>
          </el-table>
        </el-collapse-item>
      </el-collapse>
    </el-card>

    <!-- 新增待办对话框 -->
    <el-dialog v-model="addVisible" :title="$t('views.todo.dialog.add')" width="460px" destroy-on-close>
      <el-form ref="addFormRef" :model="addForm" :rules="addRules" label-width="80px">
        <el-form-item :label="$t('views.todo.form.title')" prop="title">
          <el-input v-model="addForm.title" :placeholder="$t('views.todo.placeholder.title')" />
        </el-form-item>
        <el-form-item :label="$t('views.todo.form.deadline')" prop="deadline">
          <el-date-picker
            v-model="addForm.deadline"
            type="date"
            value-format="YYYY-MM-DD"
            :placeholder="$t('views.todo.placeholder.deadline')"
            style="width: 100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="addVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" :loading="adding" @click="handleAddSubmit">{{ $t('common.btn.ok') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted } from "vue";
import type { FormInstance, FormRules } from "element-plus";
import { ElMessage, ElMessageBox } from "element-plus";
import { Plus } from "@element-plus/icons-vue";
import { useI18n } from "vue-i18n";
import {
  getTodoStatsApi,
  getTodoListApi,
  addTodoApi,
  completeTodoApi,
  deleteTodoApi,
  type TodoItem,
  type TodoStats
} from "@/api/todo/index.ts";

const { t } = useI18n();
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
  title: [{ required: true, message: t('views.todo.msg.reqTitle'), trigger: "blur" }],
  deadline: [{ required: true, message: t('views.todo.msg.reqDeadline'), trigger: "change" }]
};

const loadAll = async () => {
  loading.value = true;
  try {
    const [s, list] = await Promise.all([getTodoStatsApi(), getTodoListApi()]);
    Object.assign(stats, s);
    todoList.value = list;
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || t('views.todo.msg.loadFail'));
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
      ElMessage.success(t('views.todo.msg.addSuccess'));
    } catch (e: unknown) {
      ElMessage.error((e instanceof Error && e.message) || t('views.todo.msg.addFail'));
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
    ElMessage.success(t('views.todo.msg.doneSuccess'));
  } catch (e: unknown) {
    ElMessage.error((e instanceof Error && e.message) || t('views.todo.msg.operationFail'));
  }
};

const handleDelete = (id: string) => {
  ElMessageBox.confirm(t('views.todo.msg.confirmDelete'), t('common.msg.confirmTitle'), { type: "warning" })
    .then(async () => {
      try {
        await deleteTodoApi(id);
        todoList.value = todoList.value.filter((i) => i.id !== id);
        ElMessage.success(t('views.todo.msg.deleteSuccess'));
      } catch (e: unknown) {
        ElMessage.error((e instanceof Error && e.message) || t('views.todo.msg.deleteFail'));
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