-- 公司头像：按「公司名」共享一份 logo（同公司下所有职位同步），
-- 由教师端/管理端职位管理上传或填写图片地址；为空时前端回退本地品牌图与首字占位。
ALTER TABLE jobs ADD COLUMN IF NOT EXISTS company_logo text;

COMMENT ON COLUMN jobs.company_logo IS '公司头像地址（/api/v1/company-logos/* 或外链），同公司职位共享';
