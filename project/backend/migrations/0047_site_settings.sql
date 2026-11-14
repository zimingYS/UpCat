-- 站点管理配置（壁纸分配 / 三端菜单 / 页面开关），整份 JSON 存储
CREATE TABLE IF NOT EXISTS site_settings (
    key        TEXT PRIMARY KEY,
    value      JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by UUID NULL
);

INSERT INTO site_settings (key, value) VALUES
    ('wallpapers', '{"login":"","main":""}'),
    ('pages', '{"disabled":[]}')
ON CONFLICT (key) DO NOTHING;
