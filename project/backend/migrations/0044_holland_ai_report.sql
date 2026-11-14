-- 霍兰德测评的 AI 深度解读：随测评记录一起保存，避免每次打开页面重复调用模型。
-- 结构由 ai-service `/internal/assessment/report` 产出（profile / strengths / fit_roles / ...）。
ALTER TABLE holland_results
    ADD COLUMN IF NOT EXISTS ai_report jsonb;

COMMENT ON COLUMN holland_results.ai_report IS 'AI 深度解读（jsonb），为空表示尚未生成';
