<template>
  <div class="p-16px">
    <!-- 顶部操作栏 -->
    <el-card shadow="never" class="m-b-16px">
      <div class="flex flex-items-center gap-12px flex-wrap-wrap">
        <el-button type="primary" :icon="Upload" @click="uploadVisible = true">上传文档</el-button>
        <el-input
          v-model="searchKey"
          placeholder="请输入文档标题"
          :prefix-icon="Search"
          clearable
          class="w-220px"
          @keyup.enter="handleSearch"
        />
        <el-select v-model="statusFilter" placeholder="状态筛选" clearable class="w-140px" @change="handleSearch">
          <el-option label="待审核" value="待审核" />
          <el-option label="已发布" value="已发布" />
          <el-option label="已归档" value="已归档" />
          <el-option label="已驳回" value="已驳回" />
        </el-select>
        <el-button :icon="Refresh" @click="handleSearch">刷新</el-button>
      </div>
    </el-card>

    <!-- 文档列表 -->
    <el-card shadow="never">
      <el-table :data="docList" stripe border>
        <el-table-column prop="title" label="标题" min-width="220" show-overflow-tooltip />
        <el-table-column prop="publisher" label="发布单位" width="140" />
        <el-table-column prop="scope" label="学校/校区" width="140" />
        <el-table-column prop="version" label="版本" width="80" />
        <el-table-column prop="status" label="状态" width="100">
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">{{ row.status }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="effectiveDate" label="生效日期" width="120" />
        <el-table-column label="操作" width="280" fixed="right">
          <template #default="{ row }">
            <el-button v-if="row.status === '待审核'" link type="primary" @click="openAudit(row)">审核</el-button>
            <el-button v-if="row.status === '待审核'" link type="success" @click="handlePublish(row)">发布</el-button>
            <el-button v-if="row.status === '已发布'" link type="warning" @click="handleArchive(row)">归档</el-button>
            <el-button link type="danger" @click="handleDelete(row)">删除</el-button>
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

    <!-- 审核对话框 -->
    <el-dialog v-model="auditVisible" title="文档审核" width="720px">
      <div v-if="currentDoc">
        <el-descriptions :column="2" border>
          <el-descriptions-item label="标题">{{ currentDoc.title }}</el-descriptions-item>
          <el-descriptions-item label="发布单位">{{ currentDoc.publisher }}</el-descriptions-item>
          <el-descriptions-item label="适用范围">{{ currentDoc.scope }}</el-descriptions-item>
          <el-descriptions-item label="版本">{{ currentDoc.version }}</el-descriptions-item>
          <el-descriptions-item label="生效日期">{{ currentDoc.effectiveDate }}</el-descriptions-item>
          <el-descriptions-item label="状态">{{ currentDoc.status }}</el-descriptions-item>
        </el-descriptions>
        <div class="m-t-16px p-16px bg-[--el-fill-color-light] rounded-8px">
          <div class="text-14px font-600 m-b-8px">文档预览</div>
          <div class="text-13px text-[--el-text-color-regular] leading-24px">
            {{ currentDoc.preview }}
          </div>
        </div>
        <el-form class="m-t-16px" label-width="80px">
          <el-form-item label="审核意见">
            <el-input v-model="auditRemark" type="textarea" :rows="3" placeholder="请输入审核意见" />
          </el-form-item>
        </el-form>
      </div>
      <template #footer>
        <el-button @click="auditVisible = false">取消</el-button>
        <el-button type="danger" @click="handleAudit(false)">拒绝</el-button>
        <el-button type="success" @click="handleAudit(true)">通过</el-button>
      </template>
    </el-dialog>

    <!-- 上传对话框 -->
    <el-dialog v-model="uploadVisible" title="上传文档" width="640px">
      <el-form ref="uploadFormRef" :model="uploadForm" :rules="uploadRules" label-width="100px">
        <el-form-item label="选择文件" prop="file">
          <el-upload
            :auto-upload="false"
            :limit="1"
            :on-exceed="() => ElMessage.warning('只能上传一个文件')"
            :on-change="handleFileChange"
            :on-remove="() => (uploadForm.file = null)"
            accept=".pdf,.doc,.docx"
          >
            <el-button type="primary" :icon="Upload">点击选择</el-button>
            <template #tip>
              <div class="text-12px text-[--el-text-color-secondary]">支持 PDF / DOC / DOCX，单个文件不超过 50MB</div>
            </template>
          </el-upload>
        </el-form-item>
        <el-form-item label="标题" prop="title">
          <el-input v-model="uploadForm.title" placeholder="请输入文档标题" />
        </el-form-item>
        <el-form-item label="发布单位" prop="publisher">
          <el-input v-model="uploadForm.publisher" placeholder="请输入发布单位" />
        </el-form-item>
        <el-form-item label="适用范围" prop="scope">
          <el-input v-model="uploadForm.scope" placeholder="如：全校 / XX校区 / XX学院" />
        </el-form-item>
        <el-form-item label="版本" prop="version">
          <el-input v-model="uploadForm.version" placeholder="如：v1.0" />
        </el-form-item>
        <el-form-item label="生效日期" prop="effectiveDate">
          <el-date-picker v-model="uploadForm.effectiveDate" type="date" value-format="YYYY-MM-DD" placeholder="选择生效日期" class="w-100%" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="uploadVisible = false">取消</el-button>
        <el-button type="primary" @click="handleUploadSubmit">提交</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance } from "element-plus";
import { Upload, Search, Refresh } from "@element-plus/icons-vue";

interface DocumentRow {
  id: number | string;
  title: string;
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
  publisher: string;
  scope: string;
  version: string;
  effectiveDate: string;
}

const searchKey = ref("");
const statusFilter = ref("");
const page = reactive({ current: 1, size: 10, total: 0 });

const docList = ref([
  { id: 1, title: "2024年秋季学期校历", publisher: "教务处", scope: "全校", version: "v1.0", status: "已发布", effectiveDate: "2024-09-01", preview: "本学期自2024年9月2日开始，至2025年1月17日结束，共20周..." },
  { id: 2, title: "学生手册（修订版）", publisher: "学生处", scope: "全校", version: "v2.1", status: "待审核", effectiveDate: "2024-09-05", preview: "为规范学生日常行为，特制定本手册，涵盖学籍管理、奖惩办法..." },
  { id: 3, title: "实验室安全管理办法", publisher: "实验室管理处", scope: "理工校区", version: "v1.2", status: "已发布", effectiveDate: "2024-08-20", preview: "为加强实验室安全管理，保障师生人身安全..." },
  { id: 4, title: "奖学金评定通知", publisher: "学生处", scope: "全校", version: "v1.0", status: "待审核", effectiveDate: "2024-09-15", preview: "本学期奖学金评定工作即将开始，请各学院做好推荐工作..." },
  { id: 5, title: "宿舍管理规程", publisher: "后勤处", scope: "全校", version: "v3.0", status: "已归档", effectiveDate: "2023-09-01", preview: "本规程自2023年9月起执行，现已归档..." }
]);

const statusType = (s: string) => {
  const map: Record<string, string> = { 待审核: "warning", 已发布: "success", 已归档: "info", 已驳回: "danger" };
  return map[s] || "info";
};

const handleSearch = () => {
  page.current = 1;
  loadList();
};

const loadList = () => {
  // TODO: 调用后端接口加载文档列表
  // api.document.list({ keyword: searchKey.value, status: statusFilter.value, page: page.current, size: page.size })
  //   .then(res => { docList.value = res.records; page.total = res.total; });
  page.total = docList.value.length;
};

// 审核
const auditVisible = ref(false);
const currentDoc = ref<DocumentRow | null>(null);
const auditRemark = ref("");

const openAudit = (row: DocumentRow) => {
  currentDoc.value = row;
  auditRemark.value = "";
  auditVisible.value = true;
};

const handleAudit = async (pass: boolean) => {
  await ElMessageBox.confirm(`确认${pass ? "通过" : "拒绝"}该文档审核？`, "提示", { type: "warning" });
  if (!currentDoc.value) return;
  // TODO: api.document.audit({ id: currentDoc.value.id, pass, remark: auditRemark.value })
  currentDoc.value.status = pass ? "已发布" : "已驳回";
  ElMessage.success(pass ? "审核已通过" : "已拒绝审核");
  auditVisible.value = false;
};

const handlePublish = async (row: DocumentRow) => {
  await ElMessageBox.confirm(`确认发布文档《${row.title}》？`, "提示", { type: "warning" });
  // TODO: api.document.publish(row.id)
  row.status = "已发布";
  ElMessage.success("发布成功");
};

const handleArchive = async (row: DocumentRow) => {
  await ElMessageBox.confirm(`确认归档文档《${row.title}》？`, "提示", { type: "warning" });
  // TODO: api.document.archive(row.id)
  row.status = "已归档";
  ElMessage.success("归档成功");
};

const handleDelete = async (row: DocumentRow) => {
  await ElMessageBox.confirm(`确认删除文档《${row.title}》？删除后不可恢复。`, "危险操作", { type: "error" });
  // TODO: api.document.delete(row.id)
  docList.value = docList.value.filter(i => i.id !== row.id);
  ElMessage.success("删除成功");
};

// 上传
const uploadVisible = ref(false);
const uploadFormRef = ref<FormInstance>();
const uploadForm = reactive<UploadForm>({
  file: null,
  title: "",
  publisher: "",
  scope: "",
  version: "",
  effectiveDate: ""
});
const uploadRules = {
  title: [{ required: true, message: "请输入文档标题", trigger: "blur" }],
  publisher: [{ required: true, message: "请输入发布单位", trigger: "blur" }],
  scope: [{ required: true, message: "请输入适用范围", trigger: "blur" }],
  version: [{ required: true, message: "请输入版本号", trigger: "blur" }],
  effectiveDate: [{ required: true, message: "请选择生效日期", trigger: "change" }]
};

const handleFileChange = (file: UploadFile) => {
  uploadForm.file = file;
  if (!uploadForm.title) uploadForm.title = file.name.replace(/\.[^.]+$/, "");
};

const handleUploadSubmit = async () => {
  if (!uploadFormRef.value) return;
  await uploadFormRef.value.validate();
  if (!uploadForm.file) {
    ElMessage.warning("请选择要上传的文件");
    return;
  }
  await ElMessageBox.confirm("确认提交上传？", "提示", { type: "warning" });
  // TODO: api.document.upload(uploadForm) 使用 FormData 提交
  ElMessage.success("上传成功，等待审核");
  uploadVisible.value = false;
  uploadFormRef.value.resetFields();
  loadList();
};

onMounted(() => {
  loadList();
});
</script>