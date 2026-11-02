-- 0004_repair_entities.sql
-- B5 校园报修第一批：报修分类 / 报修工单 / 工单事件 三张表。
-- 说明：仅建立结构，不写入任何种子数据（对齐 database.md §9）。
--      工单归属创建者；事件只追加（无 UPDATE/DELETE 路径）；状态受控七值（对齐 api.md §5.3）。
--      外键删除策略：报修侧多为 ON DELETE RESTRICT（保留审计线索）；assignee_id 用 SET NULL。
--      建表顺序：repair_categories → repair_tickets → repair_ticket_events（后表外键引用前表）。

CREATE TABLE IF NOT EXISTS repair_categories (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    -- 分类以学校为主粒度（校区可选，R7；因 CurrentUser.campus_id 恒为 NULL，校区粒度暂不可判定）。
    school_id uuid NOT NULL REFERENCES schools (id) ON DELETE RESTRICT,
    campus_id uuid REFERENCES campuses (id) ON DELETE RESTRICT,
    name text NOT NULL,
    code text,
    enabled boolean NOT NULL DEFAULT true,
    sort_order integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_repair_categories_school_enabled
    ON repair_categories (school_id, enabled, sort_order);
CREATE UNIQUE INDEX IF NOT EXISTS uq_repair_categories_school_name
    ON repair_categories (school_id, name);

-- 工单编号日序列：ticket_no = REP-YYYYMMDD-XXXX（格式 R2 待确认）。
CREATE SEQUENCE IF NOT EXISTS repair_ticket_no_seq;

CREATE TABLE IF NOT EXISTS repair_tickets (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    ticket_no text NOT NULL UNIQUE,
    school_id uuid NOT NULL REFERENCES schools (id) ON DELETE RESTRICT,
    campus_id uuid REFERENCES campuses (id) ON DELETE RESTRICT,
    creator_id uuid NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    category_id uuid NOT NULL REFERENCES repair_categories (id) ON DELETE RESTRICT,
    building text NOT NULL,
    room text NOT NULL,
    location_detail text,
    description text NOT NULL,
    status text NOT NULL DEFAULT 'submitted',
    -- 处理人：本轮不驱动分配（P1），保留列以备后续。
    assignee_id uuid REFERENCES users (id) ON DELETE SET NULL,
    -- 创建幂等键（R3 待确认；本实现按建议引入）。
    client_request_id text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT repair_tickets_status_check CHECK (
        status IN ('submitted', 'accepted', 'processing', 'pending_confirmation', 'completed', 'rejected', 'cancelled')
    ),
    CONSTRAINT repair_tickets_building_len CHECK (char_length(building) BETWEEN 1 AND 200),
    CONSTRAINT repair_tickets_room_len CHECK (char_length(room) BETWEEN 1 AND 200),
    CONSTRAINT repair_tickets_location_detail_len CHECK (location_detail IS NULL OR char_length(location_detail) <= 200),
    CONSTRAINT repair_tickets_description_len CHECK (char_length(description) BETWEEN 1 AND 2000)
);

-- 学生列表路径：按创建者 + 状态 + 时间倒序。
CREATE INDEX IF NOT EXISTS idx_repair_tickets_creator_status_created
    ON repair_tickets (creator_id, status, created_at DESC);
-- 管理员列表路径：按学校/校区范围 + 状态 + 时间倒序。
CREATE INDEX IF NOT EXISTS idx_repair_tickets_scope_status_created
    ON repair_tickets (school_id, campus_id, status, created_at DESC);
-- 幂等键（仅非空值唯一）。
CREATE UNIQUE INDEX IF NOT EXISTS uq_repair_tickets_client_request_id
    ON repair_tickets (client_request_id) WHERE client_request_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS repair_ticket_events (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    ticket_id uuid NOT NULL REFERENCES repair_tickets (id) ON DELETE RESTRICT,
    operator_id uuid NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    -- 创建事件 old_status 为 NULL（工单由无到有）。
    old_status text,
    new_status text NOT NULL,
    remark text,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT repair_ticket_events_old_status_check CHECK (
        old_status IS NULL OR old_status IN ('submitted', 'accepted', 'processing', 'pending_confirmation', 'completed', 'rejected', 'cancelled')
    ),
    CONSTRAINT repair_ticket_events_new_status_check CHECK (
        new_status IN ('submitted', 'accepted', 'processing', 'pending_confirmation', 'completed', 'rejected', 'cancelled')
    )
);

CREATE INDEX IF NOT EXISTS idx_repair_ticket_events_ticket_created
    ON repair_ticket_events (ticket_id, created_at);