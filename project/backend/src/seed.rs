//! 演示初始数据种子：内置账号（1 管理员 + 4 教师 + 23 学生）、学生档案、
//! 院校专业库演示数据、知识库语料与职位。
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
//! 2026-11-11：平台仅服务科文学院，移除 schools 绑定；
//! 内置 23 学生 + 4 教师账号并完善学生档案（学院/专业/年级/班级/GPA/目标方向/技能）。

use anyhow::{Context, Result};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::ports::PasswordHasher;
use crate::infrastructure::password::Argon2PasswordHasher;

/// 种子事务咨询锁键（`pg_advisory_xact_lock`，随事务释放）。
const SEED_LOCK_KEY: &str = "campuslife_seed_demo";

const DEMO_PASSWORD: &str = "abc123456";

/// 装载结果摘要（由调用方决定打印还是记日志）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedSummary {
    pub student_total: usize,
    pub teacher_total: usize,
}

/// 演示教师：(username, 姓名, 邮箱, 手机号)
const DEMO_TEACHERS: &[(&str, &str, &str, &str)] = &[
    (
        "teacher",
        "李文静",
        "liwenjing@campuspilot.cn",
        "13901010001",
    ),
    (
        "wangzhiyuan",
        "王志远",
        "wangzhiyuan@campuspilot.cn",
        "13901010002",
    ),
    (
        "chenxiaomei",
        "陈晓梅",
        "chenxiaomei@campuspilot.cn",
        "13901010003",
    ),
    (
        "zhaojianguo",
        "赵建国",
        "zhaojianguo@campuspilot.cn",
        "13901010004",
    ),
];

/// 演示学生：(username, 姓名, 学号, 邮箱, 手机号, 学院, 专业, 年级, 班级, GPA, 目标方向, 技能标签)
///
/// 目标方向取值：employ / kaoyan / baoyan / abroad / undecided；
/// 技能标签 slug 与 tags(kind='skill') 字典一致（0029 迁移播种）。
const DEMO_STUDENTS: &[(
    &str,
    &str,
    &str,
    &str,
    &str,
    &str,
    &str,
    &str,
    &str,
    f64,
    &str,
    &[&str],
)] = &[
    // 信息工程学院 · 软件工程
    (
        "student",
        "许星河",
        "2023041199",
        "xuxinghe@stu.edu.cn",
        "15912340011",
        "信息工程学院",
        "软件工程",
        "2023级",
        "软工2302班",
        3.41,
        "employ",
        &[
            "java",
            "spring-boot",
            "mysql",
            "redis",
            "rabbitmq",
            "junit",
            "docker",
            "git",
            "linux",
        ],
    ),
    (
        "zhangwei",
        "张伟",
        "2023010101",
        "zhangwei@stu.edu.cn",
        "15912340001",
        "信息工程学院",
        "软件工程",
        "2023级",
        "软工2301班",
        3.62,
        "employ",
        &["java", "spring-boot", "mysql", "redis", "git", "linux"],
    ),
    (
        "linyang",
        "林阳",
        "2023010102",
        "linyang@stu.edu.cn",
        "15912340002",
        "信息工程学院",
        "软件工程",
        "2023级",
        "软工2301班",
        3.28,
        "employ",
        &[
            "vue",
            "javascript",
            "typescript",
            "html-css",
            "nodejs",
            "git",
        ],
    ),
    (
        "chenjia",
        "陈佳",
        "2023010103",
        "chenjia@stu.edu.cn",
        "15912340003",
        "信息工程学院",
        "软件工程",
        "2023级",
        "软工2302班",
        3.55,
        "kaoyan",
        &[
            "python",
            "sql",
            "data-structure",
            "operation-system",
            "computer-network",
        ],
    ),
    (
        "huanglei",
        "黄磊",
        "2022010104",
        "huanglei@stu.edu.cn",
        "15912340004",
        "信息工程学院",
        "软件工程",
        "2022级",
        "软工2201班",
        3.15,
        "employ",
        &["spring-boot", "mybatis", "mysql", "rabbitmq", "docker"],
    ),
    // 信息工程学院 · 计算机科学与技术
    (
        "wangfang",
        "王芳",
        "2022010105",
        "wangfang@stu.edu.cn",
        "15912340005",
        "信息工程学院",
        "计算机科学与技术",
        "2022级",
        "计科2201班",
        3.78,
        "baoyan",
        &[
            "cpp",
            "data-structure",
            "operation-system",
            "computer-network",
            "linux",
            "git",
        ],
    ),
    (
        "liuyang",
        "刘洋",
        "2022010106",
        "liuyang@stu.edu.cn",
        "15912340006",
        "信息工程学院",
        "计算机科学与技术",
        "2022级",
        "计科2201班",
        3.44,
        "kaoyan",
        &["python", "machine-learning", "data-analysis", "sql"],
    ),
    (
        "zhouxin",
        "周欣",
        "2024010107",
        "zhouxin@stu.edu.cn",
        "15912340007",
        "信息工程学院",
        "计算机科学与技术",
        "2024级",
        "计科2401班",
        3.05,
        "undecided",
        &["c", "data-structure", "html-css"],
    ),
    (
        "sunlei",
        "孙磊",
        "2024010108",
        "sunlei@stu.edu.cn",
        "15912340008",
        "信息工程学院",
        "计算机科学与技术",
        "2024级",
        "计科2401班",
        3.36,
        "employ",
        &["go", "docker", "kubernetes", "linux", "git"],
    ),
    // 信息工程学院 · 数据科学与大数据技术
    (
        "wuqian",
        "吴倩",
        "2023010109",
        "wuqian@stu.edu.cn",
        "15912340009",
        "信息工程学院",
        "数据科学与大数据技术",
        "2023级",
        "大数据2301班",
        3.52,
        "kaoyan",
        &[
            "python",
            "sql",
            "data-analysis",
            "machine-learning",
            "postgresql",
        ],
    ),
    (
        "xuting",
        "徐婷",
        "2023010110",
        "xuting@stu.edu.cn",
        "15912340010",
        "信息工程学院",
        "数据科学与大数据技术",
        "2023级",
        "大数据2301班",
        3.21,
        "employ",
        &["sql", "python", "data-analysis", "office"],
    ),
    (
        "zhumin",
        "朱敏",
        "2024010111",
        "zhumin@stu.edu.cn",
        "15912340012",
        "信息工程学院",
        "数据科学与大数据技术",
        "2024级",
        "大数据2401班",
        3.49,
        "abroad",
        &["python", "data-analysis", "machine-learning"],
    ),
    // 信息工程学院 · 网络工程
    (
        "huhao",
        "胡浩",
        "2023010112",
        "huhao@stu.edu.cn",
        "15912340013",
        "信息工程学院",
        "网络工程",
        "2023级",
        "网工2301班",
        2.96,
        "employ",
        &["linux", "computer-network", "python", "docker"],
    ),
    (
        "guojing",
        "郭静",
        "2022010113",
        "guojing@stu.edu.cn",
        "15912340014",
        "信息工程学院",
        "网络工程",
        "2022级",
        "网工2201班",
        3.33,
        "employ",
        &["computer-network", "linux", "python", "git"],
    ),
    // 信息工程学院 · 物联网工程
    (
        "heping",
        "何平",
        "2024010114",
        "heping@stu.edu.cn",
        "15912340015",
        "信息工程学院",
        "物联网工程",
        "2024级",
        "物联网2401班",
        3.10,
        "undecided",
        &["cpp", "computer-network", "python"],
    ),
    (
        "gaofei",
        "高飞",
        "2022010115",
        "gaofei@stu.edu.cn",
        "15912340016",
        "信息工程学院",
        "物联网工程",
        "2022级",
        "物联网2201班",
        3.58,
        "kaoyan",
        &["cpp", "linux", "data-structure", "operation-system"],
    ),
    // 商学院 · 电子商务 / 信息管理
    (
        "linyue",
        "林悦",
        "2023010116",
        "linyue@stu.edu.cn",
        "15912340017",
        "商学院",
        "电子商务",
        "2023级",
        "电商2301班",
        3.27,
        "employ",
        &["office", "data-analysis", "html-css"],
    ),
    (
        "luoqi",
        "罗琪",
        "2023010117",
        "luoqi@stu.edu.cn",
        "15912340018",
        "商学院",
        "信息管理与信息系统",
        "2023级",
        "信管2301班",
        3.40,
        "employ",
        &["sql", "python", "office", "data-analysis"],
    ),
    (
        "songnan",
        "宋楠",
        "2022010118",
        "songnan@stu.edu.cn",
        "15912340019",
        "商学院",
        "信息管理与信息系统",
        "2022级",
        "信管2201班",
        3.66,
        "baoyan",
        &["sql", "python", "machine-learning", "data-analysis"],
    ),
    // 人文学院 · 网络与新媒体
    (
        "tangyu",
        "唐宇",
        "2024010119",
        "tangyu@stu.edu.cn",
        "15912340020",
        "人文学院",
        "网络与新媒体",
        "2024级",
        "新媒体2401班",
        2.88,
        "undecided",
        &["office", "html-css"],
    ),
    (
        "fengxue",
        "冯雪",
        "2023010120",
        "fengxue@stu.edu.cn",
        "15912340021",
        "人文学院",
        "网络与新媒体",
        "2023级",
        "新媒体2301班",
        3.19,
        "abroad",
        &["office", "html-css", "javascript"],
    ),
    // 外国语学院 · 英语
    (
        "dengkai",
        "邓凯",
        "2023010121",
        "dengkai@stu.edu.cn",
        "15912340022",
        "外国语学院",
        "英语",
        "2023级",
        "英语2301班",
        3.02,
        "employ",
        &["office"],
    ),
    (
        "caoying",
        "蔡颖",
        "2022010122",
        "caoying@stu.edu.cn",
        "15912340023",
        "外国语学院",
        "英语",
        "2022级",
        "英语2201班",
        3.71,
        "kaoyan",
        &["office", "data-analysis"],
    ),
];

/// 装载演示初始数据（幂等；单事务；并发时经咨询锁串行化）。
pub async fn seed_demo(pool: &PgPool, hasher: &Argon2PasswordHasher) -> Result<SeedSummary> {
    let mut tx = pool.begin().await.context("开启数据库事务失败")?;

    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
        .bind(SEED_LOCK_KEY)
        .execute(&mut *tx)
        .await
        .context("获取种子咨询锁失败")?;

    let admin_id = upsert_account(
        &mut tx,
        hasher,
        "admin",
        "admin",
        "陈立衡",
        "就业中心老师",
        "admin@campuspilot.cn",
        "13800138000",
    )
    .await?;

    let mut teacher_id = Uuid::nil();
    for (username, name, email, phone) in DEMO_TEACHERS {
        let id = upsert_account(
            &mut tx, hasher, username, "teacher", name, name, email, phone,
        )
        .await
        .with_context(|| format!("写入演示教师 {username} 失败"))?;
        if *username == "teacher" {
            teacher_id = id;
        }
    }

    // 学生账号 + 学籍档案；姓名/邮箱/手机号/学号/画像每次启动对齐演示数据（幂等）。
    for (
        username,
        name,
        student_no,
        email,
        phone,
        college,
        major,
        grade,
        class,
        gpa,
        goal,
        skills,
    ) in DEMO_STUDENTS
    {
        let user_id = upsert_account(
            &mut tx, hasher, username, "student", name, name, email, phone,
        )
        .await
        .with_context(|| format!("写入演示学生 {username} 失败"))?;

        sqlx::query(
            "INSERT INTO student_profiles
                 (user_id, student_no, college, major, grade, class_name, gpa,
                  goal_direction, skill_tags)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9::text[])
             ON CONFLICT (user_id) DO UPDATE
             SET student_no = EXCLUDED.student_no,
                 college = EXCLUDED.college,
                 major = EXCLUDED.major,
                 grade = EXCLUDED.grade,
                 class_name = EXCLUDED.class_name,
                 gpa = EXCLUDED.gpa,
                 goal_direction = EXCLUDED.goal_direction,
                 skill_tags = EXCLUDED.skill_tags,
                 updated_at = now()",
        )
        .bind(user_id)
        .bind(student_no)
        .bind(college)
        .bind(major)
        .bind(grade)
        .bind(class)
        .bind(*gpa)
        .bind(goal)
        .bind(*skills)
        .execute(&mut *tx)
        .await
        .with_context(|| format!("写入演示学生档案 {username} 失败"))?;
    }

    let tag_ids = seed_tags(&mut tx).await?;
    let student_id = demo_student_id(&mut tx, "student").await?;
    seed_institutions(&mut tx, student_id, &tag_ids).await?;
    seed_knowledge_docs(&mut tx, admin_id).await?;
    seed_jobs(&mut tx, teacher_id).await?;
    seed_applications(&mut tx, admin_id).await?;

    tx.commit().await.context("提交数据库事务失败")?;

    Ok(SeedSummary {
        student_total: DEMO_STUDENTS.len(),
        teacher_total: DEMO_TEACHERS.len(),
    })
}

async fn demo_student_id(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    username: &str,
) -> Result<Uuid> {
    let id: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE username = $1")
        .bind(username)
        .fetch_one(&mut **tx)
        .await
        .with_context(|| format!("查询演示学生 {username} 失败"))?;
    Ok(id)
}

/// 写入演示账号（幂等）：演示名/邮箱/手机号/角色每次启动对齐，
/// 密码哈希同步刷新（演示口令 abc123456）。
async fn upsert_account(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    hasher: &Argon2PasswordHasher,
    username: &str,
    role: &str,
    display_name: &str,
    bio: &str,
    email: &str,
    phone: &str,
) -> Result<Uuid> {
    let password_hash = hasher
        .hash(DEMO_PASSWORD)
        .map_err(|err| anyhow::anyhow!("生成演示口令哈希失败：{err:?}"))?;

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, status, role, display_name, email, phone, bio) \
         VALUES ($1, $2, 'active', $3, $4, $5, $6, $7) \
         ON CONFLICT (username) DO UPDATE \
         SET password_hash = EXCLUDED.password_hash, status = 'active', role = EXCLUDED.role, \
             display_name = EXCLUDED.display_name, email = EXCLUDED.email, \
             phone = EXCLUDED.phone, bio = EXCLUDED.bio, \
             updated_at = now() \
         RETURNING id",
    )
    .bind(username)
    .bind(password_hash)
    .bind(role)
    .bind(display_name)
    .bind(email)
    .bind(phone)
    .bind(bio)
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
    for (idx, (title, company, emp_type, location, smin, smax, degree, skills, desc, cat_slug)) in
        DEMO_JOBS.iter().enumerate()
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

        // 演示浏览量：仅首次播种时写入（view_count 仍为 0），不覆盖真实访问累计
        let base_views = 6 + (idx * 7) % 29;
        sqlx::query("UPDATE jobs SET view_count = $2 WHERE id = $1 AND view_count = 0")
            .bind(job_id)
            .bind(base_views as i64)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

/// 演示投递：(学生用户名, 职位标题, 公司, 投递状态, 简历标题, 自荐信, 最近处理备注)
///
/// 覆盖 `applications.status` 全部业务状态，使管理端「投递处理 / 面试与 Offer」
/// 两个页签在首次启动即有真实数据；同一学生对同一职位只建一条活跃投递。
const DEMO_APPLICATIONS: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
    (
        "zhangwei",
        "Java后端开发工程师",
        "字节跳动",
        "interview",
        "后端开发求职简历",
        "熟悉 Spring Boot 与 MySQL 调优，希望在字节的高并发场景继续深入。",
        "技术一面已通过，二面安排在周三下午",
    ),
    (
        "linyang",
        "前端开发工程师",
        "腾讯",
        "screening",
        "前端开发求职简历",
        "做过三个 Vue 中后台项目，关注交互细节与首屏性能。",
        "简历初筛通过，等待业务部门确认",
    ),
    (
        "wuqian",
        "数据分析师",
        "美团",
        "submitted",
        "数据分析求职简历",
        "熟练使用 Python 与 SQL 做业务归因分析，做过校园消费行为研究。",
        "学生提交投递",
    ),
    (
        "sunlei",
        "Go后端开发工程师",
        "字节跳动",
        "offer",
        "后端开发求职简历",
        "有 Kubernetes 集群运维与 Go 微服务开发经验，能快速上手。",
        "Offer 已发出，等待学生确认",
    ),
    (
        "wangfang",
        "算法工程师",
        "阿里巴巴",
        "accepted",
        "算法方向求职简历",
        "推免方向为机器学习，复现过多篇推荐系统论文。",
        "学生已接受 Offer，进入入职准备",
    ),
    (
        "chenjia",
        "测试开发工程师",
        "网易",
        "rejected",
        "测试开发求职简历",
        "熟悉接口自动化与性能压测，参与过学院系统测试。",
        "岗位已招满，本轮不再推进",
    ),
    (
        "huanglei",
        "运维工程师",
        "百度",
        "interview",
        "运维开发求职简历",
        "做过 Docker 容器化改造与监控告警体系搭建。",
        "初面已安排，线上面试",
    ),
    (
        "xuting",
        "数据分析师",
        "美团",
        "submitted",
        "数据分析求职简历",
        "擅长用 SQL 做多表关联与指标口径梳理。",
        "学生提交投递",
    ),
];

/// 投递状态对应的完整流转路径（按顺序生成 `application_events` 时间线）。
fn application_status_path(status: &str) -> &'static [&'static str] {
    match status {
        "screening" => &["submitted", "screening"],
        "interview" => &["submitted", "screening", "interview"],
        "offer" => &["submitted", "screening", "interview", "offer"],
        "accepted" => &["submitted", "screening", "interview", "offer", "accepted"],
        "rejected" => &["submitted", "rejected"],
        "withdrawn" => &["submitted", "withdrawn"],
        _ => &["submitted"],
    }
}

/// 演示投递及其时间线 / 面试 / Offer：一次性把管理端招聘流转页签填满。
async fn seed_applications(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    operator_id: Uuid,
) -> Result<()> {
    for (username, job_title, company, status, resume_title, cover, remark) in DEMO_APPLICATIONS {
        let student_id: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM users WHERE username = $1")
                .bind(username)
                .fetch_optional(&mut **tx)
                .await
                .with_context(|| format!("查询演示学生 {username} 失败"))?;
        let Some(student_id) = student_id else {
            continue;
        };

        let job_id: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM jobs WHERE title = $1 AND company = $2 ORDER BY created_at LIMIT 1",
        )
        .bind(job_title)
        .bind(company)
        .fetch_optional(&mut **tx)
        .await
        .with_context(|| format!("查询演示职位 {job_title} 失败"))?;
        let Some(job_id) = job_id else {
            continue;
        };

        // 确保演示简历存在并刷新为最新模板（需在投递幂等跳过之前执行，
        // 否则已有投递的学生其简历内容不会再被更新）
        let resume_id =
            ensure_demo_resume(tx, student_id, username, resume_title, job_title).await?;

        // 幂等：同一学生对同一职位的活跃投递（status <> 'withdrawn'）只建一次
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM applications WHERE job_id = $1 AND student_id = $2 \
             AND status <> 'withdrawn' LIMIT 1",
        )
        .bind(job_id)
        .bind(student_id)
        .fetch_optional(&mut **tx)
        .await?;
        if existing.is_some() {
            continue;
        }

        let application_id: Uuid = sqlx::query_scalar(
            "INSERT INTO applications (job_id, student_id, resume_id, status, cover_letter) \
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(job_id)
        .bind(student_id)
        .bind(resume_id)
        .bind(*status)
        .bind(cover)
        .fetch_one(&mut **tx)
        .await
        .with_context(|| format!("写入演示投递 {username} → {job_title} 失败"))?;

        seed_application_timeline(tx, application_id, status, operator_id, remark).await?;

        match *status {
            "interview" => {
                seed_demo_interview(tx, application_id, 1, 3, "online", "scheduled", operator_id)
                    .await?;
            }
            "offer" | "accepted" => {
                seed_demo_interview(
                    tx,
                    application_id,
                    1,
                    -6,
                    "onsite",
                    "completed",
                    operator_id,
                )
                .await?;
                seed_demo_interview(
                    tx,
                    application_id,
                    2,
                    -3,
                    "online",
                    "completed",
                    operator_id,
                )
                .await?;
                let offer_status = if *status == "accepted" {
                    "accepted"
                } else {
                    "issued"
                };
                seed_demo_offer(tx, application_id, job_title, offer_status).await?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// 演示简历：按 (学生, 标题) 幂等，缺失时补一份已通过审核的在线简历；
/// 已存在时用最新模板覆盖 content（标题为演示专用「××求职简历」，不会碰学生自建数据）。
///
/// 已通过状态不影响「简历审核」队列（队列只取 pending），但让投递有据可依；
/// `is_primary` 仅在该学生尚无主简历时置真，避免撞部分唯一索引。
async fn ensure_demo_resume(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    student_id: Uuid,
    username: &str,
    title: &str,
    job_title: &str,
) -> Result<Uuid> {
    let content = demo_resume_content(tx, username, job_title).await?;

    let existing: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM resumes WHERE student_id = $1 AND title = $2 LIMIT 1")
            .bind(student_id)
            .bind(title)
            .fetch_optional(&mut **tx)
            .await?;
    if let Some(id) = existing {
        sqlx::query("UPDATE resumes SET content = $2, updated_at = now() WHERE id = $1")
            .bind(id)
            .bind(&content)
            .execute(&mut **tx)
            .await
            .with_context(|| format!("更新演示简历 {title} 失败"))?;
        return Ok(id);
    }

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO resumes (student_id, title, is_primary, status, template, source, content) \
         VALUES ($1, $2, \
                 NOT EXISTS (SELECT 1 FROM resumes WHERE student_id = $1 AND is_primary), \
                 'approved', 'zh-default', 'online', $3) \
         RETURNING id",
    )
    .bind(student_id)
    .bind(title)
    .bind(content)
    .fetch_one(&mut **tx)
    .await
    .with_context(|| format!("写入演示简历 {title} 失败"))?;

    Ok(id)
}

/// 按职位关键词返回定制的（实践与实习经历条目, 项目经历条目）。
///
/// 条目结构与学生端在线编辑器一致（org/role/range/desc、name/role/range/desc/stack），
/// 保证两端预览渲染出的都是结构化条目而非降级文本。
fn demo_resume_experiences(job_title: &str) -> (Vec<serde_json::Value>, Vec<serde_json::Value>) {
    let jt = |keywords: &[&str]| keywords.iter().any(|k| job_title.contains(k));

    let practice;
    let projects;

    if jt(&["算法", "机器学习", "深度学习", "强化学习", "NLP", "推荐"]) {
        practice = vec![
            serde_json::json!({
                "org": "学院智能计算实验室",
                "role": "科研助理",
                "range": "2025.03-至今",
                "desc": "参与横向课题「校园舆情情感分析」，负责数据清洗与基线模型对比实验，整理实验报告 4 篇。"
            }),
            serde_json::json!({
                "org": "数学建模协会",
                "role": "副队长",
                "range": "2024.09-至今",
                "desc": "带队参加全国大学生数学建模竞赛（省级二等奖），负责特征工程与模型求解。"
            }),
        ];
        projects = vec![
            serde_json::json!({
                "name": "校园资讯个性化推荐 Demo",
                "role": "独立完成",
                "range": "2025.04-2025.07",
                "desc": "复现协同过滤 + 内容特征双路召回方案，在自建数据集上 Recall@10 达 0.62，完成答辩汇报。",
                "stack": ["Python", "PyTorch", "Pandas", "scikit-learn"]
            }),
            serde_json::json!({
                "name": "中文短文本分类比赛（Kaggle inClass）",
                "role": "模型负责人",
                "range": "2025.01-2025.03",
                "desc": "微调预训练模型做课程评价情感分类，F1 0.89 进入榜单前 5%，沉淀完整实验记录。",
                "stack": ["Transformers", "Python", "Jupyter"]
            }),
        ];
    } else if jt(&["数据", "商业分析", "用户增长", "BI", "风控"]) {
        practice = vec![
            serde_json::json!({
                "org": "校学生会·生活权益部",
                "role": "数据组负责人",
                "range": "2024.09-2025.06",
                "desc": "基于食堂与超市匿名消费数据做满意度归因分析，输出 3 份数据简报，推动 2 项窗口整改。"
            }),
            serde_json::json!({
                "org": "某互联网公司·数据分析岗（暑期实习）",
                "role": "实习分析师",
                "range": "2025.07-2025.09",
                "desc": "负责活动复盘看板的口径梳理与 SQL 取数，参与 A/B 实验评估，独立产出周报模板被小组沿用。"
            }),
        ];
        projects = vec![
            serde_json::json!({
                "name": "校园消费行为分析",
                "role": "组长",
                "range": "2025.03-2025.06",
                "desc": "对 2.1 万条脱敏流水做 RFM 分层与时段热力分析，识别 4 类典型消费画像并给出运营建议。",
                "stack": ["Python", "Pandas", "SQL", "Matplotlib"]
            }),
            serde_json::json!({
                "name": "电商用户复购预测",
                "role": "独立完成",
                "range": "2024.11-2025.02",
                "desc": "天池新人赛方案复现，特征重要性筛选 + LightGBM 调参，线下 AUC 0.83。",
                "stack": ["Python", "LightGBM", "SQL"]
            }),
        ];
    } else if jt(&["测试", "QA"]) {
        practice = vec![
            serde_json::json!({
                "org": "学院教务系统运维组",
                "role": "测试志愿者",
                "range": "2024.10-2025.05",
                "desc": "承担选课高峰期回归测试，累计提交有效缺陷单 47 个，编写选课模块测试用例 120+ 条。"
            }),
            serde_json::json!({
                "org": "某外包测试团队（暑期实习）",
                "role": "测试实习生",
                "range": "2025.07-2025.09",
                "desc": "参与政务类 App 兼容性测试与接口验证，学习缺陷生命周期管理与测试左移实践。"
            }),
        ];
        projects = vec![
            serde_json::json!({
                "name": "接口自动化测试框架",
                "role": "独立开发",
                "range": "2025.02-2025.05",
                "desc": "基于 pytest + requests 的数据驱动测试框架，支持 YAML 用例与 Allure 报告，覆盖 30+ 接口。",
                "stack": ["Python", "pytest", "requests", "Allure", "Jenkins"]
            }),
            serde_json::json!({
                "name": "校园服务平台性能压测",
                "role": "核心成员",
                "range": "2024.12-2025.01",
                "desc": "用 JMeter 对选课接口做梯度压测，定位数据库慢查询 3 处并给出索引优化建议。",
                "stack": ["JMeter", "PostgreSQL", "Linux"]
            }),
        ];
    } else if jt(&["运维", "SRE", "DevOps", "云原生", "容器"]) {
        practice = vec![
            serde_json::json!({
                "org": "校IT服务中心",
                "role": "运维助理",
                "range": "2024.11-至今",
                "desc": "维护 6 台实验课服务器，负责巡检脚本与备份策略，参与 2 次故障复盘并沉淀 SOP 文档。"
            }),
            serde_json::json!({
                "org": "学院开源社团",
                "role": "基础设施组组长",
                "range": "2024.09-至今",
                "desc": "为社团 5 个项目搭建统一 CI/CD 流水线，部署耗时从手动 30 分钟降至 5 分钟。"
            }),
        ];
        projects = vec![
            serde_json::json!({
                "name": "校园服务容器化改造",
                "role": "主力",
                "range": "2025.03-2025.06",
                "desc": "将 3 个单体服务迁移至 Docker Compose + Nginx 反代，配置健康检查与日志轮转，可用性提升至 99.9%。",
                "stack": ["Docker", "Nginx", "Shell", "Prometheus"]
            }),
            serde_json::json!({
                "name": "个人监控告警平台",
                "role": "独立开发",
                "range": "2024.12-2025.02",
                "desc": "Prometheus + Grafana 监控实验室服务器，配置 CPU/磁盘/证书过期三类告警，接入企业微信机器人。",
                "stack": ["Prometheus", "Grafana", "Docker", "Linux"]
            }),
        ];
    } else if jt(&[
        "前端",
        "React",
        "Vue",
        "Web",
        "H5",
        "移动端",
        "全栈",
        "Node",
    ]) {
        practice = vec![
            serde_json::json!({
                "org": "校团委新媒体中心",
                "role": "前端开发",
                "range": "2024.09-2025.06",
                "desc": "负责「青春科文」系列 H5 活动页开发，累计上线 6 个页面，最高 PV 1.2w，首屏加载优化至 1s 内。"
            }),
            serde_json::json!({
                "org": "学院迎新志愿组",
                "role": "信息采集工具开发者",
                "range": "2024.09",
                "desc": "两周内上线迎新信息登记页（表单校验 + 导出 Excel），服务 2024 级新生 800 余人。"
            }),
        ];
        projects = vec![
            serde_json::json!({
                "name": "教务助手 Web 应用",
                "role": "前端负责人",
                "range": "2025.02-2025.06",
                "desc": "课表查询、成绩计算与空教室检索三合一工具，Vue3 + Vite 实现，全院 2000+ 学生在用。",
                "stack": ["Vue3", "TypeScript", "Vite", "Element Plus"]
            }),
            serde_json::json!({
                "name": "个人组件库及文档站",
                "role": "独立开发",
                "range": "2024.10-2025.01",
                "desc": "沉淀 12 个高频业务组件（级联选择、虚拟列表等），配套 VitePress 文档与在线 playground。",
                "stack": ["Vue3", "pnpm", "VitePress"]
            }),
        ];
    } else if jt(&["产品", "运营", "增长"]) {
        practice = vec![
            serde_json::json!({
                "org": "校学生会宣传部",
                "role": "副部长",
                "range": "2023.09-2024.09",
                "desc": "策划 3 场校级活动，累计参与 2000+ 人次，公众号粉丝增长 40%。"
            }),
            serde_json::json!({
                "org": "某教育科技公司·运营岗（暑期实习）",
                "role": "运营实习生",
                "range": "2025.07-2025.09",
                "desc": "负责社群日常运营与活动数据周报，搭建选题库并沉淀 20+ 条可复用文案模板。"
            }),
        ];
        projects = vec![
            serde_json::json!({
                "name": "校园二手交易平台产品设计",
                "role": "产品负责人",
                "range": "2025.03-2025.06",
                "desc": "完成竞品分析、用户访谈 12 人与全套 PRD，推动技术组按优先级分两期上线。",
                "stack": ["Axure", "墨刀", "Excel"]
            }),
            serde_json::json!({
                "name": "迎新服务需求调研",
                "role": "发起人",
                "range": "2024.09-2024.10",
                "desc": "设计问卷回收 560 份，聚类出 3 类新生痛点，推动学院上线 FAQ 专栏并接入自动答疑。",
                "stack": ["问卷星", "SPSS"]
            }),
        ];
    } else {
        // 后端 / 其他技术岗默认素材
        practice = vec![
            serde_json::json!({
                "org": "校IT服务中心·研发组",
                "role": "后端开发实习生",
                "range": "2025.03-2025.09",
                "desc": "参与校园综合服务平台迭代，负责选课与报修模块接口开发，高峰期日请求 3w+，接口平均响应 < 80ms。"
            }),
            serde_json::json!({
                "org": "学院科技创新协会",
                "role": "技术部部长",
                "range": "2024.09-至今",
                "desc": "组织 2 期后端技术训练营（框架入门与数据库调优主题），累计培训 60 余人。"
            }),
        ];
        projects = vec![
            serde_json::json!({
                "name": "校园二手交易平台",
                "role": "后端负责人",
                "range": "2024.10-2025.05",
                "desc": "负责鉴权、订单与消息模块设计，支撑全院 3000+ 注册用户，订单接口 P99 < 120ms。",
                "stack": ["Java", "Spring Boot", "PostgreSQL", "Redis", "RabbitMQ"]
            }),
            serde_json::json!({
                "name": "分布式短链服务",
                "role": "独立开发",
                "range": "2025.06-2025.08",
                "desc": "Go 实现的高并发短链服务，布隆过滤器防穿透 + 双 buffer 预生成号段，单机压测 QPS 8k+。",
                "stack": ["Go", "Redis", "MySQL", "Docker"]
            }),
        ];
    }

    (practice, projects)
}

/// 生成一份内容完整的演示简历 content jsonb。
///
/// 结构与学生端在线编辑器完全一致（基本信息/教育经历/实践与实习经历/项目经历/技能），
/// 学生档案（姓名/学号/电话/邮箱/专业/GPA）取自 `DEMO_STUDENTS`，技能中文标签查 tags 字典。
async fn demo_resume_content(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    username: &str,
    job_title: &str,
) -> Result<serde_json::Value> {
    let profile = DEMO_STUDENTS.iter().find(|s| s.0 == username);
    let (name, email, phone, major, grade, gpa, skill_slugs) = match profile {
        Some(p) => (p.1, p.3, p.4, p.6, p.7, p.9, p.11),
        None => ("同学", "", "", "软件工程", "2023级", 3.3, &[] as &[&str]),
    };

    // 技能 slug → 中文标签（0029 迁移播种的 kind='skill' 字典）
    let dict: Vec<(String, String)> =
        sqlx::query_as("SELECT slug, name FROM tags WHERE kind = 'skill'")
            .fetch_all(&mut **tx)
            .await
            .unwrap_or_default();
    let skill_names: Vec<String> = skill_slugs
        .iter()
        .enumerate()
        .map(|(i, slug)| {
            let zh = dict
                .iter()
                .find(|(s, _)| s == *slug)
                .map(|(_, n)| n.as_str())
                .unwrap_or(slug);
            let level = ["熟练", "掌握", "了解"][i % 3];
            format!("{zh}（{level}）")
        })
        .collect();

    // 年级 → 在校区间（2023级 → 2023-2027）
    let start = grade
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>();
    let start_year: i32 = start.parse().unwrap_or(2023);
    let range = format!("{start_year}-{}", start_year + 4);

    let (practice, projects) = demo_resume_experiences(job_title);

    Ok(serde_json::json!({
        "sections": [
            {
                "title": "基本信息",
                "items": [
                    format!("姓名：{name}"),
                    format!("电话：{phone}"),
                    format!("邮箱：{email}"),
                    format!("求职意向：{job_title}")
                ]
            },
            {
                "title": "教育经历",
                "items": [{
                    "school": "科文学院",
                    "major": major,
                    "degree": "本科",
                    "range": range,
                    "gpa": format!("{gpa:.2}")
                }]
            },
            {
                "title": "实践与实习经历",
                "items": practice
            },
            {
                "title": "项目经历",
                "items": projects
            },
            {
                "title": "技能",
                "items": skill_names
            }
        ]
    }))
}

/// 按状态路径生成投递时间线（只追加表 `application_events`）。
async fn seed_application_timeline(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    application_id: Uuid,
    status: &str,
    operator_id: Uuid,
    remark: &str,
) -> Result<()> {
    let path = application_status_path(status);
    let step_hours = 18_i32;

    for (i, to_status) in path.iter().enumerate() {
        let from_status = if i == 0 { None } else { Some(path[i - 1]) };
        let hours_ago = (path.len() as i32 - i as i32) * step_hours;
        let payload = if i + 1 == path.len() {
            serde_json::json!({ "remark": remark })
        } else if i == 0 {
            serde_json::json!({ "remark": "学生提交投递" })
        } else {
            serde_json::json!({ "remark": "" })
        };

        sqlx::query(
            "INSERT INTO application_events \
                 (application_id, from_status, to_status, operator_id, payload, created_at) \
             VALUES ($1, $2, $3, $4, $5, now() - make_interval(hours => $6))",
        )
        .bind(application_id)
        .bind(from_status)
        .bind(*to_status)
        .bind(Some(operator_id))
        .bind(payload)
        .bind(hours_ago)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

/// 演示面试安排：`day_offset` 为正表示未来、为负表示已结束。
async fn seed_demo_interview(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    application_id: Uuid,
    round: i32,
    day_offset: i32,
    mode: &str,
    status: &str,
    interviewer_id: Uuid,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO interviews \
             (application_id, round, interviewer_id, scheduled_at, mode, location, meeting_url, status) \
         VALUES ($1, $2, $3, now() + make_interval(days => $4), $5, $6, $7, $8) \
         ON CONFLICT (application_id, round) DO NOTHING",
    )
    .bind(application_id)
    .bind(round)
    .bind(interviewer_id)
    .bind(day_offset)
    .bind(mode)
    .bind(if mode == "onsite" {
        Some("科技楼 A 座 3 层会议室")
    } else {
        None
    })
    .bind(if mode == "online" {
        Some("https://meeting.tencent.com/dm/demo-interview")
    } else {
        None
    })
    .bind(status)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// 演示 Offer：一条投递仅一份，`ON CONFLICT` 保证幂等。
async fn seed_demo_offer(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    application_id: Uuid,
    position: &str,
    status: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO offers (application_id, position, salary, expires_at, status, responded_at) \
         VALUES ($1, $2, $3, now() + interval '7 days', $4, \
                 CASE WHEN $4 = 'issued' THEN NULL ELSE now() END) \
         ON CONFLICT (application_id) DO NOTHING",
    )
    .bind(application_id)
    .bind(position)
    .bind("20k-28k · 14 薪")
    .bind(status)
    .execute(&mut **tx)
    .await?;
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

/// 同名专业的学位类型与方向简介（与 0040 迁移保持一致）。
const MAJOR_PROFILES: &[(&str, &str, &str)] = &[
    (
        "计算机科学与技术",
        "学硕",
        "面向计算机系统与算法理论，覆盖操作系统、编译原理、分布式系统等核心课程，就业面广、深造基础扎实。",
    ),
    (
        "软件工程",
        "学硕",
        "聚焦软件开发全生命周期，强调工程化实践与团队协作，毕业生以进入互联网企业研发岗为主。",
    ),
    (
        "软件工程技术",
        "职业本科",
        "面向软件开发与测试岗位，强化企业真实项目实训，产教融合、就业对口率高。",
    ),
    (
        "人工智能",
        "专硕",
        "以机器学习、深度学习与计算机视觉为核心，产学研结合紧密，适合继续读研或投身 AI 行业。",
    ),
    (
        "人工智能技术应用",
        "职业本科",
        "面向 AI 应用落地岗位，重点训练模型部署、数据处理与行业解决方案能力。",
    ),
    (
        "计算机科学",
        "海外硕士",
        "全英文授课，覆盖算法、系统与机器学习方向，可衔接海外博士深造或回国进入科技企业。",
    ),
    (
        "数据科学",
        "专硕",
        "以统计学习与数据工程为核心，培养从数据到决策的完整能力，互联网与金融行业需求旺盛。",
    ),
    (
        "数据科学与分析",
        "海外硕士",
        "结合统计建模、机器学习与大数据平台，面向商业分析与智能决策岗位。",
    ),
    (
        "电子信息工程",
        "专硕",
        "覆盖信号处理、嵌入式与通信系统，软硬结合，硬件与芯片方向就业稳定。",
    ),
    (
        "电子信息工程技术",
        "职业本科",
        "面向电子设备制造与智能硬件产业，注重实操训练与企业实习。",
    ),
    (
        "信息工程",
        "学硕",
        "融合信息处理与网络技术的宽口径专业，通信与互联网行业均可就业。",
    ),
    (
        "信息系统",
        "学硕",
        "聚焦企业级系统分析与信息管理，商科与技术交叉，咨询与数字化岗位对口。",
    ),
    (
        "微电子科学与工程",
        "学硕",
        "芯片设计、半导体器件与工艺方向，集成电路人才缺口大，深造价值高。",
    ),
    (
        "情报理工学",
        "海外硕士",
        "东京大学信息理工学系，覆盖计算机科学、数理信息学与智能系统，研究导向。",
    ),
    (
        "护理",
        "职业本科",
        "面向临床护理与健康管理，实操课程占比高，医疗健康行业就业稳定。",
    ),
    (
        "控制科学与工程",
        "学硕",
        "自动控制、机器人与智能系统方向，自动化与智能制造行业对口。",
    ),
    (
        "机械设计制造及自动化",
        "职业本科",
        "机械设计与智能制造融合，注重产教融合实训，装备制造企业需求稳定。",
    ),
    (
        "电子工程",
        "海外硕士",
        "电路与系统、通信与信号处理方向，全英文授课，衔接半导体与通信行业。",
    ),
    (
        "电子情报学",
        "海外硕士",
        "东京大学电子信息学系，覆盖电子系统与信息通信，研究氛围浓厚。",
    ),
    (
        "统计学",
        "学硕",
        "数理统计与数据分析并重，金融量化与互联网数据分析岗位需求大。",
    ),
    (
        "网络工程",
        "学硕",
        "网络架构、运维与安全方向，面向互联网与运营商网络岗位。",
    ),
    (
        "网络空间安全",
        "学硕",
        "密码学、系统安全与攻防技术，网安人才缺口大，政策红利明显。",
    ),
    (
        "计算机网络技术",
        "职业本科",
        "面向网络运维与系统集成岗位，注重组网实训与厂商认证。",
    ),
    (
        "遥感科学与技术",
        "学硕",
        "遥感影像处理与地理信息系统方向，测绘、国土与遥感企业对口。",
    ),
];

/// 按专业名取（学位类型, 简介）；未收录的专业回退为学硕 + 空简介。
fn major_profile(name: &str) -> (&'static str, &'static str) {
    MAJOR_PROFILES
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, d, i)| (*d, *i))
        .unwrap_or(("学硕", ""))
}

/// 海外院校分数线的统一备注。
const OVERSEAS_LINE_NOTE: &str = "申请制：GPA 3.5+ 优先，雅思 6.5 / 托福 90 或同等成绩";

/// 逐专业的分数线画像：(院校, 专业, [2025,2024,2023] 复试线或录取均分,
/// [三年招生计划], [三年报名/申请数])。
///
/// 全部为人工设定的显式值，**不再由位次公式推导**——早期公式会把头部院校复试线
/// 统一截断到 400、把报录比压成 3.0:1，看起来千校一面。
/// - 国内：复试线区间 273（国家线）~ 400+，随层次与热门程度递减，逐年小幅波动；
/// - 海外：走申请制，min_score 表示录取均分（百分制），min_rank 为 NULL。
const ADMISSION_PROFILES: &[(&str, &str, [i32; 3], [i32; 3], [i32; 3])] = &[
    // ---------- 985 ----------
    (
        "清华大学",
        "计算机科学与技术",
        [400, 398, 395],
        [15, 16, 18],
        [210, 230, 250],
    ),
    (
        "清华大学",
        "软件工程",
        [395, 392, 390],
        [12, 12, 14],
        [150, 160, 170],
    ),
    (
        "清华大学",
        "人工智能",
        [402, 400, 398],
        [10, 10, 12],
        [180, 170, 160],
    ),
    (
        "北京大学",
        "计算机科学与技术",
        [395, 392, 388],
        [30, 30, 32],
        [420, 400, 380],
    ),
    (
        "北京大学",
        "软件工程",
        [385, 382, 378],
        [35, 35, 38],
        [380, 360, 340],
    ),
    (
        "北京大学",
        "人工智能",
        [398, 395, 390],
        [20, 20, 22],
        [300, 290, 280],
    ),
    (
        "上海交通大学",
        "计算机科学与技术",
        [382, 378, 372],
        [38, 40, 42],
        [460, 440, 420],
    ),
    (
        "上海交通大学",
        "软件工程",
        [372, 368, 362],
        [45, 45, 48],
        [400, 390, 380],
    ),
    (
        "浙江大学",
        "计算机科学与技术",
        [370, 366, 360],
        [45, 46, 48],
        [520, 500, 480],
    ),
    (
        "浙江大学",
        "软件工程",
        [362, 358, 352],
        [50, 52, 55],
        [450, 430, 410],
    ),
    (
        "复旦大学",
        "计算机科学与技术",
        [380, 376, 370],
        [35, 36, 38],
        [450, 430, 410],
    ),
    (
        "复旦大学",
        "软件工程",
        [370, 366, 360],
        [40, 42, 45],
        [400, 380, 360],
    ),
    (
        "南京大学",
        "计算机科学与技术",
        [370, 366, 360],
        [40, 42, 45],
        [420, 400, 380],
    ),
    (
        "南京大学",
        "人工智能",
        [375, 370, 365],
        [25, 26, 28],
        [300, 290, 280],
    ),
    (
        "中国科学技术大学",
        "计算机科学与技术",
        [368, 364, 358],
        [45, 46, 48],
        [400, 380, 360],
    ),
    (
        "中国科学技术大学",
        "电子信息工程",
        [350, 345, 340],
        [55, 58, 60],
        [380, 360, 340],
    ),
    (
        "华中科技大学",
        "计算机科学与技术",
        [352, 348, 340],
        [85, 88, 90],
        [760, 740, 700],
    ),
    (
        "华中科技大学",
        "人工智能",
        [358, 355, 348],
        [55, 55, 58],
        [520, 500, 480],
    ),
    (
        "北京航空航天大学",
        "计算机科学与技术",
        [365, 362, 355],
        [50, 52, 55],
        [520, 500, 480],
    ),
    (
        "北京航空航天大学",
        "软件工程",
        [358, 355, 350],
        [55, 58, 60],
        [460, 450, 430],
    ),
    (
        "同济大学",
        "计算机科学与技术",
        [360, 356, 350],
        [50, 52, 55],
        [430, 410, 390],
    ),
    (
        "同济大学",
        "软件工程",
        [352, 348, 342],
        [55, 58, 60],
        [400, 380, 360],
    ),
    (
        "哈尔滨工业大学",
        "计算机科学与技术",
        [355, 350, 345],
        [70, 72, 75],
        [560, 540, 520],
    ),
    (
        "哈尔滨工业大学",
        "控制科学与工程",
        [340, 336, 330],
        [60, 62, 65],
        [420, 400, 380],
    ),
    (
        "武汉大学",
        "计算机科学与技术",
        [358, 354, 348],
        [60, 62, 65],
        [480, 460, 440],
    ),
    (
        "武汉大学",
        "遥感科学与技术",
        [345, 340, 335],
        [30, 32, 35],
        [180, 170, 160],
    ),
    (
        "电子科技大学",
        "计算机科学与技术",
        [338, 335, 330],
        [110, 105, 100],
        [700, 680, 650],
    ),
    (
        "电子科技大学",
        "人工智能",
        [345, 342, 338],
        [60, 58, 55],
        [520, 500, 480],
    ),
    // ---------- 211 ----------
    (
        "北京邮电大学",
        "计算机科学与技术",
        [350, 346, 340],
        [90, 92, 95],
        [800, 780, 750],
    ),
    (
        "北京邮电大学",
        "人工智能",
        [355, 350, 345],
        [50, 52, 55],
        [450, 430, 410],
    ),
    (
        "北京邮电大学",
        "软件工程",
        [342, 338, 332],
        [95, 95, 100],
        [700, 680, 650],
    ),
    (
        "西安电子科技大学",
        "计算机科学与技术",
        [332, 328, 322],
        [120, 125, 130],
        [700, 680, 650],
    ),
    (
        "西安电子科技大学",
        "软件工程",
        [325, 320, 315],
        [130, 135, 140],
        [640, 620, 600],
    ),
    (
        "西安电子科技大学",
        "网络空间安全",
        [330, 326, 320],
        [80, 82, 85],
        [400, 380, 360],
    ),
    // ---------- 双一流 ----------
    (
        "中国科学院大学",
        "计算机科学与技术",
        [362, 358, 352],
        [60, 62, 65],
        [500, 480, 460],
    ),
    (
        "中国科学院大学",
        "人工智能",
        [368, 364, 358],
        [35, 36, 38],
        [320, 300, 280],
    ),
    (
        "上海科技大学",
        "计算机科学与技术",
        [350, 346, 340],
        [35, 36, 38],
        [260, 250, 240],
    ),
    (
        "上海科技大学",
        "电子信息工程",
        [342, 338, 332],
        [40, 42, 45],
        [240, 230, 220],
    ),
    (
        "南方科技大学",
        "计算机科学与技术",
        [340, 336, 330],
        [40, 42, 45],
        [300, 290, 280],
    ),
    (
        "南方科技大学",
        "微电子科学与工程",
        [332, 328, 322],
        [30, 32, 35],
        [200, 190, 180],
    ),
    // ---------- 普通本科 ----------
    (
        "南京邮电大学",
        "计算机科学与技术",
        [318, 314, 308],
        [110, 115, 120],
        [480, 460, 440],
    ),
    (
        "南京邮电大学",
        "软件工程",
        [312, 308, 302],
        [120, 125, 130],
        [450, 430, 410],
    ),
    (
        "杭州电子科技大学",
        "计算机科学与技术",
        [315, 310, 305],
        [130, 135, 140],
        [560, 540, 520],
    ),
    (
        "杭州电子科技大学",
        "网络工程",
        [306, 300, 295],
        [100, 105, 110],
        [380, 360, 340],
    ),
    (
        "深圳大学",
        "计算机科学与技术",
        [320, 315, 308],
        [140, 145, 150],
        [620, 600, 580],
    ),
    (
        "深圳大学",
        "软件工程",
        [312, 306, 300],
        [150, 155, 160],
        [560, 540, 520],
    ),
    // ---------- 职业本科（专业课统考，分数线贴近省控线）----------
    (
        "南京工业职业技术大学",
        "机械设计制造及自动化",
        [285, 280, 275],
        [80, 85, 90],
        [240, 230, 220],
    ),
    (
        "南京工业职业技术大学",
        "软件工程技术",
        [292, 288, 282],
        [90, 95, 100],
        [300, 290, 280],
    ),
    (
        "深圳职业技术大学",
        "人工智能技术应用",
        [295, 290, 285],
        [100, 105, 110],
        [350, 330, 310],
    ),
    (
        "深圳职业技术大学",
        "电子信息工程技术",
        [288, 283, 278],
        [110, 115, 120],
        [320, 300, 280],
    ),
    (
        "金华职业技术大学",
        "护理",
        [290, 285, 280],
        [120, 125, 130],
        [400, 380, 360],
    ),
    (
        "金华职业技术大学",
        "计算机网络技术",
        [280, 275, 270],
        [90, 95, 100],
        [260, 250, 240],
    ),
    // ---------- 海外（分数=录取均分，位次为 NULL）----------
    (
        "香港大学",
        "数据科学",
        [90, 89, 88],
        [120, 110, 100],
        [1500, 1300, 1200],
    ),
    (
        "香港大学",
        "计算机科学",
        [91, 90, 89],
        [150, 140, 130],
        [1800, 1600, 1400],
    ),
    (
        "香港中文大学",
        "信息工程",
        [88, 87, 86],
        [100, 95, 90],
        [1200, 1100, 1000],
    ),
    (
        "香港中文大学",
        "计算机科学",
        [89, 88, 87],
        [130, 120, 110],
        [1400, 1300, 1200],
    ),
    (
        "香港科技大学",
        "电子工程",
        [87, 86, 85],
        [90, 85, 80],
        [900, 850, 800],
    ),
    (
        "香港科技大学",
        "计算机科学",
        [90, 89, 88],
        [110, 100, 95],
        [1300, 1200, 1100],
    ),
    (
        "东京大学",
        "情报理工学",
        [92, 91, 90],
        [60, 58, 55],
        [420, 400, 380],
    ),
    (
        "东京大学",
        "电子情报学",
        [90, 89, 88],
        [45, 42, 40],
        [320, 300, 280],
    ),
    (
        "新加坡国立大学",
        "数据科学与分析",
        [93, 92, 91],
        [150, 140, 130],
        [2200, 2000, 1800],
    ),
    (
        "新加坡国立大学",
        "计算机科学",
        [93, 92, 92],
        [180, 170, 160],
        [2600, 2400, 2200],
    ),
    (
        "南洋理工大学",
        "人工智能",
        [91, 90, 89],
        [120, 110, 100],
        [1600, 1500, 1400],
    ),
    (
        "南洋理工大学",
        "计算机科学",
        [90, 89, 89],
        [160, 150, 140],
        [2000, 1900, 1800],
    ),
    (
        "墨尔本大学",
        "信息系统",
        [86, 85, 84],
        [180, 170, 160],
        [1200, 1100, 1000],
    ),
    (
        "墨尔本大学",
        "计算机科学",
        [87, 86, 86],
        [200, 190, 180],
        [1400, 1300, 1200],
    ),
    (
        "悉尼大学",
        "计算机科学",
        [85, 84, 84],
        [220, 210, 200],
        [1300, 1200, 1100],
    ),
    (
        "悉尼大学",
        "软件工程",
        [84, 84, 83],
        [160, 150, 140],
        [1000, 950, 900],
    ),
    (
        "多伦多大学",
        "统计学",
        [91, 90, 90],
        [80, 75, 70],
        [800, 750, 700],
    ),
    (
        "多伦多大学",
        "计算机科学",
        [92, 91, 91],
        [120, 110, 100],
        [1500, 1400, 1300],
    ),
    (
        "帝国理工学院",
        "人工智能",
        [93, 92, 92],
        [90, 85, 80],
        [1400, 1300, 1200],
    ),
    (
        "帝国理工学院",
        "计算机科学",
        [94, 93, 93],
        [80, 75, 70],
        [1300, 1200, 1100],
    ),
    (
        "曼彻斯特大学",
        "数据科学",
        [87, 86, 86],
        [150, 140, 130],
        [1100, 1000, 900],
    ),
    (
        "曼彻斯特大学",
        "计算机科学",
        [88, 87, 87],
        [170, 160, 150],
        [1300, 1200, 1100],
    ),
];

/// 按（院校, 专业）取分数线画像；未收录的走兜底公式。
fn admission_profile(
    institution: &str,
    major: &str,
) -> Option<(&'static [i32; 3], &'static [i32; 3], &'static [i32; 3])> {
    ADMISSION_PROFILES
        .iter()
        .find(|(i, m, _, _, _)| *i == institution && *m == major)
        .map(|(_, _, scores, plans, applied)| (scores, plans, applied))
}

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
            // 学位类型：海外=海外硕士，职业本科=职业本科，其余按专业名映射；
            // ON CONFLICT 只在为空时填充，避免覆盖管理员后续在管理端的编辑。
            let (profile_degree, profile_intro) = major_profile(major_name);
            let degree_type = if *level == "overseas" {
                "海外硕士"
            } else if *level == "vocational" {
                "职业本科"
            } else {
                profile_degree
            };
            let major_intro: Option<&str> = if profile_intro.is_empty() {
                None
            } else {
                Some(profile_intro)
            };
            let major_id: Uuid = sqlx::query_scalar(
                "INSERT INTO majors (institution_id, name, category, keywords, degree_type, intro)
                 VALUES ($1, $2, $3, $4, $5, $6)
                 ON CONFLICT (institution_id, name) DO UPDATE
                 SET category = EXCLUDED.category, keywords = EXCLUDED.keywords,
                     degree_type = COALESCE(majors.degree_type, EXCLUDED.degree_type),
                     intro = COALESCE(majors.intro, EXCLUDED.intro),
                     updated_at = now()
                 RETURNING id",
            )
            .bind(institution_id)
            .bind(major_name)
            .bind(category)
            .bind(&[major_name.to_string(), track_keyword.to_string()])
            .bind(degree_type)
            .bind(major_intro)
            .fetch_one(&mut **tx)
            .await
            .with_context(|| format!("写入演示专业 {name}/{major_name} 失败"))?;

            // 近三年录取数据：优先取逐专业画像（人工设定），未收录的才走位次兜底公式。
            // 海外院校走申请制：分数=录取均分、位次为 NULL、备注写申请要求。
            let is_overseas = *level == "overseas";
            let exam_type = if is_overseas { "liuxue" } else { "kaoyan" };
            let note = if is_overseas {
                Some(OVERSEAS_LINE_NOTE)
            } else {
                None
            };
            let profile = admission_profile(name, major_name);
            for (offset, rank) in ranks.iter().enumerate() {
                let year = 2025 - offset as i32;
                let (min_score, plan_count, applied_count) = match profile {
                    Some((scores, plans, applied)) => {
                        (scores[offset], plans[offset], applied[offset])
                    }
                    // 兜底：位次越小分数越高；海外院校不适用，直接给 0 分下限
                    None => {
                        let score = (300 + (5000 - rank).max(0) / 40).min(400);
                        (score, (rank / 25).max(3), 0)
                    }
                };
                // 复试线是一个点，max_score 表示当年分数区间上沿（海外=均分区间 ±2）
                let max_score = min_score + if is_overseas { 2 } else { 8 + offset as i32 };
                // 位次：国内按 ±10% 浮动给出区间（头部院校用固定 ±30 会算出「1 名」这种假值）
                let (min_rank, max_rank): (Option<i32>, Option<i32>) = if is_overseas {
                    (None, None)
                } else {
                    let low = ((*rank as f64 * 0.94).round() as i32).max(1);
                    let high = ((*rank as f64 * 1.12).round() as i32).max(low + 1);
                    (Some(low), Some(high))
                };
                // 报名数兜底：没有画像时按招生计划的 4 倍估算
                let applied_count = if applied_count > 0 {
                    applied_count
                } else {
                    plan_count * 4
                };
                sqlx::query(
                    "INSERT INTO admission_records
                        (major_id, year, exam_type, min_rank, max_rank, min_score, max_score,
                         plan_count, applied_count, admitted_count, note)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $8, $10)
                     ON CONFLICT (major_id, year, exam_type) DO UPDATE
                     SET min_rank = EXCLUDED.min_rank, max_rank = EXCLUDED.max_rank,
                         min_score = EXCLUDED.min_score, max_score = EXCLUDED.max_score,
                         plan_count = EXCLUDED.plan_count, applied_count = EXCLUDED.applied_count,
                         admitted_count = EXCLUDED.admitted_count, note = EXCLUDED.note,
                         updated_at = now()",
                )
                .bind(major_id)
                .bind(year)
                .bind(exam_type)
                .bind(min_rank)
                .bind(max_rank)
                .bind(min_score)
                .bind(max_score)
                .bind(plan_count)
                .bind(applied_count)
                .bind(note)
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
                 (title, category, source_type, document_no, issuing_authority, \
                  original_file_name, storage_key, file_hash, mime_type, file_ext, size_bytes, \
                  processing_status, publish_status, uploaded_by, published_at) \
                 VALUES ($1, $2, 'upload', $3, $4, $5, $6, $7, 'text/plain', 'txt', $8, \
                         'succeeded', 'published', $9, now()) \
                 ON CONFLICT DO NOTHING \
                 RETURNING id \
             ) \
             SELECT id FROM ins \
             UNION ALL SELECT id FROM documents WHERE storage_key = $6 \
             LIMIT 1",
        )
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
