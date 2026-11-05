<template>
  <div class="p-16px">
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-button type="primary" :icon="Upload" @click="uploadVisible = true">{{ $t('views.admin.documents.upload') }}</el-button>
        <el-input
          v-model="searchKey"
          :placeholder="$t('views.admin.documents.searchPlaceholder')"
          :prefix-icon="Search"
          clearable
          class="w-220px"
          @keyup.enter="handleSearch"
        />
        <el-select v-model="statusFilter" :placeholder="$t('views.admin.documents.statusFilter')" clearable class="w-140px" @change="handleSearch">
          <el-option v-for="opt in DOCUMENT_STATUS_OPTIONS" :key="opt.value" :label="opt.label" :value="opt.value" />
        </el-select>
        <el-select v-model="categoryFilter" :placeholder="$t('views.admin.documents.categoryFilter')" clearable class="w-160px" @change="handleSearch">
          <el-option v-for="opt in categoryOptions" :key="opt.value" :label="opt.label" :value="opt.value" />
        </el-select>
        <el-button :icon="Refresh" @click="handleSearch">{{ $t('common.btn.refresh') }}</el-button>
      </div>
    </el-card>

    <el-card shadow="never">
      <el-table :data="docList" stripe border>
        <el-table-column prop="title" :label="$t('views.admin.documents.table.title')" min-width="220" show-overflow-tooltip />
        <el-table-column :label="$t('views.admin.documents.table.category')" width="120">
          <template #default="{ row }">{{ categoryLabel(row.category) }}</template>
        </el-table-column>
        <el-table-column prop="publisher" :label="$t('views.admin.documents.table.publisher')" width="140" />
        <el-table-column prop="scope" :label="$t('views.admin.documents.table.scope')" width="140" />
        <el-table-column prop="version" :label="$t('views.admin.documents.table.version')" width="80" />
        <el-table-column prop="status" :label="$t('views.admin.documents.table.status')" width="100">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">{{ DOCUMENT_STATUS_DICT[row.status as DocumentStatus]?.label || row.status }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="effectiveDate" :label="$t('views.admin.documents.table.effectiveDate')" width="120" />
        <el-table-column :label="$t('views.admin.documents.table.operation')" width="280" fixed="right">
          <template #default="{ row }">
            <el-button v-if="row.status === DOCUMENT_STATUS_KEY.PENDING_REVIEW" link type="primary" @click="openAudit(row)">{{ $t('views.admin.documents.audit') }}</el-button>
            <el-button v-if="row.status === DOCUMENT_STATUS_KEY.PENDING_REVIEW" link type="success" @click="handlePublish(row)">{{ $t('views.admin.documents.publish') }}</el-button>
            <el-button v-if="row.status === DOCUMENT_STATUS_KEY.PUBLISHED" link type="warning" @click="handleArchive(row)">{{ $t('views.admin.documents.archive') }}</el-button>
            <el-button link type="danger" @click="handleDelete(row)">{{ $t('common.btn.delete') }}</el-button>
          </template>
        </el-table-column>
      </el-table>
      <div class="flex flex-justify-end m-t-16px">
        <el-pagination
          v-model:current-page="page.current"
          v-model:page-size="page.size"
          :total="page.total"
          :page-sizes="[10, 20, 50, 100]"
          layout="total, sizes, prev, pager, next, jumper"
          @size-change="loadList"
          @current-change="loadList"
        />
      </div>
    </el-card>

    <el-dialog v-model="auditVisible" :title="$t('views.admin.documents.dialog.audit')" width="720px">
      <div v-if="currentDoc">
        <el-descriptions :column="2" border>
          <el-descriptions-item :label="$t('views.admin.documents.form.title')">{{ currentDoc.title }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.documents.form.category')">{{ categoryLabel(currentDoc.category) }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.documents.form.publisher')">{{ currentDoc.publisher }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.documents.form.scope')">{{ currentDoc.scope }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.documents.form.version')">{{ currentDoc.version }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.documents.form.effectiveDate')">{{ currentDoc.effectiveDate }}</el-descriptions-item>
          <el-descriptions-item :label="$t('views.admin.documents.table.status')">{{ DOCUMENT_STATUS_DICT[currentDoc.status as DocumentStatus]?.label || currentDoc.status }}</el-descriptions-item>
        </el-descriptions>
        <div class="m-t-16px p-16px bg-[--el-fill-color-light] rounded-8px">
          <div class="text-14px font-600 m-b-8px">{{ $t('views.admin.documents.tip.preview') }}</div>
          <div class="text-13px text-[--el-text-color-regular] leading-24px">
            {{ currentDoc.preview }}
          </div>
        </div>
        <el-form class="m-t-16px" label-width="80px">
          <el-form-item :label="$t('views.admin.documents.form.auditRemark')">
            <el-input v-model="auditRemark" type="textarea" :rows="3" :placeholder="$t('views.admin.documents.placeholder.auditRemark')" />
          </el-form-item>
        </el-form>
      </div>
      <template #footer>
        <el-button @click="auditVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="danger" @click="handleAudit(false)">{{ $t('common.btn.reject') }}</el-button>
        <el-button type="success" @click="handleAudit(true)">{{ $t('common.btn.pass') }}</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="uploadVisible" :title="$t('views.admin.documents.dialog.upload')" width="640px">
      <el-form ref="uploadFormRef" :model="uploadForm" :rules="uploadRules" label-width="100px">
        <el-form-item :label="$t('views.admin.documents.form.file')" prop="file">
          <el-upload
            :auto-upload="false"
            :limit="1"
            :on-exceed="() => ElMessage.warning($t('views.admin.documents.tip.onlyOne'))"
            :on-change="handleFileChange"
            :on-remove="() => (uploadForm.file = null)"
            accept=".pdf,.doc,.docx"
          >
            <el-button type="primary" :icon="Upload">{{ $t('views.admin.documents.form.clickSelect') }}</el-button>
            <template #tip>
              <div class="text-12px text-[--el-text-color-secondary]">{{ $t('views.admin.documents.tip.fileLimit') }}</div>
            </template>
          </el-upload>
        </el-form-item>
        <el-form-item :label="$t('views.admin.documents.form.title')" prop="title">
          <el-input v-model="uploadForm.title" :placeholder="$t('views.admin.documents.placeholder.title')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.documents.form.category')" prop="category">
          <el-select v-model="uploadForm.category" :placeholder="$t('views.admin.documents.placeholder.category')" class="w-100%">
            <el-option v-for="opt in categoryOptions" :key="opt.value" :label="opt.label" :value="opt.value" />
          </el-select>
        </el-form-item>
        <el-form-item :label="$t('views.admin.documents.form.publisher')" prop="publisher">
          <el-input v-model="uploadForm.publisher" :placeholder="$t('views.admin.documents.placeholder.publisher')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.documents.form.scope')" prop="scope">
          <el-input v-model="uploadForm.scope" :placeholder="$t('views.admin.documents.placeholder.scope')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.documents.form.version')" prop="version">
          <el-input v-model="uploadForm.version" :placeholder="$t('views.admin.documents.placeholder.version')" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.documents.form.effectiveDate')" prop="effectiveDate">
          <el-date-picker v-model="uploadForm.effectiveDate" type="date" value-format="YYYY-MM-DD" :placeholder="$t('views.admin.documents.placeholder.effectiveDate')" class="w-100%" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="uploadVisible = false">{{ $t('common.btn.cancel') }}</el-button>
        <el-button type="primary" @click="handleUploadSubmit">{{ $t('common.btn.submit') }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { useI18n } from "vue-i18n";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Upload, Search, Refresh } from "@element-plus/icons-vue";
import { DOCUMENT_STATUS_DICT, DOCUMENT_STATUS_KEY, DOCUMENT_STATUS_OPTIONS, type DocumentStatus } from "@/dict/document-status.ts";
import { listDicts, type DictItemDto } from "@/api/dictionary/index.ts";

const { t } = useI18n();

interface DocumentRow {
  id: number | string;
  title: string;
  category: string;
  publisher: string;
  scope: string;
  version?: string;
  status: string;
  effectiveDate?: string;
  preview?: string;
  [key: string]: unknown;
}

interface UploadFile {
  name: string;
  [key: string]: unknown;
}

interface UploadForm {
  file: UploadFile | null;
  title: string;
  category: string;
  publisher: string;
  scope: string;
  version: string;
  effectiveDate: string;
}

const searchKey = ref("");
const statusFilter = ref("");
const categoryFilter = ref("");
const page = reactive({ current: 1, size: 10, total: 0 });

const categoryOptions = ref<{ value: string; label: string }[]>([]);
const categoryMap = ref<Record<string, string>>({});

const loadCategories = async () => {
  try {
    const bundle = await listDicts();
    const cat = bundle.categories.find(c => c.code === "regulation_category");
    if (cat) {
      categoryOptions.value = cat.items.map((i: DictItemDto) => ({ value: i.value, label: i.label }));
      categoryMap.value = Object.fromEntries(cat.items.map((i: DictItemDto) => [i.value, i.label]));
    }
  } catch {
    // 字典加载失败不阻塞页面
  }
};

const categoryLabel = (code: string) => categoryMap.value[code] || code || "—";

const docList = ref([
  { id: 1, title: "2024年秋季学期校历", category: "exam", publisher: "教务处", scope: "全校", version: "v1.0", status: "published", effectiveDate: "2024-09-01", preview: "本学期自2024年9月2日开始，至2025年1月17日结束，共20周..." },
  { id: 2, title: "学生手册（修订版）", category: "student_status", publisher: "学生处", scope: "全校", version: "v2.1", status: "pending_review", effectiveDate: "2024-09-05", preview: "为规范学生日常行为，特制定本手册，涵盖学籍管理、奖惩办法..." },
  { id: 3, title: "实验室安全管理办法", category: "dorm", publisher: "实验室管理处", scope: "理工校区", version: "v1.2", status: "published", effectiveDate: "2024-08-20", preview: "为加强实验室安全管理，保障师生人身安全..." },
  { id: 4, title: "奖学金评定通知", category: "scholarship", publisher: "学生处", scope: "全校", version: "v1.0", status: "pending_review", effectiveDate: "2024-09-15", preview: "本学期奖学金评定工作即将开始，请各学院做好推荐工作..." },
  { id: 5, title: "宿舍管理规程", category: "dorm", publisher: "后勤处", scope: "全校", version: "v3.0", status: "archived", effectiveDate: "2023-09-01", preview: "本规程自2023年9月起执行，现已归档..." }
]);

const statusType = (s: string) => DOCUMENT_STATUS_DICT[s as DocumentStatus]?.tagType ?? "info";

const handleSearch = () => {
  page.current = 1;
  loadList();
};

const loadList = () => {
  page.total = docList.value.length;
};

const auditVisible = ref(false);
const currentDoc = ref<DocumentRow | null>(null);
const auditRemark = ref("");

const openAudit = (row: DocumentRow) => {
  currentDoc.value = row;
  auditRemark.value = "";
  auditVisible.value = true;
};

const handleAudit = async (pass: boolean) => {
  await ElMessageBox.confirm(t('views.admin.documents.msg.confirmAudit', { action: pass ? t('common.btn.pass') : t('common.btn.reject') }), t('common.msg.confirmTitle'), { type: "warning" });
  if (!currentDoc.value) return;
  currentDoc.value.status = pass ? DOCUMENT_STATUS_KEY.PUBLISHED : DOCUMENT_STATUS_KEY.DRAFT;
  ElMessage.success(pass ? t('views.admin.documents.msg.auditPassed') : t('views.admin.documents.msg.auditRejected'));
  auditVisible.value = false;
};

const handlePublish = async (row: DocumentRow) => {
  await ElMessageBox.confirm(t('views.admin.documents.msg.confirmPublish', { title: row.title }), t('common.msg.confirmTitle'), { type: "warning" });
  row.status = DOCUMENT_STATUS_KEY.PUBLISHED;
  ElMessage.success(t('views.admin.documents.msg.publishSuccess'));
};

const handleArchive = async (row: DocumentRow) => {
  await ElMessageBox.confirm(t('views.admin.documents.msg.confirmArchive', { title: row.title }), t('common.msg.confirmTitle'), { type: "warning" });
  row.status = DOCUMENT_STATUS_KEY.ARCHIVED;
  ElMessage.success(t('views.admin.documents.msg.archiveSuccess'));
};

const handleDelete = async (row: DocumentRow) => {
  await ElMessageBox.confirm(t('views.admin.documents.msg.confirmDelete', { title: row.title }), t('common.msg.dangerTitle'), { type: "error" });
  docList.value = docList.value.filter(i => i.id !== row.id);
  ElMessage.success(t('common.msg.deleteSuccess'));
};

const uploadVisible = ref(false);
const uploadFormRef = ref<FormInstance>();
const uploadForm = reactive<UploadForm>({
  file: null,
  title: "",
  category: "",
  publisher: "",
  scope: "",
  version: "",
  effectiveDate: ""
});
const uploadRules = {
  title: [{ required: true, message: t('views.admin.documents.msg.reqTitle'), trigger: "blur" }],
  category: [{ required: true, message: t('views.admin.documents.msg.reqCategory'), trigger: "change" }],
  publisher: [{ required: true, message: t('views.admin.documents.msg.reqPublisher'), trigger: "blur" }],
  scope: [{ required: true, message: t('views.admin.documents.msg.reqScope'), trigger: "blur" }],
  version: [{ required: true, message: t('views.admin.documents.msg.reqVersion'), trigger: "blur" }],
  effectiveDate: [{ required: true, message: t('views.admin.documents.msg.reqEffectiveDate'), trigger: "change" }]
};

const handleFileChange = (file: UploadFile) => {
  uploadForm.file = file;
  if (!uploadForm.title) uploadForm.title = file.name.replace(/\.[^.]+$/, "");
};

const handleUploadSubmit = async () => {
  if (!uploadFormRef.value) return;
  await uploadFormRef.value.validate();
  if (!uploadForm.file) {
    ElMessage.warning(t('views.admin.documents.tip.selectFile'));
    return;
  }
  await ElMessageBox.confirm(t('views.admin.documents.msg.confirmUpload'), t('common.msg.confirmTitle'), { type: "warning" });
  ElMessage.success(t('views.admin.documents.msg.uploadSuccess'));
  uploadVisible.value = false;
  uploadFormRef.value.resetFields();
  loadList();
};

onMounted(() => {
  loadCategories();
  loadList();
});
</script>