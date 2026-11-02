export default {
  project: {
    title: "キャンパスガイド"
  },
  menu: {
    login: {
      auth: "ログイン",
      title: "キャンパスガイド",
      welcome: "ログインへようこそ",
      platform: "キャンパス規定・サービスアシスタント",
      description: "キャンパス規定・サービスアシスタント",
      account: "アカウントパスワードログイン",
      in: "ログイン",
      loading: "ログイン中",
      beiAnHao: "サイト記録番号",
      picture: "見えにくい場合、画像を変更",
      toRegister: "アカウントをお持ちでないですか？今すぐ登録",
      form: {
        loginName: "ユーザー名を入力してください",
        password: "パスワードを入力してください",
        securityCode: "認証コードを入力してください"
      },
      rules: {
        loginName: {
          required: "ユーザー名は必須です",
          validator: "アカウントは数字と英字のみ使用できます"
        },
        password: {
          required: "パスワードは必須です",
          validator1: "6〜20文字で入力してください",
          validator2: "パスワードは数字と英字を組み合わせてください"
        },
        securityCode: {
          required: "認証コードは必須です"
        }
      }
    },
    register: {
      auth: "登録",
      title: "キャンパスガイド",
      welcome: "登録へようこそ",
      description: "キャンパスガイドに参加して、スマートサービスを始めましょう",
      account: "アカウントパスワード登録",
      in: "登録",
      loading: "登録中",
      toLogin: "アカウントをお持ちですか？ログイン",
      form: {
        loginName: "ユーザー名を入力してください",
        password: "パスワードを入力してください",
        confirmPassword: "パスワードを再確認",
        securityCode: "認証コードを入力してください"
      },
      rules: {
        loginName: {
          required: "ユーザー名は必須です",
          validator: "アカウントは数字と英字のみ使用できます"
        },
        password: {
          required: "パスワードは必須です",
          validator1: "6〜20文字で入力してください",
          validator2: "パスワードは数字と英字を組み合わせてください"
        },
        confirmPassword: {
          required: "パスワードを再入力してください",
          validator: "パスワードが一致しません"
        },
        securityCode: {
          required: "認証コードは必須です"
        }
      }
    },
    home: {
      auth: "ワークベンチ",
      title: "ワークベンチ",
      welcome: "キャンパスガイドへようこそ"
    },
    hall: {
      title: "サービスホール",
      searchPlaceholder: "サービス、規定、お知らせを検索…",
      categoryAll: "すべて",
      hotTitle: "人気のサービス",
      startApply: "申請開始"
    },
    mine: {
      title: "マイ申請",
      tabs: { all: "すべて", processing: "審査中", approved: "承認済み", rejected: "却下" },
      empty: "申請記録はありません",
      viewDetail: "詳細を見る"
    },
    ai: {
      title: "AIサービスアドバイザー",
      placeholder: "サービスに関する質問を入力…",
      newConversation: "新規会話",
      clearHistory: "履歴クリア",
      confirmAction: "実行確認",
      cancelAction: "キャンセル",
      feedbackLike: "役立った",
      feedbackDislike: "役立たず",
      quickQuestions: ["寮は何時消灯？", "修繕したい", "明日授業ある？", "休暇申請方法は？", "奨学金条件", "学生証再発行", "在学証明書の発行方法は？", "食堂はどこ？"]
    },
    notice: {
      title: "お知らせ",
      unread: "未読",
      readAll: "すべて既読",
      viewDetail: "詳細を見る",
      publishBy: "発行元"
    },
    regulation: {
      title: "規定ライブラリ",
      searchPlaceholder: "規定ファイルを検索…",
      categoryAll: "すべてのカテゴリ",
      effectiveAt: "施行日",
      viewCount: "閲覧数",
      download: "ダウンロード"
    },
    repair: {
      title: "報修サービス"
    },
    schedule: {
      title: "マイ時間割",
      today: "今日",
      week: "今週",
      weekNum: "第{n}週",
      period: "時限",
      courses: "授業",
      events: "イベント",
      import: "インポート",
      refresh: "更新",
      empty: "授業はありません",
      noCourse: "なし",
      loadFail: "時間割の読み込みに失敗",
      importSuccess: "インポート成功",
      importFail: "インポート失敗"
    },
    notification: {
      title: "マイ通知",
      all: "すべて",
      unread: "未読",
      readAll: "すべて既読",
      empty: "通知はありません",
      loadFail: "通知の読み込みに失敗",
      readFail: "既読マークに失敗",
      typeRepair: "修繕",
      typeWorkflow: "申請",
      typeAnnouncement: "お知らせ",
      typeSchedule: "時間割",
      typeSystem: "システム"
    },
    todo: {
      title: "ToDo",
      today: "今日",
      week: "今週",
      month: "今月",
      overdue: "期限超過",
      empty: "ToDoはありません"
    },
    profile: {
      title: "プロフィール",
      basicInfo: "基本情報",
      accountSecurity: "アカウントセキュリティ",
      myApplications: "マイ申請",
      myFavorites: "お気に入り",
      editProfile: "プロフィール編集",
      changePassword: "パスワード変更"
    },
    admin: {
      title: "管理コンソール",
      dashboard: "ダッシュボード",
      documents: "ドキュメント管理",
      knowledge: "ナレッジベース",
      repairs: "修繕管理",
      courses: "コース管理",
      announcements: "お知らせ管理",
      agent: "Agent設定",
      evaluation: "AI評価",
      users: "アカウント管理",
      semesters: "学期設定",
      workflows: "事項テンプレート"
    },
    portal: {
      title: "キャンパスガイド",
      collapse: "折りたたみ/展開",
      searchPlaceholder: "サービス、規定、お知らせを検索…",
      navLogin: "ログイン",
      navRegister: "登録",
      navConsole: "ワークベンチ",
      navLogout: "ログアウト",
      menu: [
        { key: "workbench", icon: "HomeFilled", label: "ワークベンチ" },
        { key: "hall", icon: "OfficeBuilding", label: "サービスホール" },
        { key: "apply", icon: "EditPen", label: "新規申請" },
        { key: "mine", icon: "Document", label: "マイ申請" },
        { key: "ai", icon: "ChatDotRound", label: "AIアドバイザー" },
        { key: "notice", icon: "Bell", label: "お知らせ" },
        { key: "regulation", icon: "Reading", label: "規定ライブラリ" },
        { key: "todo", icon: "Calendar", label: "ToDo" },
        { key: "profile", icon: "User", label: "プロフィール" }
      ],
      welcome: {
        greeting: "こんにちは",
        dateWeather: "2026年10月31日 土曜日 · 曇り 20℃",
        summary: "キャンパスガイドへようこそ。キャンパスの手続きを一括で行い、サービスをより簡単に。",
        stats: { processing: "審査中", todoToday: "今日のToDo", unreadNotice: "未読お知らせ" }
      },
      quickTitle: "申請開始",
      quickApply: [
        { title: "AI質問", desc: "スマートサービス相談", dept: "AIアシスタント", count: 0 },
        { title: "休暇申請", desc: "学内用", dept: "学生課", count: 25 },
        { title: "在学証明書発行", desc: "教務用", dept: "教務課", count: 18 },
        { title: "寮の修繕", desc: "生活サービス", dept: "後勤課", count: 32 },
        { title: "忘れ物・拾い物", desc: "生活サービス", dept: "学生課", count: 12 },
        { title: "奨学金申請", desc: "学生用", dept: "学生支援部", count: 20 }
      ],
      myApplyTitle: "マイ申請",
      myApplyTabs: ["すべて", "審査中", "承認済み", "却下"],
      myApplyList: [
        { name: "休暇申請", step: "申請者提出", status: "審査中", statusType: "warning", time: "10-31 11:42" },
        { name: "在学証明書発行", step: "完了", status: "承認済み", statusType: "success", time: "10-30 18:40" },
        { name: "寮の修繕", step: "後勤処理", status: "審査中", statusType: "warning", time: "10-30 09:09" },
        { name: "奨学貸付申請", step: "学生提出", status: "審査中", statusType: "warning", time: "10-29 08:22" },
        { name: "卒業証明再発行", step: "申請者提出", status: "却下", statusType: "danger", time: "10-28 09:45" }
      ],
      aiTitle: "AIサービスアドバイザー",
      aiPlaceholder: "サービスに関する質問を入力…",
      aiHot: ["休暇に必要な書類は？", "在学証明書の申請方法は？", "寮の修繕の提出方法は？", "奨学金の審査期間は？"],
      hotTitle: "人気のサービス",
      hotList: [
        { name: "休暇申請", cycle: "3営業日" },
        { name: "在学証明書発行", cycle: "1営業日" },
        { name: "寮の修繕", cycle: "2営業日" },
        { name: "奨学金申請", cycle: "審査期間15日" }
      ],
      noticeTitle: "最新お知らせ",
      noticeMore: "すべてのお知らせ",
      noticeList: [
        { title: "2026秋学期学籍情報確認・証明書発行安排", dept: "教務課", date: "2026-10-28", read: 91 },
        { title: "今月の出張精算書類整理・集中審査安排", dept: "財務課", date: "2026-09-22", read: 10 },
        { title: "秋季寮設備巡検・修繕ガイド", dept: "後勤管理課", date: "2026-09-19", read: 29 }
      ],
      todoTitle: "マイToDo",
      todoMore: "ToDoセンター",
      todoList: [
        { title: "休暇申請添付書類提出", tag: "今日期限", important: true },
        { title: "在学証明書受取時間確認", tag: "明日期限", important: false },
        { title: "奨学金申請書類補充", tag: "期限超過", important: true }
      ],
      guestHint: "ログインしてキャンパスの手続きを確認・処理",
      footer: "© 2026 CampusGuide · 学生向けキャンパススマートサービスプラットフォーム"
    }
  },
  button: {
    logout: "ログアウト",
    confirm: "確認",
    cancel: "キャンセル"
  },
  header: {
    lightMode: "ライトモード",
    darkMode: "ダークモード",
    language: "言語切替",
    languageList: {
      chinese: "簡体中文",
      english: "English",
      japanese: "日本語"
    },
    darkModeList: {
      light: "ライトモード",
      dark: "ダークモード",
      auto: "システムに従う"
    }
  },
  msg: {
    success: "操作成功",
    fail: "操作失敗、再試行してください",
    validFail: "検証失敗、フォーム内容を確認してください",
    remind: "ヒント：",
    logIn: "再ログインしてください",
    yzmFail: "認証コード取得失敗",
    registerSuccess: "登録成功、ログインしてください",
    loginSuccess: "ログイン成功"
  }
};