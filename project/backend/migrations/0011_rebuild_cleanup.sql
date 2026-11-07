-- 0011_rebuild_cleanup.sql
-- 重构升级第二步：清理被替换的旧业务表，并把 applications/application_events
-- 重建为求职投递语义（旧表是"办事申请"语义，数据为演示数据无保留价值）。
--
-- ⚠️ 依赖约定：本迁移必须与重构后的 backend 代码同一批发布。
-- 旧代码依赖被 DROP 的表，迁移执行前旧容器必须已停止（团队升级即重建容器，天然满足）。

-- ========== 删除被新设计替换的旧表 ==========
-- 办事大厅（新设计不再保留）
DROP TABLE IF EXISTS hall_items CASCADE;
DROP TABLE IF EXISTS hall_categories CASCADE;
-- 待办 → 由 plan_checkins / 前端聚合替代
DROP TABLE IF EXISTS todos CASCADE;
-- 通知公告 → 拆为 articles + notifications(is_read)
DROP TABLE IF EXISTS notice_reads CASCADE;
DROP TABLE IF EXISTS notices CASCADE;
-- 反馈记录 → 并入咨询/通知
DROP TABLE IF EXISTS feedbacks CASCADE;
-- 入库任务 → 由 tasks + documents.processing_status 承担
DROP TABLE IF EXISTS ingestion_jobs CASCADE;
-- 数据字典 → 枚举进代码常量（docs/contract/04-枚举字典.md）
DROP TABLE IF EXISTS dict_items CASCADE;
DROP TABLE IF EXISTS dict_categories CASCADE;
-- 角色 → 已回填进 users.role
DROP TABLE IF EXISTS user_roles CASCADE;
-- 校区 → 知识库已脱离校区概念（0010 已删 documents.campus_id）
DROP TABLE IF EXISTS campuses CASCADE;

-- 旧"办事申请"投递：语义冲突，删除后按求职语义重建
DROP TABLE IF EXISTS application_events CASCADE;
DROP TABLE IF EXISTS applications CASCADE;

-- ========== 求职投递主表（同名重建，uuid 主键对齐全库） ==========
CREATE TABLE applications (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id uuid NOT NULL REFERENCES jobs (id) ON DELETE CASCADE,
    student_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    resume_id uuid NOT NULL REFERENCES resumes (id) ON DELETE RESTRICT,
    status text NOT NULL DEFAULT 'submitted'
        CHECK (status IN ('submitted','screening','interview','offer','accepted','rejected','withdrawn')),
    cover_letter text,
    match_snapshot jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

-- 活跃投递唯一：撤回（withdrawn）后允许重新投递
CREATE UNIQUE INDEX uq_applications_active
    ON applications (job_id, student_id) WHERE status <> 'withdrawn';
CREATE INDEX idx_applications_student ON applications (student_id, created_at DESC);
CREATE INDEX idx_applications_job ON applications (job_id, status);

-- 投递时间线：只追加，事务内与主表状态变更同写
CREATE TABLE application_events (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id uuid NOT NULL REFERENCES applications (id) ON DELETE CASCADE,
    from_status text,
    to_status text NOT NULL,
    operator_id uuid REFERENCES users (id) ON DELETE SET NULL,
    payload jsonb NOT NULL DEFAULT '{}',
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX idx_application_events_app ON application_events (application_id, created_at);

-- 触发器补挂（0010 挂载清单里 applications 尚未重建）
DROP TRIGGER IF EXISTS trg_applications_updated_at ON applications;
CREATE TRIGGER trg_applications_updated_at BEFORE UPDATE ON applications
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ========== 通知类型索引（新语义） ==========
CREATE INDEX IF NOT EXISTS idx_notifications_unread
    ON notifications (user_id, created_at DESC) WHERE is_read = false;
