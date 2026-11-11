-- 0032: 移除「平台绑定学校」体系。
--
-- 平台仅服务科文学院一所学校，无需多校数据模型：
-- - 删除 schools 表及其关联列（documents.school_id / student_profiles.school_id）；
-- - documents 的「同校内容去重」唯一索引改为「同内容去重」（file_hash + version_label）；
-- - student_profiles 的 (school_id, student_no) 唯一约束改为 student_no 唯一（空串占位除外）；
-- - 院校专业库（institutions）为升学目标库，与本绑定体系无关，保留。
--
-- 前置校验：student_profiles.student_no 无重复（演示与注册学号分配规则均保证唯一）。

-- documents：先重建唯一索引再删列（旧唯一索引以 school_id 为首列）
DROP INDEX IF EXISTS uq_documents_school_hash_version;
CREATE UNIQUE INDEX uq_documents_hash_version
    ON documents (file_hash, COALESCE(version_label, ''));

DROP INDEX IF EXISTS idx_documents_scope_publish_created;

ALTER TABLE documents DROP CONSTRAINT documents_school_id_fkey;
ALTER TABLE documents DROP COLUMN school_id;

-- student_profiles：唯一约束从 (school_id, student_no) 改为 student_no 单列（空串占位除外）
ALTER TABLE student_profiles
    DROP CONSTRAINT student_profiles_school_id_student_no_key;
DROP INDEX IF EXISTS idx_student_profiles_school_id;

ALTER TABLE student_profiles DROP CONSTRAINT student_profiles_school_id_fkey;
ALTER TABLE student_profiles DROP COLUMN school_id;

CREATE UNIQUE INDEX uq_student_profiles_student_no
    ON student_profiles (student_no)
    WHERE student_no <> '';

-- 最后删表
DROP TABLE IF EXISTS schools;
