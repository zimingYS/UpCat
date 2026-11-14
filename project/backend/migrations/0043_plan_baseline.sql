-- 0043_plan_baseline.sql
-- 升学规划的「学生水平基准」：冲/稳/保分层从「院校库位次三分位」改为
-- 「目标院校位次 vs 我的位次」比较，需要一处地方记住"我的水平"。
--
-- 两个字段的关系：
-- - baseline_score：最近一次填写的模考分（或学生手填的预估分），用于展示与推算；
-- - baseline_rank：学生手填的预估位次，优先级高于按分数推算的结果；
--   为 NULL 时由服务端用 `admission_records` 的「分数 → 位次」曲线插值估算。
--
-- 两者都为 NULL 时视为未设置基准，前端回退到旧的三分位粗分并在界面上标注。

ALTER TABLE student_profiles
    ADD COLUMN IF NOT EXISTS baseline_score integer,
    ADD COLUMN IF NOT EXISTS baseline_rank integer;

COMMENT ON COLUMN student_profiles.baseline_score IS '升学规划基准：模考/预估分数（0-500）';
COMMENT ON COLUMN student_profiles.baseline_rank IS '升学规划基准：预估位次（手填优先，空则按分数插值）';
