export default {
  project: {
    title: "校智通"
  },
  menu: {
    login: {
      auth: "登录",
      title: "校智通",
      welcome: "欢迎登录",
      platform: "校园规章与办事智能助手",
      description: "校园规章与办事智能助手",
      account: "账号密码登录",
      in: "登录",
      loading: "登录中",
      beiAnHao: "网站备案号",
      picture: "看不清，换一张",
      toRegister: "还没有账号？立即注册",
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
      title: "校智通",
      welcome: "欢迎注册",
      description: "加入校智通，开启智能办事之旅",
      account: "账号密码注册",
      in: "注册",
      loading: "注册中",
      toLogin: "已有账号？去登录",
      form: {
        loginName: "请输入用户名",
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
      welcome: "欢迎使用校智通"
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
      dashboard: "工作台",
      documents: "文档管理",
      knowledge: "知识库",
      repairs: "报修管理",
      courses: "课程管理",
      announcements: "公告管理",
      agent: "Agent 配置",
      evaluation: "AI 评测",
      users: "账号管理",
      semesters: "学期配置",
      workflows: "事项模板"
    },
    portal: {
      title: "校智通",
      collapse: "折叠/展开",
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
        summary: "欢迎使用校智通，一站式办理校园事务，让办事更简单。",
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
      footer: "© 2026 校智通 CampusGuide · 面向学生的校园智能服务平台"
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
  }
};