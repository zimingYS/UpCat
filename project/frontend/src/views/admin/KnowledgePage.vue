<template>
  <div class="admin-shell">
    <AdminHero
      :title="$t('views.admin.knowledgeManage.title')"
      :subtitle="$t('views.admin.knowledgeManage.subtitle')"
    >
      <template #actions>
        <el-button type="primary" @click="openUpload">
          <el-icon><Upload /></el-icon>{{ $t("views.admin.knowledgeManage.add") }}
        </el-button>
      </template>

      <template #stats>
        <AdminStat :value="stats.total" :label="$t('views.admin.knowledgeManage.stats.doc')" />
        <AdminStat :value="stats.published" :label="$t('views.admin.knowledgeManage.stats.published')" tone="ok" />
        <AdminStat :value="stats.chunk_total" :label="$t('views.admin.knowledgeManage.stats.chunk')" />
        <AdminStat :value="stats.embedded_chunk_total" :label="$t('views.admin.knowledgeManage.stats.vectorized')" tone="primary" />
      </template>

      <template #toolbar>
        <div class="admin-hero__toolbar-left hero-cats">
          <div class="admin-tabs">
            <button
              type="button"
              class="admin-tab"
              :class="{ 'is-active': activeCat === '' }"
              @click="selectCat('')"
            >
              {{ $t("views.admin.knowledgeManage.cat.all") }}
              <span class="tab-count">{{ stats.total }}</span>
            </button>
            <button
              v-for="cat in stats.by_category"
              :key="cat.category"
              type="button"
              class="admin-tab"
              :class="{ 'is-active': activeCat === cat.category }"
              @click="selectCat(cat.category)"
            >
              {{ catLabel(cat.category) }}
              <span class="tab-count">{{ cat.total }}</span>
            </button>
          </div>
        </div>
        <div class="admin-hero__toolbar-right">
          <el-select v-model="statusFilter" class="admin-field" style="width: 126px" @change="reload">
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
            class="admin-field"
            style="width: 210px"
            :placeholder="$t('views.admin.knowledgeManage.filter.search')"
            :prefix-icon="Search"
            clearable
          />
        </div>
      </template>
    </AdminHero>

    <!-- 主体：表格 + 右侧边栏 -->
    <div class="main-grid">
      <!-- 左侧表格 -->
      <article class="table-card">
        <el-table v-loading="loading" :data="documents" stripe height="100%" class="doc-table" style="width: 100%">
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

          <el-table-column :label="$t('views.admin.knowledgeManage.table.status')" width="140" align="center">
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

          <el-table-column :label="$t('views.admin.knowledgeManage.table.vector')" width="96" align="center">
            <template #default="{ row }">
              <el-tag size="small" :type="vectorDone(row) ? 'success' : 'warning'" effect="light">
                {{
                  vectorDone(row)
                    ? $t("views.admin.knowledgeManage.vectorStatus.done")
                    : $t("views.admin.knowledgeManage.vectorStatus.pending")
                }}
              </el-tag>
            </template>
          </el-table-column>

          <el-table-column :label="$t('views.admin.knowledgeManage.table.operation')" width="196" align="center" fixed="right">
            <template #default="{ row }">
              <el-button text size="small" type="primary" @click="openEdit(row)">
                {{ $t("views.admin.knowledgeManage.op.edit") }}
              </el-button>
              <el-button
                text
                size="small"
                type="warning"
                :loading="embeddingId === row.id"
                :disabled="isBusy(row)"
                @click="doReembed(row)"
              >
                {{ $t("views.admin.knowledgeManage.op.reembed") }}
              </el-button>
              <el-button text size="small" type="danger" @click="doDelete(row)">
                {{ $t("views.admin.knowledgeManage.op.delete") }}
              </el-button>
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

    <!-- 编辑抽屉：元数据表单 + 状态操作 + 片段卡片 -->
    <el-drawer
      v-model="editVisible"
      :title="$t('views.admin.knowledgeManage.edit.title')"
      size="620px"
      destroy-on-close
    >
      <div v-if="editTarget" class="edit-drawer">
        <!-- 文档信息卡 -->
        <section class="edit-card">
          <div class="doc-head">
            <h3>{{ editTarget.title }}</h3>
            <el-tag size="small" :type="statusTagType(editTarget.status)" effect="light">
              {{ $t(`views.admin.knowledgeManage.status.${editTarget.status}`) }}
            </el-tag>
          </div>
          <p class="card-meta">
            {{ editTarget.issuing_authority }}
            <template v-if="editTarget.document_no"> · {{ editTarget.document_no }}</template>
            · {{ editTarget.original_file_name }}
          </p>
          <div class="doc-stats">
            <span>{{ $t("views.admin.knowledgeManage.table.words") }} {{ editTarget.char_count }}</span>
            <span>{{ $t("views.admin.knowledgeManage.table.chunks") }} {{ editTarget.chunk_count }}</span>
            <span>
              {{ $t("views.admin.knowledgeManage.stats.vectorized") }}
              {{ editTarget.embedded_count }}/{{ editTarget.chunk_count }}
            </span>
          </div>
          <div v-if="canPublish || canArchive" class="doc-actions">
            <el-button v-if="canPublish" type="success" size="small" :loading="submitting" @click="doPublish(editTarget)">
              {{ editTarget.status === "archived"
                ? $t("views.admin.knowledgeManage.op.restore")
                : $t("views.admin.knowledgeManage.op.publish") }}
            </el-button>
            <el-button v-if="canArchive" type="warning" size="small" :loading="submitting" @click="doArchive(editTarget)">
              {{ $t("views.admin.knowledgeManage.op.archive") }}
            </el-button>
          </div>
        </section>

        <!-- 元数据表单卡 -->
        <section class="edit-card">
          <h4 class="card-heading">{{ $t("views.admin.knowledgeManage.drawer.meta") }}</h4>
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
          <el-button
            type="primary"
            size="small"
            class="save-btn"
            :loading="submitting"
            @click="submitEdit"
          >
            {{ $t("views.admin.knowledgeManage.edit.submit") }}
          </el-button>
        </section>

        <!-- 片段卡片 -->
        <section class="edit-card">
          <div class="card-head">
            <h4 class="card-heading">
              {{ $t("views.admin.knowledgeManage.chunkDrawer.title") }}
            </h4>
            <el-tag size="small" effect="plain">{{ chunks.length }}</el-tag>
          </div>
          <el-skeleton v-if="chunkLoading" :rows="4" animated />
          <p v-else-if="!chunks.length" class="card-tip">
            {{ $t("views.admin.knowledgeManage.chunkDrawer.empty") }}
          </p>
          <ul v-else class="chunk-list">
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
        </section>
      </div>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import * as echarts from "echarts";
import { ElMessage, ElMessageBox, type UploadFile, type UploadUserFile } from "element-plus";
import { Search, Upload, UploadFilled } from "@element-plus/icons-vue";
import ChartCard from "@/components/ChartCard.vue";
import AdminHero from "@/components/admin/AdminHero.vue";
import AdminStat from "@/components/admin/AdminStat.vue";
import { useI18n } from "vue-i18n";
import {
  knowledgeApi,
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

/** 单文档向量化进行中的文档 id（按钮 loading） */
const embeddingId = ref<string | null>(null);

const chunkLoading = ref(false);
const chunks = ref<KnowledgeChunk[]>([]);

/** 抽屉内可执行的状态操作：待发布可发布、已发布可归档 */
/** 待审核可发布；已归档可恢复发布（重新进入学生端检索池）。 */
const canPublish = computed(
  () => editTarget.value?.status === "pending_review" || editTarget.value?.status === "archived"
);
const canArchive = computed(() => editTarget.value?.status === "published");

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

/** 向量状态：片段全部带向量即「已量化」 */
const vectorDone = (row: KnowledgeDocument): boolean =>
  row.chunk_count > 0 && row.embedded_count >= row.chunk_count;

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
      effective_to: uploadRange.value?.[1]
    });
    ElMessage.success(t("views.admin.knowledgeManage.upload.success"));
    uploadVisible.value = false;
    await reload();
  } finally {
    submitting.value = false;
  }
};

const openEdit = async (row: KnowledgeDocument): Promise<void> => {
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
  chunkLoading.value = true;
  chunks.value = [];
  try {
    const result = await knowledgeApi.chunks(row.id);
    chunks.value = result.items;
  } finally {
    chunkLoading.value = false;
  }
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

/** 状态变更后同步抽屉数据；文档被当前筛选/分页排除时直接关闭抽屉。 */
const syncEditTarget = (id: string): void => {
  if (editTarget.value?.id !== id) return;
  const next = documents.value.find((d) => d.id === id) ?? null;
  editTarget.value = next;
  if (!next) editVisible.value = false;
};

const doPublish = async (row: KnowledgeDocument): Promise<void> => {
  const restoring = row.status === "archived";
  if (restoring) {
    await ElMessageBox.confirm(
      t("views.admin.knowledgeManage.confirm.restore"),
      t("views.admin.knowledgeManage.op.restore"),
      { type: "warning" }
    );
  }
  await knowledgeApi.publish(row.id);
  ElMessage.success(
    restoring
      ? t("views.admin.knowledgeManage.op.restored")
      : t("views.admin.knowledgeManage.op.published")
  );
  await Promise.all([loadDocs(), loadStats()]);
  syncEditTarget(row.id);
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
  // 抽屉内状态同步刷新，避免归档后仍显示「归档」按钮
  syncEditTarget(row.id);
};

const doReembed = async (row: KnowledgeDocument): Promise<void> => {
  embeddingId.value = row.id;
  try {
    const result = await knowledgeApi.embedDocument(row.id);
    if (result.embedded > 0) {
      ElMessage.success(t("views.admin.knowledgeManage.op.reembedDone", { n: result.embedded }));
    } else {
      ElMessage.info(t("views.admin.knowledgeManage.op.reembedNone"));
    }
    await Promise.all([loadDocs(), loadStats()]);
    if (editVisible.value && editTarget.value?.id === row.id) {
      const result2 = await knowledgeApi.chunks(row.id);
      chunks.value = result2.items;
    }
  } catch {
    ElMessage.error(t("views.admin.knowledgeManage.op.reembedFailed"));
  } finally {
    embeddingId.value = null;
  }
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
  await loadStats();
  await loadDocs();
});

onBeforeUnmount(() => {
  if (pollTimer) clearTimeout(pollTimer);
  if (searchTimer) clearTimeout(searchTimer);
});
</script>

<style lang="scss" scoped>
/* 分类 chips：横向滚动，多分类时不撑高工具行 */
.hero-cats {
  min-width: 0;
  overflow: hidden;

  .admin-tabs {
    max-width: 100%;
    overflow-x: auto;
    padding-bottom: 3px;

    &::-webkit-scrollbar { height: 3px; }
    &::-webkit-scrollbar-thumb { border-radius: 2px; background: var(--el-border-color); }
  }
}

/* 主体 grid：撑满页头之外的高度 */
.main-grid {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-columns: 3fr 1fr;
  gap: 12px;
}

.table-card {
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 14px 14px 10px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
}
.doc-table { flex: 1; min-height: 0; }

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
.side-cards { display: flex; flex-direction: column; gap: 12px; min-height: 0; overflow-y: auto; }
.side-card {
  padding: 16px 18px;
  background: color-mix(in srgb, var(--el-bg-color) 76%, transparent);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 45%, transparent);
  border-radius: 20px;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.03), 0 18px 40px -28px rgba(16, 24, 40, 0.22);
  backdrop-filter: saturate(180%) blur(18px);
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

/* 编辑抽屉 */
.edit-drawer { display: flex; flex-direction: column; gap: 12px; }
.edit-card {
  padding: 16px 18px;
  background: var(--el-fill-color-lighter);
  border: 1px solid color-mix(in srgb, var(--el-border-color) 60%, transparent);
  border-radius: 14px;
}
.doc-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.doc-head h3 { margin: 0; font-size: 16px; font-weight: 600; line-height: 1.4; }
.doc-stats { display: flex; gap: 14px; margin-top: 8px; font-size: 12px; color: var(--el-text-color-secondary); }
.doc-actions { display: flex; gap: 8px; margin-top: 12px; }
.card-heading { margin: 0 0 8px; font-size: 14px; font-weight: 600; }
.save-btn { margin-top: 4px; width: 100%; }
.card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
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
  .main-grid { grid-template-columns: 1fr; flex: none; }
  .doc-table { min-height: 420px; }
}
</style>
