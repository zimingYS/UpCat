-- 院校库真实校徽落库
--
-- 35 所院校的官方校徽已随前端静态资源发布（frontend/public/school-logos/*），
-- 这里把 institutions.logo_url 指到对应文件；前端列表 / 详情 / 管理端编辑卡统一渲染。
-- 幂等：重复执行只会覆盖同一批路径。

UPDATE institutions
SET logo_url = v.logo_url, updated_at = now()
FROM (VALUES
    ('北京大学', '/school-logos/pku.jpg'),
    ('清华大学', '/school-logos/tsinghua.jpg'),
    ('复旦大学', '/school-logos/fudan.jpg'),
    ('上海交通大学', '/school-logos/sjtu.jpg'),
    ('浙江大学', '/school-logos/zju.jpg'),
    ('南京大学', '/school-logos/nju.jpg'),
    ('中国科学技术大学', '/school-logos/ustc.jpg'),
    ('武汉大学', '/school-logos/whu.jpg'),
    ('华中科技大学', '/school-logos/hust.jpg'),
    ('同济大学', '/school-logos/tongji.jpg'),
    ('哈尔滨工业大学', '/school-logos/hit.jpg'),
    ('西安电子科技大学', '/school-logos/xidian.jpg'),
    ('北京航空航天大学', '/school-logos/buaa.jpg'),
    ('北京邮电大学', '/school-logos/bupt.jpg'),
    ('电子科技大学', '/school-logos/uestc.jpg'),
    ('中国科学院大学', '/school-logos/ucas.jpg'),
    ('上海科技大学', '/school-logos/shanghaitech.jpg'),
    ('南方科技大学', '/school-logos/sustech.jpg'),
    ('南京邮电大学', '/school-logos/njupt.jpg'),
    ('杭州电子科技大学', '/school-logos/hdu.jpg'),
    ('深圳大学', '/school-logos/szu.jpg'),
    ('南京工业职业技术大学', '/school-logos/niit.jpg'),
    ('深圳职业技术大学', '/school-logos/szpu.jpg'),
    ('金华职业技术大学', '/school-logos/jhc.jpg'),
    ('香港大学', '/school-logos/hku.jpg'),
    ('香港中文大学', '/school-logos/cuhk.jpg'),
    ('香港科技大学', '/school-logos/hkust.jpg'),
    ('东京大学', '/school-logos/utokyo.png'),
    ('新加坡国立大学', '/school-logos/nus.png'),
    ('南洋理工大学', '/school-logos/ntu.png'),
    ('墨尔本大学', '/school-logos/unimelb.png'),
    ('悉尼大学', '/school-logos/usyd.png'),
    ('多伦多大学', '/school-logos/utoronto.png'),
    ('帝国理工学院', '/school-logos/imperial.png'),
    ('曼彻斯特大学', '/school-logos/umanchester.png')
) AS v(name, logo_url)
WHERE institutions.name = v.name
  AND institutions.logo_url IS DISTINCT FROM v.logo_url;
