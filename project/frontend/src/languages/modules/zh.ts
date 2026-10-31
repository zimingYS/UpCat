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
      welcome: "欢迎使用校智通"
    },
    portal: {
      title: "校智通",
      subtitle: "校园规章与办事智能助手",
      slogan: "校规查询 · 办事指导 · 智能问答",
      description: "面向学生提供校规、奖学金、学籍、考试、请假、宿舍等事务的可信查询与流程指导。",
      painTitle: "业务痛点",
      pain: "校内规定分散，学生难以快速定位办理条件、材料清单和具体流程。",
      funcTitle: "核心功能",
      func: {
        item1: "上传 PDF、Word 等规章文件并维护版本",
        item2: "基于检索结果回答问题，标注文件或段落来源",
        item3: "生成办理步骤、材料清单和注意事项",
        item4: "管理知识文档、查询历史与高频问题统计"
      },
      highlightTitle: "现场演示亮点",
      highlight: "上传一份新规定，提问“办理某项业务需要什么材料”，系统给出步骤并定位原文依据。",
      scopeTitle: "首版边界",
      scope: "首版聚焦一种或两种高频事务；不依赖学校内部系统接口。",
      challengeTitle: "主要挑战",
      challenge: "文档解析、检索召回质量、政策版本与答案引用准确性。",
      tags: {
        recommend: "优先推荐",
        difficulty: "难度 低—中",
        domain: "校园与教育"
      },
      footerTags: {
        t1: "知识库问答",
        t2: "办事流程",
        t3: "校园服务"
      },
      ctaLogin: "立即登录",
      ctaRegister: "免费注册",
      ctaTry: "立即体验",
      navHome: "首页",
      navLogin: "登录",
      navRegister: "注册",
      navConsole: "工作台",
      navLogout: "退出登录"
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
      english: "英文"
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