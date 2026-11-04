-- 沙箱初始化：仅启用 pgvector 扩展（幂等）；不写入任何业务数据。
-- pgvector 装入独立 schema vector，避免其 100+ 函数污染 public；
-- 同步将 vector 加入库级 search_path，业务 SQL 无需写 schema 前缀即可用 vector 类型与 <=> 操作符。
CREATE SCHEMA IF NOT EXISTS vector;
CREATE EXTENSION IF NOT EXISTS vector SCHEMA vector;
ALTER DATABASE campuslife SET search_path TO "$user", public, vector;
