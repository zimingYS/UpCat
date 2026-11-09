<template>
  <div class="knowledge-page">
    <!-- 页头 -->
    <header class="board-head">
      <div>
        <h1>{{ $t("views.admin.knowledgeManage.title") }}</h1>
        <p class="board-sub">{{ $t("views.admin.knowledgeManage.subtitle") }}</p>
      </div>
      <div class="flex flex-items-center gap-12px">
        <span class="stat-inline">
          {{ $t("views.admin.knowledgeManage.stats.doc") }} <b>{{ stats.total }}</b>
          · {{ $t("views.admin.knowledgeManage.stats.published") }} <b>{{ stats.published }}</b>
          · {{ $t("views.admin.knowledgeManage.stats.chunk") }} <b>{{ stats.chunk_total }}</b>
          · {{ $t("views.admin.knowledgeManage.stats.vectorized") }} <b>{{ stats.embedded_chunk_total }}</b>
        </span>
        <el-button type="primary" size="small" @click="openUpload">
          <el-icon><Upload /></el-icon>{{ $t("views.admin.knowledgeManage.add") }}
        </el-button>
      </div>
    </header>

    <!-- 筛选区 -->
    <div class="filter-bar">
      <div class="cat-tabs">
        <button
          type="button"
          class="cat-tab"
          :class="{ active: activeCat === '' }"
          @click="selectCat('')"
        >
          {{ $t("views.admin.knowledgeManage.cat.all") }} <span class="cat-count">{{ stats.total }}</span>
        </button>
        <button
          v-for="cat in stats.by_category"
          :key="cat.category"
          type="button"
          class="cat-tab"
          :class="{ active: activeCat === cat.category }"
          @click="selectCat(cat.category)"
        >
          {{ catLabel(cat.category) }} <span class="cat-count">{{ cat.total }}</span>
        </button>
      </div>
      <div class="flex flex-items-center gap-8px">
        <el-select v-model="statusFilter" size="small" style="width: 130px" @change="reload">
          <el-option :label="$t('views.admin.knowledgeManage.filter.status')" value="" />
          <el-option
            v-for="key in STATUS_KEYS"
            :key="key"
            :label="$t(`views.admin.knowledgeManage.status.${key}`)"
            :value="key"
          />
        </el-select>
        <el-input
          v-model="keyword"
          size="small"
          style="width: 200px"
          :placeholder="$t('views.admin.knowledgeManage.filter.search')"
          :prefix-icon="Search"
          clearable
        />
      </div>
    </div>

    <!-- 主体：表格 + 右侧边栏 -->
    <div class="main-grid">
      <!-- 左侧表格 -->
      <article class="table-card">
        <el-table v-loading="loading" :data="documents" stripe style="width: 100%">
          <el-table-column :label="$t('views.admin.knowledgeManage.table.doc')" min-width="260">
            <template #default="{ row }">
              <div class="doc-cell">
                <span class="doc-title">{{ row.title }}</span>
                <span class="doc-summary">
                  {{ row.issuing_authority }}<template v-if="row.document_no"> · {{ row.document_no }}</template>
                  · {{ row.original_file_name }}
                </span>
              </div>
            </template>
          </el-table-column>

          <el-table-column :label="$t('views.admin.knowledgeManage.table.category')" width="100">
            <template #default="{ row }">
              <el-tag size="small" effect="light">{{ catLabel(row.category) }}</el-tag>
            </template>
          </el-table-column>

          <el-table-column :label="$t('views.admin.knowledgeManage.table.source')" width="92">
            <template #default="{ row }">
              {{ $t(`views.admin.knowledgeManage.source.${row.source_type}`) }}
            </template>
          </el-table-column>

          <el-table-column :label="$t('views.admin.knowledgeManage.table.words')" width="84" align="right">
            <template #default="{ row }">{{ row.char_count }}</template>
          </el-table-column>

          <el-table-column :label="$t('views.admin.knowledgeManage.table.chunks')" width="76" align="center">
            <template #default="{ row }">{{ row.chunk_count }}</template>
          </el-table-column>

          <el-table-column :label="$t('views.admin.knowledgeManage.table.status')" width="150" align="center">
            <template #default="{ row }">
              <el-tag size="small" :type="statusTagType(row.status)" effect="light">
                {{ $t(`views.admin.knowledgeManage.status.${row.status}`) }}
              </el-tag>
              <div v-if="stageLabel(row)" class="job-stage">{{ stageLabel(row) }}</div>
              <div v-if="row.status === 'failed' && row.job?.error_message" class="job-error">
                {{ row.job.error_message }}
              </div>
            </template>
          </el-table-column>

          <el-table-column :label="$t('views.admin.knowledgeManage.table.operation')" width="210" align="center">
            <template #default="{ row }">
              <el-button text size="small" type="primary" @click="openChunks(row)">
                {{ $t("views.admin.knowledgeManage.op.chunks") }}
              </el-button>
              <el-button
                v-if="row.status === 'pending_review'"
                text
                size="small"
                type="success"
                @click="doPublish(row)"
              >
                {{ $t("views.admin.knowledgeManage.op.publish") }}
              </el-button>
              <el-button
                v-if="row.status === 'published'"
                text
                size="small"
                type="warning"
                @click="doArchive(row)"
              >
                {{ $t("views.admin.knowledgeManage.op.archive") }}
              </el-button>
              <el-dropdown trigger="click" @command="(cmd: string | number | object) => onCommand(cmd, row)">
                <el-button text size="small" type="primary">
                  {{ $t("views.admin.knowledgeManage.op.more") }}<el-icon><ArrowDown /></el-icon>
                </el-button>
                <template #dropdown>
                  <el-dropdown-menu>
                    <el-dropdown-item command="edit">{{ $t("views.admin.knowledgeManage.op.edit") }}</el-dropdown-item>
                    <el-dropdown-item command="reprocess" :disabled="isBusy(row)">
                      {{ $t("views.admin.knowledgeManage.op.reprocess") }}
                    </el-dropdown-item>
                    <el-dropdown-item command="delete" divided>{{ $t("views.admin.knowledgeManage.op.delete") }}</el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>
            </template>
          </el-table-column>

          <template #empty>
            <el-empty :description="$t('views.admin.knowledgeManage.empty')" :image-size="72" />
          </template>
        </el-table>

        <div class="pager">
          <el-pagination
            v-model:current-page="page"
            v-model:page-size="pageSize"
            :total="total"
            :page-sizes="[10, 20, 50]"
            layout="total, sizes, prev, pager, next"
            background
            small
            @current-change="loadDocs"
            @size-change="reload"
          />
        </div>
      </article>

      <!-- 右侧边栏 -->
      <aside class="side-cards">
        <div class="side-card">
          <div class="card-head">
            <h2>{{ $t("views.admin.knowledgeManage.distribution.title") }}</h2>
            <el-tag size="small" effect="light">
              {{ $t("views.admin.knowledgeManage.distribution.total", { n: stats.total }) }}
            </el-tag>
          </div>
          <ChartCard v-if="stats.by_category.length" :option="distOption" height="180px" />
          <p v-else class="card-tip">{{ $t("views.admin.knowledgeManage.empty") }}</p>
        </div>

        <div class="side-card">
          <div class="card-head">
            <h2>{{ $t("views.admin.knowledgeManage.vector.title") }}</h2>
            <el-tag size="small" :type="stats.vector_ready ? 'success' : 'info'" effect="light">
              {{
                stats.vector_ready
                  ? $t("views.admin.knowledgeManage.vector.ready")
                  : $t("views.admin.knowledgeManage.vector.keyword")
              }}
            </el-tag>
          </div>
          <p class="card-tip">
            {{
              stats.vector_ready
                ? $t("views.admin.knowledgeManage.vector.readyTip", { n: stats.embedded_chunk_total })
                : $t("views.admin.knowledgeManage.vector.keywordTip")
            }}
          </p>
          <p v-if="stats.embedding_model" class="card-meta">
            {{ $t("views.admin.knowledgeManage.vector.model") }}：{{ stats.embedding_model }}
          </p>
          <p v-else class="card-meta warn">{{ $t("views.admin.knowledgeManage.vector.noKey") }}</p>
          <el-button
            v-if="stats.embedding_model"
            class="backfill-btn"
            size="small"
            :loading="backfilling"
            @click="runBackfill"
          >
            {{ $t("views.admin.knowledgeManage.vector.backfill") }}
          </el-button>
          <p v-if="stats.embedding_model" class="card-tip">
            {{ $t("views.admin.knowledgeManage.vector.backfillTip") }}
          </p>
        </div>

        <div class="side-card">
          <div class="card-head">
            <h2>{{ $t("views.admin.knowledgeManage.test.title") }}</h2>
            <el-tag v-if="searchResult" size="small" effect="plain">
              {{ $t(`views.admin.knowledgeManage.test.mode.${searchResult.mode}`) }} ·
              {{ $t("views.admin.knowledgeManage.test.took", { ms: searchResult.took_ms }) }}
            </el-tag>
          </div>
          <p class="card-tip">{{ $t("views.admin.knowledgeManage.test.tip") }}</p>
          <el-input
            v-model="searchQuery"
            type="textarea"
            :rows="2"
            :placeholder="$t('views.admin.knowledgeManage.test.placeholder')"
          />
          <div class="test-actions">
            <el-checkbox v-model="includeUnpublished" size="small">
              {{ $t("views.admin.knowledgeManage.test.includeDraft") }}
            </el-checkbox>
            <el-button type="primary" size="small" :loading="searching" @click="runSearch">
              {{ $t("views.admin.knowledgeManage.test.btn") }}
            </el-button>
          </div>

          <ul v-if="searchResult" class="hit-list">
            <li v-if="!searchResult.hits.length" class="hit-empty">
              {{ $t("views.admin.knowledgeManage.test.empty") }}
            </li>
            <li v-for="hit in searchResult.hits" :key="hit.chunk_id" class="hit-item">
              <div class="hit-head">
                <span class="hit-title">{{ hit.document_title }}</span>
                <span class="hit-score">{{ hit.score.toFixed(3) }}</span>
              </div>
              <div class="hit-meta">
                {{ catLabel(hit.category) }}<template v-if="hit.heading_path"> · {{ hit.heading_path }}</template>
              </div>
              <p class="hit-text">{{ hit.excerpt }}</p>
            </li>
          </ul>
        </div>
      </aside>
    </div>

    <!-- 上传对话框 -->
    <el-dialog
      v-model="uploadVisible"
      :title="$t('views.admin.knowledgeManage.upload.title')"
      width="560px"
      destroy-on-close
    >
      <el-form :model="uploadForm" label-width="88px" size="small">
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.file')">
          <el-upload
            drag
            :auto-upload="false"
            :limit="1"
            :on-change="onFileChange"
            :on-remove="onFileRemove"
            :file-list="fileList"
            accept=".txt,.md,.markdown"
            class="w-100%"
          >
            <el-icon class="el-icon--upload"><UploadFilled /></el-icon>
            <div class="el-upload__text">{{ $t("views.admin.knowledgeManage.upload.drag") }}</div>
            <template #tip>
              <div class="el-upload__tip">
                {{ $t("views.admin.knowledgeManage.upload.tip", { size: "10MB" }) }}
              </div>
            </template>
          </el-upload>
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.docTitle')">
          <el-input v-model="uploadForm.title" maxlength="200" show-word-limit />
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.category')">
          <el-select v-model="uploadForm.category" class="w-100%">
            <el-option
              v-for="cat in CATEGORY_KEYS"
              :key="cat"
              :label="$t(`views.admin.knowledgeManage.cat.${cat}`)"
              :value="cat"
            />
          </el-select>
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.authority')">
          <el-input v-model="uploadForm.issuing_authority" maxlength="200" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.docNo')">
          <el-input v-model="uploadForm.document_no" maxlength="100" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.version')">
          <el-input v-model="uploadForm.version_label" maxlength="50" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.range')">
          <el-date-picker
            v-model="uploadRange"
            type="daterange"
            value-format="YYYY-MM-DD"
            :start-placeholder="$t('views.admin.knowledgeManage.upload.from')"
            :end-placeholder="$t('views.admin.knowledgeManage.upload.to')"
            class="w-100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button size="small" @click="uploadVisible = false">
          {{ $t("views.admin.knowledgeManage.upload.cancel") }}
        </el-button>
        <el-button type="primary" size="small" :loading="submitting" @click="submitUpload">
          {{ $t("views.admin.knowledgeManage.upload.submit") }}
        </el-button>
      </template>
    </el-dialog>

    <!-- 编辑对话框 -->
    <el-dialog
      v-model="editVisible"
      :title="$t('views.admin.knowledgeManage.edit.title')"
      width="520px"
      destroy-on-close
    >
      <el-form :model="editForm" label-width="88px" size="small">
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.docTitle')">
          <el-input v-model="editForm.title" maxlength="200" show-word-limit />
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.category')">
          <el-select v-model="editForm.category" class="w-100%">
            <el-option
              v-for="cat in CATEGORY_KEYS"
              :key="cat"
              :label="$t(`views.admin.knowledgeManage.cat.${cat}`)"
              :value="cat"
            />
          </el-select>
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.authority')">
          <el-input v-model="editForm.issuing_authority" maxlength="200" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.docNo')">
          <el-input v-model="editForm.document_no" maxlength="100" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.version')">
          <el-input v-model="editForm.version_label" maxlength="50" />
        </el-form-item>
        <el-form-item :label="$t('views.admin.knowledgeManage.upload.range')">
          <el-date-picker
            v-model="editRange"
            type="daterange"
            value-format="YYYY-MM-DD"
            :start-placeholder="$t('views.admin.knowledgeManage.upload.from')"
            :end-placeholder="$t('views.admin.knowledgeManage.upload.to')"
            class="w-100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button size="small" @click="editVisible = false">
          {{ $t("views.admin.knowledgeManage.upload.cancel") }}
        </el-button>
        <el-button type="primary" size="small" :loading="submitting" @click="submitEdit">
          {{ $t("views.admin.knowledgeManage.edit.submit") }}
        </el-button>
      </template>
    </el-dialog>

    <!-- 片段抽屉 -->
    <el-drawer v-model="chunkVisible" size="520px" :title="$t('views.admin.knowledgeManage.chunkDrawer.title')">
      <div v-if="chunkDoc" class="chunk-head">
        <h3>{{ chunkDoc.title }}</h3>
        <p class="card-meta">
          {{ $t("views.admin.knowledgeManage.chunkDrawer.tip", { n: chunks.length }) }}
        </p>
      </div>
      <el-skeleton v-if="chunkLoading" :rows="6" animated />
      <ul v-else class="chunk-list">
        <li v-if="!chunks.length" class="hit-empty">
          {{ $t("views.admin.knowledgeManage.chunkDrawer.empty") }}
        </li>
        <li v-for="chunk in chunks" :key="chunk.id" class="chunk-item">
          <div class="chunk-meta">
            <span class="chunk-index">#{{ chunk.chunk_index + 1 }}</span>
            <span v-if="chunk.heading_path" class="chunk-heading">{{ chunk.heading_path }}</span>
            <el-tag size="small" :type="chunk.embedding_model ? 'success' : 'info'" effect="plain">
              {{
                chunk.embedding_model
                  ? $t("views.admin.knowledgeManage.chunkDrawer.embedded")
                  : $t("views.admin.knowledgeManage.chunkDrawer.notEmbedded")
              }}
            </el-tag>
          </div>
          <p class="chunk-text">{{ chunk.excerpt }}</p>
        </li>
      </ul>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import * as echarts from "echarts";
import { ElMessage, ElMessageBox, type UploadFile, type UploadUserFile } from "element-plus";
import { ArrowDown, Search, Upload, UploadFilled } from "@element-plus/icons-vue";
import ChartCard from "@/components/ChartCard.vue";
import { useI18n } from "vue-i18n";
import {
  knowledgeApi,
  listSchools,
  type CategoryCount,
  type KnowledgeChunk,
  type KnowledgeDocument,
  type KnowledgeStats,
  type RetrievalResult
} from "@/api/knowledge.ts";

const { t, te } = useI18n();

/** 分类 slug：与后端 documents.category / 迁移注释保持一致 */
const CATEGORY_KEYS = ["postgrad", "resume", "employ", "interview", "abroad", "general"] as const;
const STATUS_KEYS = ["uploaded", "processing", "pending_review", "published", "failed", "archived"] as const;

const stats = ref<KnowledgeStats>({
  total: 0,
  published: 0,
  pending_review: 0,
  processing: 0,
  failed: 0,
  archived: 0,
  chunk_total: 0,
  embedded_chunk_total: 0,
  vector_ready: false,
  embedding_configured: false,
  embedding_model: "",
  by_category: []
});

const documents = ref<KnowledgeDocument[]>([]);
const loading = ref(false);
const backfilling = ref(false);
const page = ref(1);
const pageSize = ref(10);
const total = ref(0);
const activeCat = ref("");
const statusFilter = ref("");
const keyword = ref("");

const submitting = ref(false);
const searchQuery = ref("");
const searchResult = ref<RetrievalResult | null>(null);
const searching = ref(false);
const includeUnpublished = ref(false);

const uploadVisible = ref(false);
const uploadFile = ref<File | null>(null);
const fileList = ref<UploadUserFile[]>([]);
const uploadRange = ref<[string, string] | null>(null);
const uploadForm = ref({
  title: "",
  category: "postgrad",
  issuing_authority: "",
  document_no: "",
  version_label: ""
});

const editVisible = ref(false);
const editRange = ref<[string, string] | null>(null);
const editTarget = ref<KnowledgeDocument | null>(null);
const editForm = ref({
  title: "",
  category: "general",
  issuing_authority: "",
  document_no: "",
  version_label: ""
});

const chunkVisible = ref(false);
const chunkLoading = ref(false);
const chunkDoc = ref<KnowledgeDocument | null>(null);
const chunks = ref<KnowledgeChunk[]>([]);

let schoolId = "";
let pollTimer: ReturnType<typeof setTimeout> | null = null;
let searchTimer: ReturnType<typeof setTimeout> | null = null;

const catLabel = (slug: string): string => {
  const key = `views.admin.knowledgeManage.cat.${slug}`;
  return te(key) ? t(key) : slug;
};

const statusTagType = (status: string): "primary" | "success" | "warning" | "danger" | "info" => {
  switch (status) {
    case "published":
      return "success";
    case "pending_review":
      return "primary";
    case "failed":
      return "danger";
    case "processing":
    case "uploaded":
      return "warning";
    default:
      return "info";
  }
};

const isBusy = (row: KnowledgeDocument): boolean =>
  row.status === "uploaded" || row.status === "processing" || row.job?.status === "queued" || row.job?.status === "processing";

/** 入库阶段文案：仅处理中显示 */
const stageLabel = (row: KnowledgeDocument): string => {
  if (!isBusy(row) || !row.job?.stage) return "";
  const key = `views.admin.knowledgeManage.job.stage.${row.job.stage}`;
  return te(key) ? t(key) : "";
};

const distOption = computed<echarts.EChartsOption>(() => {
  const items: CategoryCount[] = stats.value.by_category;
  return {
    tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
    grid: { left: 74, right: 30, top: 6, bottom: 18 },
    xAxis: { type: "value", minInterval: 1 },
    yAxis: { type: "category", data: items.map((item) => catLabel(item.category)) },
    series: [
      {
        type: "bar",
        data: items.map((item) => item.total),
        barWidth: 10,
        itemStyle: { borderRadius: [0, 4, 4, 0] },
        label: { show: true, position: "right" }
      }
    ]
  };
});

const loadStats = async (): Promise<void> => {
  try {
    stats.value = await knowledgeApi.stats();
  } catch {
    // 错误提示已由 request 拦截器统一处理
  }
};

const loadDocs = async (): Promise<void> => {
  loading.value = true;
  try {
    const result = await knowledgeApi.list({
      page: page.value,
      page_size: pageSize.value,
      category: activeCat.value || undefined,
      status: statusFilter.value || undefined,
      keyword: keyword.value || undefined
    });
    documents.value = result.items;
    total.value = result.total;
    schedulePoll();
  } finally {
    loading.value = false;
  }
};

const reload = async (): Promise<void> => {
  page.value = 1;
  await Promise.all([loadDocs(), loadStats()]);
};

const selectCat = (cat: string): void => {
  activeCat.value = cat;
  void reload();
};

/** 有文档处于排队/处理中时 3s 后自动刷新（入库是异步任务） */
const schedulePoll = (): void => {
  if (pollTimer) {
    clearTimeout(pollTimer);
    pollTimer = null;
  }
  const busy = documents.value.some((row) => isBusy(row));
  if (!busy) return;
  pollTimer = setTimeout(() => {
    void loadDocs();
    void loadStats();
  }, 3000);
};

const openUpload = (): void => {
  uploadVisible.value = true;
  uploadFile.value = null;
  fileList.value = [];
  uploadRange.value = null;
  uploadForm.value = {
    title: "",
    category: activeCat.value || "postgrad",
    issuing_authority: "",
    document_no: "",
    version_label: ""
  };
};

const onFileRemove = (): void => {
  uploadFile.value = null;
  fileList.value = [];
};

const onFileChange = (file: UploadFile): void => {
  uploadFile.value = file.raw ?? null;
  if (!uploadForm.value.title) {
    uploadForm.value.title = file.name.replace(/\.[^.]+$/, "");
  }
};

const submitUpload = async (): Promise<void> => {
  if (!uploadFile.value) {
    ElMessage.warning(t("views.admin.knowledgeManage.upload.needFile"));
    return;
  }
  if (!uploadForm.value.title.trim() || !uploadForm.value.issuing_authority.trim()) {
    ElMessage.warning(t("views.admin.knowledgeManage.upload.required"));
    return;
  }
  submitting.value = true;
  try {
    await knowledgeApi.upload({
      file: uploadFile.value,
      title: uploadForm.value.title.trim(),
      category: uploadForm.value.category,
      issuing_authority: uploadForm.value.issuing_authority.trim(),
      document_no: uploadForm.value.document_no.trim() || undefined,
      version_label: uploadForm.value.version_label.trim() || undefined,
      effective_from: uploadRange.value?.[0],
      effective_to: uploadRange.value?.[1],
      school_id: schoolId
    });
    ElMessage.success(t("views.admin.knowledgeManage.upload.success"));
    uploadVisible.value = false;
    await reload();
  } finally {
    submitting.value = false;
  }
};

const openEdit = (row: KnowledgeDocument): void => {
  editTarget.value = row;
  editForm.value = {
    title: row.title,
    category: row.category,
    issuing_authority: row.issuing_authority,
    document_no: row.document_no ?? "",
    version_label: row.version_label ?? ""
  };
  editRange.value =
    row.effective_from && row.effective_to ? [row.effective_from, row.effective_to] : null;
  editVisible.value = true;
};

const submitEdit = async (): Promise<void> => {
  if (!editTarget.value) return;
  if (!editForm.value.title.trim() || !editForm.value.issuing_authority.trim()) {
    ElMessage.warning(t("views.admin.knowledgeManage.upload.required"));
    return;
  }
  submitting.value = true;
  try {
    await knowledgeApi.update(editTarget.value.id, {
      title: editForm.value.title.trim(),
      category: editForm.value.category,
      issuing_authority: editForm.value.issuing_authority.trim(),
      document_no: editForm.value.document_no.trim() || null,
      version_label: editForm.value.version_label.trim() || null,
      effective_from: editRange.value?.[0] ?? null,
      effective_to: editRange.value?.[1] ?? null
    });
    ElMessage.success(t("views.admin.knowledgeManage.edit.success"));
    editVisible.value = false;
    await Promise.all([loadDocs(), loadStats()]);
  } finally {
    submitting.value = false;
  }
};

const openChunks = async (row: KnowledgeDocument): Promise<void> => {
  chunkDoc.value = row;
  chunkVisible.value = true;
  chunkLoading.value = true;
  chunks.value = [];
  try {
    const result = await knowledgeApi.chunks(row.id);
    chunks.value = result.items;
  } finally {
    chunkLoading.value = false;
  }
};

const doPublish = async (row: KnowledgeDocument): Promise<void> => {
  await knowledgeApi.publish(row.id);
  ElMessage.success(t("views.admin.knowledgeManage.op.published"));
  await Promise.all([loadDocs(), loadStats()]);
};

const doArchive = async (row: KnowledgeDocument): Promise<void> => {
  await ElMessageBox.confirm(
    t("views.admin.knowledgeManage.confirm.archive"),
    t("views.admin.knowledgeManage.op.archive"),
    { type: "warning" }
  );
  await knowledgeApi.archive(row.id);
  ElMessage.success(t("views.admin.knowledgeManage.op.archived"));
  await Promise.all([loadDocs(), loadStats()]);
};

const doReprocess = async (row: KnowledgeDocument): Promise<void> => {
  await knowledgeApi.reprocess(row.id);
  ElMessage.success(t("views.admin.knowledgeManage.op.requeued"));
  await Promise.all([loadDocs(), loadStats()]);
};

const doDelete = async (row: KnowledgeDocument): Promise<void> => {
  await ElMessageBox.confirm(
    t("views.admin.knowledgeManage.confirm.delete"),
    t("views.admin.knowledgeManage.op.delete"),
    { type: "warning" }
  );
  await knowledgeApi.remove(row.id);
  ElMessage.success(t("views.admin.knowledgeManage.op.deleted"));
  await reload();
};

const onCommand = (command: string | number | object, row: KnowledgeDocument): void => {
  const action = String(command);
  if (action === "edit") openEdit(row);
  else if (action === "reprocess") void doReprocess(row);
  else if (action === "delete") void doDelete(row);
};

/** 补向量：只给存量片段写 embedding，不重切分、不改文档状态 */
const runBackfill = async (): Promise<void> => {
  backfilling.value = true;
  try {
    const result = await knowledgeApi.backfillEmbeddings();
    ElMessage.success(
      t("views.admin.knowledgeManage.vector.backfillDone", {
        n: result.embedded,
        left: result.remaining
      })
    );
    await Promise.all([loadStats(), loadDocs()]);
  } catch {
    ElMessage.error(t("views.admin.knowledgeManage.vector.backfillFailed"));
  } finally {
    backfilling.value = false;
  }
};

const runSearch = async (): Promise<void> => {
  if (!searchQuery.value.trim()) return;
  searching.value = true;
  try {
    searchResult.value = await knowledgeApi.search({
      query: searchQuery.value.trim(),
      limit: 6,
      categories: activeCat.value ? [activeCat.value] : [],
      include_unpublished: includeUnpublished.value
    });
  } finally {
    searching.value = false;
  }
};

/** 关键词 400ms 防抖（避免每次按键都打接口） */
watch(keyword, () => {
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    void reload();
  }, 400);
});

onMounted(async () => {
  const [schools] = await Promise.all([listSchools().catch(() => ({ items: [] })), loadStats()]);
  schoolId = schools.items[0]?.id ?? "";
  await loadDocs();
});

onBeforeUnmount(() => {
  if (pollTimer) clearTimeout(pollTimer);
  if (searchTimer) clearTimeout(searchTimer);
});
</script>

<style lang="scss" scoped>
.knowledge-page { color: var(--el-text-color-primary); }

.board-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 16px;
}
.board-head h1 { margin: 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }
.board-sub { margin: 6px 0 0; font-size: 13px; color: var(--el-text-color-secondary); }
.stat-inline { font-size: 13px; color: var(--el-text-color-secondary); }
.stat-inline b { color: var(--el-color-primary); font-weight: 600; }

/* 筛选区 */
.filter-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 16px;
  flex-wrap: wrap;
}
.cat-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.cat-tab {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  height: 30px;
  padding: 0 12px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  color: var(--el-text-color-regular);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
  transition: all 0.18s ease;
}
.cat-tab:hover { color: var(--el-color-primary); border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent); }
.cat-tab.active {
  background: color-mix(in srgb, var(--el-color-primary) 16%, var(--el-bg-color));
  color: var(--el-color-primary);
  border-color: color-mix(in srgb, var(--el-color-primary) 40%, transparent);
  font-weight: 600;
}
.cat-count { font-size: 12px; opacity: 0.7; }

/* 主体 grid */
.main-grid {
  display: grid;
  grid-template-columns: 3fr 1fr;
  gap: 16px;
}

.table-card {
  padding: 12px 14px 8px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}

.doc-cell { display: flex; flex-direction: column; gap: 2px; }
.doc-title { font-size: 13px; font-weight: 500; }
.doc-summary { font-size: 12px; color: var(--el-text-color-secondary); }
.job-stage { margin-top: 2px; font-size: 11px; color: var(--el-color-warning); }
.job-error {
  margin-top: 2px;
  font-size: 11px;
  color: var(--el-color-danger);
  max-width: 140px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.pager { display: flex; justify-content: flex-end; padding: 8px 0 4px; }

/* 右侧边栏 */
.side-cards { display: flex; flex-direction: column; gap: 16px; }
.side-card {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 80%, transparent);
  border-radius: 16px;
}
.card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 8px; }
.card-head h2 { margin: 0; font-size: 15px; font-weight: 600; letter-spacing: -0.01em; }
.card-tip { margin: 0 0 8px; font-size: 12px; color: var(--el-text-color-secondary); line-height: 1.5; }
.card-meta { margin: 4px 0 0; font-size: 12px; color: var(--el-text-color-secondary); }
.card-meta.warn { color: var(--el-color-warning); }

.test-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-top: 8px;
}

.hit-list { list-style: none; margin: 10px 0 0; padding: 0; max-height: 320px; overflow-y: auto; }
.hit-item {
  padding: 8px 0;
  border-top: 1px dashed color-mix(in srgb, var(--el-border-color) 70%, transparent);
}
.hit-head { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; }
.hit-title { font-size: 12px; font-weight: 600; }
.hit-score { font-size: 11px; color: var(--el-color-primary); font-variant-numeric: tabular-nums; }
.hit-meta { font-size: 11px; color: var(--el-text-color-placeholder); margin-top: 2px; }
.hit-text { margin: 4px 0 0; font-size: 12px; line-height: 1.55; color: var(--el-text-color-regular); }
.hit-empty { padding: 10px 0; font-size: 12px; color: var(--el-text-color-secondary); text-align: center; }

/* 片段抽屉 */
.chunk-head h3 { margin: 0 0 4px; font-size: 16px; }
.chunk-list { list-style: none; margin: 12px 0 0; padding: 0; }
.chunk-item {
  padding: 10px 12px;
  margin-bottom: 8px;
  border: 1px solid color-mix(in srgb, var(--el-border-color) 70%, transparent);
  border-radius: 10px;
}
.chunk-meta { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.chunk-index { font-size: 12px; font-weight: 600; color: var(--el-color-primary); }
.chunk-heading { font-size: 12px; color: var(--el-text-color-secondary); }
.chunk-text { margin: 6px 0 0; font-size: 12px; line-height: 1.6; white-space: pre-wrap; }

/* 响应式 */
@media (max-width: 1080px) {
  .main-grid { grid-template-columns: 1fr; }
  .filter-bar { flex-direction: column; align-items: stretch; }
}
</style>
