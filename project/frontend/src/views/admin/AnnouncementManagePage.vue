<template>
  <div class="p-16px">
    <!-- 顶部操作栏 -->
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-button type="primary" :icon="Plus" @click="openEdit(null)">新增公告</el-button>
        <el-select v-model="statusFilter" placeholder="状态筛选" clearable class="w-140px" @change="handleSearch">
          <el-option label="草稿" value="草稿" />
          <el-option label="已发布" value="已发布" />
          <el-option label="已撤回" value="已撤回" />
          <el-option label="已失效" value="已失效" />
        </el-select>
        <el-input v-model="searchKey" placeholder="公告标题" :prefix-icon="Search" clearable class="w-220px" @keyup.enter="handleSearch" />
        <el-button :icon="Refresh" @click="handleSearch">刷新</el-button>
      </div>
    </el-card>

    <!-- 公告列表 -->
    <el-card shadow="never">
      <el-table :data="noticeList" stripe border>
        <el-table-column prop="title" label="标题" min-width="220" show-overflow-tooltip />
        <el-table-column prop="publisher" label="发布单位" width="140" />
        <el-table-column prop="status" label="状态" width="100">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">{{ row.status }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="publishTime" label="发布时间" width="160" />
        <el-table-column label="有效期" width="220">
          <template #default="{ row }">
            {{ row.effectiveStart }} 至 {{ row.effectiveEnd }}
          </template>
        </el-table-column>
        <el-table-column label="操作" width="220" fixed="right">
          <template #default="{ row }">
            <el-button link type="warning" @click="openEdit(row)">编辑</el-button>
            <el-button v-if="row.status === '草稿'" link type="primary" @click="handlePublish(row)">发布</el-button>
            <el-button v-if="row.status === '已发布'" link type="danger" @click="handleRevoke(row)">撤回</el-button>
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

    <!-- 新增/编辑对话框 -->
    <el-dialog v-model="editVisible" :title="editForm.id ? '编辑公告' : '新增公告'" width="720px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item label="公告标题" prop="title">
          <el-input v-model="editForm.title" placeholder="请输入公告标题" />
        </el-form-item>
        <el-form-item label="发布单位" prop="publisher">
          <el-input v-model="editForm.publisher" placeholder="请输入发布单位" />
        </el-form-item>
        <el-form-item label="适用范围" prop="scope">
          <el-input v-model="editForm.scope" placeholder="如：全校 / XX校区 / XX学院" />
        </el-form-item>
        <el-form-item label="正文" prop="content">
          <el-input v-model="editForm.content" type="textarea" :rows="8" placeholder="请输入公告正文" />
        </el-form-item>
        <el-form-item label="发布时间" prop="publishTime">
          <el-date-picker v-model="editForm.publishTime" type="datetime" value-format="YYYY-MM-DD HH:mm" placeholder="选择发布时间" class="w-100%" />
        </el-form-item>
        <el-form-item label="生效时间" prop="effectiveStart">
          <el-date-picker v-model="editForm.effectiveStart" type="date" value-format="YYYY-MM-DD" placeholder="生效开始" class="w-100%" />
        </el-form-item>
        <el-form-item label="失效时间" prop="effectiveEnd">
          <el-date-picker v-model="editForm.effectiveEnd" type="date" value-format="YYYY-MM-DD" placeholder="失效时间" class="w-100%" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">取消</el-button>
        <el-button type="primary" @click="handleEditSubmit">保存草稿</el-button>
        <el-button type="success" @click="handleEditSubmit(true)">保存并发布</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Search, Refresh } from "@element-plus/icons-vue";

interface AnnouncementRow {
  id: number | null;
  title: string;
  publisher: string;
  scope: string;
  content: string;
  publishTime: string;
  effectiveStart: string;
  effectiveEnd: string;
  status?: string;
  [key: string]: unknown;
}

const searchKey = ref("");
const statusFilter = ref("");
const page = reactive({ current: 1, size: 10, total: 0 });

const noticeList = ref([
  { id: 1, title: "关于2024年国庆节放假安排的通知", publisher: "校办", scope: "全校", status: "已发布", publishTime: "2024-09-25 09:00", effectiveStart: "2024-09-25", effectiveEnd: "2024-10-08", content: "根据国务院办公厅通知，国庆节放假安排如下..." },
  { id: 2, title: "2024年秋季学期选课通知", publisher: "教务处", scope: "全校", status: "已发布", publishTime: "2024-08-20 14:00", effectiveStart: "2024-08-20", effectiveEnd: "2024-09-05", content: "本学期选课工作即将开始，请同学们按时完成选课..." },
  { id: 3, title: "图书馆开放时间调整公告", publisher: "图书馆", scope: "全校", status: "草稿", publishTime: "", effectiveStart: "2024-09-15", effectiveEnd: "2025-01-17", content: "自2024年9月15日起，图书馆开放时间调整为..." },
  { id: 4, title: "校园卡系统升级维护通知", publisher: "信息中心", scope: "全校", status: "已撤回", publishTime: "2024-09-01 10:00", effectiveStart: "2024-09-01", effectiveEnd: "2024-09-03", content: "校园卡系统将于本周六凌晨进行升级维护..." }
]);

const statusType = (s: string) => {
  const map: Record<string, string> = { 草稿: "info", 已发布: "success", 已撤回: "warning", 已失效: "danger" };
  return map[s] || "info";
};

const handleSearch = () => {
  page.current = 1;
  loadList();
};

const loadList = () => {
  // TODO: api.notice.list({ keyword: searchKey.value, status: statusFilter.value, page: page.current, size: page.size })
  page.total = noticeList.value.length;
};

// 新增/编辑
const editVisible = ref(false);
const editFormRef = ref<FormInstance>();
const editForm = reactive<AnnouncementRow>({
  id: null, title: "", publisher: "", scope: "", content: "", publishTime: "", effectiveStart: "", effectiveEnd: ""
});
const editRules = {
  title: [{ required: true, message: "请输入公告标题", trigger: "blur" }],
  publisher: [{ required: true, message: "请输入发布单位", trigger: "blur" }],
  scope: [{ required: true, message: "请输入适用范围", trigger: "blur" }],
  content: [{ required: true, message: "请输入公告正文", trigger: "blur" }],
  effectiveStart: [{ required: true, message: "请选择生效时间", trigger: "change" }],
  effectiveEnd: [{ required: true, message: "请选择失效时间", trigger: "change" }]
};

const openEdit = (row: AnnouncementRow | null) => {
  if (row) {
    Object.assign(editForm, row);
  } else {
    Object.assign(editForm, { id: null, title: "", publisher: "", scope: "", content: "", publishTime: "", effectiveStart: "", effectiveEnd: "" });
  }
  editVisible.value = true;
};

const handleEditSubmit = async (publish = false) => {
  if (!editFormRef.value) return;
  await editFormRef.value.validate();
  if (publish) {
    await ElMessageBox.confirm("确认保存并发布该公告？发布后将对适用范围用户可见。", "发布确认", { type: "warning" });
  } else {
    await ElMessageBox.confirm("确认保存为草稿？", "提示", { type: "warning" });
  }
  // TODO: editForm.id ? api.notice.update(editForm) : api.notice.create(editForm)
  const status = publish ? "已发布" : "草稿";
  if (editForm.id) {
    const idx = noticeList.value.findIndex(i => i.id === editForm.id);
    if (idx > -1) {
      Object.assign(noticeList.value[idx]!, editForm, { status });
    }
    ElMessage.success("编辑成功");
  } else {
    noticeList.value.unshift({ ...editForm, id: Date.now(), status, publishTime: publish ? new Date().toLocaleString() : "" });
    ElMessage.success("新增成功");
  }
  editVisible.value = false;
};

const handlePublish = async (row: AnnouncementRow) => {
  await ElMessageBox.confirm(`确认发布公告《${row.title}》？发布后将对适用范围用户可见。`, "发布确认", { type: "warning" });
  // TODO: api.notice.publish(row.id)
  row.status = "已发布";
  row.publishTime = new Date().toLocaleString();
  ElMessage.success("发布成功");
};

const handleRevoke = async (row: AnnouncementRow) => {
  await ElMessageBox.confirm(`确认撤回公告《${row.title}》？撤回后用户将不可见。`, "撤回确认", { type: "warning" });
  // TODO: api.notice.revoke(row.id)
  row.status = "已撤回";
  ElMessage.success("撤回成功");
};

const handleDelete = async (row: AnnouncementRow) => {
  await ElMessageBox.confirm(`确认删除公告《${row.title}》？删除后不可恢复。`, "危险操作", { type: "error" });
  // TODO: api.notice.delete(row.id)
  noticeList.value = noticeList.value.filter(i => i.id !== row.id);
  ElMessage.success("删除成功");
};

onMounted(() => {
  loadList();
});
</script>