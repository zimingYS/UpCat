-- 院校库管理改造（对照设计稿）：
-- 1) 分数线行增加「录取人数」与「备注」（备注可记海外 GPA / 语言要求）；
-- 2) 报录比由前端按 报名/录取 实时计算，无需入库。
ALTER TABLE admission_records ADD COLUMN IF NOT EXISTS admitted_count INTEGER;
ALTER TABLE admission_records ADD COLUMN IF NOT EXISTS note TEXT;
