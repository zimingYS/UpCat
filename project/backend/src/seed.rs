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

use crate::domain::matching::match_snapshot;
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
        "苏清和",
        "suqinghe@campuspilot.cn",
        "13901010001",
    ),
    (
        "wangzhiyuan",
        "汪知远",
        "wangzhiyuan@campuspilot.cn",
        "13901010002",
    ),
    (
        "chenxiaomei",
        "陈慕青",
        "chenmuqing@campuspilot.cn",
        "13901010003",
    ),
    (
        "zhaojianguo",
        "赵泊宁",
        "zhaoboning@campuspilot.cn",
        "13901010004",
    ),
];

/// 演示学生：(username, 姓名, 学号, 邮箱, 手机号, 学院, 专业, 年级, 班级, GPA, 目标方向, 技能标签)
///
/// 目标方向取值：employ / kaoyan / baoyan / abroad / undecided；
/// 技能标签 slug 与 tags(kind='skill') 字典一致（0029 迁移播种）。
#[allow(clippy::type_complexity)]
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
        "沈亦然",
        "2026041199",
        "shenyiran@stu.edu.cn",
        "15912340011",
        "信息工程学院",
        "软件工程",
        "2026级",
        "软工2602班",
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
        "张予安",
        "2026010101",
        "zhangyuan@stu.edu.cn",
        "15912340001",
        "信息工程学院",
        "软件工程",
        "2026级",
        "软工2601班",
        3.62,
        "employ",
        &["java", "spring-boot", "mysql", "redis", "git", "linux"],
    ),
    (
        "linyang",
        "林砚舟",
        "2026010102",
        "linyanzhou@stu.edu.cn",
        "15912340002",
        "信息工程学院",
        "软件工程",
        "2026级",
        "软工2601班",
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
        "陈嘉禾",
        "2026010103",
        "chenjiahe@stu.edu.cn",
        "15912340003",
        "信息工程学院",
        "软件工程",
        "2026级",
        "软工2602班",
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
        "黄予川",
        "2025010104",
        "huangyuchuan@stu.edu.cn",
        "15912340004",
        "信息工程学院",
        "软件工程",
        "2025级",
        "软工2501班",
        3.15,
        "employ",
        &["spring-boot", "mybatis", "mysql", "rabbitmq", "docker"],
    ),
    // 信息工程学院 · 计算机科学与技术
    (
        "wangfang",
        "王晚晴",
        "2025010105",
        "wangwanqing@stu.edu.cn",
        "15912340005",
        "信息工程学院",
        "计算机科学与技术",
        "2025级",
        "计科2501班",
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
        "刘星野",
        "2025010106",
        "liuxingye@stu.edu.cn",
        "15912340006",
        "信息工程学院",
        "计算机科学与技术",
        "2025级",
        "计科2501班",
        3.44,
        "kaoyan",
        &["python", "machine-learning", "data-analysis", "sql"],
    ),
    (
        "zhouxin",
        "周知微",
        "2027010107",
        "zhouzhiwei@stu.edu.cn",
        "15912340007",
        "信息工程学院",
        "计算机科学与技术",
        "2027级",
        "计科2701班",
        3.05,
        "undecided",
        &["c", "data-structure", "html-css"],
    ),
    (
        "sunlei",
        "孙泊言",
        "2027010108",
        "sunboyan@stu.edu.cn",
        "15912340008",
        "信息工程学院",
        "计算机科学与技术",
        "2027级",
        "计科2701班",
        3.36,
        "employ",
        &["go", "docker", "kubernetes", "linux", "git"],
    ),
    // 信息工程学院 · 数据科学与大数据技术
    (
        "wuqian",
        "吴芊羽",
        "2026010109",
        "wuqianyu@stu.edu.cn",
        "15912340009",
        "信息工程学院",
        "数据科学与大数据技术",
        "2026级",
        "大数据2601班",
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
        "徐听澜",
        "2026010110",
        "xutinglan@stu.edu.cn",
        "15912340010",
        "信息工程学院",
        "数据科学与大数据技术",
        "2026级",
        "大数据2601班",
        3.21,
        "employ",
        &["sql", "python", "data-analysis", "office"],
    ),
    (
        "zhumin",
        "朱敏行",
        "2027010111",
        "zhuminxing@stu.edu.cn",
        "15912340012",
        "信息工程学院",
        "数据科学与大数据技术",
        "2027级",
        "大数据2701班",
        3.49,
        "abroad",
        &["python", "data-analysis", "machine-learning"],
    ),
    // 信息工程学院 · 网络工程
    (
        "huhao",
        "胡皓然",
        "2026010112",
        "huhaoran@stu.edu.cn",
        "15912340013",
        "信息工程学院",
        "网络工程",
        "2026级",
        "网工2601班",
        2.96,
        "employ",
        &["linux", "computer-network", "python", "docker"],
    ),
    (
        "guojing",
        "郭静姝",
        "2025010113",
        "guojingshu@stu.edu.cn",
        "15912340014",
        "信息工程学院",
        "网络工程",
        "2025级",
        "网工2501班",
        3.33,
        "employ",
        &["computer-network", "linux", "python", "git"],
    ),
    // 信息工程学院 · 物联网工程
    (
        "heping",
        "何知远",
        "2027010114",
        "hezhiyuan@stu.edu.cn",
        "15912340015",
        "信息工程学院",
        "物联网工程",
        "2027级",
        "物联网2701班",
        3.10,
        "undecided",
        &["cpp", "computer-network", "python"],
    ),
    (
        "gaofei",
        "高斐然",
        "2025010115",
        "gaofeiran@stu.edu.cn",
        "15912340016",
        "信息工程学院",
        "物联网工程",
        "2025级",
        "物联网2501班",
        3.58,
        "kaoyan",
        &["cpp", "linux", "data-structure", "operation-system"],
    ),
    // 商学院 · 电子商务 / 信息管理
    (
        "linyue",
        "林月白",
        "2026010116",
        "linyuebai@stu.edu.cn",
        "15912340017",
        "商学院",
        "电子商务",
        "2026级",
        "电商2601班",
        3.27,
        "employ",
        &["office", "data-analysis", "html-css"],
    ),
    (
        "luoqi",
        "罗其琛",
        "2026010117",
        "luoqichen@stu.edu.cn",
        "15912340018",
        "商学院",
        "信息管理与信息系统",
        "2026级",
        "信管2601班",
        3.40,
        "employ",
        &["sql", "python", "office", "data-analysis"],
    ),
    (
        "songnan",
        "宋南乔",
        "2025010118",
        "songnanqiao@stu.edu.cn",
        "15912340019",
        "商学院",
        "信息管理与信息系统",
        "2025级",
        "信管2501班",
        3.66,
        "baoyan",
        &["sql", "python", "machine-learning", "data-analysis"],
    ),
    // 人文学院 · 网络与新媒体
    (
        "tangyu",
        "唐予安",
        "2027010119",
        "tangyuan@stu.edu.cn",
        "15912340020",
        "人文学院",
        "网络与新媒体",
        "2027级",
        "新媒体2701班",
        2.88,
        "undecided",
        &["office", "html-css"],
    ),
    (
        "fengxue",
        "冯雪岚",
        "2026010120",
        "fengxuelan@stu.edu.cn",
        "15912340021",
        "人文学院",
        "网络与新媒体",
        "2026级",
        "新媒体2601班",
        3.19,
        "abroad",
        &["office", "html-css", "javascript"],
    ),
    // 外国语学院 · 英语
    (
        "dengkai",
        "邓恺之",
        "2026010121",
        "dengkaizhi@stu.edu.cn",
        "15912340022",
        "外国语学院",
        "英语",
        "2026级",
        "英语2601班",
        3.02,
        "employ",
        &["office"],
    ),
    (
        "caoying",
        "曹映川",
        "2025010122",
        "caoyingchuan@stu.edu.cn",
        "15912340023",
        "外国语学院",
        "英语",
        "2025级",
        "英语2501班",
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
        "顾清晏",
        "就业中心老师",
        "admin@campuspilot.cn",
        "13800138000",
    )
    .await?;

    let mut teacher_id = Uuid::nil();
    let mut teacher_accounts: Vec<(String, Uuid)> = Vec::new();
    for (username, name, email, phone) in DEMO_TEACHERS {
        let id = upsert_account(
            &mut tx, hasher, username, "teacher", name, name, email, phone,
        )
        .await
        .with_context(|| format!("写入演示教师 {username} 失败"))?;
        if *username == "teacher" {
            teacher_id = id;
        }
        teacher_accounts.push(((*username).to_string(), id));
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
    seed_demo_articles(&mut tx, admin_id).await?;
    seed_jobs(&mut tx, teacher_id).await?;
    seed_applications(&mut tx, admin_id).await?;
    // 逐账号补齐业务数据（简历/投递/规划/测评/收藏/咨询/会话/通知），幂等
    seed_account_activity(&mut tx, admin_id, &teacher_accounts).await?;
    seed_career_outcomes(&mut tx, admin_id).await?;
    // 数据一致性自愈：时序倒挂修正 + 匹配快照补齐（幂等，历史数据同修）
    heal_plan_checkin_order(&mut tx).await?;
    backfill_match_snapshots(&mut tx).await?;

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
#[allow(clippy::too_many_arguments)]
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
#[allow(clippy::type_complexity)]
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
        "student",
        "大模型应用工程师",
        "百度",
        "offer",
        "全栈开发求职简历",
        "在校期间完成两个大模型应用项目，熟悉 RAG 与 Agent 开发流程，期望在应用落地方向深入。",
        "技术二面与 HR 面均已通过，Offer 待答复",
    ),
    (
        "student",
        "算法研究工程师",
        "腾讯",
        "interview",
        "全栈开发求职简历",
        "有推荐系统与深度学习实训经验，参与过导师的科研课题。",
        "技术一面已通过，二面安排在本周五",
    ),
    (
        "student",
        "Vue前端开发",
        "哔哩哔哩",
        "screening",
        "全栈开发求职简历",
        "熟悉 Vue3 / TypeScript 生态，有校园社区平台开发经验。",
        "简历初筛通过，等待业务部门确认",
    ),
    (
        "student",
        "Python后端开发",
        "知乎",
        "submitted",
        "全栈开发求职简历",
        "熟悉 FastAPI 与 PostgreSQL，写过校园二手交易小程序后端。",
        "学生提交投递",
    ),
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

/// 数据一致性自愈：打卡日早于计划创建日时，把计划创建时间提前到首卡前 1 天。
/// 幂等（只改写存在时序倒挂的行），覆盖历史种子里留下的倒挂数据。
async fn heal_plan_checkin_order(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>) -> Result<()> {
    sqlx::query(
        "UPDATE study_plans sp \
         SET created_at = (sub.min_log - 1)::timestamptz \
         FROM (SELECT plan_id, min(log_date) AS min_log FROM plan_checkins GROUP BY plan_id) sub \
         WHERE sub.plan_id = sp.id AND sp.created_at::date > sub.min_log",
    )
    .execute(&mut **tx)
    .await
    .context("修正计划/打卡时序失败")?;
    Ok(())
}

/// 补齐投递技能匹配快照（`applications.match_snapshot` 为空的行）。
/// 与 AI 岗位推荐共用 `domain::matching` 打分口径；幂等。
/// 种子内所有投递（含本模块与 `ensure_student_application`）在事务收尾统一补齐；
/// 运行时投递走 `job_flow_repo::create_application`，创建时即写快照。
async fn backfill_match_snapshots(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>) -> Result<()> {
    // 技能 slug → 名称（0029 字典；缺失时回退 slug 本身）
    let dict: Vec<(String, String)> =
        sqlx::query_as("SELECT slug, name FROM tags WHERE kind = 'skill'")
            .fetch_all(&mut **tx)
            .await
            .context("读取技能标签字典失败")?;

    let rows: Vec<(Uuid, Vec<String>, Vec<String>)> = sqlx::query_as(
        "SELECT a.id, j.skills, \
                COALESCE((SELECT sp.skill_tags FROM student_profiles sp \
                          WHERE sp.user_id = a.student_id), '{}') \
         FROM applications a \
         JOIN jobs j ON j.id = a.job_id \
         WHERE a.match_snapshot IS NULL",
    )
    .fetch_all(&mut **tx)
    .await
    .context("读取待补匹配快照的投递失败")?;

    for (app_id, job_skills, skill_slugs) in rows {
        let skill_names: Vec<String> = skill_slugs
            .iter()
            .map(|slug| {
                dict.iter()
                    .find(|(s, _)| s == slug)
                    .map(|(_, n)| n.clone())
                    .unwrap_or_else(|| slug.clone())
            })
            .collect();
        let snap = match_snapshot(&skill_names, &job_skills);
        sqlx::query("UPDATE applications SET match_snapshot = $1 WHERE id = $2")
            .bind(sqlx::types::Json(snap))
            .bind(app_id)
            .execute(&mut **tx)
            .await
            .context("写入投递匹配快照失败")?;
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
#[allow(clippy::needless_late_init)]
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
        None => ("同学", "", "", "软件工程", "2026级", 3.3, &[] as &[&str]),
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

    // 年级 → 在校区间（年级 = 入学年，2026级 → 2026-2030）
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
#[allow(clippy::type_complexity)]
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
#[allow(clippy::type_complexity)]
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

    // 批量扩充语料：100 篇按主题生成的文档（含片段），让知识库列表与检索测试有足量数据。
    for (offset, (title, category, core)) in DEMO_DOC_TOPICS.iter().enumerate() {
        let index = DEMO_DOCS.len() + offset + 1;
        let (authority, prefix) = demo_doc_authority(category);
        let doc_no = format!("{prefix}-2026-{index:03}");
        let full_text_chunks = demo_doc_chunks(title, core, offset);
        let full_text = full_text_chunks.join("\n");
        let file_hash = format!("{:x}", Sha256::digest(full_text.as_bytes()));
        let storage_key = format!("documents/demo/gen-{index:03}.txt");

        let document_id: Option<Uuid> = sqlx::query_scalar(
            "WITH ins AS ( \
                 INSERT INTO documents \
                 (title, category, source_type, document_no, issuing_authority, \
                  original_file_name, storage_key, file_hash, mime_type, file_ext, size_bytes, \
                  processing_status, publish_status, uploaded_by, published_at) \
                 VALUES ($1, $2, 'upload', $3, $4, $5, $6, $7, 'text/plain', 'txt', $8, \
                         'succeeded', 'published', $9, now() - ($10 || ' days')::interval) \
                 ON CONFLICT DO NOTHING \
                 RETURNING id \
             ) \
             SELECT id FROM ins \
             UNION ALL SELECT id FROM documents WHERE storage_key = $6 \
             LIMIT 1",
        )
        .bind(*title)
        .bind(*category)
        .bind(&doc_no)
        .bind(authority)
        .bind(format!("gen-{index:03}-{category}.txt"))
        .bind(&storage_key)
        .bind(&file_hash)
        .bind(full_text.chars().count() as i64)
        .bind(admin_id)
        .bind((offset % 21 + 1) as i32)
        .fetch_optional(&mut **tx)
        .await
        .with_context(|| format!("写入扩充语料 {title} 失败"))?;

        let Some(document_id) = document_id else {
            continue;
        };

        let existing: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM document_chunks WHERE document_id = $1")
                .bind(document_id)
                .fetch_one(&mut **tx)
                .await
                .with_context(|| format!("统计扩充语料片段 {title} 失败"))?;
        if existing > 0 {
            continue;
        }

        for (chunk_index, content) in full_text_chunks.iter().enumerate() {
            sqlx::query(
                "INSERT INTO document_chunks \
                 (document_id, chunk_index, content, heading_path) \
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(document_id)
            .bind(chunk_index as i32)
            .bind(content)
            .bind(content.split('\n').next().unwrap_or(""))
            .execute(&mut **tx)
            .await
            .with_context(|| format!("写入扩充语料片段 {title}#{chunk_index} 失败"))?;
        }
    }

    Ok(())
}

/// 扩充语料的发文单位与文号前缀（按分类）。
fn demo_doc_authority(category: &str) -> (&'static str, &'static str) {
    match category {
        "postgrad" => ("研究生院", "YZ"),
        "abroad" => ("国际交流处", "GJ"),
        "resume" => ("就业指导中心", "JL"),
        "interview" => ("就业指导中心", "MS"),
        _ => ("就业指导中心", "JY"),
    }
}

/// 按主题生成三段式语料片段：核心要点（手写）+ 行动清单 + 常见问题（模板轮换）。
/// 模板按序号轮换、细节按序号变化，避免批量文档千篇一律。
fn demo_doc_chunks(topic: &str, core: &str, index: usize) -> Vec<String> {
    let d = index % 7 + 3;
    let first = format!("一、核心要点\n{core}");
    let second = if index.is_multiple_of(2) {
        format!(
            "二、行动清单\n1. 把「{topic}」拆成 3 个可执行的小任务，按优先级排好；\n2. 收集官方文件与 2-3 份过来人经验，交叉核对时间口径；\n3. 材料类事项至少提前 {d} 天办理，给意外留出缓冲。"
        )
    } else {
        format!(
            "二、落地步骤\n1. 明确目标：把「{topic}」的目标写成一页纸，贴在每天能看到的地方；\n2. 每周复盘一次完成度，偏差超过两成就调整节奏；\n3. 关键节点提前 {d} 天设置提醒，完成后归档积累成自己的模板。"
        )
    };
    let third = if index.is_multiple_of(3) {
        "三、常见问题\n1. 信息来源混杂：以学校官网与官方公众号为准，慎信二手转述；\n2. 拖延导致错过节点：给每个任务设截止提醒，别靠记忆；\n3. 焦虑放大不确定性：按清单推进本身就能显著降低焦虑。".to_string()
    } else if index % 3 == 1 {
        format!(
            "三、常见误区\n1. 只收藏不执行：收藏夹不是行动清单，当天就完成「{topic}」的第一步；\n2. 照搬他人路径：参考框架即可，细节按自身情况调整；\n3. 追求完美准备：完成八成先出手，边做边修正。"
        )
    } else {
        format!(
            "三、常见问题\n1. 起步时间晚：倒排日程，先锁定不可移动的截止日期（提前 {d} 天）；\n2. 资料过时：核对文件版本与适用年份，旧政策常常已调整；\n3. 单点依赖：同一件事准备两条可行路径，避免一条路走死。"
        )
    };
    vec![first, second, third]
}

/// 扩充语料主题：(标题, 分类, 核心要点)。
///
/// 核心要点为手写的主题专属内容；行动清单与常见问题由模板按序号轮换生成，
/// 保证 100 篇文档各有侧重、不千篇一律。
const DEMO_DOC_TOPICS: &[(&str, &str, &str)] = &[
    // ===== 考研升学 postgrad（25）=====
    (
        "复试英语自我介绍的段落模板",
        "postgrad",
        "自我介绍按「学业背景-项目经历-读研规划」三段展开，每段控制在 30 秒内，结尾用一句为什么选这位导师收束，全程不超 90 秒。",
    ),
    (
        "考研调剂系统开放前的准备清单",
        "postgrad",
        "调剂拼的是信息速度：先核对自己初试科目与调入专业考试科目是否一致或相近，再按冲、稳、保排好三个平行志愿的先后顺序。",
    ),
    (
        "推免夏令营材料准备指南",
        "postgrad",
        "夏令营材料的核心是证明你能做科研：成绩排名证明、英语成绩、一段拿得出手的科研或竞赛经历，三样缺一就把最弱的一块提前半年补。",
    ),
    (
        "学硕与专硕怎么选",
        "postgrad",
        "学硕偏理论与读博深造，专硕偏应用与就业；先想清楚三年后的去向，再对比目标院校两者在招生人数、学制学费与转博政策上的差异。",
    ),
    (
        "考研预报名与正式报名的区别",
        "postgrad",
        "预报名信息与正式报名同等有效，确认后无需重复填报；目标院校专业一旦确定就尽早锁定报考点，热门省市报考点很快满额。",
    ),
    (
        "初试成绩复核怎么申请",
        "postgrad",
        "成绩复核只核查漏改与加分错误，不重新评卷；出分后三日内按省考试院流程在线提交，逾期不受理，复核结果一般一周内反馈。",
    ),
    (
        "复试专业面试高频问题清单",
        "postgrad",
        "专业面试逃不开毕业设计、读研方向、专业前沿三块内容，每块准备一个 90 秒的口语化回答版本，对着镜子练到不看稿。",
    ),
    (
        "考研英语大作文行文结构",
        "postgrad",
        "图画作文按描述图画、提炼寓意、给出建议三段写，中间段是给分重点，务必写足六到八句，句式要有变化但不出语法错。",
    ),
    (
        "破格复试政策解析",
        "postgrad",
        "破格复试面向专业课特别突出而公共课差一到五分的考生，名额极少且需院校层层审批，出分后第一时间联系研招办确认资格与材料。",
    ),
    (
        "择校梯度怎么排",
        "postgrad",
        "按冲刺、匹配、保底各选一到两所：冲刺校重点看专业课是否压分，保底校重点看报录比与复试差额比例，梯度差至少拉开 30 分。",
    ),
    (
        "政治大题的答题框架",
        "postgrad",
        "大题按原理、材料结合、总结三段写：马原题先准确写出原理再套材料，答题卡写到三分之二以上是稳分的基本盘。",
    ),
    (
        "二战考生的档案与报名处理",
        "postgrad",
        "二战报名注意学籍验证与档案去向：档案在人才市场的按户籍地选择报考点，档案保留在学校的按学校规定办理政审表。",
    ),
    (
        "复试机试备考策略",
        "postgrad",
        "机试重点刷数据结构与字符串处理两类题，熟悉目标院校 OJ 的输入输出格式，历年真题按年份刷两遍并限时完成。",
    ),
    (
        "专业课真题哪里找",
        "postgrad",
        "优先目标院校研究生院官网与校内打印店的回忆版真题，注意大纲改革年份前后题型可能突变，老真题只参考知识点不参考形式。",
    ),
    (
        "考研数学强化阶段刷题策略",
        "postgrad",
        "强化阶段按专题刷题而非按套卷刷：先高数后线代概率，错题按知识点归档，每周固定半天重做本周错题直到清零。",
    ),
    (
        "非全日制研究生适合谁",
        "postgrad",
        "非全适合在职提升学历：注意定向就业条款、较高学费与一般不提供宿舍三点；应届生若以校园招聘为主路径应慎选。",
    ),
    (
        "复试被问读过什么文献怎么答",
        "postgrad",
        "准备两到三篇目标导师近三年的代表作，能说出研究方法与核心结论，再加一句自己的延伸思考，比罗列十篇泛泛而谈强得多。",
    ),
    (
        "考研报考点怎么选",
        "postgrad",
        "报考点决定你在哪考试：应届生原则上选就读学校所在地，往届生选户籍或工作所在地，部分省市要求工作地报考附社保记录。",
    ),
    (
        "国家线与院校线的区别",
        "postgrad",
        "国家线是进门线，院校线才是录取线；三十四所自划线院校自主划线、出分更早，调剂窗口也相应更短，要提前规划。",
    ),
    (
        "复试英文文献翻译怎么练",
        "postgrad",
        "每天精读两段本专业英文文献并整理专业词汇表；考场策略是先通读抓主干再拆句翻译，遇到生词按上下文与词根猜义。",
    ),
    (
        "保研与考研能否同时进行",
        "postgrad",
        "可以并行：推免系统确认待录取前都可参加统考报名；但一旦接受推免待录取，就不能再被统考录取，决策要果断。",
    ),
    (
        "管理类联考备考要点",
        "postgrad",
        "管综拼速度：数学重基础技巧、逻辑重题型套路、写作背熟两套模板，三科时间分配在模考阶段就固定下来不再改。",
    ),
    (
        "考试期间的住宿与行程安排",
        "postgrad",
        "考点公布后立刻订房，选步行十五分钟内的酒店；提前一天踩点考场、午餐地点与午休场所，考试两天的日程精确到半小时。",
    ),
    (
        "在职考研的时间管理",
        "postgrad",
        "在职备考按工作日三小时加周末十小时规划：英语单词与数学错题放通勤碎片时间，整块时间留给真题模考与专业课。",
    ),
    (
        "调剂复试与一志愿复试的差别",
        "postgrad",
        "调剂复试更看重匹配度与就读意愿：自我介绍要讲清为什么调剂该校该专业，拿到待录取通知尽快确认，超时系统自动释放名额。",
    ),
    // ===== 就业政策 employ（25）=====
    (
        "秋招与春招的差异",
        "employ",
        "秋招岗位多、流程长，春招补录快、窗口短；应届身份只有一次，秋招没拿满 offer 的同学春招要更主动地扩大投递面。",
    ),
    (
        "网申投递的节奏安排",
        "employ",
        "网申按批次截止日倒推安排：提前批先投练手并沉淀简历版本，正式批每家针对岗位 JD 关键词微调一次再提交。",
    ),
    (
        "简历实习经历的排序原则",
        "employ",
        "按相关度优先排而不是时间倒序：与目标岗位最相关的实习放最前，每条控制在三行内，先动作后量化结果。",
    ),
    (
        "无领导小组讨论怎么表现",
        "employ",
        "群面抢的是推进讨论而不是发言次数：计时者与总结者都是安全位，抢话与打断他人是明确扣分项。",
    ),
    (
        "银行校招笔试考什么",
        "employ",
        "银行笔试以行测为主，加经济金融常识与英语；行测部分直接按公务员考试资料刷题即可覆盖，银行常识考前两周突击。",
    ),
    (
        "国企校招的流程与节奏",
        "employ",
        "国企流程长：网申、笔试、多轮面试、体检、政审环环相扣；投递后保持邮箱与电话畅通，回复慢不等于没机会，别中途放弃。",
    ),
    (
        "三方协议的违约金怎么看",
        "employ",
        "三方违约金上限五千元，签约前把到岗时间与违约条款谈清；三方不等于劳动合同，入职后的权利义务以劳动合同为准。",
    ),
    (
        "应届生身份的政策含义",
        "employ",
        "应届身份影响考公考编资格、人才落户与校招通道；缴纳社保后即失效，计划 gap 一年的同学要权衡清楚再决定。",
    ),
    (
        "Offer 决策怎么比较",
        "employ",
        "用同一张表横向比较：薪资结构、公积金比例、加班强度、导师与成长空间、通勤成本，别只看总包数字做决定。",
    ),
    (
        "背景调查都查什么",
        "employ",
        "背调核实学历真伪、实习时间与离职原因；简历时间线不要注水，实习证明、工牌照片等凭证提前留档。",
    ),
    (
        "秋招补录还有机会吗",
        "employ",
        "补录岗位少而明确：紧盯目标公司招聘公众号，激活学长内推渠道，简历直接复投一次并附一句话说明岗位匹配点。",
    ),
    (
        "简历照片要不要放",
        "employ",
        "互联网岗位可不放，银行、国企、外企建议放正装照；照片要求背景纯色、光线自然，不过度修图。",
    ),
    (
        "行测数量关系的答题技巧",
        "employ",
        "数量关系先做工程问题与经济利润这类套路题型，一分钟没思路就标记跳过，全部做完再回头攻坚，别在一题上恋战。",
    ),
    (
        "英文自我介绍怎么准备",
        "employ",
        "按学校专业、项目实习、为什么选这个岗位三段准备六十秒版本并背熟；外企面试再准备一个三十秒精简版备用。",
    ),
    (
        "一个 offer 都没有怎么办",
        "employ",
        "先复盘投递漏斗定位问题：网申通过率低改简历，笔试挂刷真题，面试挂做模拟面试；再按通过率扩大投递数量。",
    ),
    (
        "口头 offer 要确认什么",
        "employ",
        "口头 offer 要当场追问薪资构成、到岗时间与审批环节；要求对方邮件书面确认后，再拒掉手里的其他流程。",
    ),
    (
        "春招投递的时间窗口",
        "employ",
        "春招金三银四，但补录二月就启动：春节假期结束第一周更新简历、激活全部内推渠道，比等到三月再动手快一个身位。",
    ),
    (
        "面试迟到的补救动作",
        "employ",
        "提前十五分钟到楼层，线上面试提前十分钟调试设备；万一迟到立即电话说明原因并给出准确的新到达时间。",
    ),
    (
        "实习转正答辩怎么讲",
        "employ",
        "转正答辩讲三件事：做了什么、产出什么、下一步计划；产出用数据量化，主动提出一个已识别的改进项更显主动性。",
    ),
    (
        "户口与档案如何随入职迁移",
        "employ",
        "入职后档案转单位或单位委托的人才中心，户口迁移看城市政策；毕业前务必在学校系统确认派遣去向，避免被打回原籍。",
    ),
    (
        "结构化与半结构化面试的区别",
        "employ",
        "结构化面试题库固定重套路，刷题库见效快；半结构化面试重追问经历，把简历上每条经历的前因后果想透更重要。",
    ),
    (
        "校招薪资谈判的空间",
        "employ",
        "校招薪资基本按定级档位执行，真正可谈的是签字费、公积金缴纳基数与入职时间，拿到 offer 后一次性谈清不留尾巴。",
    ),
    (
        "入职体检注意事项",
        "employ",
        "体检前一周清淡饮食、停止熬夜；血压心率异常可申请复检，体检结论有问题先沟通能否延期入职，别直接放弃 offer。",
    ),
    (
        "离校前的手续清单",
        "employ",
        "离校清单五件事：档案派遣去向、党团组织关系转接、户口迁移、电子报到证确认、社保公积金开户信息，逐项打钩办结。",
    ),
    (
        "试用期权益与转正要点",
        "employ",
        "试用期最长六个月、工资不低于转正标准的八成；入职第一天就和主管对齐转正标准，平时留好工作产出记录作为依据。",
    ),
    // ===== 面试技巧 interview（25）=====
    (
        "一分钟自我介绍的讲法",
        "interview",
        "一分钟版本只讲三件事：最强的一段经历、与岗位的匹配点、为什么来面试；其余信息留给追问环节自然展开。",
    ),
    (
        "被问你的缺点是什么怎么答",
        "interview",
        "说一个真实但不致命、且正在改进的缺点，并配上改进的具体证据；避免「我太追求完美」这类面试官免疫的答案。",
    ),
    (
        "反问环节问什么",
        "interview",
        "反问问团队分工、新人前三个月的期待、技术栈演进方向；薪资与加班强度留给 HR 面谈，技术面反问体现专业兴趣。",
    ),
    (
        "被问加班怎么看怎么回",
        "interview",
        "回答项目关键期没问题、日常更在意单位时间效率，顺势反问团队的真实工作节奏，态度诚恳、不卑不亢。",
    ),
    (
        "项目没有难点怎么讲",
        "interview",
        "把学新框架、跨端联调踩坑、上线排障包装成难点：按约束、方案、结果三段讲，难点真实可信比高大上更重要。",
    ),
    (
        "手写代码紧张怎么办",
        "interview",
        "先复述题意确认输入输出与边界，再讲思路征得同意后动笔，边写边解说；写完主动走一个测试用例展示严谨性。",
    ),
    (
        "HR 面薪资期望怎么报",
        "interview",
        "报区间不报死数：区间下限等于心理底线，上限为目标值上浮两成，并给出一句话依据，如对标同岗位市场档位。",
    ),
    (
        "手撕 SQL 高频题型",
        "interview",
        "窗口函数求组内 TopN、连续登录天数、次日留存率三类出现率最高；考前合上手写一遍，不查任何资料完成。",
    ),
    (
        "被问为什么不考研怎么答",
        "interview",
        "给出确定性理由：行业实践机会、家庭规划或个人学习方式偏好；避免「考不上才工作」这类消极表述。",
    ),
    (
        "视频面试注意事项",
        "interview",
        "摄像头与眼睛平齐、背景干净无打扰、手机热点做备用网络；开前十分钟测试麦克风与屏幕共享，手机静音。",
    ),
    (
        "被深挖项目细节怎么办",
        "interview",
        "每个技术决策都备好为什么不用备选方案的答案；真不知道就坦承并给出验证思路，编造被拆穿是致命扣分。",
    ),
    (
        "面试结尾的禁忌问题",
        "interview",
        "别问我表现怎么样、还有几轮；可以问培养机制、技术氛围与业务方向，把关注点放在长期成长上。",
    ),
    (
        "测开岗位面试考什么",
        "interview",
        "测试理论（用例设计方法）、简单编程题、Linux 与 SQL 基础三件套；有接口自动化或性能测试经验是明显加分项。",
    ),
    (
        "算法岗公式推导怎么准备",
        "interview",
        "LR 损失函数、KMeans 迭代过程、Attention 计算公式要能手推；推完解释每个符号的业务含义，展示理解深度。",
    ),
    (
        "压力面怎么应对",
        "interview",
        "压力面考情绪稳定性：被否定先稳住，主动问清面试官的疑虑点，用事实与数据回应而不是情绪化辩解。",
    ),
    (
        "比赛经历被深挖怎么讲",
        "interview",
        "只写能讲十分钟的获奖经历：讲清自己的角色、关键决策与量化结果，并预判三个最可能的追问提前备稿。",
    ),
    (
        "职业规划怎么回答",
        "interview",
        "按一年打基础、两三年独立负责模块、三到五年带方向回答，并与当前岗位的晋升路径挂钩，避免空谈当 leader。",
    ),
    (
        "二面三面与一面的区别",
        "interview",
        "一面考基础与代码，二面考项目深度与系统设计，主管面考协作与价值观；根据轮次调整准备重心。",
    ),
    (
        "失败经历怎么讲",
        "interview",
        "讲真实失败、当时的错误判断、发现问题的信号与修正动作，最后落一句沉淀的方法论；把失败讲成成功最容易被追问穿。",
    ),
    (
        "面试后的复盘方法",
        "interview",
        "每场面试结束三十分钟内记录被问住的问题并查清答案；复盘三场下来，你的题库就覆盖了八成高频问题。",
    ),
    (
        "线程安全单例怎么写",
        "interview",
        "双重检查锁加 volatile 修饰是标准答案；能顺带讲清指令重排导致半初始化的原因，是明确的加分点。",
    ),
    (
        "被问还面了哪些公司怎么答",
        "interview",
        "诚实但给倾向：按档位说在流程中的公司数量，随后强调对当前公司岗位的匹配与兴趣，展现诚意。",
    ),
    (
        "面试着装标准",
        "interview",
        "互联网岗位整洁得体即可，金融与国企建议正装；视频面试至少上衣正式，避免大面积条纹或格子干扰镜头。",
    ),
    (
        "面试后多久跟进合适",
        "interview",
        "一周无回复可礼貌跟进一次；口头 offer 未落纸面两天一问；跟进期间不要停下手里其他流程。",
    ),
    (
        "跨专业面试怎么补短板",
        "interview",
        "主动承认非科班，用三段针对性准备展示补齐动作：核心课程清单、项目实践、目标岗位的技术栈学习记录。",
    ),
    // ===== 简历打磨 resume（10）=====
    (
        "简历一页纸原则",
        "resume",
        "应届简历一页足够：教育背景在前，实习与项目按相关度排序，删除与目标岗位无关的一切内容，包括无关奖学金。",
    ),
    (
        "项目经历压缩到三行的方法",
        "resume",
        "每条经历等于背景一句、动作两句、结果一句；结果必须量化，没有精确数据就写规模，如支撑日活多少的用户。",
    ),
    (
        "技能栏怎么写不露怯",
        "resume",
        "技能按熟练、掌握、了解三档分级，只写经得起追问的；写清框架版本号是低成本显专业的小技巧。",
    ),
    (
        "校招简历的时间线写法",
        "resume",
        "时间倒序是默认规则；教育背景标注预计毕业时间，实习经历精确到月份起止，时间线不能有断层或重叠。",
    ),
    (
        "简历文件命名规范",
        "resume",
        "按姓名、学校、岗位、手机号命名 PDF 文件；使用经常查看的邮箱投递，外企岗位避免使用纯数字 QQ 邮箱。",
    ),
    (
        "没有实习经历怎么写简历",
        "resume",
        "用课程大作业、学科竞赛与开源贡献补位：写清角色、技术栈与可验证的产出，结构规范一样能通过初筛。",
    ),
    (
        "简历排版的三条红线",
        "resume",
        "字号不超过三种、颜色不超过两种、全页边距一致；最终导出 PDF 投递，避免 Word 在不同设备上错版。",
    ),
    (
        "与岗位 JD 对齐关键词",
        "resume",
        "网申机器初筛按关键词匹配：把 JD 里的技术栈与能力词自然写进项目描述，切忌不加语境地堆砌关键词。",
    ),
    (
        "自我评价要不要写",
        "resume",
        "三行内写定位加证据，例如后端方向、熟悉 JVM 调优、两段后端实习；全是形容词的空话直接删掉。",
    ),
    (
        "投递前找谁看简历",
        "resume",
        "找目标岗位在职学长做一次针对性 review，重点问哪一条经历最可能被追问，比反复美化排版更有价值。",
    ),
    // ===== 留学资讯 abroad（15）=====
    (
        "香港硕士申请时间线",
        "abroad",
        "港校九到十一月开放主轮且先到先审：文书与推荐信八月底前定稿，语言成绩最晚十月出分，十一月起就会出第一批结果。",
    ),
    (
        "英国院校 List 与均分门槛",
        "abroad",
        "多数英国院校对中国院校有认可名单分档，同一专业不同档位的均分要求可能差五分以上，定位前先查自己学校所在档位。",
    ),
    (
        "新加坡两所的申请偏好",
        "abroad",
        "新加坡两所看重经历的连续性：两段相关实习加一段科研的组合最稳；跨专业申请需要明确的先修课程或项目证明。",
    ),
    (
        "雅思与托福怎么选",
        "abroad",
        "英港偏雅思、北美偏托福但两边互认；口语弱选托福机考降低面对面压力，写作弱选雅思利用复议机制。",
    ),
    (
        "Conditional Offer 的条件管理",
        "abroad",
        "拿到条件录取后按条件倒排：语言班申请截止日、均分要求、押金 deadline 逐项写进日历并设两级提醒。",
    ),
    (
        "留学推荐信沟通指南",
        "abroad",
        "提前一个月预约老师，附上简历、成绩单与项目清单草稿让推荐信有细节可写；提交后发一封感谢邮件维护长期关系。",
    ),
    (
        "澳洲硕士两季入学规划",
        "abroad",
        "澳洲二月与七月两季开学、滚动录取先到先得：材料齐了就提交，用开学季倒推语言考试与签证办理时间。",
    ),
    (
        "留学存款证明怎么开",
        "abroad",
        "按签证要求冻结三到六个月，存在本人或资助人名下均可；金额覆盖一年学费加生活费，开具前先核对目标国最新标准。",
    ),
    (
        "二本均分 85 能申到什么学校",
        "abroad",
        "均分八十五的二本在 QS 前一百仍有空间：用实习与科研补软背景，避开 List 卡档严格的院校，主攻看重综合表现的学校。",
    ),
    (
        "留学中介还是 DIY",
        "abroad",
        "预算紧张且信息能力强的同学选 DIY；找中介必须盯三条：文书可无限次修改、申请邮箱共享、合同写明退款条款。",
    ),
    (
        "语言班值不值得读",
        "abroad",
        "差零点五分且语言班通过率高时值得考虑；重点核对语言班结束与主课开学的时间衔接，以及是否影响入学注册。",
    ),
    (
        "出境前的手续清单",
        "abroad",
        "签证、体检、机票、住宿、电话卡五件事按倒计时排期；体检含肺结核检测的项目提前预约，别拖到出发前一周。",
    ),
    (
        "文书 PS 的段落逻辑",
        "abroad",
        "个人陈述按动机、准备、匹配、规划四段写，每段都要有该校该项目的具体细节；招生官一眼能识别通用模板。",
    ),
    (
        "港新计算机硕士项目差异",
        "abroad",
        "同类项目侧重不同：AI 方向看科研资源与导师，工程方向看实习便利与课程实操；先定职业目标再反向选项目。",
    ),
    (
        "留学期间怎么找实习",
        "abroad",
        "到埠后先保语言与课业，第二学期通过学校职业中心与校友内推送简历；学期中可先找远程实习积累当地经验。",
    ),
];

/// 演示资讯文章：(标题, 分类 slug, 作者, 摘要, 正文 Markdown, 封面编号)。
///
/// 封面为 frontend/public/article-covers/ 的 SVG（cover-01~50，按分类配色：
/// 01-20 指导文章 / 21-30 就业政策 / 31-40 考研政策 / 41-50 留学资讯）。
const DEMO_ARTICLES: &[(&str, &str, &str, &str, &str, u32)] = &[
    // ===== 指导文章 guide（cover-06~20）=====
    (
        "无领导小组讨论通关手册",
        "guide",
        "陈瑞梅",
        "群面角色、发言时机与加分行为清单",
        "## 角色选择\n\n计时者与总结者是最容易出彩的两个安全位：说话不多但每句都被听见。抢当 leader 需要真正的控场能力，翻车概率也最高。\n\n## 发言时机\n\n开场破题、僵局破冰、收尾归纳是三个黄金节点；中途插话先说「我补充一个维度」，绝不打断他人。\n\n## 加分行为\n\n推进讨论往前走一步（提出下一步）、拉回跑题的讨论、给沉默的同学递话——这些行为面试官都记在心里。",
        6,
    ),
    (
        "技术面试手撕代码的稳妥套路",
        "guide",
        "汪知远",
        "从读题到测试用例的完整动作分解",
        "## 先确认再动笔\n\n复述题意、确认输入输出范围与边界条件，能避免八成的方向性错误；确认环节本身就是面试官观察点。\n\n## 讲思路后写代码\n\n口头给出暴力解与优化解，征得同意再写；边写边解说变量含义，沉默地闷头写是常见失分动作。\n\n## 写完自测\n\n主动走一个正常用例与一个边界用例（空输入、单元素、极值），暴露问题自己修，比被面试官指出强得多。",
        8,
    ),
    (
        "大三暑期实习申请时间线",
        "guide",
        "苏清和",
        "从二月准备到五月入职的关键节点",
        "## 二月：简历定稿\n\n寒假完成简历与项目梳理，整理一份可投岗位清单（公司-岗位-链接-截止日），二月投暑期实习正是主流节奏。\n\n## 三四月：笔试面试高峰\n\n每周安排固定时间刷题与 mock 面试；同一时间最多保持五家在流程中，精力分散会导致每家都准备不充分。\n\n## 五月：比 offer 与入职\n\n比较 offer 用统一表格；确定后尽快办实习手续，入职前把技术栈缺口补一补，第一周就能接任务。",
        10,
    ),
    (
        "项目经历怎么写才有记忆点",
        "guide",
        "汪知远",
        "让面试官记住你项目的三个抓手",
        "## 用数字开篇\n\n「支撑日活 2 万」「QPS 从 200 提到 900」这类数字先声夺人；没有精确数据就写规模与量级，绝不虚标。\n\n## 突出决策而非罗列技术栈\n\n罗列八个技术词不如讲清一个取舍：为什么选 A 不选 B、代价是什么——面试官追问的正是这个。\n\n## 留一个钩子\n\n在描述里留一个「值得追问的点」，比如踩过的坑；引导面试官往你准备最充分的方向提问。",
        12,
    ),
    (
        "行为面试高频题拆解",
        "guide",
        "赵泊宁",
        "抗压、协作、冲突三类问题的回答框架",
        "## 抗压类\n\n「同时多个 deadline」的正确答法：先讲排序依据（影响面、不可逆性），再讲沟通与取舍，体现方法而非苦劳。\n\n## 协作类\n\n讲清你在协作中的具体贡献与他人的贡献边界，既不抢功也不甩锅。\n\n## 冲突类\n\n冲突讲技术实质与数据说服，结果落在「方案兼顾了双方约束」；回避冲突的经历不要讲。",
        14,
    ),
    (
        "简历排版十分钟自查清单",
        "guide",
        "苏清和",
        "投递前必查的十个细节",
        "## 结构检查\n\n一页以内、教育背景在前、时间线无断层、模块顺序按相关度排列；字号三种以内、颜色两种以内。\n\n## 内容检查\n\n每条经历都有量化结果、技能分档合理、删掉所有空话形容词；关键词与目标 JD 对齐。\n\n## 格式检查\n\n导出 PDF 后在手机上打开检查错版；文件命名规范；邮件正文写三句话自我介绍，别只发附件。",
        16,
    ),
    (
        "前端面试八股之外的加分项",
        "guide",
        "汪知远",
        "让面试官眼前一亮的三个展示位",
        "## 性能意识\n\n主动谈首屏优化：代码分割、图片懒加载、接口合并，给出优化前后的数字对比。\n\n## 工程素养\n\n讲清组件封装的粒度判断、状态该放全局还是局部——这些「感觉」是区分初级与熟练的分水岭。\n\n## 排障能力\n\n讲一次白屏或内存泄漏的完整排查过程：复现、缩小范围、定位根因、验证修复。",
        18,
    ),
    (
        "数据岗笔试常考统计基础",
        "guide",
        "陈瑞梅",
        "假设检验、AB 测试与常见分布速览",
        "## AB 测试三件套\n\n假设检验的零假设与显著性水平、样本量估算、辛普森悖论——数据岗笔试出现率超过一半。\n\n## 常见分布\n\n泊松分布建模到达数、指数分布建模间隔时间、二项分布建模转化；知道什么场景用什么分布就够。\n\n## SQL 与统计结合\n\n窗口函数求留存、分桶看转化漏斗；统计概念要能用 SQL 落地才是笔试真考点。",
        20,
    ),
    (
        "面试复盘方法",
        "guide",
        "赵泊宁",
        "把每场失败面试变成你的题库",
        "## 三十分钟内记录\n\n趁记忆新鲜记下所有被问住的问题与当时的回答；三天后再看，问题模式就浮现了。\n\n## 按类型归档\n\n把问题归到八股、项目、算法、行为四类，找出暴露率最高的类别集中补强。\n\n## 三场一迭代\n\n每三场面试迭代一次自我介绍与项目讲法；复盘三场后你会发现高频题八成已覆盖。",
        22,
    ),
    (
        "实习转正答辩的准备框架",
        "guide",
        "苏清和",
        "用产出数据与下一步计划说话",
        "## 产出先行\n\n前八成时间讲做成了什么：需求列表、量化指标、上线结果；用数据而不是形容词描述贡献。\n\n## 主动亮问题\n\n讲一个你发现并推动改进的问题，展示 owner 意识——这是转正答辩最容易被记住的点。\n\n## 下一步计划\n\n给出转正后三个月的三个目标，与团队目标对齐；让评审觉得「转正后立刻能用」。",
        24,
    ),
    (
        "从课程设计到简历项目",
        "guide",
        "汪知远",
        "包装的边界与不可逾越的红线",
        "## 可以做的\n\n补齐课程设计的工程化短板：加测试、上 CI、写 README、部署上线——这些本来就是课程设计缺的部分。\n\n## 不要做的\n\n技术栈不熟就别写；时间线与多人项目角色不要虚构——深挖两个问题就会穿帮。\n\n## 展示技巧\n\n给项目录一段演示视频或部署在线地址，简历里放链接；可验证的诚信是最好的包装。",
        26,
    ),
    (
        "算法岗公式推导清单",
        "guide",
        "陈瑞梅",
        "手推不卡壳的十二个公式",
        "## 必推清单\n\nLR 的交叉熵损失与梯度、Softmax 及其雅可比、KMeans 的目标函数与迭代、Attention 的 QKV 计算与多头拼接。\n\n## 推导要配解释\n\n推完每个公式解释符号含义与直觉，比如为什么交叉熵比 MSE 适合分类。\n\n## 高频追问\n\n「为什么不用 MSE 做分类」「Attention 为什么除以根号 dk」——这两个追问几乎每场必现。",
        28,
    ),
    (
        "群面角色选择与发言时机",
        "guide",
        "陈瑞梅",
        "不同性格的安全位策略",
        "## 按性格选位\n\n逻辑强选破题者，细心选计时者，总结能力强选收尾者；没抢到角色就做「推进者」：每次发言都给下一步。\n\n## 三个黄金节点\n\n开场破题、僵局破冰、收尾归纳；中途插话用「我补充一个维度」句式，不直接否定他人。\n\n## 三条红线\n\n打断他人、跑题不自知、全程沉默超过五分钟——任何一条都可能直接出局。",
        30,
    ),
    (
        "校招面试着装与礼仪细则",
        "guide",
        "赵泊宁",
        "线上线下的得体标准",
        "## 线下着装\n\n互联网整洁即可：纯色衬衫或素色卫衣都行；金融国企选正装；细节是鞋和头发，别只在衣服上用力。\n\n## 线上形象\n\n摄像头与眼睛平齐、光线从正面来、背景干净；上衣正式、避免大面积条纹干扰镜头。\n\n## 礼仪细节\n\n进门问好、双手递简历、结束道谢；视频面试提前十分钟候场，手机静音并告知家人勿扰。",
        32,
    ),
    (
        "面试反问环节的十个好问题",
        "guide",
        "苏清和",
        "体现专业兴趣与长期意愿的提问清单",
        "## 业务与技术类\n\n团队目前最要紧的技术挑战是什么？新人第一个月通常接什么任务？技术栈接下来的演进方向？\n\n## 成长类\n\n导师制怎么运作？内部转岗与晋升机制？团队怎么评估新人第一年的表现？\n\n## 收尾类\n\n「以我今天的表现，您建议我重点补强哪一块」——这一个问题往往能换来真实且免费的反馈。",
        34,
    ),
    // ===== 就业政策 employ（cover-23~30）=====
    (
        "国企央企校招全流程解读",
        "employ",
        "赵泊宁",
        "网申到入职的六个环节与时间预估",
        "## 流程环节\n\n网申、笔试（行测+专业）、结构化面试、体检、政审、三方签订；全流程普遍两到三个月，比互联网长一倍。\n\n## 网申要点\n\n国企网申表字段多且必填严格：政治面貌、四六级、证书逐项如实填写，机筛按硬指标先刷。\n\n## 节奏建议\n\n投递后邮箱电话保持畅通；一两个月没消息不代表挂了，别提前放弃；多手准备其他offer。",
        23,
    ),
    (
        "银行校招笔试与面试准备",
        "employ",
        "陈瑞梅",
        "EPI、综合知识与半结构化面试",
        "## 笔试构成\n\nEPI 行测类占比最大，直接用公考资料刷题；经济金融常识考前两周集中背；英语难度约四六级之间。\n\n## 面试形式\n\n半结构化+无领导小组组合为主流；自我介绍里对银行价值认同要具体，别说空话。\n\n## 体检与签约\n\noffer 前有体检环节；三方违约金条款看清再签，银行普遍会约定违约金。",
        25,
    ),
    (
        "三方协议签订与违约风险",
        "employ",
        "赵泊宁",
        "签之前必须看清的四个条款",
        "## 违约金\n\n法定上限五千元；违约金数字之外，注意是否约定服务期与培训费返还。\n\n## 到岗时间\n\n明确报到日期与条件（如取得毕业证）；考研二战或留学计划的同学签三方要格外谨慎。\n\n## 解除流程\n\n三方解除需要单位出具解约函、学校重新发放协议，流程要一到两周；违约前先算清时间成本。",
        27,
    ),
    (
        "应届生身份的政策含义",
        "employ",
        "苏清和",
        "社保缴纳与身份失效的边界",
        "## 身份价值\n\n应届身份关联考公考编资格、人才落户加分、校招专属通道；部分城市对首次就业有补贴。\n\n## 失效时点\n\n普遍规则：签订劳动合同并缴纳社保后失效；毕业两年内未就业未社保，部分政策仍认可应届身份。\n\n## 决策建议\n\n计划 gap 或二战的同学权衡清楚：保身份还是攒经验，两条路都对，但要主动选而不是被动漂。",
        29,
    ),
    // ===== 考研政策 postgrad（cover-32~40）=====
    (
        "学硕与专硕的选择逻辑",
        "postgrad",
        "汪知远",
        "从读研目标反推报考类型",
        "## 先定去向\n\n读博深造或走学术，学硕的转博通道更顺；就业导向选专硕，实践学分与校企资源更对口。\n\n## 再看硬指标\n\n对比目标院校两者在招生人数、学制、学费、宿舍、考试科目上的差异——同校两者分差可能超过二十分。\n\n## 常见误区\n\n「专硕好考」是动态的：近年专硕报考人数激增，部分院校专硕线已反超学硕，看数据别看刻板印象。",
        33,
    ),
    (
        "考研调剂的窗口期策略",
        "postgrad",
        "汪知远",
        "系统开放前后各要做的事",
        "## 开放前\n\n出分后立即按往年调剂信息列目标清单，主动给研招办打电话确认缺额；调剂信息在每个群里流转，手快有手慢无。\n\n## 系统开放后\n\n三个平行志愿按冲稳保排布，锁定时间选短不选长；收到复试通知立刻答应并规划行程。\n\n## 心态管理\n\n调剂是信息战不是第二次高考；接受「能走就走」的务实策略，读研平台的差距没有想象中大。",
        35,
    ),
    (
        "复试专业面试高频题清单",
        "postgrad",
        "陈瑞梅",
        "毕业设计、读研方向、专业前沿三块",
        "## 毕业设计\n\n讲清选题动机、技术路线与个人贡献；被问「创新点」时诚实回答工程与验证层面的价值。\n\n## 读研方向\n\n说明感兴趣的方向与原因，最好提到目标导师的具体工作；这是展示诚意最自然的位置。\n\n## 专业前沿\n\n准备两三个本领域近期热点，能说出「是什么、为什么火、局限在哪」三层即可，不必追新论文数量。",
        37,
    ),
    (
        "推免夏令营材料清单",
        "postgrad",
        "汪知远",
        "五月底前备齐的六份材料",
        "## 硬材料\n\n成绩排名证明（教务处盖章）、英语成绩单、奖学金证书扫描件；排名证明办理有周期，五月初就去排队。\n\n## 软材料\n\n个人陈述（按院校定制）、专家推荐信两封、科研成果佐证；推荐信给老师留足一周起草时间。\n\n## 投递策略\n\n按三档投十所左右，材料复用但每份 PS 都要定制院校与方向；入营通知陆续发布后尽快确认参营。",
        39,
    ),
    (
        "择校梯度：冲稳保怎么排",
        "postgrad",
        "陈瑞梅",
        "用数据拉开三十分的梯度",
        "## 冲刺校\n\n选一所「跳一跳够得着」的：重点核查专业课是否压分、复试差额比例是否友好，压分院校会让调剂都失去资格。\n\n## 匹配校\n\n报录比与近年分数线和自身模考水平匹配；这两所是主攻方向，复习时间向其专业课倾斜。\n\n## 保底校\n\n选一所招生人数多、年年收调剂的院校托底；保底不是摆烂，是国家线出来前的心理安全垫。",
        41,
    ),
    (
        "初试成绩复核流程",
        "postgrad",
        "汪知远",
        "三天窗口与复核范围说明",
        "## 时间窗口\n\n出分后三日内在省考试院系统在线申请，逾期不受理；复核结果一般一周内反馈。\n\n## 复核范围\n\n只核查漏改、累分错误，不重新评卷；主观题宽严尺度不在复核范围，申请前想清楚预期。\n\n## 决策建议\n\n预估与实际分差超过二十分值得申请；同时不要停下复试准备，复核改分的概率很低。",
        43,
    ),
    (
        "非全日制研究生适合谁",
        "postgrad",
        "赵泊宁",
        "定向就业、学费与住宿三个关键点",
        "## 适合人群\n\n在职提升学历、体制内评职称、企业中层镀金——非全的价值在「不脱产拿学位」。\n\n## 三个关键点\n\n多数院校非全只招定向就业（档案不转）、学费显著高于学硕、一般不提供宿舍；应届生校招时部分岗位不认非全。\n\n## 决策建议\n\n应届生若以校招就业为主，全日制专硕更稳；在职者非全是性价比很高的选项。",
        45,
    ),
    (
        "复试英文文献翻译准备",
        "postgrad",
        "陈瑞梅",
        "词汇表与考场拆句策略",
        "## 日常积累\n\n每天精读两段本专业英文文献，建立五十词左右的专业词汇表；考场上八成的生词都在这张表里。\n\n## 考场策略\n\n先通读抓主干再拆句翻译，遇到生词按词根与上下文猜义；卡壳时坦然说「这个术语我的理解是」，比沉默强。\n\n## 口语衔接\n\n翻译完通常要口头总结段落大意，练习「这段主要讨论了」的开头句式，提前备三个变体。",
        47,
    ),
    (
        "报考点选择与考试安排",
        "postgrad",
        "汪知远",
        "户籍、学籍与社保的对应规则",
        "## 基本规则\n\n应届生原则上选就读学校所在地报考点；往届生选户籍或工作所在地，部分省市工作地报考要求社保记录。\n\n## 满额风险\n\n热门省市报考点先到先得，预报名第一天就锁定；报考点满额被迫异地考试会打乱全部安排。\n\n## 考前安排\n\n考点公布后立刻订步行十五分钟内的酒店；提前一天踩点考场、午餐地点与午休场所。",
        49,
    ),
    // ===== 留学资讯 abroad（cover-43~50）=====
    (
        "香港硕士申请时间线",
        "abroad",
        "苏清和",
        "先到先审机制下的关键节点",
        "## 主轮时间\n\n港校九到十一月开放主轮，滚动审理先到先得：十一月起陆续出结果，越晚批次名额越少。\n\n## 材料节点\n\n文书与推荐信八月底定稿，语言成绩最晚十月出分；港校对均分与本科背景敏感，定位要务实。\n\n## 面试准备\n\n部分专业有面试：准备一分钟英文自我介绍与专业相关问题，视频面试设备提前调试。",
        44,
    ),
    (
        "英国院校 List 与均分门槛",
        "abroad",
        "苏清和",
        "分档录取规则的应对方法",
        "## 查 List\n\n多数英国院校对中国院校分档录取，同一专业不同档位均分要求可能差五分以上；定位前先查自己学校档位。\n\n## 均分不足的补救\n\n刷分、写高分别科说明、用实习与科研补软背景；低于门槛三分以内都值得投。\n\n## 申请节奏\n\n英国滚动录取，九月到十一月是黄金窗口；材料齐了就交，不等所谓「最佳时机」。",
        46,
    ),
    (
        "新加坡两所的申请偏好",
        "abroad",
        "苏清和",
        "经历连续性比数量更重要",
        "## 经历组合\n\n两段相关实习加一段科研是最稳的组合；招生官看重经历的连续与深入，而非零散堆叠。\n\n## 跨专业策略\n\n跨专业申请需要先修课程或项目证明：Coursera 证书、校内辅修、相关项目经历三选一打底。\n\n## 时间规划\n\n新两所十到一月是主轮，部分专业有多轮；材料提前一个月备齐，推荐信预留两周沟通期。",
        48,
    ),
    (
        "雅思与托福怎么选",
        "abroad",
        "汪知远",
        "从弱项反推考试类型",
        "## 地区偏好\n\n英港传统偏雅思、北美偏托福，但两边互认；先定地区再选考试，避免两头备考。\n\n## 按弱项选\n\n口语弱选托福机考（面对屏幕压力小）；写作弱选雅思（有人工复议机制，压分可申诉）。\n\n## 备考节奏\n\n预留两次考试机会：首考摸底，二刷冲分；口语写作找批改，自学提升效率低。",
        50,
    ),
];

/// 写入演示资讯文章。幂等：按标题判重；已存在的文章仅补分类标签与缺失封面。
async fn seed_demo_articles(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    admin_id: Uuid,
) -> Result<()> {
    for (index, (title, category, author, summary, content, cover)) in DEMO_ARTICLES
        .iter()
        .chain(DEMO_ARTICLES_EXTRA.iter())
        .enumerate()
    {
        let existing: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM articles WHERE title = $1 LIMIT 1")
                .bind(*title)
                .fetch_optional(&mut **tx)
                .await
                .with_context(|| format!("查询演示文章 {title} 失败"))?;

        let article_id = match existing {
            Some(id) => id,
            None => {
                let days_ago = (index % 24 + 2) as i32;
                let views =
                    260 + ((index as i64) * 341 + (index as i64 * index as i64) * 53) % 3900;
                sqlx::query_scalar(
                    "INSERT INTO articles \
                     (author_id, author_name, title, summary, content, cover_url, status, \
                      published_at, views_count) \
                     VALUES ($1, $2, $3, $4, $5, $6, 'published', \
                             now() - ($7 || ' days')::interval, $8) \
                     RETURNING id",
                )
                .bind(admin_id)
                .bind(*author)
                .bind(*title)
                .bind(*summary)
                .bind(*content)
                .bind(format!("/article-covers/cover-{cover:02}.svg"))
                .bind(days_ago.to_string())
                .bind(views)
                .fetch_one(&mut **tx)
                .await
                .with_context(|| format!("写入演示文章 {title} 失败"))?
            }
        };

        // 绑定分类标签（article_tags 与 tags.kind='article_category'）
        sqlx::query(
            "INSERT INTO article_tags (article_id, tag_id) \
             SELECT $1, t.id FROM tags t \
             WHERE t.kind = 'article_category' AND t.slug = $2 \
             ON CONFLICT DO NOTHING",
        )
        .bind(article_id)
        .bind(*category)
        .execute(&mut **tx)
        .await
        .with_context(|| format!("绑定演示文章分类 {title}/{category} 失败"))?;
    }

    Ok(())
}

/// 补充的 8 篇文章（就业政策 cover-24/26/28/30，留学资讯 cover-41/43/45/47）。
const DEMO_ARTICLES_EXTRA: &[(&str, &str, &str, &str, &str, u32)] = &[
    (
        "春招补录的时间窗口与打法",
        "employ",
        "赵泊宁",
        "二月至四月的补录节奏",
        "## 启动时间\n\n补录二月初就启动：节后第一周更新简历、激活全部内推渠道，比等到三月再动手快一个身位。\n\n## 岗位来源\n\n补录岗位多为秋招候选人放弃释放的名额：紧盯目标公司招聘公众号、官网补录页与学长内推群。\n\n## 投递打法\n\n补录流程压缩快，简历直接找 HR 复投并附一句话岗位匹配说明；一周内跟进一次进度。",
        24,
    ),
    (
        "Offer 决策：总包之外的五个维度",
        "employ",
        "赵泊宁",
        "用同一张表比较不同 offer",
        "## 薪资结构\n\n底薪、绩效、签字费、股票分开看：绩效占比过高的总包有水分，公积金缴纳比例是隐藏福利。\n\n## 成长与强度\n\n带教制度、业务方向、加班强度、通勤成本——四个维度与薪资一起打分，用统一权重排序。\n\n## 决策纪律\n\n给自己一个决策截止日；在截止日内充分对比，截止日后不再反复，避免长期内耗。",
        26,
    ),
    (
        "背景调查的常见误区",
        "employ",
        "苏清和",
        "什么信息会被核实、怎么准备",
        "## 核实范围\n\n学历学位真伪（学信网）、实习与工作时间、职位与离职原因；部分岗位加查征信与犯罪记录。\n\n## 常见误区\n\n实习时间写满整段暑假很常见，但背调以公司记录为准；提前和前司 HR 打招呼，避免时间对不上。\n\n## 准备动作\n\n留存实习证明、工牌、工作邮件截图；离职原因统一口径，与面试时说的保持一致。",
        28,
    ),
    (
        "试用期权益与转正要点",
        "employ",
        "苏清和",
        "从入职第一天开始的转正准备",
        "## 法定底线\n\n试用期最长六个月（三年期合同），工资不低于转正标准的八成；试用期也必须缴纳社保。\n\n## 转正标准\n\n入职第一周就和主管书面确认转正评估标准；平时留好周报与产出记录，答辩时按标准逐项回应。\n\n## 常见风险\n\n「延长试用期」需双方协商且总时长不得超法定上限；被不合理对待时保留证据，可向劳动监察投诉。",
        30,
    ),
    (
        "澳洲硕士两季入学规划",
        "abroad",
        "汪知远",
        "二月与七月开学的申请节奏",
        "## 两季差异\n\n二月主开学季奖学金与课程选择更全；七月开学适合上届考研出分后改道留学的同学。\n\n## 滚动录取\n\n澳洲先到先得：材料齐了就提交，offer 下发快；用开学季倒推语言考试与签证时间。\n\n## 签证材料\n\nGTE 陈述、存款证明、体检（含肺结核检测）按清单准备；签证高峰期预留一个月缓冲。",
        41,
    ),
    (
        "Conditional Offer 的条件管理",
        "abroad",
        "汪知远",
        "把条件写进日历逐项销号",
        "## 条件类型\n\n均分要求、语言成绩、学位证取得三类最常见；拿到 offer 第一件事是把每项条件与截止日期写进日历。\n\n## 语言兜底\n\n语言达不到可选语言班，注意语言班申请截止日早于主课开学数月，别拖到出分再研究。\n\n## 押金策略\n\n押金截止日早于均分出分时，要权衡押金损失与换 offer 收益；多 offer 并行时按截止日排序处理。",
        43,
    ),
    (
        "留学推荐信沟通指南",
        "abroad",
        "苏清和",
        "让推荐信有细节而非模板",
        "## 预约时机\n\n提前一个月约老师：附上简历、成绩单与项目清单草稿，帮老师快速回忆你的具体表现。\n\n## 内容建议\n\n礼貌建议老师突出某段项目经历与你的独立思考；推荐信有细节才可信，全是形容词的模板一眼假。\n\n## 关系维护\n\n提交后发感谢邮件；出结果后同步进展——这层关系在你申请海外博士或回国推荐时仍有价值。",
        45,
    ),
    (
        "出境前的手续清单",
        "abroad",
        "陈瑞梅",
        "签证、体检、机票、住宿、电话卡",
        "## 按倒计时排期\n\n签证与体检周期最长先办；机票越早越便宜但别早于签证出签；住宿可先订一个月短租过渡。\n\n## 体检提醒\n\n英国等目的地要求肺结核检测，指定机构出报告，提前两周预约；体检报告随签证材料提交。\n\n## 落地清单\n\n电话卡可在国内提前买好；兑换部分现金应急；把录取信、护照、证件照扫描存云端备份。",
        47,
    ),
];

/// 演示毕业去向：为没有去向登记的学生按用户名确定性分配 就业 / 升学 / 求职中，
/// 让教师端工作台看板的去向分布、行业分布与院校层次图有真实可读的样本。
///
/// 幂等：`ON CONFLICT (student_id) DO NOTHING`，已有登记（含沈亦然的字节跳动就业）不受影响。
async fn seed_career_outcomes(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    admin_id: Uuid,
) -> Result<()> {
    // (公司, 岗位)：就业类样本
    const EMPLOYMENTS: &[(&str, &str)] = &[
        ("腾讯", "前端开发工程师"),
        ("美团", "数据分析师"),
        ("华为", "嵌入式测试工程师"),
        ("阿里巴巴", "移动端开发工程师"),
        ("商汤科技", "AI产品经理"),
        ("快手", "推荐算法工程师"),
        ("小米", "运维开发工程师"),
        ("滴滴", "Node.js后端开发"),
        ("京东", "性能测试工程师"),
        ("拼多多", "用户增长分析师"),
    ];
    // 院校名：升学类样本（需能在 institutions 表中找到）
    const FURTHER_STUDY: &[&str] = &[
        "清华大学",
        "北京大学",
        "复旦大学",
        "上海交通大学",
        "浙江大学",
        "南京大学",
        "中国科学技术大学",
        "西安电子科技大学",
    ];

    let students: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT u.id, u.username FROM users u \
         WHERE u.role = 'student' \
           AND NOT EXISTS (SELECT 1 FROM career_outcomes c WHERE c.student_id = u.id)",
    )
    .fetch_all(&mut **tx)
    .await?;

    for (idx, (student_id, username)) in students.into_iter().enumerate() {
        // 按序号确定性分桶：就业 5 成 / 升学 3 成 / 求职中 2 成
        let bucket = idx % 10;
        let kind: &str;
        let company: Option<&str>;
        let position: Option<&str>;
        let mut institution_id: Option<Uuid> = None;
        if bucket < 5 {
            let (c, p) = EMPLOYMENTS[idx % EMPLOYMENTS.len()];
            kind = "employment";
            company = Some(c);
            position = Some(p);
        } else if bucket < 8 {
            let name = FURTHER_STUDY[idx % FURTHER_STUDY.len()];
            institution_id =
                sqlx::query_scalar("SELECT id FROM institutions WHERE name = $1 LIMIT 1")
                    .bind(name)
                    .fetch_optional(&mut **tx)
                    .await?;
            kind = "further_study";
            company = None;
            position = None;
        } else {
            kind = "job_hunting";
            company = None;
            position = None;
        }

        // 7 成已由管理员确认，3 成待确认（让「待确认」筛选也有样本）；
        // 求职中不涉及材料核验，直接确认，避免去向图「求职中」恒为 0
        let confirmed = idx % 10 < 7 || kind == "job_hunting";

        sqlx::query(
            "INSERT INTO career_outcomes \
                 (student_id, kind, institution_id, company, position, status, confirmed_by, confirmed_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             ON CONFLICT (student_id) DO NOTHING",
        )
        .bind(student_id)
        .bind(kind)
        .bind(institution_id)
        .bind(company)
        .bind(position)
        .bind(if confirmed { "confirmed" } else { "pending" })
        .bind(if confirmed { Some(admin_id) } else { None })
        .bind(if confirmed {
            Some(chrono::Utc::now() - chrono::Duration::days(((idx % 9) + 1) as i64))
        } else {
            None
        })
        .execute(&mut **tx)
        .await
        .with_context(|| format!("写入演示毕业去向 {username} 失败"))?;
    }
    Ok(())
}

/* ===================== 每个演示账号的个性化数据 ===================== */

/// 学生画像对应的求职方向（与 DEMO_JOBS 标题一致，保证简历内容与投递岗位匹配）
const ACTIVITY_JOB_TITLES: &[&str] = &[
    "前端开发工程师",
    "Java后端开发工程师",
    "算法工程师",
    "数据分析师",
    "产品经理",
    "测试开发工程师",
];

/// 霍兰德兴趣代码轮换，避免所有账号同一份测评结果
const HOLLAND_CODES: &[&str] = &["RIA", "IRS", "ASE", "SEC", "ECS", "CRI", "AIR", "SAE"];

/// 教师岗位的公司池（按序号取，保证幂等且分散）
const ACTIVITY_COMPANIES: &[&str] = &[
    "启明信息",
    "海康威视",
    "用友网络",
    "科大讯飞",
    "携程旅行",
    "小米集团",
    "京东科技",
    "联想集团",
];

/// 给每个演示账号补齐可展示的业务数据：
/// - 学生：求职简历、2 条投递（含时间线/面试/Offer）、升学目标与当前规划、规划打卡、
///   霍兰德测评、2 个收藏院校、1 个咨询会话、1 个 AI 会话、通知
/// - 教师：2 个在招职位、职位上的学生投递、2 篇已发布文章、咨询、AI 会话、通知
/// - 管理员：审核提醒类通知
///
/// 全部写入均先查重（或依赖唯一索引），启动多次不会产生重复数据。
async fn seed_account_activity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    operator_id: Uuid,
    teachers: &[(String, Uuid)],
) -> Result<()> {
    let jobs: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, title FROM jobs WHERE status = 'published' ORDER BY created_at, id",
    )
    .fetch_all(&mut **tx)
    .await
    .context("查询演示职位列表失败")?;
    if jobs.is_empty() {
        return Ok(());
    }
    let insts: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT id, name FROM institutions ORDER BY name LIMIT 8")
            .fetch_all(&mut **tx)
            .await
            .context("查询演示院校列表失败")?;

    // 状态组合：让每个账号的投递进度各不相同
    let status_pairs: [[&str; 2]; 4] = [
        ["submitted", "screening"],
        ["interview", "submitted"],
        ["offer", "screening"],
        ["accepted", "interview"],
    ];

    for (i, s) in DEMO_STUDENTS.iter().enumerate() {
        let username = s.0;
        let name = s.1;
        let major = s.6;
        let goal = s.10;
        let student_id = demo_student_id(tx, username).await?;

        // 1) 简历（内容由画像 + 目标岗位生成）
        let job_title = ACTIVITY_JOB_TITLES[i % ACTIVITY_JOB_TITLES.len()];
        let resume_title = format!("{name}的求职简历");
        let resume_id =
            ensure_demo_resume(tx, student_id, username, &resume_title, job_title).await?;

        // 2) 两条投递：岗位按序号错开，状态按 4 组轮换
        let pair = status_pairs[i % status_pairs.len()];
        for (k, status) in pair.iter().enumerate() {
            let job = &jobs[(i * 3 + k * 7 + 1) % jobs.len()];
            ensure_student_application(
                tx,
                student_id,
                resume_id,
                job.0,
                &job.1,
                status,
                operator_id,
                i + k,
            )
            .await?;
        }

        // 3) 升学/求职目标 + 当前规划 + 打卡记录
        let target_kind = match goal {
            "kaoyan" => "kaoyan",
            "baoyan" => "baoyan",
            "abroad" => "liuxue",
            _ => "job",
        };
        let target_inst = if target_kind == "liuxue" || target_kind == "job" || insts.is_empty() {
            None
        } else {
            Some(insts[i % insts.len()].0)
        };
        let inst_name = if let Some(id) = target_inst {
            insts.iter().find(|x| x.0 == id).map(|x| x.1.clone())
        } else {
            None
        };
        let target_note = format!("{major}方向，{}", goal_note(goal));
        let target_id: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO study_targets (student_id, kind, institution_id, status, note) \
             VALUES ($1, $2, $3, 'preparing', $4) \
             ON CONFLICT (student_id, kind, institution_id, major_id) DO NOTHING \
             RETURNING id",
        )
        .bind(student_id)
        .bind(target_kind)
        .bind(target_inst)
        .bind(&target_note)
        .fetch_optional(&mut **tx)
        .await
        .context("写入演示升学目标失败")?;
        let target_id = match target_id {
            Some(id) => Some(id),
            None => {
                sqlx::query_scalar(
                    "SELECT id FROM study_targets WHERE student_id = $1 AND kind = $2 \
                 AND institution_id IS NOT DISTINCT FROM $3 LIMIT 1",
                )
                .bind(student_id)
                .bind(target_kind)
                .bind(target_inst)
                .fetch_optional(&mut **tx)
                .await?
            }
        };

        let has_plan: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM study_plans WHERE student_id = $1 AND is_current LIMIT 1",
        )
        .bind(student_id)
        .fetch_optional(&mut **tx)
        .await?;
        if has_plan.is_none() {
            let plan_title = match target_kind {
                "job" => format!("{name}求职冲刺规划：以{major}相关岗位为主线"),
                _ => format!(
                    "{name}升学备考规划：以{}为主线",
                    inst_name.as_deref().unwrap_or("目标院校")
                ),
            };
            let content = demo_activity_plan_content(name, major, goal, &inst_name);
            // created_at 回拨 30 天：打卡日志是近 3 天，避免「打卡早于计划创建」
            let plan_id: Uuid = sqlx::query_scalar(
                "INSERT INTO study_plans \
                     (student_id, target_id, version, is_current, title, content, generated_by, status, created_at) \
                 VALUES ($1, $2, 1, true, $3, $4, 'ai', 'complete', now() - interval '30 days') RETURNING id",
            )
            .bind(student_id)
            .bind(target_id)
            .bind(&plan_title)
            .bind(&content)
            .fetch_one(&mut **tx)
            .await
            .context("写入演示学习规划失败")?;

            for (n, (key, minutes, score)) in [
                ("p1-1", 50 + (i as i32 * 7) % 60, None),
                (
                    "p1-2",
                    70 + (i as i32 * 5) % 50,
                    Some(60 + (i as i32 * 3) % 25),
                ),
                ("p2-1", 40 + (i as i32 * 9) % 70, None),
            ]
            .iter()
            .enumerate()
            {
                sqlx::query(
                    "INSERT INTO plan_checkins \
                         (plan_id, student_id, log_date, task_key, minutes, mock_score, note) \
                     VALUES ($1, $2, current_date - $3, $4, $5, $6::numeric, $7) \
                     ON CONFLICT (plan_id, log_date, task_key) DO NOTHING",
                )
                .bind(plan_id)
                .bind(student_id)
                .bind(n as i32 + 1)
                .bind(*key)
                .bind(*minutes)
                .bind(*score)
                .bind("按计划完成任务，记录当日进度")
                .execute(&mut **tx)
                .await?;
            }
        }

        // 4) 收藏院校（2 个）
        for k in 0..2 {
            if insts.is_empty() {
                break;
            }
            let inst = &insts[(i * 2 + k) % insts.len()];
            sqlx::query(
                "INSERT INTO study_targets (student_id, kind, institution_id, status, note) \
                 VALUES ($1, 'favorite', $2, 'considering', $3) \
                 ON CONFLICT (student_id, kind, institution_id, major_id) DO NOTHING",
            )
            .bind(student_id)
            .bind(inst.0)
            .bind(format!("关注{}的招生与专业设置", inst.1))
            .execute(&mut **tx)
            .await?;
        }

        // 5) 霍兰德测评（每账号一份）
        let has_holland: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM holland_results WHERE student_id = $1 LIMIT 1")
                .bind(student_id)
                .fetch_optional(&mut **tx)
                .await?;
        if has_holland.is_none() {
            let code = HOLLAND_CODES[i % HOLLAND_CODES.len()];
            let base = 58 + (i as i32 * 5) % 28;
            let scores = serde_json::json!({
                "R": base, "I": base + 6, "A": base - 4, "S": base + 3, "E": base + 1, "C": base - 7
            });
            let answers = serde_json::json!({
                "R1": 1 + (i % 3), "R2": 2, "I1": 3, "I2": 2 + (i % 2),
                "A1": 1 + ((i + 1) % 3), "A2": 2, "S1": 3, "S2": 2,
                "E1": 2, "E2": 1 + ((i + 2) % 3), "C1": 2, "C2": 3
            });
            sqlx::query(
                "INSERT INTO holland_results (student_id, answers, scores, code, created_at) \
                 VALUES ($1, $2, $3, $4, now() - make_interval(days => $5))",
            )
            .bind(student_id)
            .bind(&answers)
            .bind(&scores)
            .bind(code)
            .bind(((i % 20) + 3) as i32)
            .execute(&mut **tx)
            .await
            .context("写入演示测评结果失败")?;
        }

        // 6) AI 会话（1 个会话 4 条消息）
        ensure_chat_session(
            tx,
            student_id,
            "秋招准备与简历优化",
            &[
                ("user", &format!("我是{major}专业的{name}，秋招想投{job_title}，简历该怎么改？")),
                ("assistant", &format!(
                    "建议按「岗位 JD 关键词 → 项目成果量化 → 技能匹配」三步改。你的{major}背景可以突出课程项目与技术栈，把「负责开发」改成「用 XX 技术实现 XX，性能提升 XX%」。"
                )),
                ("user", "实习经历比较少怎么办？"),
                ("assistant", "把课程设计、竞赛和开源贡献按「项目经历」写，说明你的角色、技术选型与可量化结果；再补一个 2-3 周能完成的小项目，面试时更好展开。"),
            ],
        )
        .await?;

        // 7) 咨询会话（学生 → 教师，按序号轮换对接教师）
        if let Some((_, teacher_id)) = teachers.get(i % teachers.len().max(1)) {
            ensure_consultation(
                tx,
                student_id,
                *teacher_id,
                "简历与求职方向咨询",
                &[
                    (student_id, &format!("老师您好，我是{major}的{name}，想请您看看我的简历和求职方向。")),
                    (*teacher_id, "收到，我先看下你的简历。目标岗位和城市有偏好吗？可以先把最想去的 2-3 个岗位发我。"),
                    (student_id, &format!("主要想投{job_title}，城市优先{}。", if i % 3 == 0 { "北京/上海" } else { "杭州/深圳" })),
                ],
            )
            .await?;
        }

        // 8) 通知（保证至少 3 条）
        ensure_notifications(
            tx,
            student_id,
            &[
                (
                    "resume",
                    "简历审核通过",
                    &format!("《{resume_title}》已通过就业中心审核，可用于投递。"),
                    "/resume",
                ),
                (
                    "plan",
                    "学习规划已更新",
                    "AI 已根据你的目标院校与当前进度生成本周任务。",
                    "/plan",
                ),
                (
                    "interview",
                    "面试提醒",
                    "你有一条面试安排，请提前 15 分钟进入会议。",
                    "/interview",
                ),
            ],
        )
        .await?;
    }

    // ---------------- 教师：职位 / 投递 / 文章 / 通知 ----------------
    for (ti, (t_username, t_id)) in teachers.iter().enumerate() {
        for k in 0..2 {
            let title = format!(
                "{}（{}届校园招聘）",
                ACTIVITY_JOB_TITLES[(ti * 2 + k) % ACTIVITY_JOB_TITLES.len()],
                ["2026", "2027"][(ti + k) % 2]
            );
            let company = ACTIVITY_COMPANIES[(ti * 2 + k) % ACTIVITY_COMPANIES.len()];
            let exists: Option<Uuid> = sqlx::query_scalar(
                "SELECT id FROM jobs WHERE publisher_id = $1 AND title = $2 LIMIT 1",
            )
            .bind(t_id)
            .bind(&title)
            .fetch_optional(&mut **tx)
            .await?;
            let job_id = match exists {
                Some(id) => id,
                None => sqlx::query_scalar(
                    "INSERT INTO jobs (publisher_id, title, company, employment_type, location, \
                            salary_min, salary_max, degree_required, skills, description, status, published_at, view_count) \
                     VALUES ($1, $2, $3, '全职', $4, $5, $6, '本科', $7, $8, 'published', now() - make_interval(days => $9), $10) \
                     RETURNING id",
                )
                .bind(t_id)
                .bind(&title)
                .bind(company)
                .bind(["北京", "上海", "杭州", "深圳", "成都"][(ti + k) % 5])
                .bind(12 + (ti as i32 * 3) % 10)
                .bind(24 + (ti as i32 * 5) % 20)
                .bind(&["沟通能力", "项目管理", "数据分析"][..])
                .bind(format!("面向{}届毕业生的校园招聘岗位，负责团队核心业务落地与项目推进。", ["2026", "2027"][(ti + k) % 2]))
                .bind((ti as i32 + k as i32) % 20)
                .bind(12 + (ti * 7 + k * 13) as i64)
                .fetch_one(&mut **tx)
                .await
                .context("写入教师演示职位失败")?,
            };

            // 每个职位上安排 2 条学生投递（状态 submitted / screening）
            for kk in 0..2 {
                let s_idx = (ti * 5 + k * 3 + kk) % DEMO_STUDENTS.len();
                let s = &DEMO_STUDENTS[s_idx];
                let sid = demo_student_id(tx, s.0).await?;
                let resume_title = format!("{}的求职简历", s.1);
                let rid = ensure_demo_resume(tx, sid, s.0, &resume_title, &title).await?;
                let status = if (ti + k + kk) % 2 == 0 {
                    "submitted"
                } else {
                    "screening"
                };
                ensure_student_application(tx, sid, rid, job_id, &title, status, *t_id, s_idx)
                    .await?;
            }
        }

        // 教师文章：各 2 篇已发布
        let article_count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM articles WHERE author_id = $1")
                .bind(t_id)
                .fetch_one(&mut **tx)
                .await?;
        if article_count < 2 {
            let t_name = teachers
                .get(ti)
                .map(|x| x.0.clone())
                .unwrap_or_else(|| t_username.clone());
            for k in 0..2 {
                let atitle = format!(
                    "{}：{}",
                    ["简历门诊", "面试复盘", "秋招节奏", "实习选择"][(ti + k) % 4],
                    [
                        "把项目经历写成可验证的成果",
                        "技术面常考的三类问题",
                        "九月到十二月的关键节点",
                        "低年级如何规划第一段实习"
                    ][(ti * 2 + k) % 4]
                );
                let exists: Option<Uuid> = sqlx::query_scalar(
                    "SELECT id FROM articles WHERE author_id = $1 AND title = $2 LIMIT 1",
                )
                .bind(t_id)
                .bind(&atitle)
                .fetch_optional(&mut **tx)
                .await?;
                if exists.is_none() {
                    sqlx::query(
                        "INSERT INTO articles (author_id, author_name, title, summary, content, status, published_at, views_count) \
                         VALUES ($1, $2, $3, $4, $5, 'published', now() - make_interval(days => $6), $7)",
                    )
                    .bind(t_id)
                    .bind(&t_name)
                    .bind(&atitle)
                    .bind("来自就业指导中心的实战建议，帮助同学少走弯路。")
                    .bind("## 背景\n\n每年秋招都有同学在简历与面试环节踩同样的坑。\n\n## 建议\n\n1. 用结果说话：把「参与」换成「负责」，写清技术方案与量化收益。\n2. 提前对齐 JD：把岗位要求逐条映射到自己的经历。\n3. 面试后 24 小时内复盘：记录被问住的问题并补齐知识盲区。\n\n## 小结\n\n准备得越具体，临场越从容。")
                    .bind((ti as i32 * 3 + k as i32) % 30)
                    .bind(60 + (ti * 31 + k * 17) as i64)
                    .execute(&mut **tx)
                    .await
                    .context("写入教师演示文章失败")?;
                }
            }
        }

        // 教师 AI 会话 + 通知
        ensure_chat_session(
            tx,
            *t_id,
            "如何点评学生简历",
            &[
                ("user", "帮我想想点评学生简历时的标准话术。"),
                ("assistant", "可以按「亮点肯定 → 与岗位的匹配点 → 一条可执行的修改建议」三段式反馈，避免只说问题不给方法。"),
            ],
        )
        .await?;
        ensure_notifications(
            tx,
            *t_id,
            &[
                (
                    "review",
                    "待审简历提醒",
                    "有学生提交了新的简历，等待你的审核。",
                    "/teacher/resumes",
                ),
                (
                    "application",
                    "投递处理提醒",
                    "你发布的职位收到新的学生投递。",
                    "/teacher/applications",
                ),
            ],
        )
        .await?;
    }

    // 文章作者展示名与账号姓名保持一致（历史数据曾写死旧姓名 / 用户名）
    sqlx::query(
        "UPDATE articles a SET author_name = u.display_name FROM users u \
         WHERE u.id = a.author_id AND a.author_name <> u.display_name",
    )
    .execute(&mut **tx)
    .await
    .context("同步文章作者展示名失败")?;

    // ---------------- 管理员：审核提醒 ----------------
    ensure_notifications(
        tx,
        operator_id,
        &[(
            "system",
            "演示数据已就绪",
            "所有演示账号均已生成简历、投递、规划与咨询数据。",
            "/admin/dashboard",
        )],
    )
    .await?;

    Ok(())
}

/// 目标方向的说明文案
fn goal_note(goal: &str) -> &'static str {
    match goal {
        "kaoyan" => "以考研为主线，兼顾专业课与公共课复习",
        "baoyan" => "以保研为主线，稳住 GPA 并争取夏令营",
        "abroad" => "以留学申请为主线，准备语言成绩与文书",
        _ => "以就业为主线，积累项目与实习经历",
    }
}

/// 生成与画像匹配的学习规划内容（结构与学生端规划页一致：advice + phases）
fn demo_activity_plan_content(
    name: &str,
    major: &str,
    goal: &str,
    inst_name: &Option<String>,
) -> serde_json::Value {
    let school = inst_name.as_deref().unwrap_or("目标院校");
    let direction = match goal {
        "kaoyan" => "考研",
        "baoyan" => "保研",
        "abroad" => "留学",
        _ => "就业",
    };
    serde_json::json!({
        "advice": [
            format!("{name}当前以{direction}为主线，先把{major}核心课程与项目打扎实，避免多线并行分散精力"),
            "每周固定一次复盘：记录完成度、卡点与下周调整，用数据判断计划是否可执行",
            "把目标拆到周任务，优先完成对升学/求职影响最大的三件事"
        ],
        "phases": [
            {
                "title": "定位与基础夯实期",
                "weeks": "第1-8周",
                "focus": format!("明确{direction}路径，补齐{major}核心能力"),
                "tasks": [
                    format!("梳理{major}培养方案，确认核心课程成绩与短板"),
                    "整理已有课程项目，形成一页纸的项目清单",
                    "完成一次目标岗位/院校的调研，输出对比表"
                ]
            },
            {
                "title": "背景提升与材料准备期",
                "weeks": "第9-24周",
                "focus": format!("围绕{school}的要求积累经历"),
                "tasks": [
                    "完成一个可展示的项目并沉淀到简历中",
                    "参加一次学科竞赛或科研训练，争取可量化成果",
                    "准备个人陈述/简历初稿，找老师或学长修改"
                ]
            },
            {
                "title": "冲刺与决策期",
                "weeks": "第25-40周",
                "focus": "完成申请或投递，确定最终去向",
                "tasks": [
                    "按截止时间倒排申请/投递清单，逐项打勾",
                    "进行 3 次模拟面试，记录并修正高频问题",
                    "综合比较 Offer 与录取结果，形成决策矩阵"
                ]
            }
        ]
    })
}

/// 学生投递：存在同岗位活跃投递则跳过；否则写入投递 + 状态时间线 + 面试/Offer
#[allow(clippy::too_many_arguments)]
async fn ensure_student_application(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    student_id: Uuid,
    resume_id: Uuid,
    job_id: Uuid,
    job_title: &str,
    status: &str,
    operator_id: Uuid,
    seed_idx: usize,
) -> Result<()> {
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM applications WHERE job_id = $1 AND student_id = $2 \
         AND status <> 'withdrawn' LIMIT 1",
    )
    .bind(job_id)
    .bind(student_id)
    .fetch_optional(&mut **tx)
    .await?;
    if existing.is_some() {
        return Ok(());
    }

    let cover = match status {
        "submitted" => "希望在实践中继续打磨工程能力，期待与团队一起把产品做好。",
        "screening" => "课程项目与岗位方向匹配，具备独立排查与交付能力。",
        "interview" => "已完成相关项目并有线上协作经验，期望进一步交流。",
        _ => "认同团队方向，愿意长期投入并快速补齐短板。",
    };

    let application_id: Uuid = sqlx::query_scalar(
        "INSERT INTO applications (job_id, student_id, resume_id, status, cover_letter) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(job_id)
    .bind(student_id)
    .bind(resume_id)
    .bind(status)
    .bind(cover)
    .fetch_one(&mut **tx)
    .await
    .context("写入演示投递失败")?;

    seed_application_timeline(tx, application_id, status, operator_id, "按演示数据预置").await?;

    match status {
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
            let offer_status = if status == "accepted" {
                "accepted"
            } else {
                "issued"
            };
            seed_demo_offer(tx, application_id, job_title, offer_status).await?;
        }
        _ => {}
    }
    let _ = seed_idx;
    Ok(())
}

/// 保证用户有一个 AI 会话；已存在则跳过
async fn ensure_chat_session(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
    title: &str,
    messages: &[(&str, &str)],
) -> Result<()> {
    let existing: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM chat_sessions WHERE user_id = $1 LIMIT 1")
            .bind(user_id)
            .fetch_optional(&mut **tx)
            .await?;
    if existing.is_some() {
        return Ok(());
    }
    let session_id: Uuid = sqlx::query_scalar(
        "INSERT INTO chat_sessions (user_id, title, message_count, last_time) \
         VALUES ($1, $2, $3, now() - interval '2 hours') RETURNING id",
    )
    .bind(user_id)
    .bind(title)
    .bind(messages.len() as i32)
    .fetch_one(&mut **tx)
    .await
    .context("写入演示 AI 会话失败")?;

    for (i, (role, content)) in messages.iter().enumerate() {
        sqlx::query(
            "INSERT INTO chat_messages (session_id, role, content, created_at) \
             VALUES ($1, $2, $3, now() - make_interval(mins => $4))",
        )
        .bind(session_id)
        .bind(*role)
        .bind(*content)
        .bind((messages.len() as i32 - i as i32) * 6)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

/// 保证学生与教师之间存在一个咨询会话（含消息）
async fn ensure_consultation(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    student_id: Uuid,
    teacher_id: Uuid,
    subject: &str,
    messages: &[(Uuid, &str)],
) -> Result<()> {
    let existing: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM consultations WHERE student_id = $1 LIMIT 1")
            .bind(student_id)
            .fetch_optional(&mut **tx)
            .await?;
    if existing.is_some() {
        return Ok(());
    }
    let preview = messages
        .last()
        .map(|(_, body)| body.chars().take(40).collect::<String>())
        .unwrap_or_default();
    let consultation_id: Uuid = sqlx::query_scalar(
        "INSERT INTO consultations \
             (student_id, teacher_id, subject, status, last_message_at, last_message_preview) \
         VALUES ($1, $2, $3, 'open', now() - interval '30 minutes', $4) RETURNING id",
    )
    .bind(student_id)
    .bind(teacher_id)
    .bind(subject)
    .bind(&preview)
    .fetch_one(&mut **tx)
    .await
    .context("写入演示咨询会话失败")?;

    for (i, (sender, body)) in messages.iter().enumerate() {
        sqlx::query(
            "INSERT INTO consultation_messages (consultation_id, sender_id, body, created_at) \
             VALUES ($1, $2, $3, now() - make_interval(mins => $4))",
        )
        .bind(consultation_id)
        .bind(*sender)
        .bind(*body)
        .bind((messages.len() as i32 - i as i32) * 9)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

/// 通知：现有不足 3 条时补齐（按标题查重，避免重复）
async fn ensure_notifications(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
    items: &[(&str, &str, &str, &str)],
) -> Result<()> {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM notifications WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(&mut **tx)
        .await?;
    if count >= 3 {
        return Ok(());
    }
    for (n, (kind, title, content, link)) in items.iter().enumerate() {
        let exists: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM notifications WHERE user_id = $1 AND title = $2 LIMIT 1",
        )
        .bind(user_id)
        .bind(*title)
        .fetch_optional(&mut **tx)
        .await?;
        if exists.is_some() {
            continue;
        }
        sqlx::query(
            "INSERT INTO notifications (user_id, type, title, content, is_read, link, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, now() - make_interval(hours => $7))",
        )
        .bind(user_id)
        .bind(*kind)
        .bind(*title)
        .bind(*content)
        .bind(n > 1)
        .bind(*link)
        .bind((n as i32 + 1) * 5)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}
