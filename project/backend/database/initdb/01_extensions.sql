-- 沙箱初始化：仅启用 pgvector 扩展（幂等）；不写入任何业务数据。
CREATE EXTENSION IF NOT EXISTS vector;