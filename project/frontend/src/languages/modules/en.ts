export default {
  project: {
    title: "CampusGuide"
  },
  menu: {
    login: {
      auth: "Login",
      title: "CampusGuide",
      welcome: "Welcome to login",
      platform: "Campus Regulations & Service Assistant",
      description: "Campus Regulations & Service Assistant",
      account: "Account password login",
      in: "Log in",
      loading: "Be logging in",
      beiAnHao: "Website record number",
      picture: "I can't see it. Change it",
      toRegister: "No account? Sign up now",
      form: {
        loginName: "Please enter your username",
        password: "Please enter password",
        securityCode: "Please enter the verification code"
      },
      rules: {
        loginName: {
          required: "The user name cannot be empty",
          validator: "The account can only contain numbers and letters"
        },
        password: {
          required: "The password cannot be empty",
          validator1: "6 to 20 characters in length",
          validator2: "The password must contain both numbers and letters"
        },
        securityCode: {
          required: "The verification code cannot be empty"
        }
      }
    },
    register: {
      auth: "Register",
      title: "CampusGuide",
      welcome: "Welcome to register",
      description: "Join CampusGuide and start your smart service journey",
      account: "Account password register",
      in: "Register",
      loading: "Be registering",
      toLogin: "Already have an account? Login",
      form: {
        loginName: "Please enter your username",
        password: "Please enter password",
        confirmPassword: "Please confirm password",
        securityCode: "Please enter the verification code"
      },
      rules: {
        loginName: {
          required: "The user name cannot be empty",
          validator: "The account can only contain numbers and letters"
        },
        password: {
          required: "The password cannot be empty",
          validator1: "6 to 20 characters in length",
          validator2: "The password must contain both numbers and letters"
        },
        confirmPassword: {
          required: "Please enter the password again",
          validator: "The two passwords do not match"
        },
        securityCode: {
          required: "The verification code cannot be empty"
        }
      }
    },
    home: {
      auth: "Console",
      title: "Workbench",
      welcome: "Welcome to CampusGuide"
    },
    hall: {
      title: "Service Hall",
      searchPlaceholder: "Search affairs, regulations, notices…",
      categoryAll: "All",
      hotTitle: "Popular services",
      startApply: "Start a request"
    },
    mine: {
      title: "My Requests",
      tabs: { all: "All", processing: "In review", approved: "Approved", rejected: "Rejected" },
      empty: "No applications yet",
      viewDetail: "View detail"
    },
    ai: {
      title: "AI Service Advisor",
      placeholder: "Ask a service question…",
      newConversation: "New chat",
      clearHistory: "Clear history",
      confirmAction: "Confirm",
      cancelAction: "Cancel",
      feedbackLike: "Helpful",
      feedbackDislike: "Not helpful",
      quickQuestions: ["When does the dorm lights out?", "I need repair", "Any class tomorrow?", "How to take leave?", "Scholarship requirements", "Reissue student ID", "How to get enrollment cert.?", "Where is the cafeteria?"]
    },
    notice: {
      title: "Notices",
      unread: "Unread",
      readAll: "Mark all read",
      viewDetail: "View detail",
      publishBy: "Published by"
    },
    regulation: {
      title: "Regulation Library",
      searchPlaceholder: "Search regulations…",
      categoryAll: "All categories",
      effectiveAt: "Effective date",
      viewCount: "Views",
      download: "Download"
    },
    repair: {
      title: "Repair Service"
    },
    schedule: {
      title: "My Schedule",
      today: "Today",
      week: "This Week",
      weekNum: "Week {n}",
      period: "Period",
      courses: "Courses",
      events: "Events",
      import: "Import",
      refresh: "Refresh",
      empty: "No courses scheduled",
      noCourse: "None",
      loadFail: "Failed to load schedule",
      importSuccess: "Imported successfully",
      importFail: "Import failed"
    },
    notification: {
      title: "My Notifications",
      all: "All",
      unread: "Unread",
      readAll: "Mark all read",
      empty: "No notifications",
      loadFail: "Failed to load notifications",
      readFail: "Failed to mark read",
      typeRepair: "Repair",
      typeWorkflow: "Workflow",
      typeAnnouncement: "Notice",
      typeSchedule: "Schedule",
      typeSystem: "System"
    },
    todo: {
      title: "Todo",
      today: "Today",
      week: "This week",
      month: "This month",
      overdue: "Overdue",
      empty: "No todos"
    },
    profile: {
      title: "Profile",
      basicInfo: "Basic info",
      accountSecurity: "Account security",
      myApplications: "My applications",
      myFavorites: "My favorites",
      editProfile: "Edit profile",
      changePassword: "Change password"
    },
    admin: {
      title: "Admin Console",
      dashboard: "Dashboard",
      documents: "Documents",
      knowledge: "Knowledge Base",
      repairs: "Repairs",
      courses: "Courses",
      announcements: "Announcements",
      agent: "Agent Config",
      evaluation: "AI Evaluation",
      users: "User Management",
      semesters: "Semester Config",
      workflows: "Workflow Templates"
    },
    portal: {
      title: "CampusGuide",
      collapse: "Collapse/Expand",
      searchPlaceholder: "Search affairs, regulations, notices…",
      navLogin: "Login",
      navRegister: "Register",
      navConsole: "Console",
      navLogout: "Logout",
      menu: [
        { key: "workbench", icon: "HomeFilled", label: "Workbench" },
        { key: "hall", icon: "OfficeBuilding", label: "Service Hall" },
        { key: "apply", icon: "EditPen", label: "New Request" },
        { key: "mine", icon: "Document", label: "My Requests" },
        { key: "ai", icon: "ChatDotRound", label: "AI Advisor" },
        { key: "notice", icon: "Bell", label: "Notices" },
        { key: "regulation", icon: "Reading", label: "Regulation Library" },
        { key: "todo", icon: "Calendar", label: "Todo" },
        { key: "profile", icon: "User", label: "Profile" }
      ],
      welcome: {
        greeting: "Good afternoon",
        dateWeather: "Sat, Oct 31, 2026 · Cloudy 20℃",
        summary: "Welcome to CampusGuide, handle campus affairs in one place, making services easier.",
        stats: { processing: "In review", todoToday: "Due today", unreadNotice: "Unread" }
      },
      quickTitle: "Start a request",
      quickApply: [
        { title: "AI Ask", desc: "Smart service consult", dept: "AI Assistant", count: 0 },
        { title: "Leave request", desc: "On-campus", dept: "Student Office", count: 25 },
        { title: "Enrollment cert.", desc: "Academic", dept: "Academic Office", count: 18 },
        { title: "Dorm repair", desc: "Life service", dept: "Logistics", count: 32 },
        { title: "Lost & found", desc: "Life service", dept: "Student Office", count: 12 },
        { title: "Scholarship", desc: "Student", dept: "Student Affairs", count: 20 }
      ],
      myApplyTitle: "My requests",
      myApplyTabs: ["All", "In review", "Approved", "Rejected"],
      myApplyList: [
        { name: "Leave request", step: "Submitted", status: "In review", statusType: "warning", time: "10-31 11:42" },
        { name: "Enrollment cert.", step: "Completed", status: "Approved", statusType: "success", time: "10-30 18:40" },
        { name: "Dorm repair", step: "Logistics handling", status: "In review", statusType: "warning", time: "10-30 09:09" },
        { name: "Aid loan request", step: "Submitted", status: "In review", statusType: "warning", time: "10-29 08:22" },
        { name: "Diploma reissue", step: "Submitted", status: "Rejected", statusType: "danger", time: "10-28 09:45" }
      ],
      aiTitle: "AI Service Advisor",
      aiPlaceholder: "Ask a service question…",
      aiHot: ["What materials for leave?", "How to get enrollment cert.?", "How to submit dorm repair?", "Scholarship review cycle?"],
      hotTitle: "Popular services",
      hotList: [
        { name: "Leave request", cycle: "3 workdays" },
        { name: "Enrollment cert.", cycle: "1 workday" },
        { name: "Dorm repair", cycle: "2 workdays" },
        { name: "Scholarship", cycle: "15-day cycle" }
      ],
      noticeTitle: "Latest notices",
      noticeMore: "All notices",
      noticeList: [
        { title: "Fall 2026 enrollment info verification & cert. arrangement", dept: "Academic Office", date: "2026-10-28", read: 91 },
        { title: "Travel reimbursement materials & centralized review", dept: "Finance Office", date: "2026-09-22", read: 10 },
        { title: "Fall dorm utility inspection & repair guide", dept: "Logistics", date: "2026-09-19", read: 29 }
      ],
      todoTitle: "My todos",
      todoMore: "Todo center",
      todoList: [
        { title: "Submit leave request attachment", tag: "Due today", important: true },
        { title: "Confirm enrollment cert. pickup time", tag: "Due tomorrow", important: false },
        { title: "Supplement scholarship materials", tag: "Overdue", important: true }
      ],
      guestHint: "Log in to view and handle your campus affairs",
      footer: "© 2026 CampusGuide · A campus smart service platform for students"
    }
  },
  button: {
    logout: "Logout",
    confirm: "Confirm",
    cancel: "Cancel"
  },
  header: {
    lightMode: "Light mode",
    darkMode: "Dark mode",
    language: "Language translation",
    languageList: {
      chinese: "Chinese",
      english: "English",
      japanese: "Japanese"
    },
    darkModeList: {
      light: "Light mode",
      dark: "Dark mode",
      auto: "Follow system"
    }
  },
  msg: {
    success: "Operation successful",
    fail: "Operation failed. Please refresh and try again",
    validFail: "Validation failed. Please check the form contents",
    remind: "Friendly reminder:",
    logIn: "Please log in again",
    yzmFail: "Captcha acquisition failed",
    registerSuccess: "Registration successful, please log in",
    loginSuccess: "Login successful"
  }
};