-- 0008_seed_demo_data.sql
-- 为所有空表填充演示数据（users/user_roles 已有数据，不修改）。
-- 幂等：使用 ON CONFLICT DO NOTHING 或 WHERE NOT EXISTS 保护。

-- ============================================================
-- 常量（从现有数据解析，避免硬编码新 UUID）
-- ============================================================
-- school_id:  ae365c4e-093d-4dda-b92f-13047c53662e
-- campus_id:  a1763df8-d6f4-4d97-b0a5-00ae8ab6819c
-- student:    81c943c2-08ea-405a-8504-962487f644d4
-- service_ad: d05d7202-812b-4631-ac69-c4d3e9912949
-- knowledge:  62e707d8-7a05-4bed-8609-330127c958a9
-- system_ad:  c537f94f-8d19-45fb-8a7a-ec32d1d2c998

-- ============================================================
-- 1. 补全 student_profiles 空字段
-- ============================================================
UPDATE student_profiles
SET college  = '计算机学院',
    major    = '软件工程',
    grade    = '2024',
    class_name = '软工2401班'
WHERE user_id = '81c943c2-08ea-405a-8504-962487f644d4'
  AND college IS NULL;

-- ============================================================
-- 2. documents + document_chunks + ingestion_jobs
--    regulation API 复用 documents 表，publish_status 映射：
--    published→effective, archived→repealed, pending_review→draft
-- ============================================================
INSERT INTO documents (id, school_id, campus_id, title, document_no, issuing_authority,
    version_label, original_file_name, storage_key, file_hash, mime_type, file_ext,
    size_bytes, processing_status, publish_status, effective_from, effective_to,
    uploaded_by, published_by, published_at)
VALUES
    ('a1000001-0000-0000-0000-000000000001',
     'ae365c4e-093d-4dda-b92f-13047c53662e', NULL,
     '学生手册（2024版）', 'XSC-2024-001', '学生处',
     '2024版', 'student_handbook_2024.md', 'docs/student_handbook_2024.md',
     'a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2',
     'text/markdown', 'md', 51200, 'succeeded', 'published',
     '2024-09-01', NULL,
     '62e707d8-7a05-4bed-8609-330127c958a9',
     '62e707d8-7a05-4bed-8609-330127c958a9', now()),
    ('a1000002-0000-0000-0000-000000000002',
     'ae365c4e-093d-4dda-b92f-13047c53662e', NULL,
     '学生宿舍管理规定', 'HQC-2023-008', '后勤管理处',
     '修订版', 'dorm_rules_2023.md', 'docs/dorm_rules_2023.md',
     'b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3',
     'text/markdown', 'md', 38400, 'succeeded', 'published',
     '2023-09-01', NULL,
     '62e707d8-7a05-4bed-8609-330127c958a9',
     '62e707d8-7a05-4bed-8609-330127c958a9', now()),
    ('a1000003-0000-0000-0000-000000000003',
     'ae365c4e-093d-4dda-b92f-13047c53662e', NULL,
     '考试管理办法（旧版）', 'JWC-2019-015', '教务处',
     '2019版', 'exam_rules_2019.md', 'docs/exam_rules_2019.md',
     'c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4',
     'text/markdown', 'md', 25600, 'succeeded', 'archived',
     '2019-09-01', '2024-08-31',
     '62e707d8-7a05-4bed-8609-330127c958a9',
     '62e707d8-7a05-4bed-8609-330127c958a9', '2024-08-31'),
    ('a1000004-0000-0000-0000-000000000004',
     'ae365c4e-093d-4dda-b92f-13047c53662e', NULL,
     '奖学金评定管理办法（草案）', 'XSC-2024-012', '学生处',
     NULL, 'scholarship_draft_2024.md', 'docs/scholarship_draft_2024.md',
     'd4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5',
     'text/markdown', 'md', 18900, 'succeeded', 'pending_review',
     NULL, NULL,
     '62e707d8-7a05-4bed-8609-330127c958a9', NULL, NULL)
ON CONFLICT (id) DO NOTHING;

-- document_chunks：为每个文档创建 2-3 个分块（无 embedding，符合约束）
INSERT INTO document_chunks (id, document_id, chunk_index, content, heading_path, page_no)
VALUES
    ('c1000001-0000-0000-0000-000000000001', 'a1000001-0000-0000-0000-000000000001', 0,
     '第一章 总则。第一条 为规范学生管理，保障学生合法权益，根据教育法、高等教育法制定本手册。第二条 本手册适用于本校全体在籍学生。',
     '第一章 总则', 1),
    ('c1000002-0000-0000-0000-000000000002', 'a1000001-0000-0000-0000-000000000001', 1,
     '第二章 学籍管理。第三条 学生应当在学校规定年限内完成学业。第四条 学生休学、保留学籍、退学等按学校相关规定办理。',
     '第二章 学籍管理', 2),
    ('c1000003-0000-0000-0000-000000000003', 'a1000002-0000-0000-0000-000000000002', 0,
     '第一章 住宿申请与分配。第一条 学生住宿由后勤管理处统一安排。第二条 学生应当在每学期开学前办理住宿登记手续。',
     '第一章 住宿申请与分配', 1),
    ('c1000004-0000-0000-0000-000000000004', 'a1000002-0000-0000-0000-000000000002', 1,
     '第二章 宿舍日常管理。第三条 宿舍开放时间为每日6:00-23:00。第四条 严禁在宿舍内使用大功率电器。',
     '第二章 宿舍日常管理', 2),
    ('c1000005-0000-0000-0000-000000000005', 'a1000003-0000-0000-0000-000000000003', 0,
     '第一章 考试组织。第一条 考试由教务处统一组织安排。第二条 学生应当持有效证件参加考试。',
     '第一章 考试组织', 1),
    ('c1000006-0000-0000-0000-000000000006', 'a1000004-0000-0000-0000-000000000004', 0,
     '第一章 总则。第一条 为激励学生勤奋学习，根据国家有关规定制定本办法。第二条 本办法适用于本校全日制本科学生。',
     '第一章 总则', 1)
ON CONFLICT (id) DO NOTHING;

-- ingestion_jobs：为已发布的文档创建成功的入库任务
INSERT INTO ingestion_jobs (document_id, status, stage, attempts, max_attempts, started_at, finished_at)
VALUES
    ('a1000001-0000-0000-0000-000000000001', 'succeeded', 'finalizing', 1, 3, now() - interval '1 hour', now() - interval '59 minutes'),
    ('a1000002-0000-0000-0000-000000000002', 'succeeded', 'finalizing', 1, 3, now() - interval '2 hours', now() - interval '119 minutes'),
    ('a1000003-0000-0000-0000-000000000003', 'succeeded', 'finalizing', 1, 3, now() - interval '3 hours', now() - interval '179 minutes')
ON CONFLICT DO NOTHING;

-- ============================================================
-- 3. applications + application_events
-- ============================================================
INSERT INTO applications (id, school_id, applicant_id, type, title, content, status)
VALUES
    ('b1000001-0000-0000-0000-000000000001',
     'ae365c4e-093d-4dda-b92f-13047c53662e',
     '81c943c2-08ea-405a-8504-962487f644d4',
     'leave', '请假申请（病假）', '因感冒发烧请假3天，附医院诊断证明。', 'processing'),
    ('b1000002-0000-0000-0000-000000000002',
     'ae365c4e-093d-4dda-b92f-13047c53662e',
     '81c943c2-08ea-405a-8504-962487f644d4',
     'scholarship', '奖学金申请（一等）', '申请2024-2025学年一等奖学金，GPA 3.8。', 'wait_confirm'),
    ('b1000003-0000-0000-0000-000000000003',
     'ae365c4e-093d-4dda-b92f-13047c53662e',
     '81c943c2-08ea-405a-8504-962487f644d4',
     'grade_review', '成绩复查申请', '申请复查《高等数学》期末成绩。', 'done'),
    ('b1000004-0000-0000-0000-000000000004',
     'ae365c4e-093d-4dda-b92f-13047c53662e',
     '81c943c2-08ea-405a-8504-962487f644d4',
     'leave', '请假申请（事假）', '因家中有事请假1天。', 'cancelled')
ON CONFLICT (id) DO NOTHING;

-- application_events
INSERT INTO application_events (application_id, operator_id, action, remark)
VALUES
    ('b1000001-0000-0000-0000-000000000001', '81c943c2-08ea-405a-8504-962487f644d4', 'submit', '学生提交请假申请'),
    ('b1000001-0000-0000-0000-000000000001', 'd05d7202-812b-4631-ac69-c4d3e9912949', 'process', '辅导员审核通过，转交教务处'),
    ('b1000002-0000-0000-0000-000000000002', '81c943c2-08ea-405a-8504-962487f644d4', 'submit', '学生提交奖学金申请'),
    ('b1000002-0000-0000-0000-000000000002', 'd05d7202-812b-4631-ac69-c4d3e9912949', 'process', '学院初审通过，等待学校终审'),
    ('b1000003-0000-0000-0000-000000000003', '81c943c2-08ea-405a-8504-962487f644d4', 'submit', '学生提交成绩复查申请'),
    ('b1000003-0000-0000-0000-000000000003', 'd05d7202-812b-4631-ac69-c4d3e9912949', 'complete', '复查完成，成绩无误'),
    ('b1000004-0000-0000-0000-000000000004', '81c943c2-08ea-405a-8504-962487f644d4', 'submit', '学生提交请假申请'),
    ('b1000004-0000-0000-0000-000000000004', '81c943c2-08ea-405a-8504-962487f644d4', 'cancel', '学生撤销申请')
ON CONFLICT DO NOTHING;

-- ============================================================
-- 4. chat_sessions
-- ============================================================
INSERT INTO chat_sessions (id, user_id, title, message_count, last_time)
VALUES
    ('d1000001-0000-0000-0000-000000000001',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '关于请假流程的咨询', 4, now() - interval '2 hours'),
    ('d1000002-0000-0000-0000-000000000002',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '宿舍报修怎么操作', 6, now() - interval '1 day'),
    ('d1000003-0000-0000-0000-000000000003',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '奖学金申请条件咨询', 2, now() - interval '3 days')
ON CONFLICT (id) DO NOTHING;

-- ============================================================
-- 5. feedbacks
-- ============================================================
INSERT INTO feedbacks (id, user_id, question, rating, remark)
VALUES
    ('e1000001-0000-0000-0000-000000000001',
     '81c943c2-08ea-405a-8504-962487f644d4',
     'AI 助手回答是否准确？', 'satisfied', '回答很详细，帮我解决了请假流程的疑问。'),
    ('e1000002-0000-0000-0000-000000000002',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '页面加载速度如何？', 'neutral', '整体还可以，偶尔有点慢。'),
    ('e1000003-0000-0000-0000-000000000003',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '报修功能是否好用？', 'satisfied', '提交报修很方便，希望能增加图片上传功能。')
ON CONFLICT (id) DO NOTHING;

-- ============================================================
-- 6. notifications
-- ============================================================
INSERT INTO notifications (id, user_id, type, title, content, is_read, link)
VALUES
    ('f1000001-0000-0000-0000-000000000001',
     '81c943c2-08ea-405a-8504-962487f644d4',
     'repair', '报修工单已受理', '您的报修工单（编号：WT20241101001）已被受理，维修师傅将在24小时内联系您。',
     false, '/repair'),
    ('f1000002-0000-0000-0000-000000000002',
     '81c943c2-08ea-405a-8504-962487f644d4',
     'workflow', '请假申请已通过', '您的请假申请已通过审批，请假时间：11月5日-11月7日。',
     false, '/mine'),
    ('f1000003-0000-0000-0000-000000000003',
     '81c943c2-08ea-405a-8504-962487f644d4',
     'announcement', '期末考试安排已发布', '教务处已发布期末考试安排，请及时查看。',
     true, '/notice'),
    ('f1000004-0000-0000-0000-000000000004',
     '81c943c2-08ea-405a-8504-962487f644d4',
     'system', '系统维护通知', '系统将于本周六凌晨2:00-4:00进行维护，届时将无法访问。',
     true, NULL)
ON CONFLICT (id) DO NOTHING;

-- ============================================================
-- 7. todos
-- ============================================================
INSERT INTO todos (id, user_id, title, source, deadline, status)
VALUES
    ('10000001-0000-0000-0000-000000000001',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '提交奖学金申请材料', 'checklist', '2026-11-10', 'pending'),
    ('10000002-0000-0000-0000-000000000002',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '完成期末选课', 'checklist', '2026-11-15', 'pending'),
    ('10000003-0000-0000-0000-000000000003',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '填写教学评价问卷', 'checklist', '2026-11-08', 'done'),
    ('10000004-0000-0000-0000-000000000004',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '体检预约', 'manual', '2026-11-20', 'pending')
ON CONFLICT (id) DO NOTHING;

-- ============================================================
-- 8. notice_reads（标记学生已读前2条通知）
-- ============================================================
INSERT INTO notice_reads (notice_id, user_id, read_at)
VALUES
    ('6eefed02-face-4e8c-a26b-856f644726b5', '81c943c2-08ea-405a-8504-962487f644d4', now() - interval '1 hour'),
    ('4e05ecdf-03d6-4910-930d-241ddf38e246', '81c943c2-08ea-405a-8504-962487f644d4', now() - interval '2 hours')
ON CONFLICT (notice_id, user_id) DO NOTHING;

-- ============================================================
-- 9. audit_logs
-- ============================================================
INSERT INTO audit_logs (actor_id, action, resource_type, resource_id, metadata, request_id)
VALUES
    ('62e707d8-7a05-4bed-8609-330127c958a9', 'publish', 'document',
     'a1000001-0000-0000-0000-000000000001',
     '{"title": "学生手册（2024版）"}'::jsonb, 'req_demo_001'),
    ('62e707d8-7a05-4bed-8609-330127c958a9', 'publish', 'document',
     'a1000002-0000-0000-0000-000000000002',
     '{"title": "学生宿舍管理规定"}'::jsonb, 'req_demo_002'),
    ('d05d7202-812b-4631-ac69-c4d3e9912949', 'process', 'repair_ticket',
     '00000000-0000-0000-0000-000000000000',
     '{"action": "accept_ticket"}'::jsonb, 'req_demo_003'),
    ('c537f94f-8d19-45fb-8a7a-ec32d1d2c998', 'create_user', 'user',
     '81c943c2-08ea-405a-8504-962487f644d4',
     '{"username": "student", "role": "student"}'::jsonb, 'req_demo_004')
ON CONFLICT DO NOTHING;