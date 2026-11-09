/**
 * 知识库（RAG 语料）API —— 对接 Rust 后端 /api/v1/admin/documents*
 *
 * 设计要点：
 * - 语料是"文档 → 片段（chunk）→ 向量"三级结构，管理端只面向文档；
 * - 上传后由后台 worker 解析/切分/向量化，前端轮询列表看状态；
 * - 检索测试走 /admin/documents/search：配置 Embedding 时走向量，否则关键词兜底。
 */
import { request } from "@/utils/request.ts";

/** 对外六值状态（由 processing_status + publish_status 映射） */
export type DocumentStatus = "uploaded" | "processing" | "pending_review" | "published" | "failed" | "archived";

/** 后台入库任务（tasks 表 type=knowledge_ingest） */
export interface IngestionJob {
  id: string;
  status: "queued" | "processing" | "succeeded" | "failed";
  stage: "parsing" | "chunking" | "embedding" | "finalizing" | null;
  attempts: number;
  max_attempts: number;
  error_code: string | null;
  error_message: string | null;
  started_at: string | null;
  finished_at: string | null;
}

/** 文档（列表项 = 文档字段扁平 + job） */
export interface KnowledgeDocument {
  id: string;
  title: string;
  /** 分类 slug：general / resume / employ / postgrad / interview / abroad */
  category: string;
  /** upload（上传）/ article（文章同步） */
  source_type: string;
  document_no: string | null;
  issuing_authority: string;
  school_id: string;
  version_label: string | null;
  status: DocumentStatus;
  chunk_count: number;
  char_count: number;
  embedded_count: number;
  original_file_name: string;
  file_type: string;
  file_size: number;
  effective_from: string | null;
  effective_to: string | null;
  created_at: string;
  published_at: string | null;
  archived_at: string | null;
  job?: IngestionJob | null;
}

/** 文档片段 */
export interface KnowledgeChunk {
  id: string;
  chunk_index: number;
  heading_path: string | null;
  article_no: string | null;
  page_no: number | null;
  excerpt: string;
  embedding_model: string | null;
  embedding_dimensions: number | null;
}

/** 分类计数 */
export interface CategoryCount {
  category: string;
  total: number;
  published: number;
}

/** 看板统计 */
export interface KnowledgeStats {
  total: number;
  published: number;
  pending_review: number;
  processing: number;
  failed: number;
  archived: number;
  chunk_total: number;
  embedded_chunk_total: number;
  /** 存在向量（true 时检索走向量） */
  vector_ready: boolean;
  /** 是否配置了 Embedding 服务 */
  embedding_configured: boolean;
  embedding_model: string;
  by_category: CategoryCount[];
}

/** 检索命中 */
export interface RetrievalHit {
  chunk_id: string;
  document_id: string;
  document_title: string;
  category: string;
  source_type: string;
  heading_path: string | null;
  excerpt: string;
  score: number;
}

/** 检索结果 */
export interface RetrievalResult {
  mode: "vector" | "keyword" | "hybrid";
  took_ms: number;
  vector_ready: boolean;
  hits: RetrievalHit[];
}

/** 列表查询参数 */
export interface KnowledgeListParams {
  status?: string;
  category?: string;
  keyword?: string;
  page?: number;
  page_size?: number;
}

/** 列表返回 */
export interface KnowledgeListResult {
  items: KnowledgeDocument[];
  page: number;
  page_size: number;
  total: number;
}

/** 上传参数（文件 + 元数据） */
export interface UploadDocumentInput {
  file: File;
  title: string;
  category: string;
  issuing_authority: string;
  document_no?: string;
  version_label?: string;
  effective_from?: string;
  effective_to?: string;
  school_id: string;
}

/** 元数据更新参数 */
export interface UpdateDocumentInput {
  title: string;
  category: string;
  issuing_authority: string;
  document_no?: string | null;
  version_label?: string | null;
  effective_from?: string | null;
  effective_to?: string | null;
}

export const knowledgeApi = {
  /** 文档列表（分页 + 状态/分类/关键词过滤） */
  list: (params: KnowledgeListParams) =>
    request<KnowledgeListResult>({ url: "/admin/documents", method: "get", params }),

  /** 看板统计（分类分布、向量覆盖） */
  stats: () => request<KnowledgeStats>({ url: "/admin/documents/stats", method: "get" }),

  /** 文档详情 */
  detail: (id: string) =>
    request<{ document: KnowledgeDocument; job: IngestionJob | null }>({
      url: `/admin/documents/${id}`,
      method: "get"
    }),

  /** 文档片段（切分结果，用于人工校验） */
  chunks: (id: string) =>
    request<{ items: KnowledgeChunk[]; total: number }>({
      url: `/admin/documents/${id}/chunks`,
      method: "get"
    }),

  /** 上传语料（multipart，后端自动排队入库） */
  upload: (input: UploadDocumentInput) => {
    const form = new FormData();
    form.append("file", input.file);
    form.append("school_id", input.school_id);
    form.append("title", input.title);
    form.append("category", input.category);
    form.append("issuing_authority", input.issuing_authority);
    if (input.document_no) form.append("document_no", input.document_no);
    if (input.version_label) form.append("version_label", input.version_label);
    if (input.effective_from) form.append("effective_from", input.effective_from);
    if (input.effective_to) form.append("effective_to", input.effective_to);
    return request<{ document_id: string; ingestion_job_id: string; status: string; document_status: string }>({
      url: "/admin/documents",
      method: "post",
      data: form
      // 不手动设置 Content-Type：交给浏览器/axios 生成带 boundary 的 multipart 头
    });
  },

  /** 更新描述字段（不改文件与片段） */
  update: (id: string, data: UpdateDocumentInput) =>
    request<{ document: KnowledgeDocument; job: IngestionJob | null }>({
      url: `/admin/documents/${id}`,
      method: "put",
      data
    }),

  /** 删除（已发布需先归档） */
  remove: (id: string) => request<{ deleted: boolean }>({ url: `/admin/documents/${id}`, method: "delete" }),

  /** 重新入库（重新解析 / 补向量） */
  reprocess: (id: string) =>
    request<{ document_id: string; ingestion_job_id: string; status: string }>({
      url: `/admin/documents/${id}/reprocess`,
      method: "post"
    }),

  /** 发布（进入学生端 RAG 语料池） */
  publish: (id: string) =>
    request<{ id: string; status: string }>({ url: `/admin/documents/${id}/publish`, method: "post" }),

  /** 归档（从语料池撤下） */
  archive: (id: string) =>
    request<{ id: string; status: string }>({ url: `/admin/documents/${id}/archive`, method: "post" }),

  /** 检索测试 */
  search: (payload: { query: string; limit?: number; categories?: string[]; include_unpublished?: boolean }) =>
    request<RetrievalResult>({ url: "/admin/documents/search", method: "post", data: payload }),

  /**
   * 给存量片段补向量：只写 embedding，不重切分、不改文档状态，
   * 因此已发布语料也能直接补（「重新入库」要求先归档）。
   */
  backfillEmbeddings: () =>
    request<BackfillResult>({ url: "/admin/documents/embeddings/backfill", method: "post" })
};

/** 向量回填结果 */
export interface BackfillResult {
  scanned: number;
  embedded: number;
  failed: number;
  /** > 0 说明还有遗留，可再执行一次 */
  remaining: number;
  model: string;
  dimensions: number;
}

/** 学校列表（上传语料需绑定 school_id；当前仅一所学校，取第一所即可） */
export const listSchools = () =>
  request<{ items: Array<{ id: string; name: string }> }>({ url: "/schools", method: "get" });
