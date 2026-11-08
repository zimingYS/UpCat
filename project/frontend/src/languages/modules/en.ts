export default {
  project: {
    title: "UpCat"
  },
  menu: {
    login: {
      auth: "Login",
      title: "UpCat",
      welcome: "Welcome back",
      platform: "AI Study & Career Assistant",
      description: "Plan your path · Match your schools · Guide your career",
      account: "Account password login",
      in: "Log in",
      loading: "Be logging in",
      beiAnHao: "Website record number",
      picture: "I can't see it. Change it",
      toRegister: "No account? Sign up now",
      demoAccount: "Demo account quick fill",
      demo: { student: "Student", teacher: "Teacher", admin: "Admin" },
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
      title: "UpCat",
      welcome: "Join UpCat",
      description: "Sign up for AI-powered study planning and career guidance",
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
      welcome: "Welcome to UpCat"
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
      role: "Admin",
      side: {
        dashboard: "Dashboard",
        users: "Users",
        students: "Students",
        jobs: "Jobs",
        resumes: "Resume Review",
        reports: "AI Reports",
        schools: "Schools & Majors",
        tags: "Tags",
        knowledge: "Knowledge Base",
        articles: "Articles",
        monitor: "System Monitor",
        settings: "Settings"
      }
    },
    teacher: {
      role: "Career Advisor",
      side: {
        work: "Workbench",
        board: "Board",
        students: "Students",
        service: "Career Services",
        jobs: "Jobs",
        resumes: "Resume Review",
        articles: "Articles",
        schools: "Schools & Majors",
        account: "Messages & Account",
        destination: "My Destination",
        chat: "Consultation",
        profile: "Profile"
      }
    },
    portal: {
      title: "UpCat",
      role: "Student",
      collapse: "Collapse/Expand",
      side: {
        brand: "Smart Services",
        product: "Career Guide",
        study: "Study and jobs",
        assess: "Assessment",
        news: "News and messages",
        account: "Account",
        board: "My board",
        schools: "Schools and majors",
        plan: "Study plan",
        jobs: "Job board",
        resume: "My resume",
        progress: "Applications",
        interview: "Interviews and offers",
        test: "Career assessment",
        direction: "My direction",
        newsCenter: "News",
        consult: "Messages",
        profile: "Profile"
      },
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
        summary: "AI-powered study planning, smart school matching, and one-stop career guidance — your future starts here.",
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
      footer: "© 2026 UpCat · AI-powered smart study & career platform"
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
    schools: {
      back: "Back to school list",
      favorite: "Favorite",
      favorited: "Favorited",
      location: "China · Beijing",
      majors: "{n} majors",
      scores: "{n} score lines",
      minLine: "Min retest line {n} ({year})",
      intro: "Overview",
      majorList: "Admission majors",
      majorTip: "Click a major to update the chart",
      majorLine: "{year} min retest line {n}",
      majorCount: "{n} records",
      scoreHistory: "Score history",
      scoreSub: "{major} · {range}",
      setTarget: "Set as target · {major}",
      targetSet: "Set as target: {major}",
      service: "Online consult",
      serviceHint: "Consult service coming soon",
      year: "Year",
      type: "Type",
      line: "Line",
      apply: "Applied",
      admit: "Admitted",
      ratio: "Ratio",
      remark: "Note"
    },
    portal: {
      plan: {
        title: "Study Plan",
        subtitle: "Grad school targets and AI prep scheme",
        addTarget: "Add Target",
        reach: "Reach",
        stable: "Stable",
        safe: "Safe",
        cutoff: "Cutoff {n}",
        gap: "Gap {n}",
        generate: "Generate",
        edit: "Edit",
        aiScheme: "AI Prep Scheme",
        aiTip: "Based on target and current level",
        phase1: "Foundation",
        phase1Desc: "Math basics + English vocab & reading",
        phase2: "Strengthen",
        phase2Desc: "Math patterns + English reading + Politics",
        phase3: "Sprint",
        phase3Desc: "Past papers + English writing + Politics + Major",
        phase4: "Mock Exam",
        phase4Desc: "Full mocks + gap filling + mindset",
        checkin: "Check-in",
        checkinTip: "{n} day streak",
        scoreTrend: "Score Trend",
        addTargetTip: "Select target school and major",
        generateMsg: "Generating AI prep for {s}",
        editMsg: "Edit {s} target"
      },
      applications: {
        title: "Applications",
        subtitle: "Track all job applications",
        match: "Match",
        latest: "Latest",
        dist: "Status Distribution",
        timeline: "Recent Activity",
        tl1: "ByteDance HR interview notice",
        tl2: "Baidu resume viewed",
        tl3: "Tencent rejected",
        tl4: "Meituan screening passed",
        tab: { all: "All", submitted: "Submitted", viewed: "Viewed", screening: "Screening", interview: "Interview", rejected: "Ended" },
        st: { submitted: "Submitted", viewed: "Viewed", screening: "Screening", interview: "Interview", rejected: "Ended" }
      },
      assessment: {
        title: "Career Assessment",
        subtitle: "Holland interest profile and recommendations",
        retake: "Retake",
        radar: "Interest Radar",
        radarTip: "RIASEC profile",
        profile: "Interest Profile",
        recJob: "Recommended Jobs",
        recMajor: "Recommended Majors",
        recDir: "Recommended Directions",
        I: "Investigative",
        R: "Realistic",
        C: "Conventional",
        A: "Artistic",
        S: "Social",
        E: "Enterprising",
        job1: "Algorithm R&D",
        job2: "Data Analysis",
        job3: "Backend Dev",
        job4: "QA Dev",
        major1: "Computer Science",
        major2: "AI",
        major3: "Data Science",
        dir1: "AI Direction",
        dir2: "Data Engineering",
        dir3: "Software R&D",
        retakeTip: "Start a new career assessment"
      },
      schools: {
        title: "Schools & Majors",
        subtitle: "985 / 211 / Double-First-Class and overseas universities, admission data for decision-making",
        totalLabel: "{n} schools",
        subjectCount: "{n} subjects",
        favorited: "{n} favorited",
        search: "Search school / keyword",
        recommend: "Recommended",
        recommendSub: "Ranked by GPA competitiveness, target direction and major similarity",
        recommendTip: "Competitive enough, high admission probability",
        reach: "Reach",
        stable: "Stable",
        safe: "Safe",
        recReach: "2025 cutoff {n}, reach",
        recStable: "Recent cutoff {n}, stable",
        recSafe: "Recent cutoff {n}, safe",
        recLine: "Recent min cutoff {n}",
        recPlan: "Quota {n}",
        recPlanFew: "Limited quota",
        recRatio: "Exempt ratio ~{n}%",
        recLang: "Language {n}",
        minLine: "{n} ({year} min cutoff)",
        detail: "Details",
        majorCount: "Majors {n}",
        scoreCount: "Scores {n}",
        noLine: "No admission data",
        level: {
          all: "All",
          l985: "985",
          l211: "211",
          doubleFirst: "Double-1st",
          nonDouble: "Others",
          overseas: "Overseas"
        },
        type: { all: "All types", kaoyan: "PG exam", baoyan: "Exempt", liuxue: "Abroad" },
        filter: {
          region: "Region",
          allRegion: "All",
          discipline: "Subject",
          allDiscipline: "All subjects",
          myFav: "My favorites"
        }
      },
      board: {
        hello: "Hello, {name}",
        student: "Student",
        semester: "{s} · {w}",
        sGoal: "Target",
        sDays: "Study Days",
        sApply: "Applications",
        sOffer: "Offers",
        scoreTrend: "Score Trend",
        scoreTip: "Mock scores over 8 months",
        applyDist: "Application Distribution",
        applyTip: "Count by stage",
        assessRadar: "Assessment Radar",
        radarTip: "Six-dimension radar",
        todo: "To-Do",
        goal: "Goal Progress"
      },
      interview: {
        title: "Interviews & Offers",
        subtitle: "Interview schedule and offer records",
        online: "Online",
        onsite: "Onsite",
        confirm: "Confirm",
        feedback: "Feedback",
        offerRecord: "Offer Records",
        deadline: "Deadline",
        accept: "Accept",
        reject: "Reject",
        accepted: "Accepted",
        rejected: "Rejected",
        tab: { all: "All", pending: "Pending", confirmed: "Confirmed", done: "Await Feedback", cancelled: "Cancelled" },
        st: { pending: "Pending", confirmed: "Confirmed", done: "Await Feedback", cancelled: "Cancelled" },
        confirmedMsg: "Confirmed interview with {c}",
        feedbackMsg: "Fill feedback for {c}",
        acceptMsg: "Accepted offer from {c}",
        rejectMsg: "Rejected offer from {c}"
      },
      consult: {
        title: "Messages",
        subtitle: "One-on-one with teachers, counselors, alumni",
        search: "Search contacts",
        roleTeacher: "Teacher",
        roleCounselor: "Counselor",
        roleAlumni: "Alumni",
        inputPlaceholder: "Type a message, Enter to send",
        send: "Send",
        empty: "Select a conversation"
      },
      news: {
        title: "News Center",
        subtitle: "Grad school / Career / Study abroad guides",
        search: "Search articles",
        readsUnit: "reads",
        hotRank: "Popular",
        related: "Related",
        cat: { all: "All", kaoyan: "Grad School", jiuye: "Career", liuxue: "Study Abroad" }
      },
      jobs: {
        title: "Job Board",
        subtitle: "{n} open positions, sorted by match",
        search: "Search job / company / skill",

        apply: "Apply",
        applied: "Applied for \"{title}\"",
        filter: { city: "City", allCity: "All cities" },
        facets: {
          filter: "Filters",
          category: "Category",
          allCategory: "All categories",
          city: "City",
          allCity: "All cities",
          salary: "Salary range",
          salaryAny: "Any salary",
          type: "Job type",
          typeAny: "All types",
          totalTitle: "{n} open positions"
        },
        daysLeft: "{n} days left",
        sort: { match: "By match", salary: "Top salary", newest: "Latest", hot: "Trending" },
        cat: { all: "All", backend: "Backend", frontend: "Frontend", algo: "Algorithm", data: "Data", test: "QA", devops: "DevOps", pm: "Product" },
        match: { high: "High", mid: "Medium", low: "Low" },
        detail: {
          back: "Back to jobs",
          favorited: "Favorited",
          favorite: "Favorite",
          applied: "Applied",
          hire: "Hire {n}",
          desc: "Description",
          work: "Responsibilities",
          require: "Requirements",
          skillRequire: "Skill Requirements",
          process: "Process",
          growth: "Collaboration & Growth",
          matchTitle: "Job Match",
          matchHigh: "High match, recommended",
          scoreUnit: "pts",
          skillHit: "Skill match",
          majorMatch: "Major match",
          holland: "Holland",
          mySkills: "Your skills",
          companyIntro: "Company",
          otherJobs: "Other openings",
          noSkill: "No skill data"
        }
      },
      jobBoard: {
        summary: "Job overview",
        salary: "Salary",
        degree: "Degree",
        type: "Type",
        location: "Location",
        category: "Category",
        skills: "Skills",
        deadline: "Deadline",
        publishedAt: "Published",
        longTerm: "Open until filled",
        any: "Any",
        apply: "Apply",
        applyHint: "Applying opens together with the resume module",
        viewDetail: "View detail",
        empty: "No positions match your filters",
        notFound: "Position not found or already closed",
        noDesc: "No description yet",
        noSkills: "No skills specified"
      },
      resume: {
        title: "My Resume",
        subtitle: "{n} resumes",
        upload: "Upload",
        create: "Edit",
        intent: "Intent",
        intentLabel: "Intent",
        basic: "Basic Info",
        name: "Name",
        phone: "Phone",
        email: "Email",
        edu: "Education",
        practice: "Practice",
        project: "Projects",
        skills: "Skills",
        order: "Section Order",
        up: "Up",
        down: "Down",
        uploadTip: "Select a PDF / Word resume",
        createTip: "Create a new resume online",
        status: { approved: "Approved", pending: "Pending" },
        src: { edit: "Online edit", upload: "File upload" }
      }
    },
    teacher: {
      board: {
        title: "Workbench Board",
        subtitle: "Overview of students' destination, industry, school level and application trend",
        grade: "Grade",
        class: "Class",
        allClass: "All classes",
        cover: "Covering {n} students",
        stats: {
          cover: "Covered students",
          logged: "Logged destination",
          interview: "In-progress interviews",
          offer: "Accepted offers"
        },
        destination: {
          title: "Destination Distribution",
          tip: "Employment / Study / Idle ratio",
          employRate: "Employment rate {r}",
          studyRate: "Study rate {r}"
        },
        industry: {
          title: "Industry Distribution",
          tip: "Employed destinations by job category",
          signed: "Signed {n}"
        },
        schoolLevel: {
          title: "School Level",
          tip: "Admissions by school level × year stacked",
          study: "Study {n}"
        },
        trend: {
          title: "Monthly Application Trend",
          tip: "Students' application pace on the platform",
          total: "Total {n}",
          peak: "Peak {m}: {n}"
        }
      },
      jobs: {
        title: "Job Posts",
        subtitle: "Manage job posts published by your school",
        publish: "New Post",
        search: "Search position/company",
        city: "City",
        allCity: "All cities",
        t: { position: "Position", company: "Company", city: "City", salary: "Salary", edu: "Edu", status: "Status" },
        open: "Open",
        closed: "Closed",
        require: "Requirements",
        duty: "Duties",
        edit: "Edit",
        close: "Close",
        reopen: "Reopen",
        publishTip: "Open new post form",
        editMsg: "Edit position: {p}",
        reopened: "Position reopened",
        closedMsg: "Position closed"
      },
      resumes: {
        title: "Resume Review",
        subtitle: "Review student resumes and approve for recommendation",
        edu: "Education",
        intern: "Internships",
        project: "Projects",
        approve: "Approve",
        reject: "Reject",
        st: { approved: "Approved", rejected: "Rejected", pending: "Pending" },
        approvedMsg: "Approved resume of {n}",
        rejectedMsg: "Rejected resume of {n}"
      },
      articles: {
        title: "Articles",
        subtitle: "Publish policy, career and study-abroad articles",
        create: "New Article",
        allStatus: "All status",
        st: { published: "Published", draft: "Draft", offline: "Offline" },
        search: "Search article title",
        t: { title: "Title", category: "Category", reads: "Reads", status: "Status", time: "Published", op: "Action" },
        edit: "Edit",
        preview: "Preview",
        cat: { all: "All", policy: "Policy", career: "Career", abroad: "Abroad" },
        createTip: "Open new article editor",
        editMsg: "Edit article: {t}",
        previewMsg: "Preview article: {t}"
      },
      chat: {
        title: "Consultation",
        subtitle: "One-on-one career consultation with students",
        search: "Search student name",
        inputPlaceholder: "Type a message…",
        send: "Send",
        studentInfo: "Student Info",
        name: "Name",
        grade: "Grade",
        major: "Major",
        suggestion: "Suggestion",
        roleStudent: "Student"
      },
      students: {
        title: "Students",
        subtitle: "View destination and application targets of your students",
        total: "Total",
        confirmed: "Confirmed",
        unregistered: "Unregistered",
        search: "Search name/major",
        allStatus: "All status",
        t: { name: "Name", grade: "Grade", major: "Major", gpa: "GPA", destination: "Destination", target: "Target", status: "Status" }
      },
      destination: {
        title: "My Destination",
        subtitle: "Register your graduation destination for statistics",
        register: "Register",
        type: "Type",
        typeJob: "Employment",
        typeStudy: "Further Study",
        company: "Company",
        companyPh: "Enter company",
        position: "Position",
        positionPh: "Enter position",
        salary: "Salary",
        salaryPh: "e.g. 15k×14",
        school: "School",
        schoolPh: "Enter school",
        major: "Major",
        majorPh: "Enter major",
        mode: "Mode",
        kaoyan: "Exam",
        baoyan: "Recommend",
        submit: "Submit",
        current: "Current",
        clear: "Clear",
        empty: "Not registered",
        validate: "Please fill in all fields",
        submitted: "Destination registered"
      },
      profile: {
        title: "Profile",
        subtitle: "Manage your basic info and password",
        basic: "Basic Info",
        name: "Name",
        email: "Email",
        phone: "Phone",
        gender: "Gender",
        male: "Male",
        female: "Female",
        age: "Age",
        bio: "Bio",
        save: "Save",
        security: "Change Password",
        oldPwd: "Old Password",
        newPwd: "New Password",
        confirmPwd: "Confirm Password",
        update: "Update",
        saved: "Basic info saved",
        pwdValidate: "Please fill in all password fields",
        pwdMismatch: "Passwords do not match",
        pwdUpdated: "Password updated"
      }
    },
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
        subtitle: "Campus career & study global board",
        updated: "Updated {time}",
        refresh: "Refresh",
        stats: {
          userScale: "User Scale",
          totalUser: "Total Users",
          student: "Students",
          teacher: "Teachers",
          destination: "Destination Records",
          logged: "Logged",
          employ: "Employed",
          study: "Further Study",
          pending: "Pending",
          usage: "Platform Usage",
          totalRun: "Total Runs",
          recent7d: "Last 7d",
          ratio: "Destination Ratio",
          employRate: "Employ Rate",
          studyRate: "Study Rate"
        },
        trend: { title: "Monthly Trend", tip: "Monthly employment vs study registrations" },
        pie: { title: "Destination Distribution", tip: "Logged students' destination ratio", pending: "{n} pending" },
        schoolRank: { title: "Top 10 Target Schools", tip: "By application/admission count", total: "{n} schools" },
        jobRank: { title: "Top 10 Job Categories", tip: "By application count", total: "{n} categories" }
      },
      knowledgeManage: {
        title: "Knowledge Base",
        subtitle: "RAG corpus for the assistant: uploads are parsed and chunked in the background, and become retrievable once published",
        add: "Upload corpus",
        empty: "No corpus yet — upload a file to start",
        stats: {
          doc: "Docs",
          published: "Published",
          chunk: "Chunks",
          vectorized: "Embedded"
        },
        filter: {
          status: "All statuses",
          search: "Search title / doc no. / issuer"
        },
        cat: {
          all: "All",
          general: "General",
          resume: "Resume",
          employ: "Employment",
          postgrad: "Postgraduate",
          interview: "Interview",
          abroad: "Study abroad"
        },
        status: {
          uploaded: "Queued",
          processing: "Processing",
          pending_review: "To publish",
          published: "Published",
          failed: "Failed",
          archived: "Archived"
        },
        source: {
          upload: "Upload",
          article: "Article sync"
        },
        table: {
          doc: "Document",
          category: "Category",
          source: "Source",
          words: "Chars",
          chunks: "Chunks",
          status: "Status",
          operation: "Actions"
        },
        op: {
          chunks: "Chunks",
          publish: "Publish",
          archive: "Archive",
          more: "More",
          edit: "Edit",
          reprocess: "Re-ingest",
          delete: "Delete",
          published: "Published — retrievable by students",
          archived: "Archived",
          requeued: "Re-queued for ingestion",
          deleted: "Deleted"
        },
        confirm: {
          delete: "All chunks and the stored file will be removed permanently. Delete this document?",
          archive: "Archiving removes this document from the student retrieval pool. Continue?"
        },
        distribution: {
          title: "Corpus by category",
          total: "{n} docs"
        },
        vector: {
          title: "Retrieval mode",
          ready: "Vector",
          keyword: "Keyword",
          readyTip: "{n} chunks have embeddings; results are ranked by cosine similarity",
          keywordTip: "No embeddings yet; retrieval falls back to keyword matching",
          noKey: "Embedding service is not configured. Configure it, then click Re-ingest to backfill vectors.",
          model: "Model"
        },
        test: {
          title: "Retrieval test",
          tip: "Ask what a student might ask and inspect the recalled chunks",
          placeholder: "e.g. How to answer a question about project difficulties?",
          btn: "Test",
          mode: {
            vector: "Vector",
            keyword: "Keyword"
          },
          took: "{ms}ms",
          empty: "No chunk matched — rephrase the query or add more corpus",
          includeDraft: "Include unpublished"
        },
        upload: {
          title: "Upload corpus",
          file: "File",
          drag: "Drop a file here, or click to select",
          tip: "txt / md, up to {size} (PDF parsing not wired yet)",
          docTitle: "Title",
          category: "Category",
          authority: "Issuer",
          docNo: "Doc no.",
          version: "Version",
          range: "Effective range",
          from: "From",
          to: "To",
          submit: "Upload & ingest",
          cancel: "Cancel",
          required: "Title and issuer are required",
          needFile: "Please choose a file first",
          success: "Uploaded — chunking in the background"
        },
        edit: {
          title: "Edit document",
          submit: "Save",
          success: "Saved"
        },
        chunkDrawer: {
          title: "Chunks",
          tip: "{n} chunks (split on headings and article boundaries)",
          embedded: "Embedded",
          notEmbedded: "Not embedded",
          empty: "This document has no chunks yet"
        },
        job: {
          stage: {
            parsing: "Parsing",
            chunking: "Chunking",
            embedding: "Embedding",
            finalizing: "Writing"
          }
        }
      },
      settings: {
        title: "System Settings",
        subtitle: "Infrastructure and runtime configuration",
        service: { title: "Service Status", desc: "Connectivity & resources", tip: "Probe Redis, AI engine and core DB connectivity", refresh: "Refresh", ok: "OK", loading: "Probing", jvmUsed: "JVM Used", jvmFree: "JVM Free", jvmTotal: "JVM Total", users: "Users", storage: "Storage" },
        cache: { title: "Cache Management", desc: "Business cache domains", tip: "View and clear cache domains", clear: "Clear" },
        info: { title: "System Info", desc: "Architecture & demo accounts", tip: "System version and environment", version: "Version", env: "Environment", rust: "Rust Version", db: "Database", demoAccounts: "Demo Accounts", demoPassword: "Demo Password" }
      },
      monitor: {
        title: "Runtime Monitor",
        subtitle: "Multi-agent run records and replay",
        refresh: "Refresh",
        runList: "Agent Run Records",
        records: "records",
        topology: "Agent Topology",
        nodePath: "Node Path",
        detail: "Run Detail",
        runId: "Run ID",
        input: "Input",
        result: "Result",
        timeline: "Event Timeline",
        timelineTip: "{n} key events"
      },
      articles: {
        title: "Policy Articles",
        subtitle: "Publish employment, postgrad, abroad and guide articles",
        publish: "Publish",
        stats: { published: "Published", reads: "Total Reads" },
        filter: { status: "All Status", allStatus: "All", search: "Search title/summary" },
        status: { published: "Published", draft: "Draft", offline: "Offline" },
        cat: { all: "All", employ: "Employment", postgrad: "Postgrad", abroad: "Abroad", guide: "Guide" },
        table: { cover: "Cover", article: "Article", category: "Category", author: "Author", reads: "Reads", status: "Status", publishTime: "Published", operation: "Action" },
        op: { edit: "Edit", preview: "Preview", more: "More" }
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
      session: { title: "Sessions", new: "New Chat", count: "messages", empty: "No sessions", clear: "Clear Chat" },
      studio: {
        name: "Career Agent",
        en: "CampusPilot Agent",
        newChat: "New chat",
        back: "Back to console",
        role: "Student",
        route: "5 nodes · supervisor routing",
        idle: "Ready",
        busy: "Answering",
        lead: "Agents search schools, jobs, and the knowledge base, then return a conclusion you can act on.",
        placeholder: "Describe a study or job question. The agent will search before answering...",
        sendHint: "Enter to send · Shift+Enter for a new line",
        send: "Send",
        notice: "Generated from retrieved records. Please verify important facts.",
        count: "{n} messages",
        prompts: [
          "Which 211 computer science programs can I reach?",
          "Which open roles fit me?",
          "What is new in the 2026 graduate exam registration?",
          "Draft a graduate exam study plan"
        ],
        tags: ["Score lines", "Open roles", "Policy search", "Study plan"],
        history: [
          "What to do after a resume parse fails",
          "Compare my study goal with this week's classes",
          "What to check when several offers arrive",
          "Backend campus roles and skill gaps",
          "How to prepare a project review before an interview"
        ],
        when: ["20 min ago", "0 days ago", "1 day ago", "2 days ago", "3 days ago"]
      }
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