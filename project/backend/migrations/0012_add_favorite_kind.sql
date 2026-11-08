-- 0012_add_favorite_kind.sql
-- 院校库收藏：study_targets.kind 增加 'favorite'（学生收藏院校）。
-- 业务语义：kind='favorite' 表示普通收藏；kaoyan/baoyan/liuxue 仍表示升学目标。

ALTER TABLE study_targets DROP CONSTRAINT IF EXISTS study_targets_kind_check;
ALTER TABLE study_targets ADD CONSTRAINT study_targets_kind_check
    CHECK (kind IN ('kaoyan', 'baoyan', 'liuxue', 'job', 'favorite'));
