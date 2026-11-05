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
      dictionaries: "字典管理",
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
      dictionary: {
        title: "字典管理", addCategory: "新增分类", addItem: "新增条目",
        cardCategory: "字典分类", cardItem: "请选择左侧分类",
        table: { name: "名称", code: "code", system: "系统", label: "标签", sortOrder: "排序", status: "状态", operation: "操作" },
        dialog: { editCategory: "编辑分类", addCategory: "新增分类", editItem: "编辑条目", addItem: "新增条目" },
        form: { code: "code", name: "名称", description: "描述", sortOrder: "排序", label: "标签", enabled: "启用" },
        placeholder: { name: "中文名称", description: "可选", label: "中文标签，如 高", code: "英文标识，如 priority", value: "英文标识，如 high" },
        msg: {
          loadFail: "加载字典失败", loadItemFail: "加载条目失败",
          reqCode: "请输入 code", reqName: "请输入名称", reqValue: "请输入 value", reqLabel: "请输入标签",
          categoryProtected: "分类编辑暂未开放（系统分类保护）", createSuccess: "创建成功", updateSuccess: "更新成功",
          confirmDelete: "确认删除条目 {value}（{label}）？", deleteSuccess: "删除成功", deleteFail: "删除失败"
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
        title: "工作台",
        card: { docTasks: "最近文档处理任务", recentRepairs: "最近工单", aiStats: "AI 问答统计" },
        table: { docName: "文档名", status: "状态", processTime: "处理时间", ticketNo: "工单号", category: "类别", createdAt: "提交时间" },
        stats: { docTotal: "文档总数", chunkCount: "知识片段数", pendingReview: "待审核文档", qaCount: "问答次数", pendingRepair: "待受理工单", processingRepair: "处理中工单" },
        aiStats: { total: "总问答次数", dailyAvg: "日均问答", avgResponse: "平均响应时长(ms)", satisfaction: "用户满意度" },
        label: { period: "统计周期：近 7 天 · 更新时间：" }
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
      session: { title: "会话列表", new: "新建对话", count: "条消息", empty: "暂无会话", clear: "清空对话" }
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