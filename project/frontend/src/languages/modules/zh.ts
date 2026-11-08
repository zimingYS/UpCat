export default {
  project: {
    title: "升学猫"
  },
  menu: {
    login: {
      auth: "登录",
      title: "升学猫",
      welcome: "欢迎回来",
      platform: "AI 升学就业智能助手",
      description: "规划升学路径 · 匹配理想院校 · 智能就业指导",
      account: "账号密码登录",
      in: "登录",
      loading: "登录中",
      beiAnHao: "网站备案号",
      picture: "看不清，换一张",
      toRegister: "还没有账号？立即注册",
      demoAccount: "演示账号快速填充",
      demo: { student: "学生", teacher: "教师", admin: "管理员" },
      form: {
        loginName: "请输入用户名",
        password: "请输入密码",
        securityCode: "请输入验证码"
      },
      rules: {
        loginName: {
          required: "用户名不能为空",
          validator: "账号只能包含数字和字母"
        },
        password: {
          required: "密码不能为空",
          validator1: "长度在 6 到 20 个字符",
          validator2: "密码必须包含数字和字母"
        },
        securityCode: {
          required: "验证码不能为空"
        }
      }
    },
    register: {
      auth: "注册",
      title: "升学猫",
      welcome: "加入升学猫",
      description: "注册账号，AI 为你量身规划升学与就业",
      account: "账号密码注册",
      in: "注册",
      loading: "注册中",
      toLogin: "已有账号？去登录",
      form: {
        loginName: "请输入用户名",
        displayName: "真实姓名",
        displayNamePlaceholder: "请输入真实姓名（选填）",
        password: "请输入密码",
        confirmPassword: "请确认密码",
        securityCode: "请输入验证码"
      },
      rules: {
        loginName: {
          required: "用户名不能为空",
          validator: "账号只能包含数字和字母"
        },
        password: {
          required: "密码不能为空",
          validator1: "长度在 6 到 20 个字符",
          validator2: "密码必须包含数字和字母"
        },
        confirmPassword: {
          required: "请再次输入密码",
          validator: "两次输入的密码不一致"
        },
        securityCode: {
          required: "验证码不能为空"
        }
      }
    },
    home: {
      auth: "工作台",
      title: "工作台",
      welcome: "欢迎来到升学猫"
    },
    hall: {
      title: "办事大厅",
      searchPlaceholder: "搜索办事事项、制度、公告…",
      categoryAll: "全部",
      hotTitle: "热门办事",
      startApply: "发起申请"
    },
    mine: {
      title: "我的申请",
      tabs: { all: "全部", processing: "审批中", approved: "已通过", rejected: "已驳回" },
      empty: "暂无申请记录",
      viewDetail: "查看详情"
    },
    ai: {
      title: "AI 办事顾问",
      placeholder: "输入办事问题，可直接提问…",
      newConversation: "新对话",
      clearHistory: "清空历史",
      confirmAction: "确认执行",
      cancelAction: "取消",
      feedbackLike: "有用",
      feedbackDislike: "无用",
      quickQuestions: ["宿舍几点熄灯？", "我要报修", "明天有课吗？", "如何请假？", "奖学金申请条件", "补办学生证", "在读证明怎么开？", "食堂在哪？"]
    },
    notice: {
      title: "通知公告",
      unread: "未读",
      readAll: "全部已读",
      viewDetail: "查看详情",
      publishBy: "发布单位"
    },
    regulation: {
      title: "制度文件库",
      searchPlaceholder: "搜索制度文件…",
      categoryAll: "全部分类",
      effectiveAt: "生效日期",
      viewCount: "阅读量",
      download: "下载"
    },
    repair: {
      title: "报修服务"
    },
    schedule: {
      title: "我的课表",
      today: "今日",
      week: "本周",
      weekNum: "第 {n} 周",
      period: "节次",
      courses: "课程",
      events: "日程事件",
      import: "导入课表",
      refresh: "刷新",
      empty: "暂无课程安排",
      noCourse: "无课",
      loadFail: "加载课表失败",
      importSuccess: "导入成功",
      importFail: "导入失败"
    },
    notification: {
      title: "我的通知",
      all: "全部",
      unread: "未读",
      readAll: "全部已读",
      empty: "暂无通知",
      loadFail: "加载通知失败",
      readFail: "标记已读失败",
      typeRepair: "报修",
      typeWorkflow: "办事",
      typeAnnouncement: "公告",
      typeSchedule: "课表",
      typeSystem: "系统"
    },
    todo: {
      title: "待办日程",
      today: "今日",
      week: "本周",
      month: "本月",
      overdue: "已逾期",
      empty: "暂无待办"
    },
    profile: {
      title: "个人中心",
      basicInfo: "基本信息",
      accountSecurity: "账号安全",
      myApplications: "我的申请",
      myFavorites: "我的收藏",
      editProfile: "编辑资料",
      changePassword: "修改密码"
    },

    admin: {
      title: "管理后台",
      role: "管理员",
      side: {
        dashboard: "数据大盘",
        users: "账号管理",
        students: "学生管理",
        jobs: "招聘信息",
        resumes: "简历审核",
        reports: "AI 分析报告",
        schools: "院校专业",
        tags: "标签管理",
        knowledge: "知识库",
        articles: "政策文章",
        monitor: "系统监控",
        settings: "系统设置"
      }
    },
    teacher: {
      role: "就业指导老师",
      side: {
        work: "工作台",
        board: "工作台看板",
        students: "学生名单",
        service: "就业服务",
        jobs: "招聘信息",
        resumes: "简历审核",
        articles: "政策文章",
        schools: "院校专业库",
        account: "消息与账户",
        destination: "我的去向",
        chat: "咨询消息",
        profile: "个人中心"
      }
    },
    portal: {
      title: "升学猫",
      role: "学生",
      collapse: "折叠/展开",
      side: {
        brand: "智能服务",
        product: "升学就业智能体",
        study: "升学与就业",
        assess: "测评与去向",
        news: "资讯与消息",
        account: "账户",
        board: "个人看板",
        schools: "院校专业",
        plan: "升学规划",
        jobs: "职位广场",
        resume: "我的简历",
        progress: "投递进度",
        interview: "面试与 Offer",
        test: "职业测评",
        direction: "我的去向",
        newsCenter: "资讯中心",
        consult: "咨询消息",
        profile: "个人中心"
      },
      searchPlaceholder: "搜索办事事项、制度、公告…",
      navLogin: "登录",
      navRegister: "注册",
      navConsole: "工作台",
      navLogout: "退出登录",
      menu: [
        { key: "workbench", icon: "HomeFilled", label: "工作台" },
        { key: "hall", icon: "OfficeBuilding", label: "办事大厅" },
        { key: "apply", icon: "EditPen", label: "事务申请" },
        { key: "mine", icon: "Document", label: "我的申请" },
        { key: "ai", icon: "ChatDotRound", label: "AI 办事顾问" },
        { key: "notice", icon: "Bell", label: "通知公告" },
        { key: "regulation", icon: "Reading", label: "制度文件库" },
        { key: "todo", icon: "Calendar", label: "待办日程" },
        { key: "profile", icon: "User", label: "个人中心" }
      ],
      welcome: {
        greeting: "下午好",
        dateWeather: "2026年10月31日 星期六 · 多云 20℃",
        summary: "AI 规划升学路径，智能匹配理想院校，一站式就业指导，助你迈向未来。",
        stats: { processing: "审批中", todoToday: "今日待办", unreadNotice: "未读公告" }
      },
      quickTitle: "发起申请",
      quickApply: [
        { title: "AI 提问", desc: "智能办事咨询", dept: "AI 助手", count: 0 },
        { title: "学生请假申请", desc: "校内用", dept: "学生处", count: 25 },
        { title: "在读证明开具", desc: "教务用", dept: "教务处", count: 18 },
        { title: "宿舍报修", desc: "生活服务", dept: "后勤处", count: 32 },
        { title: "失物招领", desc: "生活服务", dept: "学生处", count: 12 },
        { title: "奖学金申请", desc: "学生用", dept: "学工部", count: 20 }
      ],
      myApplyTitle: "我的申请",
      myApplyTabs: ["全部", "审批中", "已通过", "已驳回"],
      myApplyList: [
        { name: "学生请假申请", step: "申请人提交", status: "审批中", statusType: "warning", time: "10-31 11:42" },
        { name: "在读证明开具", step: "已办结", status: "已通过", statusType: "success", time: "10-30 18:40" },
        { name: "宿舍报修", step: "后勤处理", status: "审批中", statusType: "warning", time: "10-30 09:09" },
        { name: "国家助学贷款申请", step: "学生提交申请", status: "审批中", statusType: "warning", time: "10-29 08:22" },
        { name: "毕业证明补办", step: "申请人提交", status: "已驳回", statusType: "danger", time: "10-28 09:45" }
      ],
      aiTitle: "AI 办事顾问",
      aiPlaceholder: "输入办事问题，可直接提问…",
      aiHot: ["请假需要哪些材料？", "如何申请在读证明？", "宿舍报修怎么提交？", "奖学金评审周期多久？"],
      hotTitle: "热门办事",
      hotList: [
        { name: "学生请假申请", cycle: "3 个工作日" },
        { name: "在读证明开具", cycle: "1 个工作日" },
        { name: "宿舍报修", cycle: "2 个工作日" },
        { name: "奖学金申请", cycle: "审批周期 15 天" }
      ],
      noticeTitle: "最新公告",
      noticeMore: "全部公告",
      noticeList: [
        { title: "2026 秋季学期学籍信息核对与证明办理安排", dept: "教务处", date: "2026-10-28", read: 91 },
        { title: "本月差旅报销材料整理与集中审核安排", dept: "财务处", date: "2026-09-22", read: 10 },
        { title: "秋季宿舍水电设施巡检与报修指引", dept: "后勤管理处", date: "2026-09-19", read: 29 }
      ],
      todoTitle: "我的待办",
      todoMore: "待办中心",
      todoList: [
        { title: "提交请假申请附件", tag: "今日到期", important: true },
        { title: "确认在读证明领取时间", tag: "明日到期", important: false },
        { title: "补充奖学金申请材料", tag: "已逾期", important: true }
      ],
      guestHint: "登录后可查看与办理你的校园事务",
      footer: "© 2026 升学猫 UpCat · AI 驱动的智慧升学就业平台"
    }
  },
  button: {
    logout: "退出登录",
    confirm: "确定",
    cancel: "取消"
  },
  header: {
    lightMode: "明亮模式",
    darkMode: "暗黑模式",
    language: "语言翻译",
    languageList: {
      chinese: "简体中文",
      english: "英文",
      japanese: "日本語"
    },
    darkModeList: {
      light: "明亮模式",
      dark: "暗黑模式",
      auto: "跟随系统"
    }
  },
  msg: {
    success: "操作成功",
    fail: "操作失败，请刷新重试",
    validFail: "验证失败，请检查表单内容",
    remind: "温馨提示：",
    logIn: "请重新登录",
    yzmFail: "验证码获取失败",
    registerSuccess: "注册成功，请登录",
    loginSuccess: "登录成功"
  },
  common: {
    btn: {
      upload: "上传文档", submit: "提交", save: "保存", cancel: "取消", confirm: "确认",
      delete: "删除", edit: "编辑", refresh: "刷新", reset: "重置", close: "关闭",
      search: "搜索", publish: "发布", archive: "归档", withdraw: "撤回", detail: "详情",
      add: "新增", saveDraft: "保存草稿", savePublish: "保存并发布", ok: "确定",
      reject: "拒绝", pass: "通过", enable: "启用", disable: "禁用", view: "查看",
      import: "导入", retry: "重试", viewAll: "查看全部 →", more: "更多 →"
    },
    table: { title: "标题", status: "状态", operation: "操作", createdAt: "创建时间", category: "分类" },
    msg: {
      deleteSuccess: "删除成功", editSuccess: "编辑成功", addSuccess: "新增成功",
      saveSuccess: "保存成功", publishSuccess: "发布成功", operationFail: "操作失败",
      deleteFail: "删除失败", saveFail: "保存失败", confirmTitle: "提示",
      dangerTitle: "危险操作", loadFail: "加载失败", required: "请输入{field}",
      confirmDelete: "确认删除？此操作不可恢复。"
    },
    tag: { enabled: "启用", disabled: "禁用", system: "系统", current: "当前" },
    connector: { to: "至" },
    empty: { noData: "暂无数据", noRecord: "暂无记录" }
  },
  views: {
    schools: {
      back: "返回院校专业库",
      favorite: "收藏",
      favorited: "已收藏",
      location: "中国·北京",
      majors: "招生专业 {n} 个",
      scores: "分数线 {n} 组",
      minLine: "最低复试线 {n} 分 ({year})",
      intro: "院校简介",
      majorList: "招生专业",
      majorTip: "点击专业联动右侧分数线",
      majorLine: "{year} 最低复试线 {n} 分",
      majorCount: "共 {n} 组数据",
      scoreHistory: "历年分数线",
      scoreSub: "{major} · {range}",
      setTarget: "设为升学目标·{major}",
      targetSet: "已设为升学目标：{major}",
      service: "在线咨询",
      serviceHint: "客服功能即将上线",
      year: "年份",
      type: "类型",
      line: "复试线",
      apply: "报名",
      admit: "录取",
      ratio: "报录比",
      remark: "备注"
    },
    portal: {
      plan: {
        title: "升学规划",
        subtitle: "考研/保研目标管理与 AI 备考方案",
        addTarget: "新增目标",
        reach: "冲",
        stable: "稳",
        safe: "保",
        cutoff: "复试线 {n}",
        gap: "差距 {n}",
        generate: "生成方案",
        edit: "编辑",
        aiScheme: "AI 备考方案",
        aiTip: "基于目标与当前水平生成",
        phase1: "基础夯实",
        phase1Desc: "数学高数线代 + 英语单词长难句",
        phase2: "强化提升",
        phase2Desc: "数学题型归纳 + 英语阅读 + 政治启动",
        phase3: "冲刺突破",
        phase3Desc: "数学真题 + 英语作文 + 政治背诵 + 专业课",
        phase4: "考前模拟",
        phase4Desc: "全真模拟 + 查漏补缺 + 心态调整",
        checkin: "备考打卡",
        checkinTip: "已连续打卡 {n} 天",
        scoreTrend: "模拟成绩趋势",
        addTargetTip: "请选择目标院校与专业",
        generateMsg: "正在为「{s}」生成 AI 备考方案",
        editMsg: "编辑「{s}」目标"
      },
      applications: {
        title: "投递进度",
        subtitle: "跟踪所有职位申请状态",
        match: "匹配",
        latest: "最新进展",
        dist: "状态分布",
        timeline: "最近进展",
        tl1: "字节跳动 HR 面通知",
        tl2: "百度简历被查看",
        tl3: "腾讯不合适",
        tl4: "美团初筛通过",
        tab: { all: "全部", submitted: "已投递", viewed: "被查看", screening: "初筛通过", interview: "面试中", rejected: "已结束" },
        st: { submitted: "已投递", viewed: "被查看", screening: "初筛通过", interview: "面试中", rejected: "已结束" }
      },
      assessment: {
        title: "职业测评",
        subtitle: "霍兰德兴趣画像与方向推荐",
        retake: "重新测评",
        radar: "兴趣雷达图",
        radarTip: "RIASEC 六维画像",
        profile: "兴趣画像",
        recJob: "推荐职位",
        recMajor: "推荐专业",
        recDir: "推荐方向",
        I: "研究型 I",
        R: "现实型 R",
        C: "常规型 C",
        A: "艺术型 A",
        S: "社会型 S",
        E: "企业型 E",
        job1: "算法研发",
        job2: "数据分析",
        job3: "后端开发",
        job4: "测试开发",
        major1: "计算机科学与技术",
        major2: "人工智能",
        major3: "数据科学",
        dir1: "人工智能方向",
        dir2: "数据工程方向",
        dir3: "软件研发方向",
        retakeTip: "开始新的职业兴趣测评"
      },
      schools: {
        title: "院校专业库",
        subtitle: "覆盖 985 / 211 / 双一流与海外名校，历年分数线与报录比数据支撑择校决策",
        totalLabel: "收录 {n} 所院校",
        subjectCount: "{n} 个学科门类",
        favorited: "已收藏 {n} 所",
        search: "搜索院校名称 / 关键词",
        recommend: "推荐院校",
        recommendSub: "按 GPA 竞争力、目标方向与院校难度基准评估，结合专业背景相似度排序",
        recommendTip: "竞争力与院校基准相当，录取概率较大",
        reach: "冲",
        stable: "稳",
        safe: "保",
        recReach: "2025复试线 {n}，评估为冲",
        recStable: "近年最低复试线 {n}，评估为稳",
        recSafe: "近年最低复试线 {n}，评估为保",
        recLine: "近年最低复试线 {n}",
        recPlan: "统考名额 {n}",
        recPlanFew: "统考名额较少",
        recRatio: "推免比例约 {n}%",
        recLang: "语言要求 {n}",
        minLine: "{n} 分（{year} 最低复试线）",
        detail: "详情",
        majorCount: "专业 {n}",
        scoreCount: "分数线 {n} 组",
        noLine: "暂无录取数据",
        level: {
          all: "全部",
          l985: "985",
          l211: "211",
          doubleFirst: "双一流",
          nonDouble: "双非",
          overseas: "海外"
        },
        type: { all: "全部类型", kaoyan: "考研", baoyan: "保研", liuxue: "留学" },
        filter: {
          region: "地区",
          allRegion: "全部地区",
          discipline: "学科门类",
          allDiscipline: "全部学科",
          myFav: "我的收藏"
        }
      },
      board: {
        hello: "你好，{name}",
        student: "同学",
        semester: "{s}学期 · {w}",
        sGoal: "升学目标",
        sDays: "备考打卡",
        sApply: "投递数",
        sOffer: "Offer 数",
        scoreTrend: "模拟成绩走势",
        scoreTip: "近 8 个月模考分数",
        applyDist: "投递进展分布",
        applyTip: "各阶段职位数量",
        assessRadar: "职业测评画像",
        radarTip: "六维能力雷达",
        todo: "待办事项",
        goal: "目标进度"
      },
      interview: {
        title: "面试与 Offer",
        subtitle: "面试日程与 Offer 记录",
        online: "线上",
        onsite: "线下",
        confirm: "确认参加",
        feedback: "填写反馈",
        offerRecord: "Offer 记录",
        deadline: "截止日期",
        accept: "接受",
        reject: "拒绝",
        accepted: "已接受",
        rejected: "已拒绝",
        tab: { all: "全部", pending: "待确认", confirmed: "已确认", done: "待反馈", cancelled: "已取消" },
        st: { pending: "待确认", confirmed: "已确认", done: "待反馈", cancelled: "已取消" },
        confirmedMsg: "已确认「{c}」面试",
        feedbackMsg: "填写「{c}」面试反馈",
        acceptMsg: "已接受「{c}」的 Offer",
        rejectMsg: "已拒绝「{c}」的 Offer"
      },
      consult: {
        title: "咨询消息",
        subtitle: "与老师、辅导员、校友一对一咨询",
        search: "搜索联系人",
        roleTeacher: "教师",
        roleCounselor: "辅导员",
        roleAlumni: "校友",
        inputPlaceholder: "输入消息，回车发送",
        send: "发送",
        empty: "选择左侧会话开始聊天"
      },
      news: {
        title: "资讯中心",
        subtitle: "考研 / 就业 / 留学攻略与政策速递",
        search: "搜索文章",
        readsUnit: "阅读",
        hotRank: "热门阅读",
        related: "相关阅读",
        cat: { all: "全部", kaoyan: "考研", jiuye: "就业", liuxue: "留学" }
      },
      jobs: {
        title: "职位广场",
        subtitle: "共 {n} 个在招职位，按匹配度优先推荐",
        search: "搜索职位 / 公司 / 技能",

        apply: "投递",
        applied: "已投递「{title}」",
        filter: { city: "城市", allCity: "全部城市" },
        facets: {
          filter: "筛选",
          category: "岗位类目",
          allCategory: "全部类目",
          city: "工作城市",
          allCity: "全部城市",
          salary: "月薪范围",
          salaryAny: "薪资不限",
          type: "职位类型",
          typeAny: "全部类型",
          totalTitle: "共 {n} 个在招职位"
        },
        daysLeft: "剩 {n} 天",
        sort: { match: "按匹配度", salary: "薪资最高", newest: "最新发布", hot: "热度优先" },
        cat: { all: "全部", backend: "后端", frontend: "前端", algo: "算法", data: "数据", test: "测试", devops: "运维", pm: "产品" },
        match: { high: "高匹配", mid: "中匹配", low: "待提升" },
        detail: {
          back: "返回职位广场",
          favorited: "已收藏",
          favorite: "收藏",
          applied: "已投递",
          hire: "招{n}人",
          desc: "职位描述",
          work: "工作内容",
          require: "任职条件",
          skillRequire: "技能要求",
          process: "招聘流程",
          growth: "协作与成长",
          matchTitle: "岗位匹配度",
          matchHigh: "匹配度高，建议投递",
          scoreUnit: "分",
          skillHit: "技能命中",
          majorMatch: "专业背景",
          holland: "霍兰德",
          mySkills: "已具备技能",
          companyIntro: "公司简介",
          otherJobs: "该公司其他在招职位",
          noSkill: "暂无技能数据"
        }
      },
      jobBoard: {
        summary: "职位信息",
        salary: "薪资",
        degree: "学历",
        type: "类型",
        location: "地点",
        category: "职位分类",
        skills: "技能要求",
        deadline: "截止日期",
        publishedAt: "发布于",
        longTerm: "长期有效",
        any: "不限",
        apply: "投递简历",
        applyHint: "投递功能将随「我的简历」模块开放",
        viewDetail: "查看详情",
        empty: "暂无符合条件的职位",
        notFound: "职位不存在或已下架",
        noDesc: "暂无职位描述",
        noSkills: "未填写技能要求"
      },
      resume: {
        title: "我的简历",
        subtitle: "共 {n} 份简历",
        upload: "文件上传",
        create: "在线编辑",
        intent: "求职意向",
        intentLabel: "意向",
        basic: "基本信息",
        name: "姓名",
        phone: "电话",
        email: "邮箱",
        edu: "教育经历",
        practice: "实践经历",
        project: "项目经历",
        skills: "技能标签",
        order: "内容顺序",
        up: "上移",
        down: "下移",
        uploadTip: "请选择 PDF / Word 简历文件",
        createTip: "在线编辑新简历",
        status: { approved: "已通过", pending: "待审核" },
        src: { edit: "在线编辑", upload: "文件上传" }
      }
    },
    teacher: {
      board: {
        title: "工作台看板",
        subtitle: "所带学生的去向结构、行业流向、升学层次与投递节奏总览",
        grade: "年级",
        class: "班级",
        allClass: "全部班级",
        cover: "覆盖 {n} 名学生",
        stats: {
          cover: "覆盖学生",
          logged: "已登记去向",
          interview: "进行中面试",
          offer: "已接受 offer"
        },
        destination: {
          title: "毕业去向分布",
          tip: "就业 / 升学 / 待业登记占比",
          employRate: "就业率 {r}",
          studyRate: "升学率 {r}"
        },
        industry: {
          title: "就业行业分布",
          tip: "已就业去向按岗位类目聚合",
          signed: "签约 {n} 人"
        },
        schoolLevel: {
          title: "升学院校层次",
          tip: "录取去向按院校层次 × 年份堆叠",
          study: "升学 {n} 人"
        },
        trend: {
          title: "月度投递趋势",
          tip: "范围内学生在平台上的投递节奏",
          total: "累计 {n} 次",
          peak: "峰值 {m}：{n} 次"
        }
      },
      jobs: {
        title: "招聘信息",
        subtitle: "管理本院校发布的招聘职位，支持发布、编辑与上下架",
        publish: "发布职位",
        search: "搜索职位/公司",
        city: "城市",
        allCity: "全部城市",
        t: { position: "职位", company: "公司", city: "城市", salary: "薪资", edu: "学历", status: "状态" },
        open: "招聘中",
        closed: "已关闭",
        require: "任职要求",
        duty: "岗位职责",
        edit: "编辑",
        close: "关闭",
        reopen: "重新开放",
        publishTip: "打开发布职位表单",
        editMsg: "编辑职位：{p}",
        reopened: "职位已重新开放",
        closedMsg: "职位已关闭"
      },
      resumes: {
        title: "简历审核",
        subtitle: "审核学生提交的简历，通过后可对外推荐",
        edu: "教育经历",
        intern: "实习经历",
        project: "项目经历",
        approve: "通过审核",
        reject: "退回修改",
        st: { approved: "已通过", rejected: "已退回", pending: "待审核" },
        approvedMsg: "已通过 {n} 的简历审核",
        rejectedMsg: "已退回 {n} 的简历"
      },
      articles: {
        title: "政策文章",
        subtitle: "发布就业政策、升学指南与留学资讯",
        create: "新建文章",
        allStatus: "全部状态",
        st: { published: "已发布", draft: "草稿", offline: "已下线" },
        search: "搜索文章标题",
        t: { title: "标题", category: "分类", reads: "阅读", status: "状态", time: "发布时间", op: "操作" },
        edit: "编辑",
        preview: "预览",
        cat: { all: "全部", policy: "政策", career: "就业", abroad: "留学" },
        createTip: "打开新建文章编辑器",
        editMsg: "编辑文章：{t}",
        previewMsg: "预览文章：{t}"
      },
      chat: {
        title: "咨询消息",
        subtitle: "与学生进行一对一就业咨询",
        search: "搜索学生姓名",
        inputPlaceholder: "输入消息…",
        send: "发送",
        studentInfo: "学生资料",
        name: "姓名",
        grade: "年级",
        major: "专业",
        suggestion: "咨询建议",
        roleStudent: "学生"
      },
      students: {
        title: "学生名单",
        subtitle: "查看所带学生的去向登记与投递目标",
        total: "学生总数",
        confirmed: "已登记去向",
        unregistered: "未登记",
        search: "搜索姓名/专业",
        allStatus: "全部状态",
        t: { name: "姓名", grade: "年级", major: "专业", gpa: "GPA", destination: "去向", target: "投递目标", status: "状态" }
      },
      destination: {
        title: "我的去向",
        subtitle: "登记本人的毕业去向，供学院统计",
        register: "登记去向",
        type: "去向类型",
        typeJob: "就业",
        typeStudy: "升学",
        company: "签约单位",
        companyPh: "请输入签约单位",
        position: "岗位",
        positionPh: "请输入岗位",
        salary: "薪资",
        salaryPh: "如：15k×14",
        school: "录取院校",
        schoolPh: "请输入录取院校",
        major: "录取专业",
        majorPh: "请输入录取专业",
        mode: "录取方式",
        kaoyan: "考研",
        baoyan: "保研",
        submit: "提交登记",
        current: "当前登记",
        clear: "清除",
        empty: "尚未登记去向",
        validate: "请填写完整信息",
        submitted: "去向登记已提交"
      },
      profile: {
        title: "个人中心",
        subtitle: "维护基本资料与登录密码",
        basic: "基本信息",
        name: "姓名",
        email: "邮箱",
        phone: "手机号",
        gender: "性别",
        male: "男",
        female: "女",
        age: "年龄",
        bio: "个人简介",
        save: "保存",
        security: "修改密码",
        oldPwd: "原密码",
        newPwd: "新密码",
        confirmPwd: "确认密码",
        update: "更新密码",
        saved: "基本信息已保存",
        pwdValidate: "请填写完整密码信息",
        pwdMismatch: "两次密码不一致",
        pwdUpdated: "密码已更新"
      }
    },
    admin: {
      documents: {
        title: "文档管理", upload: "上传文档", audit: "审核", publish: "发布", archive: "归档",
        searchPlaceholder: "请输入文档标题", statusFilter: "状态筛选", categoryFilter: "分类筛选",
        table: { title: "标题", category: "分类", publisher: "发布单位", scope: "学校/校区", version: "版本", status: "状态", effectiveDate: "生效日期", operation: "操作" },
        dialog: { audit: "文档审核", upload: "上传文档" },
        form: { file: "选择文件", title: "标题", category: "分类", publisher: "发布单位", scope: "适用范围", version: "版本", effectiveDate: "生效日期", auditRemark: "审核意见", clickSelect: "点击选择" },
        placeholder: { title: "请输入文档标题", category: "请选择规章分类", publisher: "请输入发布单位", scope: "如：全校 / XX校区 / XX学院", version: "如：v1.0", effectiveDate: "选择生效日期", auditRemark: "请输入审核意见" },
        tip: { fileLimit: "支持 PDF / DOC / DOCX，单个文件不超过 50MB", onlyOne: "只能上传一个文件", preview: "文档预览", selectFile: "请选择要上传的文件" },
        msg: {
          confirmAudit: "确认{action}该文档审核？", auditPassed: "审核已通过", auditRejected: "已拒绝审核，退回草稿",
          confirmPublish: "确认发布文档《{title}》？", publishSuccess: "发布成功",
          confirmArchive: "确认归档文档《{title}》？", archiveSuccess: "归档成功",
          confirmDelete: "确认删除文档《{title}》？删除后不可恢复。", deleteSuccess: "删除成功",
          confirmUpload: "确认提交上传？", uploadSuccess: "上传成功，等待审核",
          reqTitle: "请输入文档标题", reqCategory: "请选择分类", reqPublisher: "请输入发布单位", reqScope: "请输入适用范围", reqVersion: "请输入版本号", reqEffectiveDate: "请选择生效日期"
        }
      },
      announcement: {
        title: "公告管理", add: "新增公告",
        searchPlaceholder: "公告标题", statusFilter: "状态筛选",
        table: { title: "标题", publisher: "发布单位", status: "状态", publishTime: "发布时间", validPeriod: "有效期", operation: "操作" },
        dialog: { edit: "编辑公告", add: "新增公告" },
        form: { title: "公告标题", publisher: "发布单位", scope: "适用范围", content: "正文", publishTime: "发布时间", effectiveTime: "生效时间", expireTime: "失效时间" },
        placeholder: { title: "请输入公告标题", publisher: "请输入发布单位", scope: "如：全校 / XX校区 / XX学院", content: "请输入公告正文", publishTime: "选择发布时间", effectiveStart: "生效开始", expireTime: "失效时间" },
        msg: {
          reqTitle: "请输入公告标题", reqPublisher: "请输入发布单位", reqScope: "请输入适用范围", reqContent: "请输入公告正文", reqEffective: "请选择生效时间", reqExpire: "请选择失效时间",
          confirmPublishSave: "确认保存并发布该公告？发布后将对适用范围用户可见。", confirmDraftSave: "确认保存为草稿？", publishConfirm: "发布确认",
          editSuccess: "编辑成功", addSuccess: "新增成功",
          confirmPublish: "确认发布公告《{title}》？发布后将对适用范围用户可见。", publishSuccess: "发布成功",
          confirmWithdraw: "确认撤回公告《{title}》？撤回后用户将不可见。", withdrawConfirm: "撤回确认", withdrawSuccess: "撤回成功",
          confirmDelete: "确认删除公告《{title}》？删除后不可恢复。", deleteSuccess: "删除成功"
        }
      },
      repair: {
        title: "报修管理", statusFilter: "状态", categoryFilter: "类别",
        dateFrom: "提交开始日期", dateTo: "提交结束日期",
        table: { ticketNo: "工单号", category: "类别", location: "位置", status: "状态", createdAt: "提交时间", operation: "操作" },
        btn: { accept: "受理", startProcess: "开始处理", requestConfirm: "请求确认", reject: "退回", confirmReject: "确认退回" },
        dialog: { reject: "退回工单", detail: "工单详情" },
        form: { ticketNo: "工单号", rejectReason: "退回原因", status: "状态", category: "类别", location: "位置", createdAt: "提交时间", updatedAt: "更新时间", description: "问题描述" },
        placeholder: { rejectReason: "请输入退回原因（必填）" },
        label: { flowHistory: "流转历史", statusChange: "状态变更为【{action}】", noFlow: "暂无流转记录" },
        msg: {
          accept: "受理", startProcess: "开始处理", requestConfirm: "请求学生确认",
          confirmAction: "确认对工单 {ticketNo} 执行【{action}】？", actionConfirm: "操作确认",
          actionSuccess: "{action}成功", reqRejectReason: "请输入退回原因", rejected: "已退回"
        }
      },
      user: {
        title: "账号管理", add: "新增用户",
        searchPlaceholder: "用户名/显示名/学号", roleFilter: "角色筛选",
        table: { username: "用户名", displayName: "显示名", studentNo: "学号", role: "角色", school: "学校", campus: "校区", status: "状态", createdAt: "创建时间", operation: "操作" },
        dialog: { edit: "编辑用户", add: "新增用户" },
        form: { username: "用户名", displayName: "显示名", studentNo: "学号", role: "角色", school: "学校", campus: "校区", password: "密码" },
        placeholder: { username: "登录用户名", displayName: "真实姓名", studentNo: "仅学生需填写", school: "选择学校（留空则不关联）", passwordEdit: "留空则不修改", passwordAdd: "必填" },
        msg: {
          reqUsername: "请输入用户名", reqDisplayName: "请输入显示名", reqRole: "请至少选择一个角色",
          confirmEdit: "确认编辑用户 {username} 的信息？", editConfirm: "编辑确认", editSuccess: "编辑成功",
          confirmAdd: "确认新增用户 {username}？", addConfirm: "新增确认", addSuccess: "新增成功",
          confirmToggle: "确认{action}账号 {username}？", accountStatus: "账号状态", toggleSuccess: "{action}成功",
          confirmDelete: "确认删除账号 {username}（{displayName}）？此操作不可恢复，将记入审计日志。", deleteSuccess: "删除成功"
        }
      },
      workflow: {
        title: "事项模板", add: "新增事项模板",
        searchPlaceholder: "事项名称", statusFilter: "状态筛选",
        table: { name: "事项名称", code: "事项代码", department: "办理部门", cycle: "办理周期", materialCount: "材料数", status: "状态", operation: "操作" },
        dialog: { edit: "编辑事项模板", add: "新增事项模板" },
        form: { name: "事项名称", code: "事项代码", department: "办理部门", cycle: "办理周期", process: "办理流程", materials: "所需材料" },
        placeholder: { name: "如：请假申请", department: "如：教务处", cycle: "如：3个工作日", process: "每行一个步骤", materials: "每行一个材料名称" },
        msg: {
          reqName: "请输入事项名称", reqCode: "请输入事项代码", reqDepartment: "请输入办理部门",
          editSuccess: "编辑成功", addSuccess: "新增成功",
          confirmPublish: "确认发布事项《{name}》？", publishConfirm: "发布确认", publishSuccess: "发布成功",
          confirmWithdraw: "确认撤回事项《{name}》？", withdrawConfirm: "撤回确认", withdrawSuccess: "撤回成功",
          confirmDelete: "确认删除事项《{name}》？", deleteSuccess: "删除成功"
        }
      },
      semester: {
        title: "学期配置", add: "新增学期",
        table: { name: "学期名称", code: "学期代码", period: "起止时间", isCurrent: "当前学期", sections: "节次配置", status: "状态", operation: "操作" },
        btn: { setCurrent: "设为当前", addSection: "添加节次" },
        dialog: { edit: "编辑学期", add: "新增学期" },
        form: { name: "学期名称", code: "学期代码", startDate: "开始日期", endDate: "结束日期", sectionTime: "节次时间" },
        placeholder: { name: "如：2026秋季学期", code: "如：2026-2", start: "开始", end: "结束" },
        label: { section: "第{n}节" },
        msg: {
          reqName: "请输入学期名称", reqCode: "请输入学期代码", reqStartDate: "请选择开始日期", reqEndDate: "请选择结束日期",
          editSuccess: "编辑成功", addSuccess: "新增成功",
          confirmSetCurrent: "确认将 {name} 设为当前学期？", setCurrentTitle: "设置当前学期", setCurrentSuccess: "设置成功"
        }
      },
      course: {
        title: "课程管理", import: "导入课程", add: "新增课程",
        termFilter: "学期筛选", searchPlaceholder: "课程代码/课程名",
        table: { code: "课程代码", name: "课程名", teacher: "教师", term: "学期", studentCount: "学生数", operation: "操作" },
        dialog: { edit: "编辑课程", add: "新增课程", detail: "课程详情", importResult: "导入结果" },
        form: { code: "课程代码", name: "课程名称", teacher: "授课教师", term: "学期", weekday: "星期", sectionRange: "节次范围", weekRange: "周次范围", weekType: "单双周", classroom: "教室", studentCount: "学生数" },
        placeholder: { code: "如：CS101", name: "请输入课程名称", teacher: "请输入教师姓名", term: "选择学期", weekday: "选择星期", section: "如：1-2节", week: "如：1-16周", classroom: "如：教学楼A栋301" },
        radio: { every: "全周", odd: "单周", even: "双周" },
        msg: {
          reqCode: "请输入课程代码", reqName: "请输入课程名称", reqTeacher: "请输入教师姓名", reqTerm: "请选择学期", reqWeekday: "请选择星期", reqSection: "请输入节次范围", reqWeek: "请输入周次范围", reqClassroom: "请输入教室",
          confirmSave: "确认保存课程信息？", editSuccess: "编辑成功", addSuccess: "新增成功",
          confirmDelete: "确认删除课程《{name}》？", deleteSuccess: "删除成功",
          confirmImport: "确认导入文件《{name}》？", importSuccess: "导入完成",
          importResult: "成功导入 {success} 条，失败 {fail} 条", importFailDetail: "以下为失败行详情",
          table: { row: "行号", reason: "失败原因" }
        }
      },
      agent: {
        title: "Agent 配置",
        tab: { model: "模型配置", prompt: "Prompt配置", tools: "工具白名单" },
        form: { modelName: "模型名称", provider: "Provider", apiUrl: "API地址", apiKey: "API密钥", temperature: "温度", maxToken: "最大Token数", retrievalCount: "检索数量", retrievalThreshold: "检索阈值", version: "版本号", content: "提示词内容" },
        placeholder: { modelName: "如：gpt-4 / qwen-max", provider: "选择模型提供商", apiKey: "请输入API密钥", version: "如：v1.3", content: "请输入系统提示词内容", selectVersion: "选择版本", searchTool: "搜索工具" },
        provider: { aliyun: "阿里通义", zhipu: "智谱AI", local: "本地部署" },
        btn: { save: "保存配置", reset: "重置", newVersion: "新建版本", savePrompt: "保存提示词" },
        label: { versionLabel: "系统提示词版本：" },
        table: { name: "工具名", type: "类型", desc: "描述", enabled: "启用状态" },
        msg: {
          reqModelName: "请输入模型名称", reqProvider: "请选择模型提供商", reqApiUrl: "请输入API地址", reqApiKey: "请输入API密钥",
          confirmSave: "确认保存模型配置？", saveSuccess: "模型配置已保存",
          reqContent: "请输入提示词内容", reqVersion: "请输入版本号", confirmSavePrompt: "确认保存提示词配置？", savePromptSuccess: "提示词已保存",
          confirmToggle: "确认{action}工具【{name}】？", toggleSuccess: "已{action}"
        }
      },
      evaluation: {
        title: "AI 评测",
        tab: { cases: "评测用例", run: "评测运行", stats: "统计结果" },
        btn: { add: "新增用例", start: "开始评测" },
        table: { id: "用例ID", question: "问题", expectedSource: "预期来源", expectedBehavior: "预期行为", operation: "操作", actualAnswer: "实际回答", actualSource: "实际来源", refValid: "引用有效", status: "状态", cost: "耗时(ms)" },
        tag: { valid: "有效", invalid: "无效", pass: "通过" },
        scope: { all: "全部用例", reject: "仅拒答用例", answer: "仅回答用例" },
        label: { lastRun: "上次运行：", noResult: "暂无运行结果，请点击开始评测", total: "总用例数", passCount: "通过数", failCount: "失败数", passRate: "通过率", refAccuracy: "引用准确率", rejectAccuracy: "拒答准确率", relevance: "回答相关性", satisfaction: "整体满意度" },
        dialog: { edit: "编辑用例", add: "新增用例" },
        form: { question: "问题", expectedSource: "预期来源", expectedBehavior: "预期行为" },
        placeholder: { question: "请输入评测问题", expectedSource: "如：学生手册#第12条 / 拒答", behavior: "选择预期行为" },
        behavior: { answer: "正常回答", reject: "拒答", transfer: "转人工" },
        msg: {
          reqQuestion: "请输入评测问题", reqSource: "请输入预期来源", reqBehavior: "请选择预期行为",
          editSuccess: "编辑成功", addSuccess: "新增成功",
          confirmDelete: "确认删除用例 #{id}？", deleteSuccess: "删除成功",
          confirmRun: "确认对【{scope}】开始评测？", runSuccess: "评测完成"
        }
      },
      knowledge: {
        title: "知识库",
        tab: { tasks: "入库任务", search: "检索测试", chunks: "知识片段" },
        table: { docName: "文档名", status: "状态", progress: "进度", error: "错误信息", operation: "操作", content: "片段内容", source: "来源文档", score: "相似度分数", page: "页码", titlePath: "标题路径", clauseNo: "条款号", summary: "内容摘要" },
        btn: { retry: "重试", search: "检索" },
        placeholder: { searchQuestion: "请输入检索问题", searchChunk: "搜索片段" },
        label: { noResult: "暂无检索结果" },
        msg: {
          confirmRetry: "确认重新入库《{name}》？", retrySuccess: "已重新提交入库任务", reqQuestion: "请输入检索问题"
        }
      },
      dashboard: {
        title: "数据大盘",
        subtitle: "全校升学就业全局看板",
        updated: "更新于 {time}",
        refresh: "刷新",
        stats: {
          userScale: "用户规模",
          totalUser: "总用户",
          student: "学生",
          teacher: "教师",
          destination: "毕业去向登记",
          logged: "已登记",
          employ: "就业",
          study: "升学",
          pending: "待登记",
          usage: "平台使用",
          totalRun: "累计运行",
          recent7d: "近 7 天",
          ratio: "去向占比",
          employRate: "就业率",
          studyRate: "升学率"
        },
        trend: { title: "升学与就业月度趋势", tip: "按月统计就业登记与升学登记条数" },
        pie: { title: "全校去向分布", tip: "已登记学生的去向占比", pending: "待登记 {n} 人" },
        schoolRank: { title: "热门目标院校 Top10", tip: "按投递/录取人数排序", total: "共 {n} 所" },
        jobRank: { title: "热门岗位类目 Top10", tip: "按投递次数排序", total: "共 {n} 类" }
      },
      knowledgeManage: {
        title: "知识库管理",
        subtitle: "智能体检索语料（RAG）：上传后自动解析切分入库，发布后进入问答召回池",
        add: "上传语料",
        empty: "暂无语料，先上传一份文件",
        stats: {
          doc: "文档",
          published: "已发布",
          chunk: "片段",
          vectorized: "已向量化"
        },
        filter: {
          status: "全部状态",
          search: "搜索标题 / 文号 / 发文单位"
        },
        cat: {
          all: "全部",
          general: "综合",
          resume: "简历指南",
          employ: "就业政策",
          postgrad: "考研政策",
          interview: "面试题库",
          abroad: "留学指南"
        },
        status: {
          uploaded: "待处理",
          processing: "处理中",
          pending_review: "待发布",
          published: "已发布",
          failed: "失败",
          archived: "已归档"
        },
        source: {
          upload: "上传",
          article: "文章同步"
        },
        table: {
          doc: "文档",
          category: "分类",
          source: "来源",
          words: "字数",
          chunks: "片段",
          status: "状态",
          operation: "操作"
        },
        op: {
          chunks: "片段",
          publish: "发布",
          archive: "归档",
          more: "更多",
          edit: "编辑",
          reprocess: "重新入库",
          delete: "删除",
          published: "已发布，学生端可检索",
          archived: "已归档",
          requeued: "已重新排队入库",
          deleted: "已删除"
        },
        confirm: {
          delete: "删除后该文档的全部片段与文件将一并清除，且不可恢复，确认删除？",
          archive: "归档后该文档将从学生端检索池撤下，确认归档？"
        },
        distribution: {
          title: "语料分布",
          total: "共 {n} 篇"
        },
        vector: {
          title: "检索模式",
          ready: "向量检索",
          keyword: "关键词检索",
          readyTip: "已有 {n} 个片段带向量，召回按余弦相似度排序",
          keywordTip: "尚无向量，召回退化为标题/正文关键词匹配",
          noKey: "未配置 Embedding 服务，配置后可点「重新入库」补向量",
          model: "模型"
        },
        test: {
          title: "检索测试",
          tip: "输入学生可能问的问题，验证 RAG 召回的片段",
          placeholder: "如：面试被问项目难点怎么回答",
          btn: "测试",
          mode: {
            vector: "向量检索",
            keyword: "关键词检索"
          },
          took: "{ms}ms",
          empty: "没有命中片段，可调整问法或补充语料",
          includeDraft: "含未发布"
        },
        upload: {
          title: "上传语料",
          file: "文件",
          drag: "拖拽文件到此处，或点击选择",
          tip: "支持 txt / md，单文件不超过 {size}（PDF 解析待接入）",
          docTitle: "标题",
          category: "分类",
          authority: "发文单位",
          docNo: "文号",
          version: "版本",
          range: "有效期",
          from: "生效日期",
          to: "失效日期",
          submit: "上传并入库",
          cancel: "取消",
          required: "标题与发文单位必填",
          needFile: "请先选择文件",
          success: "已上传，后台正在切分入库"
        },
        edit: {
          title: "编辑文档信息",
          submit: "保存",
          success: "已保存"
        },
        chunkDrawer: {
          title: "文档片段",
          tip: "共 {n} 段（切分粒度为文本块，标题与条款优先）",
          embedded: "已向量化",
          notEmbedded: "未向量化",
          empty: "该文档暂无片段"
        },
        job: {
          stage: {
            parsing: "解析中",
            chunking: "切分中",
            embedding: "向量化中",
            finalizing: "写入中"
          }
        }
      },
      settings: {
        title: "系统设置",
        subtitle: "平台基础设施与运行参数配置",
        service: { title: "服务状态", desc: "连通性与运行资源", tip: "业务后端实时探测 Redis、智能体引擎与核心数据的连通情况", refresh: "刷新", ok: "正常", loading: "探测中", jvmUsed: "JVM 已用内存", jvmFree: "JVM 空闲内存", jvmTotal: "JVM 总内存", users: "注册用户", storage: "文件存储" },
        cache: { title: "缓存管理", desc: "五类业务缓存域", tip: "查看与清理各缓存域", clear: "清理" },
        info: { title: "系统信息", desc: "架构与演示账号", tip: "系统版本与运行环境信息", version: "系统版本", env: "运行环境", rust: "Rust 版本", db: "数据库", demoAccounts: "演示账号", demoPassword: "演示密码" }
      },
      monitor: {
        title: "运行监控",
        subtitle: "多智能体运行记录与执行回放",
        refresh: "刷新",
        runList: "智能体运行记录",
        records: "条",
        topology: "多智能体拓扑",
        nodePath: "节点路径",
        detail: "运行详情",
        runId: "运行 ID",
        input: "输入",
        result: "结果",
        timeline: "事件时间线",
        timelineTip: "{n} 条关键事件"
      },
      articles: {
        title: "政策文章",
        subtitle: "发布就业政策、考研政策、留学资讯与指导文章，内容实时同步学生端资讯中心与智能体知识库",
        publish: "发布文章",
        stats: { published: "已发布", reads: "累计阅读" },
        filter: { status: "全部状态", allStatus: "全部", search: "搜索文章标题/摘要" },
        status: { published: "已发布", draft: "草稿", offline: "已下架" },
        cat: { all: "全部", employ: "就业政策", postgrad: "考研政策", abroad: "留学资讯", guide: "指导文章" },
        table: { cover: "封面", article: "文章", category: "分类", author: "作者", reads: "阅读量", status: "状态", publishTime: "发布时间", operation: "操作" },
        op: { edit: "编辑", preview: "预览", more: "更多" }
      }
    },
    repair: {
      title: "报修",
      tab: { submit: "提交报修", mine: "我的报修" },
      form: { category: "报修分类", campus: "校区", building: "楼栋", room: "房间号", location: "位置详情", description: "问题描述", attachment: "附件" },
      placeholder: { category: "请选择报修分类", campus: "请选择校区", building: "如：5号宿舍楼", room: "如：302", location: "如：卫生间、阳台", description: "详细描述故障情况，便于维修人员准备工具" },
      btn: { selectImage: "选择图片", submit: "提交报修", reset: "重置", confirmComplete: "确认完成" },
      tip: { attachment: "支持上传故障现场照片，最多 3 张（后端对接后生效）" },
      table: { ticketNo: "工单号", category: "分类", location: "位置", status: "状态", createdAt: "提交时间", operation: "操作" },
      dialog: { detail: "工单详情" },
      detailForm: { ticketNo: "工单号", category: "分类", building: "楼栋", room: "房间", location: "位置详情", description: "问题描述", status: "状态", createdAt: "提交时间" },
      label: { flowHistory: "流转历史", noFlow: "暂无流转记录" },
      msg: {
        reqCategory: "请选择报修分类", reqCampus: "请选择校区", reqBuilding: "请输入楼栋", reqRoom: "请输入房间号", reqDescription: "请描述问题",
        loadCategoryFail: "报修分类加载失败，请检查后端服务",
        confirmSubmit: "确认提交报修工单？", submitConfirm: "提交确认", submitSuccess: "报修提交成功", submitFail: "提交失败，请稍后重试",
        loadFlowFail: "流转历史加载失败",
        confirmCancel: "确认取消工单 {ticketNo}？", cancelTitle: "取消工单", cancelSuccess: "已取消", cancelFail: "取消失败",
        confirmComplete: "确认维修已完成？", completeTitle: "确认完成", completeSuccess: "已确认完成", completeFail: "确认失败"
      }
    },
    mine: {
      title: "我的申请",
      table: { index: "序号", type: "类型", title: "标题", status: "状态", createdAt: "提交时间", operation: "操作" },
      btn: { viewDetail: "查看详情" },
      empty: "暂无申请记录",
      dialog: { detail: "申请详情" },
      form: { applyNo: "申请编号", type: "类型", title: "标题", status: "状态", createdAt: "提交时间", content: "申请内容" },
      label: { flowHistory: "处理历史", operator: "操作人：" },
      statusFilter: { all: "全部" },
      msg: { loadListFail: "加载申请列表失败", loadDetailFail: "加载详情失败" }
    },
    home: {
      welcome: "欢迎回来，", student: "同学",
      card: { schedule: "今日课表", todo: "我的待办", repair: "报修概览", notice: "校园通知" },
      empty: { noClass: "今日无课", noNotice: "暂无通知" },
      todo: { uncompleted: "未完成清单", pendingConfirm: "待确认工单" },
      repair: { pending: "待受理", processing: "处理中", pendingConfirm: "待确认" },
      quick: { ai: "AI顾问", schedule: "查课表", repair: "我要报修", hall: "办事大厅" },
      label: { section: "第{start}-{end}节" },
      msg: { loadFail: "加载首页数据失败" }
    },
    profile: {
      label: { studentNo: "学号：" },
      tab: { basic: "基本资料", courses: "我的课程", tickets: "我的工单", chats: "对话历史", feedback: "反馈记录" },
      form: { nickname: "昵称" },
      placeholder: { nickname: "请输入昵称" },
      table: {
        course: { index: "序号", name: "课程名称", teacher: "任课教师", credit: "学分", location: "上课地点", time: "上课时间" },
        ticket: { ticketNo: "工单号", title: "标题", type: "类型", status: "状态", createdAt: "创建时间" },
        chat: { index: "序号", topic: "会话主题", msgCount: "消息数", lastTime: "最近时间" },
        feedback: { index: "序号", question: "问题", rating: "评分", remark: "备注", time: "时间" }
      },
      empty: { noCourse: "暂无课程", noTicket: "暂无工单", noChat: "暂无对话记录", noFeedback: "暂无反馈记录" },
      msg: { reqNickname: "请输入昵称", loadFail: "加载资料失败", loadDataFail: "加载数据失败", saveSuccess: "保存成功", saveFail: "保存失败" }
    },
    regulation: {
      title: "制度文件库",
      placeholder: "请输入关键词搜索制度文件",
      table: { title: "标题", publisher: "发布单位", version: "版本", effectiveDate: "生效日期", status: "状态", operation: "操作" },
      btn: { viewOriginal: "查看原文", askAi: "向 AI 提问" },
      empty: "暂无制度文件",
      dialog: { detail: "制度文件详情" },
      label: { basicInfo: "基本信息", contentPreview: "文档内容预览", relatedClauses: "相关条款" },
      form: { title: "标题", publisher: "发布单位", docNo: "文号", version: "版本", effectiveDate: "生效日期" },
      category: { all: "全部", studentStatus: "学籍管理", exam: "考试管理", scholarship: "奖助学金", dorm: "宿舍管理", leave: "请假制度", graduation: "毕业相关" },
      statusText: { effective: "有效", repealed: "已废止", draft: "草稿" },
      msg: { loadFail: "加载制度文件失败", loadDetailFail: "加载详情失败", askPrefix: "关于《{title}》的疑问：" }
    },
    notice: {
      title: "通知公告",
      placeholder: { title: "请输入公告标题搜索", publisher: "发布单位", status: "有效状态" },
      statusOption: { valid: "有效", expired: "已失效", draft: "草稿" },
      table: { title: "标题", publisher: "发布单位", publishTime: "发布时间", validPeriod: "有效期", status: "状态", operation: "操作" },
      btn: { view: "查看" },
      empty: "暂无公告",
      dialog: { detail: "公告详情" },
      label: { publishedAt: "发布于", validUntil: "有效期至", read: "已读" },
      msg: { loadListFail: "加载公告列表失败", loadDetailFail: "加载详情失败" }
    },
    apply: {
      result: { success: "申请提交成功", applyNo: "申请编号：", estimatedTime: "预计处理时间：" },
      btn: { viewProgress: "查看进度", continue: "继续办理", selectFile: "选择文件", submit: "提交申请" },
      breadcrumb: { hall: "办事大厅", current: "当前事项" },
      card: { instruction: "事项说明", form: "办理表单" },
      tab: { intro: "事项简介", process: "办理流程", materials: "所需材料", notice: "注意事项" },
      placeholder: { date: "请选择日期", start: "开始日期", end: "结束日期", select: "请选择", fileTip: "支持上传C文件" },
      faq: "常见问题", steps: "办理进度"
    },
    ai: {
      btn: { clear: "清空消息", submit: "提交" },
      dialog: { feedback: "反馈原因" },
      placeholder: { feedback: "请告诉我们哪里做得不好，我们会努力改进" },
      msg: { sources: "引用来源 ({count})", page: "第 {page} 页", thinking: "AI 正在思考...", welcome: "开始和 AI 办事顾问对话吧", like: "点赞", dislike: "点踩" },
      session: { title: "会话列表", new: "新建对话", count: "条消息", empty: "暂无会话", clear: "清空对话" },
      studio: {
        name: "升学就业智能体",
        en: "CampusPilot Agent",
        newChat: "新建对话",
        back: "返回控制台",
        role: "学生",
        route: "5 节点协同 · supervisor 路由",
        idle: "待发起",
        busy: "回答中",
        lead: "多智能体协同，先检索院校库、职位库与知识库真实数据，再给出可执行的结论",
        placeholder: "描述你的升学或求职问题，智能体将检索真实数据后回答...",
        sendHint: "Enter 发送 · Shift+Enter 换行",
        send: "发送",
        notice: "内容由 AI 生成并基于平台真实数据检索，请注意核实关键信息",
        count: "{n} 条",
        prompts: [
          "帮我分析能冲哪些 211 院校的计算机专业",
          "帮我看看我适合投哪些在招岗位",
          "2026 年考研报名有什么新政策",
          "帮我制定一份考研复习规划"
        ],
        tags: ["院校分数线分析", "在招岗位匹配", "政策联网检索", "备考规划生成"],
        history: [
          "上传简历解析失败后如何处理",
          "帮我比较升学目标与本周学习安排",
          "收到多个录用通知要核对什么",
          "查询后端校招岗位与技能差距",
          "面试前怎样准备项目与失败复盘"
        ],
        when: ["20分钟前", "0天前", "1天前", "2天前", "3天前"]
      }
    },
    todo: {
      tab: { today: "今日待办", week: "本周待办", done: "已完成" },
      title: "待办清单", add: "新增待办", empty: "暂无待办",
      collapse: { affairs: "办事清单", manual: "手动添加" },
      table: { title: "标题", source: "来源", deadline: "截止日期", status: "状态", operation: "操作" },
      source: { affairs: "办事清单", manual: "手动添加" },
      tag: { done: "已完成", pending: "待完成" },
      emptyAffairs: "暂无办事清单待办", emptyManual: "暂无手动添加待办",
      dialog: { add: "新增待办" },
      form: { title: "标题", deadline: "截止日期" },
      placeholder: { title: "请输入待办标题", deadline: "请选择截止日期" },
      msg: {
        reqTitle: "请输入待办标题", reqDeadline: "请选择截止日期", loadFail: "加载待办失败",
        addSuccess: "新增成功", addFail: "新增失败", doneSuccess: "已完成", operationFail: "操作失败",
        confirmDelete: "确认删除该待办吗？", deleteSuccess: "删除成功", deleteFail: "删除失败"
      }
    },
    hall: {
      title: "办事大厅", placeholder: "搜索可办事项", empty: "暂无可办事项",
      label: { doneCount: "人已办" }, btn: { goApply: "去办理" },
      msg: { loadCategoryFail: "加载分类失败", loadListFail: "加载事项失败" }
    },
    schedule: {
      label: { section: "第{n}节", sectionRange: "第{start}-{end}节" },
      weekday: { mon: "周一", tue: "周二", wed: "周三", thu: "周四", fri: "周五", sat: "周六", sun: "周日" }
    },
    adminIndex: { loading: "正在进入管理端工作台..." }
  }
};