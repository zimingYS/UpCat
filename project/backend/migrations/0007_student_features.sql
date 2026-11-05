-- 0007_student_features.sql
-- 学生端功能表：办事大厅、申请记录、通知公告、个人通知、待办、对话会话、反馈记录。
-- 约束：本迁移建立结构 + 种子数据（种子用子查询引用 demo school/campus，幂等安全）。

-- ========== 办事大厅 ==========
CREATE TABLE IF NOT EXISTS hall_categories (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id uuid NOT NULL REFERENCES schools(id) ON DELETE CASCADE,
    key text NOT NULL,
    label text NOT NULL,
    sort_order integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (school_id, key)
);

CREATE TABLE IF NOT EXISTS hall_items (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id uuid NOT NULL REFERENCES schools(id) ON DELETE CASCADE,
    category_id uuid NOT NULL REFERENCES hall_categories(id) ON DELETE CASCADE,
    title text NOT NULL,
    description text NOT NULL DEFAULT '',
    icon text NOT NULL DEFAULT 'Document',
    handler_count integer NOT NULL DEFAULT 0,
    is_enabled boolean NOT NULL DEFAULT true,
    sort_order integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_hall_items_school_category ON hall_items (school_id, category_id, is_enabled, sort_order);

-- ========== 申请记录 ==========
CREATE TABLE IF NOT EXISTS applications (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id uuid NOT NULL REFERENCES schools(id) ON DELETE RESTRICT,
    applicant_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    type text NOT NULL,
    title text NOT NULL,
    content text NOT NULL DEFAULT '',
    status text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','processing','wait_confirm','done','cancelled')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_applications_applicant_status ON applications (applicant_id, status, created_at DESC);

CREATE TABLE IF NOT EXISTS application_events (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id uuid NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    operator_id uuid NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    action text NOT NULL,
    remark text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_application_events_app ON application_events (application_id, created_at);

-- ========== 通知公告 ==========
CREATE TABLE IF NOT EXISTS notices (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    school_id uuid NOT NULL REFERENCES schools(id) ON DELETE CASCADE,
    title text NOT NULL,
    publisher text NOT NULL,
    content text NOT NULL DEFAULT '',
    status text NOT NULL DEFAULT 'draft' CHECK (status IN ('active','expired','draft')),
    valid_from date,
    valid_to date,
    published_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_notices_school_status ON notices (school_id, status, created_at DESC);

CREATE TABLE IF NOT EXISTS notice_reads (
    notice_id uuid NOT NULL REFERENCES notices(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    read_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (notice_id, user_id)
);

-- ========== 个人通知 ==========
CREATE TABLE IF NOT EXISTS notifications (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    type text NOT NULL CHECK (type IN ('repair','workflow','announcement','schedule','system')),
    title text NOT NULL,
    content text NOT NULL DEFAULT '',
    is_read boolean NOT NULL DEFAULT false,
    link text,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_notifications_user_created ON notifications (user_id, created_at DESC);

-- ========== 待办 ==========
CREATE TABLE IF NOT EXISTS todos (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title text NOT NULL,
    source text NOT NULL DEFAULT 'manual' CHECK (source IN ('checklist','manual')),
    deadline date NOT NULL,
    status text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','done')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_todos_user_status ON todos (user_id, status, deadline);

-- ========== 对话会话 ==========
CREATE TABLE IF NOT EXISTS chat_sessions (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title text NOT NULL,
    message_count integer NOT NULL DEFAULT 0,
    last_time timestamptz NOT NULL DEFAULT now(),
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_chat_sessions_user ON chat_sessions (user_id, last_time DESC);

-- ========== 反馈记录 ==========
CREATE TABLE IF NOT EXISTS feedbacks (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    question text NOT NULL,
    rating text NOT NULL,
    remark text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_feedbacks_user ON feedbacks (user_id, created_at DESC);

-- ========== 种子数据（幂等，引用 demo school） ==========
-- 办事大厅分类
INSERT INTO hall_categories (school_id, key, label, sort_order)
SELECT s.id, 'student_affairs', '学生事务', 1
FROM schools s
WHERE NOT EXISTS (SELECT 1 FROM hall_categories hc WHERE hc.school_id = s.id AND hc.key = 'student_affairs')
LIMIT 1;

INSERT INTO hall_categories (school_id, key, label, sort_order)
SELECT s.id, 'academic', '教务教学', 2
FROM schools s
WHERE NOT EXISTS (SELECT 1 FROM hall_categories hc WHERE hc.school_id = s.id AND hc.key = 'academic')
LIMIT 1;

INSERT INTO hall_categories (school_id, key, label, sort_order)
SELECT s.id, 'logistics', '后勤服务', 3
FROM schools s
WHERE NOT EXISTS (SELECT 1 FROM hall_categories hc WHERE hc.school_id = s.id AND hc.key = 'logistics')
LIMIT 1;

-- 办事大厅事项
INSERT INTO hall_items (school_id, category_id, title, description, icon, handler_count, sort_order)
SELECT s.id, hc.id, '请假申请', '在线提交请假申请，自动流转至辅导员审批', 'Calendar', 156, 1
FROM schools s JOIN hall_categories hc ON hc.school_id = s.id AND hc.key = 'student_affairs'
WHERE NOT EXISTS (SELECT 1 FROM hall_items hi WHERE hi.title = '请假申请' AND hi.school_id = s.id)
LIMIT 1;

INSERT INTO hall_items (school_id, category_id, title, description, icon, handler_count, sort_order)
SELECT s.id, hc.id, '奖学金申请', '申请各类奖学金，上传证明材料', 'Trophy', 89, 2
FROM schools s JOIN hall_categories hc ON hc.school_id = s.id AND hc.key = 'student_affairs'
WHERE NOT EXISTS (SELECT 1 FROM hall_items hi WHERE hi.title = '奖学金申请' AND hi.school_id = s.id)
LIMIT 1;

INSERT INTO hall_items (school_id, category_id, title, description, icon, handler_count, sort_order)
SELECT s.id, hc.id, '成绩查询', '查询本学期成绩及历年成绩单', 'Document', 432, 1
FROM schools s JOIN hall_categories hc ON hc.school_id = s.id AND hc.key = 'academic'
WHERE NOT EXISTS (SELECT 1 FROM hall_items hi WHERE hi.title = '成绩查询' AND hi.school_id = s.id)
LIMIT 1;

INSERT INTO hall_items (school_id, category_id, title, description, icon, handler_count, sort_order)
SELECT s.id, hc.id, '选课办理', '在线选课、退课', 'EditPen', 267, 2
FROM schools s JOIN hall_categories hc ON hc.school_id = s.id AND hc.key = 'academic'
WHERE NOT EXISTS (SELECT 1 FROM hall_items hi WHERE hi.title = '选课办理' AND hi.school_id = s.id)
LIMIT 1;

INSERT INTO hall_items (school_id, category_id, title, description, icon, handler_count, sort_order)
SELECT s.id, hc.id, '报修申请', '在线提交报修工单', 'Tools', 178, 1
FROM schools s JOIN hall_categories hc ON hc.school_id = s.id AND hc.key = 'logistics'
WHERE NOT EXISTS (SELECT 1 FROM hall_items hi WHERE hi.title = '报修申请' AND hi.school_id = s.id)
LIMIT 1;

-- 通知公告
INSERT INTO notices (school_id, title, publisher, content, status, valid_from, valid_to, published_at)
SELECT s.id, '关于2024年秋季学期开学安排的通知', '教务处', '各位同学：2024年秋季学期将于9月2日正式上课，请提前做好开学准备。', 'active', '2024-08-25', '2024-09-30', now()
FROM schools s
WHERE NOT EXISTS (SELECT 1 FROM notices n WHERE n.title = '关于2024年秋季学期开学安排的通知' AND n.school_id = s.id)
LIMIT 1;

INSERT INTO notices (school_id, title, publisher, content, status, valid_from, valid_to, published_at)
SELECT s.id, '关于奖学金评定工作的通知', '学生处', '本学期奖学金评定工作即将开始，请各学院做好推荐工作。', 'active', '2024-09-10', '2024-10-31', now()
FROM schools s
WHERE NOT EXISTS (SELECT 1 FROM notices n WHERE n.title = '关于奖学金评定工作的通知' AND n.school_id = s.id)
LIMIT 1;

INSERT INTO notices (school_id, title, publisher, content, status, valid_from, valid_to, published_at)
SELECT s.id, '关于宿舍安全检查的通知', '后勤处', '定于本周进行宿舍安全检查，请同学们配合。', 'active', '2024-09-15', '2024-09-25', now()
FROM schools s
WHERE NOT EXISTS (SELECT 1 FROM notices n WHERE n.title = '关于宿舍安全检查的通知' AND n.school_id = s.id)
LIMIT 1;

INSERT INTO notices (school_id, title, publisher, content, status, valid_from, valid_to, published_at)
SELECT s.id, '关于期末考试安排的通知', '教务处', '期末考试安排已发布，请同学们查看考试时间表。', 'expired', '2024-12-20', '2025-01-17', now()
FROM schools s
WHERE NOT EXISTS (SELECT 1 FROM notices n WHERE n.title = '关于期末考试安排的通知' AND n.school_id = s.id)
LIMIT 1;