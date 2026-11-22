-- 霍兰德测评量表题目落库：24 题（RIASEC 六维 × 4 题）。
--
-- 背景：题目原先只散落在前端文案里，演示被问「题目哪来」时无从展示。
-- 落库后量表成为可查资产：GET /me/holland/scale 下发题目与计分规则，
-- 提交测评时服务端按本表权威计分（不再信任客户端分数）。
--
-- 幂等：主键为题目编号，重跑以 ON CONFLICT DO NOTHING 跳过。
-- 题面文案为中文基准，前端按 i18n key（views.portal.assessment.q.<item_key>）渲染译文、缺译回落本文。

CREATE TABLE IF NOT EXISTS holland_scale_items (
    item_key text PRIMARY KEY,
    dimension text NOT NULL CHECK (dimension IN ('R', 'I', 'A', 'S', 'E', 'C')),
    wording text NOT NULL,
    sort_order integer NOT NULL
);

COMMENT ON TABLE holland_scale_items IS '霍兰德量表题目（RIASEC 六维 × 4 题 = 24 题）';
COMMENT ON COLUMN holland_scale_items.item_key IS '题目编号（R1~C4），前端 i18n 键与作答键均用此值';
COMMENT ON COLUMN holland_scale_items.dimension IS '所属 RIASEC 维度';
COMMENT ON COLUMN holland_scale_items.wording IS '题面（中文基准文案）';
COMMENT ON COLUMN holland_scale_items.sort_order IS '展示顺序（按 R→I→A→S→E→C 维内题序）';

INSERT INTO holland_scale_items (item_key, dimension, wording, sort_order) VALUES
    ('R1', 'R', '动手拆装或修理东西，研究机械、电子设备如何运转', 1),
    ('R2', 'R', '进行户外活动或体力型运动，而不是长时间坐着', 2),
    ('R3', 'R', '装配或调试设备时，愿意反复试到能正常运行为止', 3),
    ('R4', 'R', '喜欢用工具、仪器完成具体的活儿，而不是只讨论方案', 4),
    ('I1', 'I', '钻研一个难题直到彻底弄懂它的原理', 5),
    ('I2', 'I', '阅读科普文章或做实验，验证自己的想法', 6),
    ('I3', 'I', '从数据里找规律，用证据说明一个结论，会让你很有成就感', 7),
    ('I4', 'I', '遇到没有标准答案的问题，愿意自己查资料、设计方案', 8),
    ('A1', 'A', '画画、写作、演奏乐器等自由创作', 9),
    ('A2', 'A', '用与众不同的方式表达想法，不喜欢按部就班', 10),
    ('A3', 'A', '喜欢设计排版、配色或剪辑视频这类有美感的东西', 11),
    ('A4', 'A', '想到新颖的点子会兴奋，愿意把它做出来给人看', 12),
    ('S1', 'S', '倾听朋友的烦恼并帮忙出主意', 13),
    ('S2', 'S', '参加志愿服务、社团活动，帮助他人', 14),
    ('S3', 'S', '给同学讲解知识点，看到对方弄懂会很有成就感', 15),
    ('S4', 'S', '在团队里愿意照顾大家的情绪，协调分歧', 16),
    ('E1', 'E', '组织一场活动或带领小组完成任务', 17),
    ('E2', 'E', '说服别人接受你的观点或推销一个想法', 18),
    ('E3', 'E', '喜欢争取资源，推动一件事从想法变成落地', 19),
    ('E4', 'E', '愿意在公开场合表达观点，影响别人的决定', 20),
    ('C1', 'C', '把数据、表格整理得井井有条', 21),
    ('C2', 'C', '按明确的规则和流程把事情做准确', 22),
    ('C3', 'C', '喜欢把复杂任务拆成清单，按顺序逐个完成', 23),
    ('C4', 'C', '做事之前习惯先确认规范和细节，避免出错', 24)
ON CONFLICT (item_key) DO NOTHING;
