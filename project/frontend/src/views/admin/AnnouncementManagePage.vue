<template>
  <div class="p-16px">
    <!-- 顶部操作栏 -->
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-button type="primary" :icon="Plus" @click="openEdit(null)">{{ $t('views.admin.announcement.add') }}</el-button>
        <el-select v-model="statusFilter" :placeholder="$t('views.admin.announcement.statusFilter')" clearable class="w-140px" @change="handleSearch">
          <el-option v-for="opt in ANNOUNCEMENT_STATUS_OPTIONS" :key="opt.value" :label="opt.label" :value="opt.value" />
        </el-select>
        <el-input v-model="searchKey" :placeholder="$t('views.admin.announcement.searchPlaceholder')" :prefix-icon="Search" clearable class="w-220px" @keyup.enter="handleSearch" />
        <el-button :icon="Refresh" @click="handleSearch">{{ $t('common.btn.refresh') }}</el-button>
      </div>
    </el-card>

    <!-- 公告列表 -->
    <el-card shadow="never">
      <el-table :data="noticeList" stripe border>
        <el-table-column prop="title" :label="$t('views.admin.announcement.table.title')" min-width="220" show-overflow-tooltip />
        <el-table-column prop="publisher" :label="$t('views.admin.announcement.table.publisher')" width="140" />
        <el-table-column prop="status" :label="$t('views.admin.announcement.table.status')" width="100">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">{{ ANNOUNCEMENT_STATUS_DICT[row.status as AnnouncementStatus]?.label || row.status }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="publishTime" :label="$t('views.admin.announcement.table.publishTime')" width="160" />
        <el-table-column :label="$t('views.admin.announcement.table.validPeriod')" width="220">
          <template #default="{ row }">
            {{ row.effectiveStart }} {{ $t('common.connector.to') }} {{ row.effectiveEnd }}
          </template>
        </el-table-column>
        <el-table-column :label="$t('views.admin.announcement.table.operation')" width="220" fixed="right">
          <template #default="{ row }">
            <el-button link type="warning" @click="openEdit(row)">{{ $t('common.btn.edit') }}</el-button>
            <el-button v-if="row.status === ANNOUNCEMENT_STATUS_KEY.DRAFT" link type="primary" @click="handlePublish(row)">{{ $t('common.btn.publish') }}</el-button>
            <el-button v-if="row.status === ANNOUNCEMENT_STATUS_KEY.PUBLISHED" link type="danger" @click="handleRevoke(row)">{{ $t('common.btn.withdraw') }}</el-button>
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

    <!-- 新增/编辑对话框 -->
    <el-dialog v-model="editVisible" :title="editForm.id ? $t('views.admin.announcement.dialog.edit') : $t('views.admin.announcement.dialog.add')" width="720px">
      <el-form ref="editFormRef" :model="editForm" :rules="editRules" label-width="100px">
        <el-form-item :label="$t('views.admin.announcement.form.title')" prop="title">
          <el-input v-model="editForm.title" :placeholder="$t('views.admin.announcement.placeholder.title')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.announcement.form.publisher')" prop="publisher">
          <el-input v-model="editForm.publisher" :placeholder="$t('views.admin.announcement.placeholder.publisher')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.announcement.form.scope')" prop="scope">
          <el-input v-model="editForm.scope" :placeholder="$t('views.admin.announcement.placeholder.scope')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.announcement.form.content')" prop="content">
          <el-input v-model="editForm.content" type="textarea" :rows="8" :placeholder="$t('views.admin.announcement.placeholder.content')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.announcement.form.publishTime')" prop="publishTime">
          <el-date-picker v-model="editForm.publishTime" type="datetime" value-format="YYYY-MM-DD HH:mm" :placeholder="$t('views.admin.announcement.placeholder.publishTime')" class="w-100%" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.announcement.form.effectiveTime')" prop="effectiveStart">
          <el-date-picker v-model="editForm.effectiveStart" type="date" value-format="YYYY-MM-DD" :placeholder="$t('views.admin.announcement.placeholder.effectiveStart')" class="w-100%" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.announcement.form.expireTime')" prop="effectiveEnd">
          <el-date-picker v-model="editForm.effectiveEnd" type="date" value-format="YYYY-MM-DD" :placeholder="$t('views.admin.announcement.placeholder.expireTime')" class="w-100%" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" @click="handleEditSubmit">{{ $t('common.btn.saveDraft') }}</el-button>
        <el-button type="success" @click="handleEditSubmit(true)">{{ $t('common.btn.savePublish') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Plus, Search, Refresh } from "@element-plus/icons-vue";
import { ANNOUNCEMENT_STATUS_DICT, ANNOUNCEMENT_STATUS_KEY, ANNOUNCEMENT_STATUS_OPTIONS, type AnnouncementStatus } from "@/dict/announcement-status.ts";

const { t } = useI18n();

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
  { id: 1, title: "关于2024年国庆节放假安排的通知", publisher: "校办", scope: "全校", status: "published", publishTime: "2024-09-25 09:00", effectiveStart: "2024-09-25", effectiveEnd: "2024-10-08", content: "根据国务院办公厅通知，国庆节放假安排如下..." },
  { id: 2, title: "2024年秋季学期选课通知", publisher: "教务处", scope: "全校", status: "published", publishTime: "2024-08-20 14:00", effectiveStart: "2024-08-20", effectiveEnd: "2024-09-05", content: "本学期选课工作即将开始，请同学们按时完成选课..." },
  { id: 3, title: "图书馆开放时间调整公告", publisher: "图书馆", scope: "全校", status: "draft", publishTime: "", effectiveStart: "2024-09-15", effectiveEnd: "2025-01-17", content: "自2024年9月15日起，图书馆开放时间调整为..." },
  { id: 4, title: "校园卡系统升级维护通知", publisher: "信息中心", scope: "全校", status: "withdrawn", publishTime: "2024-09-01 10:00", effectiveStart: "2024-09-01", effectiveEnd: "2024-09-03", content: "校园卡系统将于本周六凌晨进行升级维护..." }
]);

const statusType = (s: string) => ANNOUNCEMENT_STATUS_DICT[s as AnnouncementStatus]?.tagType ?? "info";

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
  title: [{ required: true, message: t('views.admin.announcement.msg.reqTitle'), trigger: "blur" }],
  publisher: [{ required: true, message: t('views.admin.announcement.msg.reqPublisher'), trigger: "blur" }],
  scope: [{ required: true, message: t('views.admin.announcement.msg.reqScope'), trigger: "blur" }],
  content: [{ required: true, message: t('views.admin.announcement.msg.reqContent'), trigger: "blur" }],
  effectiveStart: [{ required: true, message: t('views.admin.announcement.msg.reqEffective'), trigger: "change" }],
  effectiveEnd: [{ required: true, message: t('views.admin.announcement.msg.reqExpire'), trigger: "change" }]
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
    await ElMessageBox.confirm(t('views.admin.announcement.msg.confirmPublishSave'), t('views.admin.announcement.msg.publishConfirm'), { type: "warning" });
  } else {
    await ElMessageBox.confirm(t('views.admin.announcement.msg.confirmDraftSave'), t('common.msg.confirmTitle'), { type: "warning" });
  }
  // TODO: editForm.id ? api.notice.update(editForm) : api.notice.create(editForm)
  const status = publish ? ANNOUNCEMENT_STATUS_KEY.PUBLISHED : ANNOUNCEMENT_STATUS_KEY.DRAFT;
  if (editForm.id) {
    const idx = noticeList.value.findIndex(i => i.id === editForm.id);
    if (idx > -1) {
      Object.assign(noticeList.value[idx]!, editForm, { status });
    }
    ElMessage.success(t('views.admin.announcement.msg.editSuccess'));
  } else {
    noticeList.value.unshift({ ...editForm, id: Date.now(), status, publishTime: publish ? new Date().toLocaleString() : "" });
    ElMessage.success(t('views.admin.announcement.msg.addSuccess'));
  }
  editVisible.value = false;
};

const handlePublish = async (row: AnnouncementRow) => {
  await ElMessageBox.confirm(t('views.admin.announcement.msg.confirmPublish', { title: row.title }), t('views.admin.announcement.msg.publishConfirm'), { type: "warning" });
  // TODO: api.notice.publish(row.id)
  row.status = ANNOUNCEMENT_STATUS_KEY.PUBLISHED;
  row.publishTime = new Date().toLocaleString();
  ElMessage.success(t('views.admin.announcement.msg.publishSuccess'));
};

const handleRevoke = async (row: AnnouncementRow) => {
  await ElMessageBox.confirm(t('views.admin.announcement.msg.confirmWithdraw', { title: row.title }), t('views.admin.announcement.msg.withdrawConfirm'), { type: "warning" });
  // TODO: api.notice.revoke(row.id)
  row.status = ANNOUNCEMENT_STATUS_KEY.WITHDRAWN;
  ElMessage.success(t('views.admin.announcement.msg.withdrawSuccess'));
};

const handleDelete = async (row: AnnouncementRow) => {
  await ElMessageBox.confirm(t('views.admin.announcement.msg.confirmDelete', { title: row.title }), t('common.msg.dangerTitle'), { type: "error" });
  // TODO: api.notice.delete(row.id)
  noticeList.value = noticeList.value.filter(i => i.id !== row.id);
  ElMessage.success(t('views.admin.announcement.msg.deleteSuccess'));
};

onMounted(() => {
  loadList();
});
</script>