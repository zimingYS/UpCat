//! 演示初始数据种子：演示学校、三角色账号、院校专业库演示数据。
//!
//! 两种触发方式（逻辑同一份，不复制）：
//! 1. **启动时自动装载**：`SEED_DEMO_ON_START` 开关（默认 `APP_ENV != "production"` 即开启）；
//! 2. **手动执行**：`cargo run --bin seed_demo`。
//!
//! 约束：
//! - 种子**不经过** `migrations/*.sql`，仅经本模块或独立 bin 装载；
//! - 全部写入幂等（可重复执行），单事务提交（失败整体回滚）；
//! - 并发启动经咨询锁串行化。
//!
//! 2026-11-08：适配 0010/0011 迁移后的新表结构——role 存 users.role 单列；
//! campuses / user_roles / dict_* 已删除；新增院校专业库演示数据（institutions/
//! majors/admission_records/study_targets）。

use anyhow::{Context, Result};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::PasswordHasher;
use crate::infrastructure::password::Argon2PasswordHasher;

/// 种子事务咨询锁键（`pg_advisory_xact_lock`，随事务释放）。
const SEED_LOCK_KEY: &str = "campuslife_seed_demo";

const DEMO_SCHOOL_NAME: &str = "科文学院";
const DEMO_SCHOOL_CODE: &str = "KWXY";
const DEMO_STUDENT_NO: &str = "2023041199";
const DEMO_PASSWORD: &str = "abc123456";

/// 装载结果摘要（由调用方决定打印还是记日志）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedSummary {
    pub school_name: String,
    pub school_code: String,
}

/// 装载演示初始数据（幂等；单事务；并发时经咨询锁串行化）。
pub async fn seed_demo(pool: &PgPool, hasher: &Argon2PasswordHasher) -> Result<SeedSummary> {
    let mut tx = pool.begin().await.context("开启数据库事务失败")?;

    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
        .bind(SEED_LOCK_KEY)
        .execute(&mut *tx)
        .await
        .context("获取种子咨询锁失败")?;

    let school_id: Uuid = sqlx::query_scalar(
        "INSERT INTO schools (name, code) VALUES ($1, $2)
         ON CONFLICT (code) DO UPDATE SET name = EXCLUDED.name, updated_at = now()
         RETURNING id",
    )
    .bind(DEMO_SCHOOL_NAME)
    .bind(DEMO_SCHOOL_CODE)
    .fetch_one(&mut *tx)
    .await
    .context("写入演示学校失败")?;

    let student_id = upsert_account(&mut tx, hasher, "student", "student", "许星河").await?;
    let teacher_id = upsert_account(&mut tx, hasher, "teacher", "teacher", "李文静").await?;
    let _admin_id = upsert_account(&mut tx, hasher, "admin", "admin", "系统管理员").await?;

    // 学籍档案预置对齐个人中心设计稿（软件工程 · 2023级 · 软工2303班 · GPA 3.41 · 就业），
    // 技能标签 slug 与 tags(kind='skill') 字典一致（0029 迁移播种）。
    // student_no/school_id 每次启动对齐；画像列用 COALESCE 保留用户已改值。
    sqlx::query(
        "INSERT INTO student_profiles
             (user_id, student_no, school_id, college, major, grade, class_name, gpa,
              goal_direction, skill_tags)
         VALUES ($1, $2, $3, '信息工程学院', '软件工程', '2023级', '软工2303班', 3.41,
              'employ', $4::text[])
         ON CONFLICT (user_id) DO UPDATE
         SET student_no = EXCLUDED.student_no,
             school_id = EXCLUDED.school_id,
             college = COALESCE(student_profiles.college, EXCLUDED.college),
             major = COALESCE(student_profiles.major, EXCLUDED.major),
             grade = COALESCE(student_profiles.grade, EXCLUDED.grade),
             class_name = COALESCE(student_profiles.class_name, EXCLUDED.class_name),
             gpa = COALESCE(student_profiles.gpa, EXCLUDED.gpa),
             goal_direction = COALESCE(student_profiles.goal_direction, EXCLUDED.goal_direction),
             skill_tags = CASE WHEN student_profiles.skill_tags = '{}' \
                                THEN EXCLUDED.skill_tags ELSE student_profiles.skill_tags END,
             updated_at = now()",
    )
    .bind(student_id)
    .bind(DEMO_STUDENT_NO)
    .bind(school_id)
    .bind(&[
        "java", "spring-boot", "mysql", "redis", "rabbitmq", "junit", "docker", "git", "linux",
        "python", "postgresql", "pgvector",
    ])
    .execute(&mut *tx)
    .await
    .context("写入演示学生资料失败")?;

    let tag_ids = seed_tags(&mut tx).await?;
    seed_institutions(&mut tx, student_id, &tag_ids).await?;
    seed_knowledge_docs(&mut tx, school_id, _admin_id).await?;
    seed_jobs(&mut tx, teacher_id).await?;

    tx.commit().await.context("提交数据库事务失败")?;

    Ok(SeedSummary {
        school_name: DEMO_SCHOOL_NAME.to_string(),
        school_code: DEMO_SCHOOL_CODE.to_string(),
    })
}

async fn upsert_account(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    hasher: &Argon2PasswordHasher,
    username: &str,
    role: &str,
    display_name: &str,
) -> Result<Uuid> {
    let password_hash = hasher
        .hash(DEMO_PASSWORD)
        .map_err(|err| anyhow::anyhow!("生成演示口令哈希失败：{err:?}"))?;

    let id: Uuid = sqlx::query_scalar(
        // display_name 只在为空时补：管理员改过的名字不被每次启动覆盖
        "INSERT INTO users (username, password_hash, status, role, display_name) \
         VALUES ($1, $2, 'active', $3, $4) \
         ON CONFLICT (username) DO UPDATE \
         SET password_hash = EXCLUDED.password_hash, status = 'active', role = EXCLUDED.role, \
             display_name = COALESCE(users.display_name, EXCLUDED.display_name), \
             updated_at = now() \
         RETURNING id",
    )
    .bind(username)
    .bind(password_hash)
    .bind(role)
    .bind(display_name)
    .fetch_one(&mut **tx)
    .await
    .with_context(|| format!("写入演示账号 {username} 失败"))?;

    Ok(id)
}

/// 演示标签：(名称, slug, 颜色, 排序, 备注)
///
/// 说明：`ON CONFLICT (slug) DO NOTHING`——管理员改过的名称/颜色/排序不会被每次启动覆盖。
const DEMO_TAGS: &[(&str, &str, &str, i32, &str)] = &[
    ("考研", "kaoyan", "#409EFF", 10, "国内研究生统一考试方向"),
    ("保研", "baoyan", "#67C23A", 20, "推免 / 保送研究生方向"),
    ("留学", "liuxue", "#E6A23C", 30, "海外及港澳院校申请方向"),
];

/// 演示职位分类标签：(名称, slug, 颜色, 排序, 备注)
const DEMO_JOB_CATEGORIES: &[(&str, &str, &str, i32, &str)] = &[
    ("后端", "backend", "#409EFF", 10, "后端开发职位"),
    ("前端", "frontend", "#67C23A", 20, "前端开发职位"),
    ("算法", "algo", "#E6A23C", 30, "算法研究职位"),
    ("数据", "data", "#F56C6C", 40, "数据分析职位"),
    ("测试", "test", "#909399", 50, "测试开发职位"),
    ("运维", "devops", "#9C27B0", 60, "运维开发职位"),
    ("产品", "pm", "#00BCD4", 70, "产品经理职位"),
];

/// 演示职位：(标题, 公司, 类型, 城市, 薪资下, 薪资上, 学历, 技能, 描述, 分类slug)
const DEMO_JOBS: &[(&str, &str, &str, &str, i32, i32, &str, &[&str], &str, &str)] = &[
    (
        "Java后端开发工程师",
        "字节跳动",
        "全职",
        "北京",
        20,
        40,
        "本科",
        &["Java", "Spring", "MySQL", "Redis"],
        "负责高并发后端服务开发，参与系统架构设计。",
        "backend",
    ),
    (
        "前端开发工程师",
        "腾讯",
        "全职",
        "深圳",
        18,
        35,
        "本科",
        &["Vue", "React", "TypeScript"],
        "负责 Web 前端开发，打造流畅用户交互体验。",
        "frontend",
    ),
    (
        "算法工程师",
        "阿里巴巴",
        "全职",
        "杭州",
        25,
        50,
        "硕士",
        &["Python", "PyTorch", "NLP"],
        "负责 NLP/推荐算法研发，落地业务场景。",
        "algo",
    ),
    (
        "数据分析师",
        "美团",
        "全职",
        "北京",
        15,
        30,
        "本科",
        &["SQL", "Python", "Tableau"],
        "负责业务数据分析，驱动增长决策。",
        "data",
    ),
    (
        "测试开发工程师",
        "网易",
        "实习",
        "武汉",
        3,
        8,
        "本科",
        &["Python", "Java", "Selenium"],
        "负责接口自动化测试，保障交付质量。",
        "test",
    ),
    (
        "运维工程师",
        "百度",
        "全职",
        "北京",
        18,
        35,
        "本科",
        &["Linux", "Docker", "K8s"],
        "负责集群运维与稳定性建设。",
        "devops",
    ),
    (
        "产品经理",
        "京东",
        "全职",
        "北京",
        20,
        40,
        "本科",
        &["Axure", "数据分析"],
        "负责产品规划与需求落地，协同研发交付。",
        "pm",
    ),
    (
        "Go后端开发工程师",
        "字节跳动",
        "全职",
        "上海",
        25,
        45,
        "本科",
        &["Go", "gRPC", "K8s"],
        "用 Go 构建高性能微服务，支撑亿级流量。",
        "backend",
    ),
    (
        "React前端开发",
        "阿里巴巴",
        "全职",
        "杭州",
        20,
        38,
        "本科",
        &["React", "Redux", "Webpack"],
        "负责中后台 React 应用开发与组件库建设。",
        "frontend",
    ),
    (
        "机器学习工程师",
        "华为",
        "全职",
        "深圳",
        30,
        60,
        "硕士",
        &["Python", "TensorFlow", "C++"],
        "负责模型训练与部署，优化推理性能。",
        "algo",
    ),
    (
        "数据工程师",
        "蚂蚁集团",
        "全职",
        "杭州",
        22,
        42,
        "本科",
        &["Spark", "Hadoop", "Hive"],
        "负责数据仓库建设与 ETL 管道开发。",
        "data",
    ),
    (
        "自动化测试工程师",
        "腾讯",
        "全职",
        "深圳",
        16,
        32,
        "本科",
        &["Python", "Appium", "Jest"],
        "负责端到端自动化测试体系建设。",
        "test",
    ),
    (
        "DevOps工程师",
        "美团",
        "全职",
        "北京",
        20,
        38,
        "本科",
        &["Jenkins", "GitLab", "Ansible"],
        "负责 CI/CD 管道与发布平台建设。",
        "devops",
    ),
    (
        "高级产品经理",
        "拼多多",
        "全职",
        "上海",
        25,
        50,
        "本科",
        &["SQL", "用户研究"],
        "负责核心业务产品规划，数据驱动迭代。",
        "pm",
    ),
    (
        "Python后端开发",
        "知乎",
        "全职",
        "北京",
        18,
        35,
        "本科",
        &["Python", "Django", "PostgreSQL"],
        "负责社区后端服务开发与性能优化。",
        "backend",
    ),
    (
        "Vue前端开发",
        "哔哩哔哩",
        "全职",
        "上海",
        18,
        35,
        "本科",
        &["Vue", "Nuxt", "SCSS"],
        "负责 B 站前端开发，追求极致体验。",
        "frontend",
    ),
    (
        "深度学习工程师",
        "商汤科技",
        "全职",
        "上海",
        35,
        70,
        "硕士",
        &["PyTorch", "CUDA", "C++"],
        "负责视觉模型研发与工程化部署。",
        "algo",
    ),
    (
        "商业分析师",
        "小红书",
        "全职",
        "上海",
        20,
        40,
        "本科",
        &["SQL", "R", "Excel"],
        "负责商业化数据分析与策略输出。",
        "data",
    ),
    (
        "性能测试工程师",
        "京东",
        "全职",
        "北京",
        15,
        30,
        "本科",
        &["JMeter", "LoadRunner"],
        "负责全链路性能压测与瓶颈定位。",
        "test",
    ),
    (
        "云原生工程师",
        "华为",
        "全职",
        "深圳",
        22,
        45,
        "本科",
        &["K8s", "Istio", "Helm"],
        "负责云原生架构演进与 Service Mesh 落地。",
        "devops",
    ),
    (
        "数据产品经理",
        "字节跳动",
        "全职",
        "北京",
        25,
        48,
        "本科",
        &["SQL", "数据可视化"],
        "负责数据平台产品规划与看板建设。",
        "pm",
    ),
    (
        "C++后端开发",
        "腾讯",
        "全职",
        "深圳",
        22,
        42,
        "本科",
        &["C++", "Linux", "protobuf"],
        "负责游戏/社交后端高性能服务开发。",
        "backend",
    ),
    (
        "移动端开发工程师",
        "阿里巴巴",
        "全职",
        "杭州",
        20,
        40,
        "本科",
        &["Flutter", "Dart", "iOS"],
        "负责跨端 App 开发，覆盖 iOS/Android。",
        "frontend",
    ),
    (
        "推荐算法工程师",
        "快手",
        "全职",
        "北京",
        28,
        55,
        "硕士",
        &["Python", "Spark", "ML"],
        "负责短视频推荐链路算法优化。",
        "algo",
    ),
    (
        "用户增长分析师",
        "拼多多",
        "全职",
        "上海",
        18,
        35,
        "本科",
        &["Python", "SQL", "A/B测试"],
        "负责增长实验设计与效果分析。",
        "data",
    ),
    (
        "嵌入式测试工程师",
        "华为",
        "实习",
        "深圳",
        4,
        10,
        "本科",
        &["C", "Python", "Linux"],
        "负责嵌入式系统功能与性能测试。",
        "test",
    ),
    (
        "SRE工程师",
        "字节跳动",
        "全职",
        "北京",
        25,
        50,
        "本科",
        &["Go", "K8s", "Prometheus"],
        "负责核心链路稳定性保障与故障演练。",
        "devops",
    ),
    (
        "技术产品经理",
        "美团",
        "全职",
        "北京",
        22,
        42,
        "本科",
        &["技术架构", "项目管理"],
        "负责平台型产品规划与技术方案落地。",
        "pm",
    ),
    (
        "Node.js后端开发",
        "滴滴",
        "全职",
        "北京",
        18,
        35,
        "本科",
        &["Node.js", "Express", "MongoDB"],
        "负责出行后端服务开发与实时数据处理。",
        "backend",
    ),
    (
        "全栈开发工程师",
        "小红书",
        "全职",
        "上海",
        20,
        40,
        "本科",
        &["Vue", "Node.js", "MySQL"],
        "负责社区功能全栈开发，端到端交付。",
        "frontend",
    ),
    (
        "NLP算法工程师",
        "百度",
        "全职",
        "北京",
        30,
        60,
        "硕士",
        &["Python", "NLP", "BERT"],
        "负责搜索/对话 NLP 算法研发。",
        "algo",
    ),
    (
        "风控数据分析师",
        "蚂蚁集团",
        "全职",
        "杭州",
        22,
        42,
        "本科",
        &["Python", "SQL", "风控建模"],
        "负责支付风控模型分析与策略迭代。",
        "data",
    ),
    (
        "接口测试工程师",
        "网易",
        "全职",
        "杭州",
        12,
        25,
        "本科",
        &["Python", "Postman", "Jenkins"],
        "负责接口质量保障与自动化用例维护。",
        "test",
    ),
    (
        "容器化运维工程师",
        "阿里巴巴",
        "全职",
        "杭州",
        20,
        40,
        "本科",
        &["Docker", "K8s", "Terraform"],
        "负责基础设施自动化与容器平台运维。",
        "devops",
    ),
    (
        "AI产品经理",
        "商汤科技",
        "全职",
        "上海",
        28,
        55,
        "硕士",
        &["AI", "产品设计"],
        "负责 AI 产品规划与商业化落地。",
        "pm",
    ),
    (
        "Rust后端开发工程师",
        "字节跳动",
        "全职",
        "北京",
        30,
        55,
        "本科",
        &["Rust", "Tokio", "gRPC"],
        "用 Rust 构建零成本抽象的高性能服务。",
        "backend",
    ),
    (
        "图形学开发工程师",
        "腾讯",
        "全职",
        "深圳",
        25,
        50,
        "硕士",
        &["C++", "OpenGL", "Shader"],
        "负责渲染引擎与图形效果开发。",
        "frontend",
    ),
    (
        "强化学习工程师",
        "华为",
        "全职",
        "深圳",
        35,
        70,
        "博士",
        &["Python", "RL", "PyTorch"],
        "负责决策智能体研发与仿真环境建设。",
        "algo",
    ),
    (
        "BI数据工程师",
        "京东",
        "全职",
        "北京",
        15,
        30,
        "本科",
        &["SQL", "PowerBI", "Python"],
        "负责 BI 报表建设与经营分析支持。",
        "data",
    ),
    (
        "安全测试工程师",
        "美团",
        "全职",
        "北京",
        18,
        35,
        "本科",
        &["Python", "Burp", "渗透测试"],
        "负责应用安全测试与漏洞修复跟进。",
        "test",
    ),
];

/// 写入演示标签，返回 slug → id 映射。
async fn seed_tags(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
) -> Result<std::collections::HashMap<&'static str, Uuid>> {
    let mut map = std::collections::HashMap::new();
    for (name, slug, color, sort, remark) in DEMO_TAGS {
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO tags (name, slug, kind, color, sort, remark) VALUES ($1, $2, 'institution_tag', $3, $4, $5)
             ON CONFLICT (kind, slug) DO NOTHING
             RETURNING id",
        )
        .bind(name)
        .bind(slug)
        .bind(color)
        .bind(sort)
        .bind(remark)
        .fetch_optional(&mut **tx)
        .await
        .with_context(|| format!("写入演示标签 {name} 失败"))?;

        // 已存在（管理员可能改过名称/颜色）时仅取回 id，不覆盖其配置。
        let id = match inserted {
            Some(id) => id,
            None => sqlx::query_scalar("SELECT id FROM tags WHERE slug = $1")
                .bind(slug)
                .fetch_one(&mut **tx)
                .await
                .with_context(|| format!("查询已存在标签 {slug} 失败"))?,
        };
        map.insert(*slug, id);
    }

    for (name, slug, color, sort, remark) in DEMO_JOB_CATEGORIES {
        sqlx::query(
            "INSERT INTO tags (name, slug, kind, color, sort, remark) VALUES ($1, $2, 'job_category', $3, $4, $5)
             ON CONFLICT (kind, slug) DO NOTHING",
        )
        .bind(name)
        .bind(slug)
        .bind(color)
        .bind(sort)
        .bind(remark)
        .execute(&mut **tx)
        .await
        .with_context(|| format!("写入职位分类标签 {name} 失败"))?;
    }

    Ok(map)
}

/// 写入演示职位（幂等：按 title + company 去重），每个绑定一个 job_category 标签。
async fn seed_jobs(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    publisher_id: Uuid,
) -> Result<()> {
    for (title, company, emp_type, location, smin, smax, degree, skills, desc, cat_slug) in
        DEMO_JOBS
    {
        // 查分类标签 id
        let tag_id: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM tags WHERE slug = $1 AND kind = 'job_category'")
                .bind(cat_slug)
                .fetch_optional(&mut **tx)
                .await
                .with_context(|| format!("查询职位分类 {cat_slug} 失败"))?;

        // 幂等：按 title + company 查重
        let existing: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM jobs WHERE title = $1 AND company = $2 LIMIT 1")
                .bind(title)
                .bind(company)
                .fetch_optional(&mut **tx)
                .await?;

        let job_id = match existing {
            Some(id) => id,
            None => {
                sqlx::query_scalar(
                    "INSERT INTO jobs (publisher_id, title, company, employment_type, location, \
                            salary_min, salary_max, degree_required, skills, description, status, published_at) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'published', now()) \
                     RETURNING id",
                )
                .bind(publisher_id)
                .bind(title)
                .bind(company)
                .bind(emp_type)
                .bind(location)
                .bind(smin)
                .bind(smax)
                .bind(degree)
                .bind(skills)
                .bind(desc)
                .fetch_one(&mut **tx)
                .await
                .with_context(|| format!("写入演示职位 {title} 失败"))?
            }
        };

        // 绑定标签（幂等）
        if let Some(tag_id) = tag_id {
            sqlx::query(
                "INSERT INTO job_tags (job_id, tag_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            )
            .bind(job_id)
            .bind(tag_id)
            .execute(&mut **tx)
            .await?;
        }
    }
    Ok(())
}

/// 演示院校库：(名称, 省份, 城市, 层次, 官网, 简介, [(专业, 类别, 3 年位次区间)])
///
/// 层次覆盖 `institutions.level` 全部枚举值：985 / 211 / double_first_class /
/// undergraduate / vocational / overseas，便于三端筛选页签做全量演示。
const DEMO_INSTITUTIONS: &[(
    &str,
    &str,
    &str,
    &str,
    &str,
    &str,
    &[(&str, &str, [i32; 3])],
)] = &[
    // ---------- 985 ----------
    (
        "清华大学",
        "北京",
        "北京",
        "985",
        "https://www.tsinghua.edu.cn",
        "国内顶尖综合研究型大学，计算机科学与技术学科评估 A+，科研资源丰富。",
        &[
            ("计算机科学与技术", "工学", [50, 55, 60]),
            ("软件工程", "工学", [70, 78, 85]),
            ("人工智能", "工学", [40, 45, 52]),
        ],
    ),
    (
        "电子科技大学",
        "四川",
        "成都",
        "985",
        "https://www.uestc.edu.cn",
        "电子信息类专精院校，电子科学与技术学科评估 A+，成都就业优势明显。",
        &[
            ("计算机科学与技术", "工学", [2600, 2750, 2900]),
            ("人工智能", "工学", [2400, 2550, 2700]),
        ],
    ),
    (
        "上海交通大学",
        "上海",
        "上海",
        "985",
        "https://www.sjtu.edu.cn",
        "工科见长的顶尖综合大学，计算机系与人工智能研究院实力强劲。",
        &[
            ("计算机科学与技术", "工学", [180, 190, 200]),
            ("软件工程", "工学", [260, 275, 290]),
        ],
    ),
    (
        "浙江大学",
        "浙江",
        "杭州",
        "985",
        "https://www.zju.edu.cn",
        "综合实力稳居前三，计算机学院规模大、方向全，杭州互联网就业地利优势。",
        &[
            ("计算机科学与技术", "工学", [320, 340, 360]),
            ("软件工程", "工学", [450, 480, 510]),
        ],
    ),
    (
        "华中科技大学",
        "湖北",
        "武汉",
        "985",
        "https://www.hust.edu.cn",
        "工科见长的综合大学，计算机学院与光电学院实力强，武汉光谷就业地利。",
        &[
            ("计算机科学与技术", "工学", [1500, 1600, 1700]),
            ("人工智能", "工学", [1350, 1450, 1550]),
        ],
    ),
    // ---------- 211 ----------
    (
        "北京邮电大学",
        "北京",
        "北京",
        "211",
        "https://www.bupt.edu.cn",
        "信息科技特色鲜明，通信与计算机学科业内认可度极高，大厂校招重点院校。",
        &[
            ("计算机科学与技术", "工学", [1800, 1950, 2100]),
            ("人工智能", "工学", [1500, 1620, 1750]),
            ("软件工程", "工学", [2200, 2350, 2500]),
        ],
    ),
    (
        "西安电子科技大学",
        "陕西",
        "西安",
        "211",
        "https://www.xidian.edu.cn",
        "电子信息领域王牌院校，雷达与信号处理全国领先，大厂就业率高。",
        &[
            ("计算机科学与技术", "工学", [4200, 4400, 4600]),
            ("软件工程", "工学", [5100, 5300, 5500]),
            ("网络空间安全", "工学", [4800, 5000, 5200]),
        ],
    ),
    // ---------- 双一流（非 985/211） ----------
    (
        "中国科学院大学",
        "北京",
        "北京",
        "double_first_class",
        "https://www.ucas.ac.cn",
        "依托中科院各研究所办学，科研平台与导师资源顶级，深造与科研导向极强。",
        &[
            ("计算机科学与技术", "工学", [800, 860, 920]),
            ("人工智能", "工学", [700, 760, 820]),
        ],
    ),
    (
        "上海科技大学",
        "上海",
        "上海",
        "double_first_class",
        "https://www.shanghaitech.edu.cn",
        "小规模、国际化、科教融合的新型研究型大学，信息学院师生比高。",
        &[
            ("计算机科学与技术", "工学", [1200, 1300, 1400]),
            ("电子信息工程", "工学", [1500, 1620, 1740]),
        ],
    ),
    (
        "南方科技大学",
        "广东",
        "深圳",
        "double_first_class",
        "https://www.sustech.edu.cn",
        "深圳新型研究型大学，书院制培养，计算机与电子学科发展迅速。",
        &[
            ("计算机科学与技术", "工学", [2000, 2150, 2300]),
            ("微电子科学与工程", "工学", [2600, 2750, 2900]),
        ],
    ),
    // ---------- 普通本科 ----------
    (
        "南京邮电大学",
        "江苏",
        "南京",
        "undergraduate",
        "https://www.njupt.edu.cn",
        "双一流学科高校，通信工程与电子信息特色鲜明，长三角就业认可度高。",
        &[
            ("计算机科学与技术", "工学", [9800, 10200, 10600]),
            ("软件工程", "工学", [11000, 11400, 11800]),
        ],
    ),
    (
        "杭州电子科技大学",
        "浙江",
        "杭州",
        "undergraduate",
        "https://www.hdu.edu.cn",
        "电子信息特色突出，IT 类专业就业质量常年位居省属高校前列。",
        &[
            ("计算机科学与技术", "工学", [8800, 9200, 9600]),
            ("网络工程", "工学", [10200, 10600, 11000]),
        ],
    ),
    (
        "深圳大学",
        "广东",
        "深圳",
        "undergraduate",
        "https://www.szu.edu.cn",
        "特区大学，毗邻腾讯华为等大厂，计算机与电子信息类专业实习就业便利。",
        &[
            ("计算机科学与技术", "工学", [7600, 8000, 8400]),
            ("软件工程", "工学", [8600, 9000, 9400]),
        ],
    ),
    // ---------- 职业本科 / 高职 ----------
    (
        "深圳职业技术大学",
        "广东",
        "深圳",
        "vocational",
        "https://www.szpu.edu.cn",
        "公办职业本科，电子信息与人工智能类专业与深圳产业高度对接，就业率高。",
        &[
            ("电子信息工程技术", "电子信息", [26000, 27500, 29000]),
            ("人工智能技术应用", "电子信息", [24000, 25500, 27000]),
        ],
    ),
    (
        "南京工业职业技术大学",
        "江苏",
        "南京",
        "vocational",
        "https://www.niit.edu.cn",
        "全国首所公办本科层次职业学校，机电与信息技术类专业实训条件优越。",
        &[
            ("机械设计制造及自动化", "装备制造", [31000, 32500, 34000]),
            ("软件工程技术", "电子信息", [29000, 30500, 32000]),
        ],
    ),
    (
        "金华职业技术大学",
        "浙江",
        "金华",
        "vocational",
        "https://www.jhc.cn",
        "浙江公办职业本科，医护与电子信息类专业为传统优势，专升本通道顺畅。",
        &[
            ("计算机网络技术", "电子信息", [34000, 35500, 37000]),
            ("护理", "医药卫生", [32000, 33500, 35000]),
        ],
    ),
    // ---------- 海外 / 港澳 ----------
    (
        "香港中文大学",
        "中国香港",
        "香港",
        "overseas",
        "https://www.cuhk.edu.hk",
        "研究型综合大学，计算机科学与信息工程学科国际排名靠前，英文授课。",
        &[
            ("计算机科学", "工学", [1500, 1600, 1700]),
            ("信息工程", "工学", [1800, 1950, 2100]),
        ],
    ),
    (
        "新加坡国立大学",
        "新加坡",
        "新加坡",
        "overseas",
        "https://www.nus.edu.sg",
        "亚洲顶尖综合大学，计算机学院 QS 学科排名全球前列，留学热门目标校。",
        &[
            ("计算机科学", "工学", [900, 980, 1060]),
            ("数据科学与分析", "工学", [1100, 1200, 1300]),
        ],
    ),
    (
        "东京大学",
        "日本",
        "东京",
        "overseas",
        "https://www.u-tokyo.ac.jp",
        "日本最高学府，情报理工学系研究科实力顶尖，需日语或英语项目申请。",
        &[
            ("情报理工学", "工学", [1300, 1400, 1500]),
            ("电子情报学", "工学", [1600, 1720, 1840]),
        ],
    ),
    // ---------- 保研导向院校（国内头部 985，推免率高，简介含"保研"关键词便于搜索） ----------
    (
        "北京大学",
        "北京",
        "北京",
        "985",
        "https://www.pku.edu.cn",
        "国内顶尖综合大学，保研（推免）率约 55%，信息科学技术学院推免名额充足，保研首选目标。",
        &[
            ("计算机科学与技术", "工学", [30, 33, 36]),
            ("软件工程", "工学", [45, 48, 52]),
            ("人工智能", "工学", [25, 28, 31]),
        ],
    ),
    (
        "复旦大学",
        "上海",
        "上海",
        "985",
        "https://www.fudan.edu.cn",
        "沪上顶尖综合大学，保研率约 40%，计算机科学技术学院与类脑研究院科研方向齐全。",
        &[
            ("计算机科学与技术", "工学", [120, 130, 140]),
            ("软件工程", "工学", [160, 172, 184]),
        ],
    ),
    (
        "南京大学",
        "江苏",
        "南京",
        "985",
        "https://www.nju.edu.cn",
        "文理见长的百年名校，保研率约 40%，计算机科学与技术系在软件方法学方向积淀深厚。",
        &[
            ("计算机科学与技术", "工学", [200, 215, 230]),
            ("人工智能", "工学", [180, 192, 205]),
        ],
    ),
    (
        "中国科学技术大学",
        "安徽",
        "合肥",
        "985",
        "https://www.ustc.edu.cn",
        "科研导向的顶尖高校，保研率约 45%，本科阶段即可进实验室，深造比例全国领先。",
        &[
            ("计算机科学与技术", "工学", [150, 160, 172]),
            ("电子信息工程", "工学", [220, 235, 250]),
        ],
    ),
    (
        "哈尔滨工业大学",
        "黑龙江",
        "哈尔滨",
        "985",
        "https://www.hit.edu.cn",
        "工科老牌强校，保研率约 35%，计算机与航天国防方向就业、保研双通道优质。",
        &[
            ("计算机科学与技术", "工学", [900, 960, 1020]),
            ("控制科学与工程", "工学", [1100, 1180, 1260]),
        ],
    ),
    (
        "北京航空航天大学",
        "北京",
        "北京",
        "985",
        "https://www.buaa.edu.cn",
        "航空航天与信息技术特色鲜明，保研率约 32%，计算机学院与软件学院推免竞争激烈。",
        &[
            ("计算机科学与技术", "工学", [700, 760, 820]),
            ("软件工程", "工学", [900, 970, 1040]),
        ],
    ),
    (
        "同济大学",
        "上海",
        "上海",
        "985",
        "https://www.tongji.edu.cn",
        "工科强校，保研率约 30%，电子与信息工程学院在智能交通、嵌入式方向优势明显。",
        &[
            ("计算机科学与技术", "工学", [1100, 1180, 1260]),
            ("软件工程", "工学", [1300, 1390, 1480]),
        ],
    ),
    (
        "武汉大学",
        "湖北",
        "武汉",
        "985",
        "https://www.whu.edu.cn",
        "综合实力强劲，保研率约 30%，计算机学院与测绘遥感学科交叉方向特色突出。",
        &[
            ("计算机科学与技术", "工学", [1000, 1070, 1140]),
            ("遥感科学与技术", "工学", [1200, 1280, 1360]),
        ],
    ),
    // ---------- 留学导向院校（海外 / 港澳，简介含"留学"关键词便于搜索） ----------
    (
        "香港大学",
        "中国香港",
        "香港",
        "overseas",
        "https://www.hku.hk",
        "香港历史最悠久的高校，留学申请看重本科均分与英语成绩，计算机科学 QS 学科前列。",
        &[
            ("计算机科学", "工学", [600, 650, 700]),
            ("数据科学", "工学", [750, 810, 870]),
        ],
    ),
    (
        "香港科技大学",
        "中国香港",
        "香港",
        "overseas",
        "https://hkust.edu.hk",
        "研究型大学，留学热门目标校，工学院与计算学系科研产出高，英文授课全奖机会多。",
        &[
            ("计算机科学", "工学", [700, 760, 820]),
            ("电子工程", "工学", [900, 970, 1040]),
        ],
    ),
    (
        "南洋理工大学",
        "新加坡",
        "新加坡",
        "overseas",
        "https://www.ntu.edu.sg",
        "新加坡研究型大学，留学申请需雅思 6.5+ 或托福 90+，计算机与 AI 学科亚洲领先。",
        &[
            ("计算机科学", "工学", [800, 860, 920]),
            ("人工智能", "工学", [950, 1020, 1090]),
        ],
    ),
    (
        "帝国理工学院",
        "英国",
        "伦敦",
        "overseas",
        "https://www.imperial.ac.uk",
        "英国 G5 理工强校，留学申请要求一等学位背景，计算机与 AI 项目竞争激烈。",
        &[
            ("计算机科学", "工学", [500, 540, 580]),
            ("人工智能", "工学", [560, 600, 640]),
        ],
    ),
    (
        "曼彻斯特大学",
        "英国",
        "曼彻斯特",
        "overseas",
        "https://www.manchester.ac.uk",
        "英国红砖大学代表，留学性价比高，计算机科学学院方向覆盖数据科学与软件工程。",
        &[
            ("计算机科学", "工学", [1400, 1500, 1600]),
            ("数据科学", "工学", [1600, 1720, 1840]),
        ],
    ),
    (
        "悉尼大学",
        "澳大利亚",
        "悉尼",
        "overseas",
        "https://www.sydney.edu.au",
        "澳洲八大之一，留学申请接受多种本科背景，IT 与软件工程硕士为热门转码项目。",
        &[
            ("计算机科学", "工学", [2600, 2800, 3000]),
            ("软件工程", "工学", [2900, 3100, 3300]),
        ],
    ),
    (
        "墨尔本大学",
        "澳大利亚",
        "墨尔本",
        "overseas",
        "https://www.unimelb.edu.au",
        "澳洲排名领先的综合大学，留学申请看重均分与语言，信息系统与计算机方向就业面广。",
        &[
            ("计算机科学", "工学", [2200, 2400, 2600]),
            ("信息系统", "工学", [2500, 2700, 2900]),
        ],
    ),
    (
        "多伦多大学",
        "加拿大",
        "多伦多",
        "overseas",
        "https://www.utoronto.ca",
        "加拿大顶尖研究型大学，留学申请需较高均分与语言成绩，计算机科学带薪实习项目强势。",
        &[
            ("计算机科学", "工学", [1200, 1300, 1400]),
            ("统计学", "理学", [1500, 1620, 1740]),
        ],
    ),
];

/// 院校专业库演示数据：institutions / majors / admission_records + 学生收藏（幂等）。
async fn seed_institutions(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    student_id: Uuid,
    tag_ids: &std::collections::HashMap<&'static str, Uuid>,
) -> Result<()> {
    for (name, province, city, level, website, intro, majors) in DEMO_INSTITUTIONS {
        let institution_id: Uuid = sqlx::query_scalar(
            "INSERT INTO institutions (name, province, city, level, website, intro)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (name) DO UPDATE
             SET province = EXCLUDED.province, city = EXCLUDED.city, level = EXCLUDED.level,
                 website = EXCLUDED.website, intro = EXCLUDED.intro, updated_at = now()
             RETURNING id",
        )
        .bind(name)
        .bind(province)
        .bind(city)
        .bind(level)
        .bind(website)
        .bind(intro)
        .fetch_one(&mut **tx)
        .await
        .with_context(|| format!("写入演示院校 {name} 失败"))?;

        // 按层次绑定默认标签：海外=留学；985/211/双一流=考研+保研；其余=考研。
        let slugs: &[&str] = match *level {
            "overseas" => &["liuxue"],
            "985" | "211" | "double_first_class" => &["kaoyan", "baoyan"],
            _ => &["kaoyan"],
        };
        for slug in slugs {
            let Some(tag_id) = tag_ids.get(slug) else {
                continue;
            };
            sqlx::query(
                "INSERT INTO institution_tags (institution_id, tag_id) VALUES ($1, $2)
                 ON CONFLICT (institution_id, tag_id) DO NOTHING",
            )
            .bind(institution_id)
            .bind(tag_id)
            .execute(&mut **tx)
            .await
            .with_context(|| format!("绑定演示院校标签 {name}/{slug} 失败"))?;
        }

        // 专业关键词按院校层次标注升学路径：海外=留学、985=保研、其余=考研。
        let track_keyword = match *level {
            "overseas" => "留学",
            "985" => "保研",
            _ => "考研",
        };

        for (major_name, category, ranks) in *majors {
            let major_id: Uuid = sqlx::query_scalar(
                "INSERT INTO majors (institution_id, name, category, keywords)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (institution_id, name) DO UPDATE
                 SET category = EXCLUDED.category, keywords = EXCLUDED.keywords, updated_at = now()
                 RETURNING id",
            )
            .bind(institution_id)
            .bind(major_name)
            .bind(category)
            .bind(&[major_name.to_string(), track_keyword.to_string()])
            .fetch_one(&mut **tx)
            .await
            .with_context(|| format!("写入演示专业 {name}/{major_name} 失败"))?;

            // 近三年录取数据：位次 + 复试线 + 招生计划 + 报考数（按位次推算，贴近真实）。
            // 位次下限钳到 1：头部院校（如北大 25~30 名）减 30 会得到 0 或负数。
            for (offset, rank) in ranks.iter().enumerate() {
                let year = 2025 - offset as i32;
                let min_rank = (rank - 30).max(1);
                let max_rank = (rank + 30).max(min_rank + 1);
                // 复试线：位次越小（越好）分数越高，范围 300~400
                let min_score = (300 + (5000 - rank).max(0) / 40).min(400);
                let max_score = min_score + 8;
                // 招生计划：位次越大（越靠后）招生越多
                let plan_count = (rank / 25).max(3);
                // 报考数：报录比随位次增大而升高（3:1 ~ 8:1）
                let applied_count = plan_count * (3 + rank / 1500);
                sqlx::query(
                    "INSERT INTO admission_records
                        (major_id, year, exam_type, min_rank, max_rank, min_score, max_score, plan_count, applied_count)
                     VALUES ($1, $2, 'kaoyan', $3, $4, $5, $6, $7, $8)
                     ON CONFLICT (major_id, year, exam_type) DO UPDATE
                     SET min_rank = EXCLUDED.min_rank, max_rank = EXCLUDED.max_rank,
                         min_score = EXCLUDED.min_score, max_score = EXCLUDED.max_score,
                         plan_count = EXCLUDED.plan_count, applied_count = EXCLUDED.applied_count,
                         updated_at = now()",
                )
                .bind(major_id)
                .bind(year)
                .bind(min_rank)
                .bind(max_rank)
                .bind(min_score)
                .bind(max_score)
                .bind(plan_count)
                .bind(applied_count)
                .execute(&mut **tx)
                .await
                .with_context(|| format!("写入演示分数线 {name}/{major_name}/{year} 失败"))?;
            }
        }

        // 学生收藏前 3 所（kind='favorite'，语义见 0012 迁移）。
        if name.starts_with("清华") || name.starts_with("北京邮电") || name.starts_with("西安电子")
        {
            sqlx::query(
                "INSERT INTO study_targets (student_id, kind, institution_id, status)
                 VALUES ($1, 'favorite', $2, 'considering')
                 ON CONFLICT (student_id, kind, institution_id, major_id) DO NOTHING",
            )
            .bind(student_id)
            .bind(institution_id)
            .execute(&mut **tx)
            .await
            .with_context(|| format!("写入演示收藏 {name} 失败"))?;
        }
    }
    Ok(())
}

/// 演示语料：(标题, 分类 slug, 发文单位, 文号, 片段列表)
///
/// 片段手工按语义切好，模拟"解析 → 切分"结果；不写 `embedding`，
/// 因此开箱即走关键词检索；配置 Embedding 后点"重新入库"即可补齐向量。
const DEMO_DOCS: &[(&str, &str, &str, &str, &[&str])] = &[
    (
        "考研报名与网上确认操作指南",
        "postgrad",
        "研究生院",
        "YJS-2026-01",
        &[
            "一、报名时间与入口\n预报名一般在 9 月下旬，正式报名为 10 月 5 日至 10 月 25 日，每天 9:00-22:00，入口为中国研究生招生信息网。逾期不再补报，也不得修改报名信息。",
            "二、网上确认材料\n应届生需上传学生证或在读证明、身份证正反面；往届生需上传毕业证、学位证与工作或户籍证明。所有材料要求 JPG/PNG，单张不超过 5MB，模糊或遮挡会被退回重传。",
            "三、常见退回原因\n照片背景非纯色、身份证边缘被裁切、学生证注册章缺失、报考点选择与户籍/学籍不符。退回后须在报考点规定时间内重新提交，错过即报名无效。",
        ],
    ),
    (
        "推免（保研）材料准备清单",
        "postgrad",
        "教务处",
        "JW-2025-18",
        &[
            "一、核心材料\n成绩单（教务处盖章）、专业排名证明、英语四六级成绩单、科研与竞赛证明、个人陈述、两封副教授以上推荐信。部分院校要求提交本科培养方案对照表。",
            "二、个人陈述写法\n结构建议：研究兴趣来源 → 已完成的科研训练 → 目标方向的理解 → 未来研究计划。避免写成简历复述，篇幅控制在 1500 字以内。",
            "三、时间节点\n夏令营集中在 6-7 月，预推免为 9 月，系统填报在 9 月 28 日开放。拿到多个 offer 后须在规定时间内确认接收，一旦确认不可更改。",
        ],
    ),
    (
        "考研择校：把冲稳保建立在位次上",
        "postgrad",
        "学生发展中心",
        "XS-2026-03",
        &[
            "一、用位次而不是分数比较\n不同年份试题难度不同，分数线会漂移，但招生位次相对稳定。建议取目标院校专业近三年录取最低位次的中位数作为基准。",
            "二、冲稳保三档\n冲刺院校：位次比自身预估高 10%-20%；稳妥院校：与自身位次基本持平；保底院校：位次低于自身 20% 以上。三档各准备 2-3 所，避免只盯一所。",
            "三、避开只看分数线的坑\n部分院校公布的是复试线而非录取线，且存在单科线、差额复试比例等隐性门槛，需要同时看招生人数与复试比例。",
        ],
    ),
    (
        "简历项目经历怎么写：STAR 法",
        "resume",
        "就业指导中心",
        "JY-2026-06",
        &[
            "一、STAR 结构\nSituation（背景）→ Task（任务）→ Action（你做了什么）→ Result（结果）。校招简历每条经历控制在 3 行以内，重点写 Action 与 Result。",
            "二、量化结果\n把“提升了系统性能”改成“把接口 P99 从 800ms 降到 120ms，支撑日均 20 万次调用”。没有精确数据时可用区间估计并说明口径。",
            "三、常见问题\n只写职责不写结果、堆砌技术名词、项目描述与岗位无关。投递前按岗位 JD 调整关键词顺序，但不要编造未做过的内容。",
        ],
    ),
    (
        "秋招信息核验：识别收费陷阱",
        "employ",
        "就业指导中心",
        "JY-2026-09",
        &[
            "一、三条红线\n任何以“培训费、押金、服装费、体检费”名义向学生收费的招聘均属违规；要求上交身份证原件、毕业证原件的需警惕；承诺“包过、包分配”的多为虚假宣传。",
            "二、核验企业资质\n通过国家企业信用信息公示系统查询营业执照、经营状态与行政处罚；核对招聘邮箱域名是否与企业官网一致，警惕个人邮箱收简历。",
            "三、遇到问题怎么办\n保留聊天记录、转账凭证与招聘页面截图，第一时间联系学校就业指导中心，并向当地人社部门或 12333 投诉举报。",
        ],
    ),
    (
        "面试被问项目难点怎么回答",
        "interview",
        "就业指导中心",
        "JY-2026-12",
        &[
            "一、先讲清难点是什么\n把难点具体化为技术约束或协作约束，例如“并发写入导致数据不一致”“历史数据无法回滚”，而不是笼统地说“时间紧任务重”。",
            "二、讲你的判断过程\n面试官更关心你怎么权衡：列出 2-3 个候选方案，说明取舍依据（改造成本、风险、可回滚性），再讲最终选择。",
            "三、讲结果与复盘\n给出可验证的结果，并说明如果重做会怎么改。承认边界与不足比强行包装更加分。",
        ],
    ),
    (
        "留学申请文书：个人陈述开篇三法",
        "abroad",
        "国际交流处",
        "GJ-2026-02",
        &[
            "一、场景切入\n用一个具体场景或细节开场，代替“从小我就热爱”式表述。场景要与申请方向相关，并能自然引出后续动机。",
            "二、问题切入\n提出一个你真正想解决的问题，说明为什么现有方法不够，再讲你为这个问题做过什么准备。",
            "三、避免的写法\n空泛的价值宣言、复制模板的成长故事、与项目无关的家庭叙事。整篇控制在 800-1000 词，每个段落只讲一件事。",
        ],
    ),
];

/// 写入演示语料（文档 + 已切分片段）。幂等：按 `storage_key` 判重。
async fn seed_knowledge_docs(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    school_id: Uuid,
    admin_id: Uuid,
) -> Result<()> {
    use sha2::{Digest, Sha256};

    for (index, (title, category, authority, doc_no, chunks)) in DEMO_DOCS.iter().enumerate() {
        let full_text = chunks.join("\n");
        let file_hash = format!("{:x}", Sha256::digest(full_text.as_bytes()));
        let storage_key = format!("documents/demo/{:02}.txt", index + 1);

        let document_id: Option<Uuid> = sqlx::query_scalar(
            "WITH ins AS ( \
                 INSERT INTO documents \
                 (school_id, title, category, source_type, document_no, issuing_authority, \
                  original_file_name, storage_key, file_hash, mime_type, file_ext, size_bytes, \
                  processing_status, publish_status, uploaded_by, published_at) \
                 VALUES ($1, $2, $3, 'upload', $4, $5, $6, $7, $8, 'text/plain', 'txt', $9, \
                         'succeeded', 'published', $10, now()) \
                 ON CONFLICT DO NOTHING \
                 RETURNING id \
             ) \
             SELECT id FROM ins \
             UNION ALL SELECT id FROM documents WHERE storage_key = $7 \
             LIMIT 1",
        )
        .bind(school_id)
        .bind(*title)
        .bind(*category)
        .bind(*doc_no)
        .bind(*authority)
        .bind(format!("{:02}-{}.txt", index + 1, category))
        .bind(&storage_key)
        .bind(&file_hash)
        .bind(full_text.chars().count() as i64)
        .bind(admin_id)
        .fetch_optional(&mut **tx)
        .await
        .with_context(|| format!("写入演示语料 {title} 失败"))?;

        let Some(document_id) = document_id else {
            continue;
        };

        let existing: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM document_chunks WHERE document_id = $1")
                .bind(document_id)
                .fetch_one(&mut **tx)
                .await
                .with_context(|| format!("统计演示语料片段 {title} 失败"))?;
        if existing > 0 {
            continue;
        }

        for (chunk_index, content) in chunks.iter().enumerate() {
            sqlx::query(
                "INSERT INTO document_chunks \
                 (document_id, chunk_index, content, heading_path) \
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(document_id)
            .bind(chunk_index as i32)
            .bind(*content)
            .bind(content.split('\n').next().unwrap_or(""))
            .execute(&mut **tx)
            .await
            .with_context(|| format!("写入演示语料片段 {title}#{chunk_index} 失败"))?;
        }
    }

    Ok(())
}
