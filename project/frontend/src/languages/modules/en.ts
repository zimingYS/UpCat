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
        displayName: "Real name",
        displayNamePlaceholder: "Enter your real name (optional)",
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
      dictionaries: "Dictionaries",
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
  },
  common: {
    btn: {
      upload: "Upload", submit: "Submit", save: "Save", cancel: "Cancel", confirm: "Confirm",
      delete: "Delete", edit: "Edit", refresh: "Refresh", reset: "Reset", close: "Close",
      search: "Search", publish: "Publish", archive: "Archive", withdraw: "Withdraw", detail: "Detail",
      add: "Add", saveDraft: "Save Draft", savePublish: "Save & Publish", ok: "OK",
      reject: "Reject", pass: "Pass", enable: "Enable", disable: "Disable", view: "View",
      import: "Import", retry: "Retry", viewAll: "View All →", more: "More →"
    },
    table: { title: "Title", status: "Status", operation: "Operation", createdAt: "Created At", category: "Category" },
    msg: {
      deleteSuccess: "Deleted successfully", editSuccess: "Edited successfully", addSuccess: "Added successfully",
      saveSuccess: "Saved successfully", publishSuccess: "Published successfully", operationFail: "Operation failed",
      deleteFail: "Delete failed", saveFail: "Save failed", confirmTitle: "Confirm",
      dangerTitle: "Dangerous Action", loadFail: "Load failed", required: "Please enter {field}",
      confirmDelete: "Confirm delete? This action is irreversible."
    },
    tag: { enabled: "Enabled", disabled: "Disabled", system: "System", current: "Current" },
    connector: { to: "to" },
    empty: { noData: "No data", noRecord: "No records" }
  },
  views: {
    admin: {
      documents: {
        title: "Document Management", upload: "Upload Document", audit: "Audit", publish: "Publish", archive: "Archive",
        searchPlaceholder: "Enter document title", statusFilter: "Status Filter", categoryFilter: "Category Filter",
        table: { title: "Title", category: "Category", publisher: "Publisher", scope: "School/Campus", version: "Version", status: "Status", effectiveDate: "Effective Date", operation: "Operation" },
        dialog: { audit: "Document Audit", upload: "Upload Document" },
        form: { file: "Select File", title: "Title", category: "Category", publisher: "Publisher", scope: "Scope", version: "Version", effectiveDate: "Effective Date", auditRemark: "Audit Remark", clickSelect: "Click to select" },
        placeholder: { title: "Enter document title", category: "Select category", publisher: "Enter publisher", scope: "e.g. All / Campus A", version: "e.g. v1.0", effectiveDate: "Select effective date", auditRemark: "Enter audit remark" },
        tip: { fileLimit: "Supports PDF / DOC / DOCX, max 50MB per file", onlyOne: "Only one file can be uploaded", preview: "Document Preview", selectFile: "Please select a file to upload" },
        msg: {
          confirmAudit: "Confirm {action} this document audit?", auditPassed: "Audit passed", auditRejected: "Audit rejected, returned to draft",
          confirmPublish: "Confirm publish document \"{title}\"?", publishSuccess: "Published successfully",
          confirmArchive: "Confirm archive document \"{title}\"?", archiveSuccess: "Archived successfully",
          confirmDelete: "Confirm delete document \"{title}\"? This action is irreversible.", deleteSuccess: "Deleted successfully",
          confirmUpload: "Confirm submit upload?", uploadSuccess: "Upload successful, pending review",
          reqTitle: "Please enter document title", reqCategory: "Please select category", reqPublisher: "Please enter publisher", reqScope: "Please enter scope", reqVersion: "Please enter version", reqEffectiveDate: "Please select effective date"
        }
      },
      dictionary: {
        title: "Dictionary Management", addCategory: "Add Category", addItem: "Add Item",
        cardCategory: "Dictionary Categories", cardItem: "Select a category on the left",
        table: { name: "Name", code: "code", system: "System", label: "Label", sortOrder: "Sort", status: "Status", operation: "Operation" },
        dialog: { editCategory: "Edit Category", addCategory: "Add Category", editItem: "Edit Item", addItem: "Add Item" },
        form: { code: "code", name: "Name", description: "Description", sortOrder: "Sort", label: "Label", enabled: "Enabled" },
        placeholder: { name: "Display name", description: "Optional", label: "Display label, e.g. High", code: "English identifier, e.g. priority", value: "English identifier, e.g. high" },
        msg: {
          loadFail: "Failed to load dictionary", loadItemFail: "Failed to load items",
          reqCode: "Please enter code", reqName: "Please enter name", reqValue: "Please enter value", reqLabel: "Please enter label",
          categoryProtected: "Category editing is not available (system category protected)", createSuccess: "Created successfully", updateSuccess: "Updated successfully",
          confirmDelete: "Confirm delete item {value} ({label})?", deleteSuccess: "Deleted successfully", deleteFail: "Delete failed"
        }
      },
      announcement: {
        title: "Announcement Management", add: "Add Announcement",
        searchPlaceholder: "Announcement title", statusFilter: "Status Filter",
        table: { title: "Title", publisher: "Publisher", status: "Status", publishTime: "Publish Time", validPeriod: "Valid Period", operation: "Operation" },
        dialog: { edit: "Edit Announcement", add: "Add Announcement" },
        form: { title: "Title", publisher: "Publisher", scope: "Scope", content: "Content", publishTime: "Publish Time", effectiveTime: "Effective Time", expireTime: "Expire Time" },
        placeholder: { title: "Enter announcement title", publisher: "Enter publisher", scope: "e.g. All / Campus A", content: "Enter content", publishTime: "Select publish time", effectiveStart: "Effective start", expireTime: "Expire time" },
        msg: {
          reqTitle: "Please enter title", reqPublisher: "Please enter publisher", reqScope: "Please enter scope", reqContent: "Please enter content", reqEffective: "Please select effective time", reqExpire: "Please select expire time",
          confirmPublishSave: "Confirm save and publish? This announcement will be visible to users in scope.", confirmDraftSave: "Confirm save as draft?", publishConfirm: "Publish Confirm",
          editSuccess: "Edited successfully", addSuccess: "Added successfully",
          confirmPublish: "Confirm publish announcement \"{title}\"? It will be visible to users in scope.", publishSuccess: "Published successfully",
          confirmWithdraw: "Confirm withdraw announcement \"{title}\"? It will no longer be visible.", withdrawConfirm: "Withdraw Confirm", withdrawSuccess: "Withdrawn successfully",
          confirmDelete: "Confirm delete announcement \"{title}\"? This action is irreversible.", deleteSuccess: "Deleted successfully"
        }
      },
      repair: {
        title: "Repair Management", statusFilter: "Status", categoryFilter: "Category",
        dateFrom: "Submit Start Date", dateTo: "Submit End Date",
        table: { ticketNo: "Ticket No.", category: "Category", location: "Location", status: "Status", createdAt: "Submitted At", operation: "Operation" },
        btn: { accept: "Accept", startProcess: "Start Processing", requestConfirm: "Request Confirm", reject: "Return", confirmReject: "Confirm Return" },
        dialog: { reject: "Return Ticket", detail: "Ticket Detail" },
        form: { ticketNo: "Ticket No.", rejectReason: "Return Reason", status: "Status", category: "Category", location: "Location", createdAt: "Submitted At", updatedAt: "Updated At", description: "Description" },
        placeholder: { rejectReason: "Please enter return reason (required)" },
        label: { flowHistory: "Flow History", statusChange: "Status changed to [{action}]", noFlow: "No flow records" },
        msg: {
          accept: "Accept", startProcess: "Start Processing", requestConfirm: "Request Student Confirm",
          confirmAction: "Confirm action [{action}] on ticket {ticketNo}?", actionConfirm: "Action Confirm",
          actionSuccess: "{action} successful", reqRejectReason: "Please enter return reason", rejected: "Returned"
        }
      },
      user: {
        title: "User Management", add: "Add User",
        searchPlaceholder: "Username/Display Name/Student No.", roleFilter: "Role Filter",
        table: { username: "Username", displayName: "Display Name", studentNo: "Student No.", role: "Role", school: "School", campus: "Campus", status: "Status", createdAt: "Created At", operation: "Operation" },
        dialog: { edit: "Edit User", add: "Add User" },
        form: { username: "Username", displayName: "Display Name", studentNo: "Student No.", role: "Role", school: "School", campus: "Campus", password: "Password" },
        placeholder: { username: "Login username", displayName: "Real name", studentNo: "Required for students only", school: "Select school (leave blank for none)", passwordEdit: "Leave blank to keep unchanged", passwordAdd: "Required" },
        msg: {
          reqUsername: "Please enter username", reqDisplayName: "Please enter display name", reqRole: "Please select at least one role",
          confirmEdit: "Confirm edit user {username}?", editConfirm: "Edit Confirm", editSuccess: "Edited successfully",
          confirmAdd: "Confirm add user {username}?", addConfirm: "Add Confirm", addSuccess: "Added successfully",
          confirmToggle: "Confirm {action} account {username}?", accountStatus: "Account Status", toggleSuccess: "{action} successful",
          confirmDelete: "Confirm delete account {username} ({displayName})? This action is irreversible and will be logged.", deleteSuccess: "Deleted successfully"
        }
      },
      workflow: {
        title: "Workflow Templates", add: "Add Template",
        searchPlaceholder: "Workflow name", statusFilter: "Status Filter",
        table: { name: "Name", code: "Code", department: "Department", cycle: "Cycle", materialCount: "Materials", status: "Status", operation: "Operation" },
        dialog: { edit: "Edit Template", add: "Add Template" },
        form: { name: "Name", code: "Code", department: "Department", cycle: "Cycle", process: "Process", materials: "Materials" },
        placeholder: { name: "e.g. Leave Application", department: "e.g. Academic Affairs", cycle: "e.g. 3 business days", process: "One step per line", materials: "One material per line" },
        msg: {
          reqName: "Please enter name", reqCode: "Please enter code", reqDepartment: "Please enter department",
          editSuccess: "Edited successfully", addSuccess: "Added successfully",
          confirmPublish: "Confirm publish workflow \"{name}\"?", publishConfirm: "Publish Confirm", publishSuccess: "Published successfully",
          confirmWithdraw: "Confirm withdraw workflow \"{name}\"?", withdrawConfirm: "Withdraw Confirm", withdrawSuccess: "Withdrawn successfully",
          confirmDelete: "Confirm delete workflow \"{name}\"?", deleteSuccess: "Deleted successfully"
        }
      },
      semester: {
        title: "Semester Settings", add: "Add Semester",
        table: { name: "Name", code: "Code", period: "Period", isCurrent: "Current", sections: "Sections", status: "Status", operation: "Operation" },
        btn: { setCurrent: "Set Current", addSection: "Add Section" },
        dialog: { edit: "Edit Semester", add: "Add Semester" },
        form: { name: "Name", code: "Code", startDate: "Start Date", endDate: "End Date", sectionTime: "Section Time" },
        placeholder: { name: "e.g. 2026 Fall", code: "e.g. 2026-2", start: "Start", end: "End" },
        label: { section: "Section {n}" },
        msg: {
          reqName: "Please enter name", reqCode: "Please enter code", reqStartDate: "Please select start date", reqEndDate: "Please select end date",
          editSuccess: "Edited successfully", addSuccess: "Added successfully",
          confirmSetCurrent: "Confirm set {name} as current semester?", setCurrentTitle: "Set Current Semester", setCurrentSuccess: "Set successfully"
        }
      },
      course: {
        title: "Course Management", import: "Import", add: "Add Course",
        termFilter: "Term Filter", searchPlaceholder: "Course code/name",
        table: { code: "Code", name: "Name", teacher: "Teacher", term: "Term", studentCount: "Students", operation: "Operation" },
        dialog: { edit: "Edit Course", add: "Add Course", detail: "Course Detail", importResult: "Import Result" },
        form: { code: "Code", name: "Name", teacher: "Teacher", term: "Term", weekday: "Weekday", sectionRange: "Section Range", weekRange: "Week Range", weekType: "Week Type", classroom: "Classroom", studentCount: "Student Count" },
        placeholder: { code: "e.g. CS101", name: "Enter course name", teacher: "Enter teacher name", term: "Select term", weekday: "Select weekday", section: "e.g. 1-2", week: "e.g. 1-16", classroom: "e.g. Building A Room 301" },
        radio: { every: "Every week", odd: "Odd weeks", even: "Even weeks" },
        msg: {
          reqCode: "Please enter code", reqName: "Please enter name", reqTeacher: "Please enter teacher", reqTerm: "Please select term", reqWeekday: "Please select weekday", reqSection: "Please enter section range", reqWeek: "Please enter week range", reqClassroom: "Please enter classroom",
          confirmSave: "Confirm save course?", editSuccess: "Edited successfully", addSuccess: "Added successfully",
          confirmDelete: "Confirm delete course \"{name}\"?", deleteSuccess: "Deleted successfully",
          confirmImport: "Confirm import file \"{name}\"?", importSuccess: "Import completed",
          importResult: "Imported {success} successfully, {fail} failed", importFailDetail: "Failed rows detail",
          table: { row: "Row", reason: "Reason" }
        }
      },
      agent: {
        title: "Agent Configuration",
        tab: { model: "Model Config", prompt: "Prompt Config", tools: "Tool Whitelist" },
        form: { modelName: "Model Name", provider: "Provider", apiUrl: "API URL", apiKey: "API Key", temperature: "Temperature", maxToken: "Max Tokens", retrievalCount: "Retrieval Count", retrievalThreshold: "Retrieval Threshold", version: "Version", content: "Prompt Content" },
        placeholder: { modelName: "e.g. gpt-4 / qwen-max", provider: "Select provider", apiKey: "Enter API key", version: "e.g. v1.3", content: "Enter system prompt content", selectVersion: "Select version", searchTool: "Search tools" },
        provider: { aliyun: "Aliyun Tongyi", zhipu: "Zhipu AI", local: "Local" },
        btn: { save: "Save Config", reset: "Reset", newVersion: "New Version", savePrompt: "Save Prompt" },
        label: { versionLabel: "System Prompt Version:" },
        table: { name: "Tool Name", type: "Type", desc: "Description", enabled: "Enabled" },
        msg: {
          reqModelName: "Please enter model name", reqProvider: "Please select provider", reqApiUrl: "Please enter API URL", reqApiKey: "Please enter API key",
          confirmSave: "Confirm save model config?", saveSuccess: "Model config saved",
          reqContent: "Please enter prompt content", reqVersion: "Please enter version", confirmSavePrompt: "Confirm save prompt config?", savePromptSuccess: "Prompt saved",
          confirmToggle: "Confirm {action} tool \"{name}\"?", toggleSuccess: "{action}d"
        }
      },
      evaluation: {
        title: "AI Evaluation",
        tab: { cases: "Test Cases", run: "Run Evaluation", stats: "Statistics" },
        btn: { add: "Add Case", start: "Start Evaluation" },
        table: { id: "Case ID", question: "Question", expectedSource: "Expected Source", expectedBehavior: "Expected Behavior", operation: "Operation", actualAnswer: "Actual Answer", actualSource: "Actual Source", refValid: "Ref Valid", status: "Status", cost: "Cost (ms)" },
        tag: { valid: "Valid", invalid: "Invalid", pass: "Pass" },
        scope: { all: "All Cases", reject: "Reject Only", answer: "Answer Only" },
        label: { lastRun: "Last run:", noResult: "No results yet. Click start to run evaluation.", total: "Total", passCount: "Pass", failCount: "Fail", passRate: "Pass Rate", refAccuracy: "Ref Accuracy", rejectAccuracy: "Reject Accuracy", relevance: "Relevance", satisfaction: "Satisfaction" },
        dialog: { edit: "Edit Case", add: "Add Case" },
        form: { question: "Question", expectedSource: "Expected Source", expectedBehavior: "Expected Behavior" },
        placeholder: { question: "Enter evaluation question", expectedSource: "e.g. Student Handbook#12 / Reject", behavior: "Select expected behavior" },
        behavior: { answer: "Answer", reject: "Reject", transfer: "Transfer to Human" },
        msg: {
          reqQuestion: "Please enter question", reqSource: "Please enter expected source", reqBehavior: "Please select expected behavior",
          editSuccess: "Edited successfully", addSuccess: "Added successfully",
          confirmDelete: "Confirm delete case #{id}?", deleteSuccess: "Deleted successfully",
          confirmRun: "Confirm run evaluation on [{scope}]?", runSuccess: "Evaluation completed"
        }
      },
      knowledge: {
        title: "Knowledge Base",
        tab: { tasks: "Ingestion Tasks", search: "Search Test", chunks: "Knowledge Chunks" },
        table: { docName: "Document", status: "Status", progress: "Progress", error: "Error", operation: "Operation", content: "Content", source: "Source", score: "Score", page: "Page", titlePath: "Title Path", clauseNo: "Clause No.", summary: "Summary" },
        btn: { retry: "Retry", search: "Search" },
        placeholder: { searchQuestion: "Enter search question", searchChunk: "Search chunks" },
        label: { noResult: "No search results" },
        msg: {
          confirmRetry: "Confirm re-ingest \"{name}\"?", retrySuccess: "Re-ingestion task submitted", reqQuestion: "Please enter search question"
        }
      },
      dashboard: {
        title: "Dashboard",
        card: { docTasks: "Recent Document Tasks", recentRepairs: "Recent Tickets", aiStats: "AI Q&A Stats" },
        table: { docName: "Document", status: "Status", processTime: "Process Time", ticketNo: "Ticket No.", category: "Category", createdAt: "Submitted At" },
        stats: { docTotal: "Total Documents", chunkCount: "Knowledge Chunks", pendingReview: "Pending Review", qaCount: "Q&A Count", pendingRepair: "Pending Tickets", processingRepair: "Processing Tickets" },
        aiStats: { total: "Total Q&A", dailyAvg: "Daily Average", avgResponse: "Avg Response (ms)", satisfaction: "Satisfaction" },
        label: { period: "Period: Last 7 days · Updated:" }
      }
    },
    repair: {
      title: "Repair",
      tab: { submit: "Submit Repair", mine: "My Repairs" },
      form: { category: "Category", campus: "Campus", building: "Building", room: "Room", location: "Location Detail", description: "Description", attachment: "Attachment" },
      placeholder: { category: "Select category", campus: "Select campus", building: "e.g. Dorm Building 5", room: "e.g. 302", location: "e.g. Bathroom, Balcony", description: "Describe the issue in detail for maintenance staff" },
      btn: { selectImage: "Select Image", submit: "Submit", reset: "Reset", confirmComplete: "Confirm Complete" },
      tip: { attachment: "Upload up to 3 photos of the issue (effective after backend integration)" },
      table: { ticketNo: "Ticket No.", category: "Category", location: "Location", status: "Status", createdAt: "Submitted At", operation: "Operation" },
      dialog: { detail: "Ticket Detail" },
      detailForm: { ticketNo: "Ticket No.", category: "Category", building: "Building", room: "Room", location: "Location Detail", description: "Description", status: "Status", createdAt: "Submitted At" },
      label: { flowHistory: "Flow History", noFlow: "No flow records" },
      msg: {
        reqCategory: "Please select category", reqCampus: "Please select campus", reqBuilding: "Please enter building", reqRoom: "Please enter room", reqDescription: "Please describe the issue",
        loadCategoryFail: "Failed to load categories, please check backend service",
        confirmSubmit: "Confirm submit repair ticket?", submitConfirm: "Submit Confirm", submitSuccess: "Repair submitted successfully", submitFail: "Submit failed, please try again later",
        loadFlowFail: "Failed to load flow history",
        confirmCancel: "Confirm cancel ticket {ticketNo}?", cancelTitle: "Cancel Ticket", cancelSuccess: "Cancelled", cancelFail: "Cancel failed",
        confirmComplete: "Confirm repair is completed?", completeTitle: "Confirm Complete", completeSuccess: "Confirmed complete", completeFail: "Confirm failed"
      }
    },
    mine: {
      title: "My Applications",
      table: { index: "No.", type: "Type", title: "Title", status: "Status", createdAt: "Submitted At", operation: "Operation" },
      btn: { viewDetail: "View Detail" },
      empty: "No application records",
      dialog: { detail: "Application Detail" },
      form: { applyNo: "Application No.", type: "Type", title: "Title", status: "Status", createdAt: "Submitted At", content: "Content" },
      label: { flowHistory: "Process History", operator: "Operator:" },
      statusFilter: { all: "All" },
      msg: { loadListFail: "Failed to load application list", loadDetailFail: "Failed to load detail" }
    },
    home: {
      welcome: "Welcome, ", student: "",
      card: { schedule: "Today's Schedule", todo: "My To-Do", repair: "Repair Overview", notice: "Campus Notice" },
      empty: { noClass: "No classes today", noNotice: "No notices" },
      todo: { uncompleted: "Uncompleted", pendingConfirm: "Pending Confirm" },
      repair: { pending: "Pending", processing: "Processing", pendingConfirm: "Pending Confirm" },
      quick: { ai: "AI Advisor", schedule: "Schedule", repair: "Repair", hall: "Service Hall" },
      label: { section: "Section {start}-{end}" },
      msg: { loadFail: "Failed to load home data" }
    },
    profile: {
      label: { studentNo: "Student No.:" },
      tab: { basic: "Basic Info", courses: "My Courses", tickets: "My Tickets", chats: "Chat History", feedback: "Feedback" },
      form: { nickname: "Nickname" },
      placeholder: { nickname: "Enter nickname" },
      table: {
        course: { index: "No.", name: "Course Name", teacher: "Teacher", credit: "Credit", location: "Location", time: "Time" },
        ticket: { ticketNo: "Ticket No.", title: "Title", type: "Type", status: "Status", createdAt: "Created At" },
        chat: { index: "No.", topic: "Topic", msgCount: "Messages", lastTime: "Last Time" },
        feedback: { index: "No.", question: "Question", rating: "Rating", remark: "Remark", time: "Time" }
      },
      empty: { noCourse: "No courses", noTicket: "No tickets", noChat: "No chat records", noFeedback: "No feedback records" },
      msg: { reqNickname: "Please enter nickname", loadFail: "Failed to load profile", loadDataFail: "Failed to load data", saveSuccess: "Saved successfully", saveFail: "Save failed" }
    },
    regulation: {
      title: "Regulation Library",
      placeholder: "Search regulations by keyword",
      table: { title: "Title", publisher: "Publisher", version: "Version", effectiveDate: "Effective Date", status: "Status", operation: "Operation" },
      btn: { viewOriginal: "View Original", askAi: "Ask AI" },
      empty: "No regulations",
      dialog: { detail: "Regulation Detail" },
      label: { basicInfo: "Basic Info", contentPreview: "Content Preview", relatedClauses: "Related Clauses" },
      form: { title: "Title", publisher: "Publisher", docNo: "Doc No.", version: "Version", effectiveDate: "Effective Date" },
      category: { all: "All", studentStatus: "Student Status", exam: "Exam Management", scholarship: "Scholarship", dorm: "Dormitory", leave: "Leave Policy", graduation: "Graduation" },
      statusText: { effective: "Valid", repealed: "Repealed", draft: "Draft" },
      msg: { loadFail: "Failed to load regulations", loadDetailFail: "Failed to load detail", askPrefix: "Question about \"{title}\":" }
    },
    notice: {
      title: "Notice & Announcement",
      placeholder: { title: "Search by title", publisher: "Publisher", status: "Status" },
      statusOption: { valid: "Valid", expired: "Expired", draft: "Draft" },
      table: { title: "Title", publisher: "Publisher", publishTime: "Publish Time", validPeriod: "Valid Period", status: "Status", operation: "Operation" },
      btn: { view: "View" },
      empty: "No announcements",
      dialog: { detail: "Announcement Detail" },
      label: { publishedAt: "Published at", validUntil: "Valid until", read: "Read" },
      msg: { loadListFail: "Failed to load announcements", loadDetailFail: "Failed to load detail" }
    },
    apply: {
      result: { success: "Application submitted successfully", applyNo: "Application No.:", estimatedTime: "Estimated processing time:" },
      btn: { viewProgress: "View Progress", continue: "Continue", selectFile: "Select File", submit: "Submit" },
      breadcrumb: { hall: "Service Hall", current: "Current Item" },
      card: { instruction: "Instructions", form: "Application Form" },
      tab: { intro: "Introduction", process: "Process", materials: "Materials", notice: "Notes" },
      placeholder: { date: "Select date", start: "Start date", end: "End date", select: "Please select", fileTip: "Supports file upload" },
      faq: "FAQ", steps: "Progress"
    },
    ai: {
      btn: { clear: "Clear Messages", submit: "Submit" },
      dialog: { feedback: "Feedback Reason" },
      placeholder: { feedback: "Please tell us what went wrong, we'll try to improve" },
      msg: { sources: "Sources ({count})", page: "Page {page}", thinking: "AI is thinking...", welcome: "Start a conversation with AI advisor", like: "Like", dislike: "Dislike" },
      session: { title: "Sessions", new: "New Chat", count: "messages", empty: "No sessions", clear: "Clear Chat" }
    },
    todo: {
      tab: { today: "Today", week: "This Week", done: "Completed" },
      title: "To-Do List", add: "Add To-Do", empty: "No to-do items",
      collapse: { affairs: "Service Items", manual: "Manual Items" },
      table: { title: "Title", source: "Source", deadline: "Deadline", status: "Status", operation: "Operation" },
      source: { affairs: "Service Items", manual: "Manual" },
      tag: { done: "Completed", pending: "Pending" },
      emptyAffairs: "No service item to-do", emptyManual: "No manual to-do",
      dialog: { add: "Add To-Do" },
      form: { title: "Title", deadline: "Deadline" },
      placeholder: { title: "Enter to-do title", deadline: "Select deadline" },
      msg: {
        reqTitle: "Please enter title", reqDeadline: "Please select deadline", loadFail: "Failed to load to-do",
        addSuccess: "Added successfully", addFail: "Add failed", doneSuccess: "Completed", operationFail: "Operation failed",
        confirmDelete: "Confirm delete this to-do?", deleteSuccess: "Deleted successfully", deleteFail: "Delete failed"
      }
    },
    hall: {
      title: "Service Hall", placeholder: "Search services", empty: "No services available",
      label: { doneCount: "completed" }, btn: { goApply: "Apply" },
      msg: { loadCategoryFail: "Failed to load categories", loadListFail: "Failed to load services" }
    },
    schedule: {
      label: { section: "Section {n}", sectionRange: "Section {start}-{end}" },
      weekday: { mon: "Mon", tue: "Tue", wed: "Wed", thu: "Thu", fri: "Fri", sat: "Sat", sun: "Sun" }
    },
    adminIndex: { loading: "Entering admin dashboard..." }
  }
};