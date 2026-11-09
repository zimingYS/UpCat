<template>
  <div class="admin-page">
    <header class="page-head">
      <div>
        <h1>学生名单</h1>
        <p class="page-sub">来自账号与学生档案的实时数据，支持搜索与筛选</p>
      </div>
    </header>

    <div class="stat-cards">
      <div class="stat-card">
        <span class="stat-num">{{ summary.total }}</span><span class="stat-label">学生总数</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ summary.active }}</span><span class="stat-label">账号正常</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ summary.with_gpa }}</span><span class="stat-label">已填 GPA</span>
      </div>
      <div class="stat-card">
        <span class="stat-num">{{ summary.avg_gpa || "—" }}</span><span class="stat-label">平均 GPA</span>
      </div>
    </div>

    <div class="filter-bar">
      <el-input
        v-model="keyword"
        placeholder="搜索姓名 / 学号 / 用户名"
        :prefix-icon="Search"
        clearable
        class="filter-search"
        @input="onSearchInput"
        @clear="onSearchClear"
        @keyup.enter="onSearchEnter"
      />
      <el-select v-model="gradeFilter" clearable placeholder="年级筛选" @change="onFilterChange">
        <el-option v-for="g in grades" :key="g" :label="g" :value="g" />
      </el-select>
      <el-select v-model="statusFilter" clearable placeholder="账号状态" @change="onFilterChange">
        <el-option label="正常" value="active" />
        <el-option label="已禁用" value="disabled" />
      </el-select>
      <el-button :loading="loading" @click="fetchList">刷新</el-button>
    </div>

    <div class="table-card">
      <el-table v-loading="loading" :data="students" stripe>
        <el-table-column label="姓名" min-width="110">
          <template #default="{ row }">{{ row.display_name || row.username }}</template>
        </el-table-column>
        <el-table-column label="学号" min-width="120">
          <template #default="{ row }">{{ row.student_no || "—" }}</template>
        </el-table-column>
        <el-table-column label="年级" width="90">
          <template #default="{ row }">{{ row.grade || "—" }}</template>
        </el-table-column>
        <el-table-column label="专业" min-width="150">
          <template #default="{ row }">{{ row.major || "—" }}</template>
        </el-table-column>
        <el-table-column label="学院" min-width="140">
          <template #default="{ row }">{{ row.college || "—" }}</template>
        </el-table-column>
        <el-table-column label="GPA" width="80">
          <template #default="{ row }">{{ row.gpa ?? "—" }}</template>
        </el-table-column>
        <el-table-column label="账号状态" width="100">
          <template #default="{ row }">
            <el-tag :type="row.status === 'active' ? 'success' : 'danger'" size="small">
              {{ row.status === "active" ? "正常" : "已禁用" }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="90" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" size="small" @click="viewDetail(row)">详情</el-button>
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

    <el-dialog v-model="detailVisible" title="学生详情" width="520px">
      <el-descriptions v-if="current" :column="2" border>
        <el-descriptions-item label="用户名">{{ current.username }}</el-descriptions-item>
        <el-descriptions-item label="姓名">{{ current.display_name || "—" }}</el-descriptions-item>
        <el-descriptions-item label="学号">{{ current.student_no || "—" }}</el-descriptions-item>
        <el-descriptions-item label="年级">{{ current.grade || "—" }}</el-descriptions-item>
        <el-descriptions-item label="专业">{{ current.major || "—" }}</el-descriptions-item>
        <el-descriptions-item label="学院">{{ current.college || "—" }}</el-descriptions-item>
        <el-descriptions-item label="班级">{{ current.class_name || "—" }}</el-descriptions-item>
        <el-descriptions-item label="GPA">{{ current.gpa ?? "—" }}</el-descriptions-item>
        <el-descriptions-item label="院校">{{ current.school_name || "—" }}</el-descriptions-item>
        <el-descriptions-item label="账号状态">
          <el-tag :type="current.status === 'active' ? 'success' : 'danger'" size="small">
            {{ current.status === "active" ? "正常" : "已禁用" }}
          </el-tag>
        </el-descriptions-item>
        <el-descriptions-item label="注册时间" :span="2">{{ formatTime(current.created_at) }}</el-descriptions-item>
      </el-descriptions>
      <template #footer>
        <el-button @click="detailVisible = false">关闭</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { onMounted, reactive, ref } from "vue";
import { Search } from "@element-plus/icons-vue";
import { studentApi, type StudentItem } from "@/api/admin/users.ts";

const students = ref<StudentItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = ref(10);
const loading = ref(false);

const keyword = ref("");
const gradeFilter = ref("");
const statusFilter = ref("");

/** 年级选项与顶部卡片由后端同一次响应返回，口径固定「全站学生」 */
const grades = ref<string[]>([]);
const summary = reactive({ total: 0, active: 0, with_gpa: 0, avg_gpa: 0 });

const current = ref<StudentItem | null>(null);
const detailVisible = ref(false);

const formatTime = (iso: string) => {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
};

const fetchList = async () => {
  loading.value = true;
  try {
    const res = await studentApi.list({
      search: keyword.value.trim() || undefined,
      grade: gradeFilter.value || undefined,
      status: statusFilter.value || undefined,
      page: page.value,
      page_size: pageSize.value
    });
    students.value = res.items;
    total.value = res.total;
    grades.value = res.grades;
    Object.assign(summary, res.summary);
  } catch (e) {
    console.error("学生名单加载失败", e);
  } finally {
    loading.value = false;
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
const onFilterChange = () => {
  page.value = 1;
  fetchList();
};
const onSizeChange = () => {
  page.value = 1;
  fetchList();
};

const viewDetail = (row: StudentItem) => {
  current.value = row;
  detailVisible.value = true;
};

onMounted(fetchList);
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
