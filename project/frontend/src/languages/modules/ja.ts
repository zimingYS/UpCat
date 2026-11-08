export default {
  project: {
    title: "進学猫"
  },
  menu: {
    login: {
      auth: "ログイン",
      title: "進学猫",
      welcome: "おかえりなさい",
      platform: "AI 進学・就職アシスタント",
      description: "進路設計 · 志望校マッチング · 就職ガイダンス",
      account: "アカウントパスワードログイン",
      in: "ログイン",
      loading: "ログイン中",
      beiAnHao: "サイト記録番号",
      picture: "見えにくい場合、画像を変更",
      toRegister: "アカウントをお持ちでないですか？今すぐ登録",
      demoAccount: "デモアカウントクイック入力",
      demo: { student: "学生", teacher: "教師", admin: "管理者" },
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
      title: "進学猫",
      welcome: "進学猫に参加",
      description: "登録して、AI 進学計画と就職ガイダンスを始めよう",
      account: "アカウントパスワード登録",
      in: "登録",
      loading: "登録中",
      toLogin: "アカウントをお持ちですか？ログイン",
      form: {
        loginName: "ユーザー名を入力してください",
        displayName: "本名",
        displayNamePlaceholder: "本名を入力してください（任意）",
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
      welcome: "進学猫へようこそ"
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
      role: "管理者",
      side: {
        dashboard: "データダッシュボード",
        users: "アカウント管理",
        students: "学生管理",
        jobs: "求人情報",
        resumes: "履歴書審査",
        reports: "AI 分析レポート",
        schools: "院校専業",
        tags: "タグ管理",
        knowledge: "ナレッジベース",
        articles: "政策記事",
        monitor: "システム監視",
        settings: "システム設定"
      }
    },
    teacher: {
      role: "就職指導教師",
      side: {
        work: "ワークベンチ",
        board: "ワークベンチボード",
        students: "学生名簿",
        service: "就職サービス",
        jobs: "求人情報",
        resumes: "履歴書審査",
        articles: "政策記事",
        schools: "大学・専攻",
        account: "メッセージとアカウント",
        destination: "私の進路",
        chat: "相談メッセージ",
        profile: "個人中心"
      }
    },
    portal: {
      title: "進学猫",
      role: "学生",
      collapse: "折りたたみ/展開",
      side: {
        brand: "スマートサービス",
        product: "進学・就職ガイド",
        study: "進学と就職",
        assess: "診断と進路",
        news: "ニュースとメッセージ",
        account: "アカウント",
        board: "個人ボード",
        schools: "学校と専攻",
        plan: "進学計画",
        jobs: "求人広場",
        resume: "履歴書",
        progress: "応募状況",
        interview: "面接とオファー",
        test: "職業診断",
        direction: "進路",
        newsCenter: "ニュース",
        consult: "相談メッセージ",
        profile: "プロフィール"
      },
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
        summary: "AI 進路設計、志望校マッチング、一括就職ガイダンスで未来へ。",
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
      footer: "© 2026 進学猫 UpCat · AI 駆動のスマート進学・就職プラットフォーム"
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
  },
  common: {
    btn: {
      upload: "アップロード", submit: "送信", save: "保存", cancel: "キャンセル", confirm: "確認",
      delete: "削除", edit: "編集", refresh: "更新", reset: "リセット", close: "閉じる",
      search: "検索", publish: "公開", archive: "アーカイブ", withdraw: "取り下げ", detail: "詳細",
      add: "追加", saveDraft: "下書き保存", savePublish: "保存して公開", ok: "OK",
      reject: "却下", pass: "承認", enable: "有効化", disable: "無効化", view: "表示",
      import: "インポート", retry: "再試行", viewAll: "すべて表示 →", more: "もっと見る →"
    },
    table: { title: "タイトル", status: "ステータス", operation: "操作", createdAt: "作成日時", category: "カテゴリ" },
    msg: {
      deleteSuccess: "削除成功", editSuccess: "編集成功", addSuccess: "追加成功",
      saveSuccess: "保存成功", publishSuccess: "公開成功", operationFail: "操作失敗",
      deleteFail: "削除失敗", saveFail: "保存失敗", confirmTitle: "確認",
      dangerTitle: "危険操作", loadFail: "読み込み失敗", required: "{field}を入力してください",
      confirmDelete: "削除しますか？この操作は取り消せません。"
    },
    tag: { enabled: "有効", disabled: "無効", system: "システム", current: "現在" },
    connector: { to: "〜" },
    empty: { noData: "データなし", noRecord: "記録なし" }
  },
  views: {
    schools: {
      back: "院校專業庫へ戻る",
      favorite: "お気に入り",
      favorited: "お気に入り済み",
      location: "中国·北京",
      majors: "募集専業 {n} 個",
      scores: "合格点 {n} 組",
      minLine: "最低再試験点 {n} ({year})",
      intro: "学校紹介",
      majorList: "募集専業",
      majorTip: "専業をクリックで右図連動",
      majorLine: "{year} 最低再試験点 {n}",
      majorCount: "全 {n} 組データ",
      scoreHistory: "歴年合格点",
      scoreSub: "{major} · {range}",
      setTarget: "進学目標に設定·{major}",
      targetSet: "進学目標に設定：{major}",
      service: "オンライン相談",
      serviceHint: "相談機能は近日公開",
      year: "年度",
      type: "類型",
      line: "再試験点",
      apply: "出願",
      admit: "合格",
      ratio: "倍率",
      remark: "備考"
    },
    portal: {
      plan: {
        title: "進学計画",
        subtitle: "大学院目標管理とAI勉強計画",
        addTarget: "目標追加",
        reach: "挑戦",
        stable: "安定",
        safe: "安全",
        cutoff: "合格線 {n}",
        gap: "差 {n}",
        generate: "計画生成",
        edit: "編集",
        aiScheme: "AI勉強計画",
        aiTip: "目標と現在のレベルから生成",
        phase1: "基礎固め",
        phase1Desc: "数学基礎 + 英語語彙・長文",
        phase2: "強化提升",
        phase2Desc: "数学题型 + 英語リーディング + 政治",
        phase3: "ラストスパート",
        phase3Desc: "過去問 + 英語作文 + 暗記 + 専業課目",
        phase4: "模擬試験",
        phase4Desc: "全真模擬 + 補強 + メンタル調整",
        checkin: "勉強打卡",
        checkinTip: "連続 {n} 日",
        scoreTrend: "模擬成績推移",
        addTargetTip: "目標校と専業を選択",
        generateMsg: "「{s}」のAI勉強計画を生成中",
        editMsg: "「{s}」の編集"
      },
      applications: {
        title: "応募進捗",
        subtitle: "全ての応募状況を追跡",
        match: "マッチ",
        latest: "最新",
        dist: "状態分布",
        timeline: "最近の動き",
        tl1: "ByteDance HR面接通知",
        tl2: "Baidu履歴閲覧",
        tl3: "Tencent不採用",
        tl4: "Meituan書類通過",
        tab: { all: "全て", submitted: "応募済", viewed: "閲覧済", screening: "書類通過", interview: "面接中", rejected: "終了" },
        st: { submitted: "応募済", viewed: "閲覧済", screening: "書類通過", interview: "面接中", rejected: "終了" }
      },
      assessment: {
        title: "職業診断",
        subtitle: "ホランド興趣画像と方向推奨",
        retake: "再診断",
        radar: "興趣レーダー",
        radarTip: "RIASEC六次元画像",
        profile: "興趣画像",
        recJob: "推奨職種",
        recMajor: "推奨専業",
        recDir: "推奨方向",
        I: "研究型 I",
        R: "現実型 R",
        C: "慣習型 C",
        A: "芸術型 A",
        S: "社会型 S",
        E: "企業型 E",
        job1: "アルゴリズム研发",
        job2: "データ分析",
        job3: "バックエンド開発",
        job4: "テスト開発",
        major1: "計算機科学",
        major2: "人工知能",
        major3: "データ科学",
        dir1: "AI方向",
        dir2: "データエンジニアリング",
        dir3: "ソフトウェア研发",
        retakeTip: "新しい職業診断を開始"
      },
      schools: {
        title: "院校専業",
        subtitle: "985/211/双一流と海外名門校、合格データで進学先を支援",
        totalLabel: "収録 {n} 校",
        subjectCount: "{n} 学科",
        favorited: "お気に入り {n} 校",
        search: "校名・キーワード検索",
        recommend: "推奨院校",
        recommendSub: "GPA・目標方向・専攻類似度で総合評価しランク付け",
        recommendTip: "競争力が基準相当で合格確率が高い",
        reach: "挑戦",
        stable: "安定",
        safe: "安全",
        recReach: "2025合格線 {n}、挑戦評価",
        recStable: "近年最低合格線 {n}、安定評価",
        recSafe: "近年最低合格線 {n}、安全評価",
        recLine: "近年最低合格線 {n}",
        recPlan: "統考枠 {n}",
        recPlanFew: "統考枠少",
        recRatio: "推免率約 {n}%",
        recLang: "語言要件 {n}",
        minLine: "{n}点（{year}最低合格線）",
        detail: "詳細",
        majorCount: "専攻 {n}",
        scoreCount: "合格線 {n} 組",
        noLine: "合格データなし",
        level: {
          all: "全て",
          l985: "985",
          l211: "211",
          doubleFirst: "双一流",
          nonDouble: "その他",
          overseas: "海外"
        },
        type: { all: "全タイプ", kaoyan: "大学院", baoyan: "推免", liuxue: "留学" },
        filter: {
          region: "地域",
          allRegion: "全地域",
          discipline: "学科",
          allDiscipline: "全学科",
          myFav: "お気に入り"
        }
      },
      board: {
        hello: "こんにちは、{name}",
        student: "さん",
        semester: "{s} · {w}",
        sGoal: "進学目標",
        sDays: "勉強日数",
        sApply: "応募数",
        sOffer: "オファー数",
        scoreTrend: "模擬成績推移",
        scoreTip: "過去8ヶ月の模試スコア",
        applyDist: "応募進捗分布",
        applyTip: "各段階の件数",
        assessRadar: "職業診断レーダー",
        radarTip: "6次元能力レーダー",
        todo: "ToDo",
        goal: "目標進捗"
      },
      interview: {
        title: "面接とオファー",
        subtitle: "面接スケジュールとオファー記録",
        online: "オンライン",
        onsite: "対面",
        confirm: "参加確認",
        feedback: "フィードバック",
        offerRecord: "オファー記録",
        deadline: "期限",
        accept: "承諾",
        reject: "辞退",
        accepted: "承諾済み",
        rejected: "辞退済み",
        tab: { all: "全て", pending: "未確認", confirmed: "確認済み", done: "フィードバック待ち", cancelled: "キャンセル" },
        st: { pending: "未確認", confirmed: "確認済み", done: "フィードバック待ち", cancelled: "キャンセル" },
        confirmedMsg: "「{c}」の面接を確認しました",
        feedbackMsg: "「{c}」の面接フィードバックを入力",
        acceptMsg: "「{c}」のオファーを承諾しました",
        rejectMsg: "「{c}」のオファーを辞退しました"
      },
      consult: {
        title: "相談メッセージ",
        subtitle: "教員・カウンセラー・卒業生と個別相談",
        search: "連絡先を検索",
        roleTeacher: "教員",
        roleCounselor: "カウンセラー",
        roleAlumni: "卒業生",
        inputPlaceholder: "メッセージを入力、Enterで送信",
        send: "送信",
        empty: "左側の会話を選択"
      },
      news: {
        title: "ニュースセンター",
        subtitle: "大学院 / 就職 / 留学ガイド",
        search: "記事を検索",
        readsUnit: "閲覧",
        hotRank: "人気ランキング",
        related: "関連記事",
        cat: { all: "全て", kaoyan: "大学院", jiuye: "就職", liuxue: "留学" }
      },
      jobs: {
        title: "求人広場",
        subtitle: "募集中 {n} 件、マッチ度順",
        search: "職種 / 企業 / スキル検索",

        apply: "応募",
        applied: "「{title}」に応募しました",
        filter: { city: "都市", allCity: "全都市" },
        sort: { match: "マッチ度順", salary: "給与最高順", newest: "新着順", hot: "人気順" },
        facets: {
          filter: "絞り込み",
          category: "職種カテゴリ",
          allCategory: "すべて",
          city: "勤務地",
          allCity: "全ての都市",
          salary: "月給範囲",
          salaryAny: "給与指定なし",
          type: "雇用形態",
          typeAny: "すべて",
          totalTitle: "募集中 {n} 件"
        },
        daysLeft: "残り{n}日",
        cat: { all: "全て", backend: "バックエンド", frontend: "フロントエンド", algo: "アルゴリズム", data: "データ", test: "テスト", devops: "DevOps", pm: "プロダクト" },
        match: { high: "高マッチ", mid: "中マッチ", low: "要改善" },
        detail: {
          back: "求人広場へ戻る",
          favorited: "お気に入り済み",
          favorite: "お気に入り",
          applied: "応募済み",
          hire: "募集{n}名",
          desc: "職務内容",
          work: "業務内容",
          require: "応募資格",
          skillRequire: "スキル要件",
          process: "採用プロセス",
          growth: "協働と成長",
          matchTitle: "マッチ度",
          matchHigh: "マッチ度高、推奨",
          scoreUnit: "点",
          skillHit: "スキル一致",
          majorMatch: "専門一致",
          holland: "ホランド",
          mySkills: "所持スキル",
          companyIntro: "会社概要",
          otherJobs: "同社の他の求人",
          noSkill: "スキルデータなし"
        }
      },
      jobBoard: {
        summary: "求人概要",
        salary: "給与",
        degree: "学歴",
        type: "雇用形態",
        location: "勤務地",
        category: "職種分類",
        skills: "スキル要件",
        deadline: "応募締切",
        publishedAt: "掲載日",
        longTerm: "随時募集",
        any: "不問",
        apply: "応募",
        applyHint: "応募機能は履歴書モジュールと同時に公開されます",
        viewDetail: "詳細を見る",
        empty: "条件に合う求人がありません",
        notFound: "求人が存在しないか、掲載終了しました",
        noDesc: "職務内容は未登録です",
        noSkills: "スキル要件は未登録です"
      },
      resume: {
        title: "履歴書",
        subtitle: "{n} 件の履歴書",
        upload: "ファイルアップロード",
        create: "オンライン編集",
        intent: "志望先",
        intentLabel: "志望",
        basic: "基本情報",
        name: "氏名",
        phone: "電話",
        email: "メール",
        edu: "学歴",
        practice: "実践経験",
        project: "プロジェクト",
        skills: "スキル",
        order: "項目順序",
        up: "上へ",
        down: "下へ",
        uploadTip: "PDF / Word 履歴書を選択",
        createTip: "オンラインで新規作成",
        status: { approved: "承認済み", pending: "審査中" },
        src: { edit: "オンライン編集", upload: "ファイルアップロード" }
      }
    },
    teacher: {
      board: {
        title: "ワークベンチボード",
        subtitle: "担当学生の進路構成・業界流向・進学層次・投递ペースの総覧",
        grade: "学年",
        class: "クラス",
        allClass: "全クラス",
        cover: "{n} 名の学生をカバー",
        stats: {
          cover: "カバー学生",
          logged: "進路登録済み",
          interview: "面接進行中",
          offer: "内定承諾済み"
        },
        destination: {
          title: "卒業進路分布",
          tip: "就職 / 進学 / 未定の割合",
          employRate: "就職率 {r}",
          studyRate: "進学率 {r}"
        },
        industry: {
          title: "就職業界分布",
          tip: "就職進路を職種別に集計",
          signed: "契約 {n} 人"
        },
        schoolLevel: {
          title: "進学院校層次",
          tip: "合格進路を院校層次 × 年度で積み上げ",
          study: "進学 {n} 人"
        },
        trend: {
          title: "月別投递推移",
          tip: "期間内の学生の投递ペース",
          total: "累計 {n} 回",
          peak: "ピーク {m}：{n} 回"
        }
      },
      jobs: {
        title: "求人情報",
        subtitle: "本学が発信した求人を管理",
        publish: "新規求人",
        search: "職種/企業を検索",
        city: "都市",
        allCity: "全都市",
        t: { position: "職種", company: "企業", city: "都市", salary: "給与", edu: "学歴", status: "状態" },
        open: "募集中",
        closed: "終了",
        require: "応募要件",
        duty: "業務内容",
        edit: "編集",
        close: "終了",
        reopen: "再公開",
        publishTip: "新規求人フォームを開く",
        editMsg: "求人を編集：{p}",
        reopened: "求人を再公開しました",
        closedMsg: "求人を終了しました"
      },
      resumes: {
        title: "履歴書審査",
        subtitle: "学生の履歴書を審査し、推薦可否を判定",
        edu: "学歴",
        intern: "インターン",
        project: "プロジェクト",
        approve: "承認",
        reject: "差戻し",
        st: { approved: "承認済み", rejected: "差戻し", pending: "審査中" },
        approvedMsg: "{n} さんの履歴書を承認しました",
        rejectedMsg: "{n} さんの履歴書を差戻しました"
      },
      articles: {
        title: "政策記事",
        subtitle: "就職政策・進学ガイド・留学記事を発信",
        create: "新規記事",
        allStatus: "全状態",
        st: { published: "公開済み", draft: "下書き", offline: "非公開" },
        search: "記事タイトルを検索",
        t: { title: "タイトル", category: "分類", reads: "閲覧", status: "状態", time: "公開日", op: "操作" },
        edit: "編集",
        preview: "プレビュー",
        cat: { all: "全て", policy: "政策", career: "就職", abroad: "留学" },
        createTip: "新規記事エディタを開く",
        editMsg: "記事を編集：{t}",
        previewMsg: "記事をプレビュー：{t}"
      },
      chat: {
        title: "相談メッセージ",
        subtitle: "学生と一対一で就職相談を行う",
        search: "学生名を検索",
        inputPlaceholder: "メッセージを入力…",
        send: "送信",
        studentInfo: "学生情報",
        name: "氏名",
        grade: "学年",
        major: "専業",
        suggestion: "アドバイス",
        roleStudent: "学生"
      },
      students: {
        title: "学生名簿",
        subtitle: "担当学生の進路登録と応募目標を確認",
        total: "総数",
        confirmed: "登録済み",
        unregistered: "未登録",
        search: "氏名/専業を検索",
        allStatus: "全状態",
        t: { name: "氏名", grade: "学年", major: "専業", gpa: "GPA", destination: "進路", target: "目標", status: "状態" }
      },
      destination: {
        title: "私の進路",
        subtitle: "卒業進路を登録し、学部集計に反映",
        register: "進路登録",
        type: "進路区分",
        typeJob: "就職",
        typeStudy: "進学",
        company: "契約企業",
        companyPh: "企業名を入力",
        position: "職種",
        positionPh: "職種を入力",
        salary: "給与",
        salaryPh: "例：15k×14",
        school: "合格校",
        schoolPh: "合格校を入力",
        major: "合格専攻",
        majorPh: "合格専攻を入力",
        mode: "入学方式",
        kaoyan: "受験",
        baoyan: "推薦",
        submit: "提出",
        current: "現在の登録",
        clear: "クリア",
        empty: "未登録",
        validate: "全項目を入力してください",
        submitted: "進路を登録しました"
      },
      profile: {
        title: "個人中心",
        subtitle: "基本情報とパスワードを管理",
        basic: "基本情報",
        name: "氏名",
        email: "メール",
        phone: "電話",
        gender: "性別",
        male: "男性",
        female: "女性",
        age: "年齢",
        bio: "自己紹介",
        save: "保存",
        security: "パスワード変更",
        oldPwd: "旧パスワード",
        newPwd: "新パスワード",
        confirmPwd: "確認パスワード",
        update: "更新",
        saved: "基本情報を保存しました",
        pwdValidate: "パスワードを全て入力してください",
        pwdMismatch: "パスワードが一致しません",
        pwdUpdated: "パスワードを更新しました"
      }
    },
    admin: {
      documents: {
        title: "文書管理", upload: "文書アップロード", audit: "審査", publish: "公開", archive: "アーカイブ",
        searchPlaceholder: "文書タイトルを入力", statusFilter: "ステータス絞込", categoryFilter: "カテゴリ絞込",
        table: { title: "タイトル", category: "カテゴリ", publisher: "発行元", scope: "学校/キャンパス", version: "バージョン", status: "ステータス", effectiveDate: "発効日", operation: "操作" },
        dialog: { audit: "文書審査", upload: "文書アップロード" },
        form: { file: "ファイル選択", title: "タイトル", category: "カテゴリ", publisher: "発行元", scope: "適用範囲", version: "バージョン", effectiveDate: "発効日", auditRemark: "審査意見", clickSelect: "クリックして選択" },
        placeholder: { title: "文書タイトルを入力", category: "カテゴリを選択", publisher: "発行元を入力", scope: "例：全学 / XXキャンパス", version: "例：v1.0", effectiveDate: "発効日を選択", auditRemark: "審査意見を入力" },
        tip: { fileLimit: "PDF / DOC / DOCX対応、1ファイル50MBまで", onlyOne: "1ファイルのみアップロード可能", preview: "文書プレビュー", selectFile: "アップロードファイルを選択" },
        msg: {
          confirmAudit: "この文書の�査を{action}しますか？", auditPassed: "審査承認", auditRejected: "審査却下、下書きに戻りました",
          confirmPublish: "文書「{title}」を公開しますか？", publishSuccess: "公開成功",
          confirmArchive: "文書「{title}」をアーカイブしますか？", archiveSuccess: "アーカイブ成功",
          confirmDelete: "文書「{title}」を削除しますか？この操作は取り消せません。", deleteSuccess: "削除成功",
          confirmUpload: "アップロードを送信しますか？", uploadSuccess: "アップロード成功、審査待ち",
          reqTitle: "タイトルを入力してください", reqCategory: "カテゴリを選択してください", reqPublisher: "発行元を入力してください", reqScope: "適用範囲を入力してください", reqVersion: "バージョンを入力してください", reqEffectiveDate: "発効日を選択してください"
        }
      },
      announcement: {
        title: "公告管理", add: "公告追加",
        searchPlaceholder: "公告タイトル", statusFilter: "ステータス絞込",
        table: { title: "タイトル", publisher: "発行元", status: "ステータス", publishTime: "公開日時", validPeriod: "有効期間", operation: "操作" },
        dialog: { edit: "公告編集", add: "公告追加" },
        form: { title: "タイトル", publisher: "発行元", scope: "適用範囲", content: "本文", publishTime: "公開日時", effectiveTime: "発効日時", expireTime: "失効日時" },
        placeholder: { title: "公告タイトルを入力", publisher: "発行元を入力", scope: "例：全学 / XXキャンパス", content: "公告本文を入力", publishTime: "公開日時を選択", effectiveStart: "発効開始", expireTime: "失効日時" },
        msg: {
          reqTitle: "タイトルを入力してください", reqPublisher: "発行元を入力してください", reqScope: "適用範囲を入力してください", reqContent: "本文を入力してください", reqEffective: "発効日時を選択してください", reqExpire: "失効日時を選択してください",
          confirmPublishSave: "保存して公開しますか？適用範囲のユーザーに表示されます。", confirmDraftSave: "下書きとして保存しますか？", publishConfirm: "公開確認",
          editSuccess: "編集成功", addSuccess: "追加成功",
          confirmPublish: "公告「{title}」を公開しますか？適用範囲のユーザーに表示されます。", publishSuccess: "公開成功",
          confirmWithdraw: "公告「{title}」を取り下げますか？ユーザーに表示されなくなります。", withdrawConfirm: "取り下げ確認", withdrawSuccess: "取り下げ成功",
          confirmDelete: "公告「{title}」を削除しますか？この操作は取り消せません。", deleteSuccess: "削除成功"
        }
      },
      repair: {
        title: "報修管理", statusFilter: "ステータス", categoryFilter: "カテゴリ",
        dateFrom: "提出開始日", dateTo: "提出終了日",
        table: { ticketNo: "工单番号", category: "カテゴリ", location: "場所", status: "ステータス", createdAt: "提出日時", operation: "操作" },
        btn: { accept: "受付", startProcess: "処理開始", requestConfirm: "確認依頼", reject: "差戻し", confirmReject: "差戻し確認" },
        dialog: { reject: "工单差戻し", detail: "工单詳細" },
        form: { ticketNo: "工单番号", rejectReason: "差戻し理由", status: "ステータス", category: "カテゴリ", location: "場所", createdAt: "提出日時", updatedAt: "更新日時", description: "問題描述" },
        placeholder: { rejectReason: "差戻し理由を入力してください（必須）" },
        label: { flowHistory: "流転履歴", statusChange: "ステータス変更：【{action}】", noFlow: "流転記録なし" },
        msg: {
          accept: "受付", startProcess: "処理開始", requestConfirm: "学生確認依頼",
          confirmAction: "工单{ticketNo}に【{action}】を実行しますか？", actionConfirm: "操作確認",
          actionSuccess: "{action}成功", reqRejectReason: "差戻し理由を入力してください", rejected: "差戻し済み"
        }
      },
      user: {
        title: "アカウント管理", add: "ユーザー追加",
        searchPlaceholder: "ユーザー名/表示名/学籍番号", roleFilter: "ロール絞込",
        table: { username: "ユーザー名", displayName: "表示名", studentNo: "学籍番号", role: "ロール", school: "学校", campus: "キャンパス", status: "ステータス", createdAt: "作成日時", operation: "操作" },
        dialog: { edit: "ユーザー編集", add: "ユーザー追加" },
        form: { username: "ユーザー名", displayName: "表示名", studentNo: "学籍番号", role: "ロール", school: "学校", campus: "キャンパス", password: "パスワード" },
        placeholder: { username: "ログインユーザー名", displayName: "実名", studentNo: "学生のみ入力", school: "学校を選択（空欄なら未関連）", passwordEdit: "空欄なら変更なし", passwordAdd: "必須" },
        msg: {
          reqUsername: "ユーザー名を入力してください", reqDisplayName: "表示名を入力してください", reqRole: "ロールを少なくとも1つ選択してください",
          confirmEdit: "ユーザー{username}の編集を確認しますか？", editConfirm: "編集確認", editSuccess: "編集成功",
          confirmAdd: "ユーザー{username}を追加しますか？", addConfirm: "追加確認", addSuccess: "追加成功",
          confirmToggle: "アカウント{username}を{action}しますか？", accountStatus: "アカウントステータス", toggleSuccess: "{action}成功",
          confirmDelete: "アカウント{username}（{displayName}）を削除しますか？この操作は取り消せず、監査ログに記録されます。", deleteSuccess: "削除成功"
        }
      },
      workflow: {
        title: "事項テンプレート", add: "テンプレート追加",
        searchPlaceholder: "事項名称", statusFilter: "ステータス絞込",
        table: { name: "事項名称", code: "事項コード", department: "担当部門", cycle: "処理周期", materialCount: "材料数", status: "ステータス", operation: "操作" },
        dialog: { edit: "テンプレート編集", add: "テンプレート追加" },
        form: { name: "事項名称", code: "事項コード", department: "担当部門", cycle: "処理周期", process: "処理フロー", materials: "必要材料" },
        placeholder: { name: "例：休暇申請", department: "例：教務部", cycle: "例：3営業日", process: "1行1ステップ", materials: "1行1材料" },
        msg: {
          reqName: "事項名称を入力してください", reqCode: "事項コードを入力してください", reqDepartment: "担当部門を入力してください",
          editSuccess: "編集成功", addSuccess: "追加成功",
          confirmPublish: "事項「{name}」を公開しますか？", publishConfirm: "公開確認", publishSuccess: "公開成功",
          confirmWithdraw: "事項「{name}」を取り下げますか？", withdrawConfirm: "取り下げ確認", withdrawSuccess: "取り下げ成功",
          confirmDelete: "事項「{name}」を削除しますか？", deleteSuccess: "削除成功"
        }
      },
      semester: {
        title: "学期設定", add: "学期追加",
        table: { name: "学期名称", code: "学期コード", period: "期間", isCurrent: "現在学期", sections: "節次設定", status: "ステータス", operation: "操作" },
        btn: { setCurrent: "現在に設定", addSection: "節次追加" },
        dialog: { edit: "学期編集", add: "学期追加" },
        form: { name: "学期名称", code: "学期コード", startDate: "開始日", endDate: "終了日", sectionTime: "節次時間" },
        placeholder: { name: "例：2026秋季学期", code: "例：2026-2", start: "開始", end: "終了" },
        label: { section: "第{n}節" },
        msg: {
          reqName: "学期名称を入力してください", reqCode: "学期コードを入力してください", reqStartDate: "開始日を選択してください", reqEndDate: "終了日を選択してください",
          editSuccess: "編集成功", addSuccess: "追加成功",
          confirmSetCurrent: "{name}を現在学期に設定しますか？", setCurrentTitle: "現在学期設定", setCurrentSuccess: "設定成功"
        }
      },
      course: {
        title: "课程管理", import: "インポート", add: "课程追加",
        termFilter: "学期絞込", searchPlaceholder: "课程コード/课程名",
        table: { code: "课程コード", name: "课程名", teacher: "教師", term: "学期", studentCount: "学生数", operation: "操作" },
        dialog: { edit: "课程編集", add: "课程追加", detail: "课程詳細", importResult: "インポート結果" },
        form: { code: "课程コード", name: "课程名称", teacher: "担当教師", term: "学期", weekday: "曜日", sectionRange: "節次範囲", weekRange: "週次範囲", weekType: "週種別", classroom: "教室", studentCount: "学生数" },
        placeholder: { code: "例：CS101", name: "课程名を入力", teacher: "教師名を入力", term: "学期を選択", weekday: "曜日を選択", section: "例：1-2", week: "例：1-16", classroom: "例：A館301" },
        radio: { every: "全週", odd: "奇数週", even: "偶数週" },
        msg: {
          reqCode: "课程コードを入力してください", reqName: "课程名を入力してください", reqTeacher: "教師名を入力してください", reqTerm: "学期を選択してください", reqWeekday: "曜日を選択してください", reqSection: "節次範囲を入力してください", reqWeek: "週次範囲を入力してください", reqClassroom: "教室を入力してください",
          confirmSave: "课程情報を保存しますか？", editSuccess: "編集成功", addSuccess: "追加成功",
          confirmDelete: "课程「{name}」を削除しますか？", deleteSuccess: "削除成功",
          confirmImport: "ファイル「{name}」をインポートしますか？", importSuccess: "インポート完了",
          importResult: "成功{success}件、失敗{fail}件", importFailDetail: "失敗行の詳細",
          table: { row: "行番号", reason: "失敗理由" }
        }
      },
      agent: {
        title: "Agent設定",
        tab: { model: "モデル設定", prompt: "Prompt設定", tools: "ツール白名单" },
        form: { modelName: "モデル名", provider: "Provider", apiUrl: "APIアドレス", apiKey: "APIキー", temperature: "温度", maxToken: "最大Token数", retrievalCount: "検索数", retrievalThreshold: "検索閾値", version: "バージョン", content: "プロンプト内容" },
        placeholder: { modelName: "例：gpt-4 / qwen-max", provider: "プロバイダーを選択", apiKey: "APIキーを入力", version: "例：v1.3", content: "システムプロンプトを入力", selectVersion: "バージョンを選択", searchTool: "ツールを検索" },
        provider: { aliyun: "Aliyun Tongyi", zhipu: "Zhipu AI", local: "ローカル" },
        btn: { save: "設定保存", reset: "リセット", newVersion: "新バージョン", savePrompt: "プロンプト保存" },
        label: { versionLabel: "システムプロンプトバージョン：" },
        table: { name: "ツール名", type: "種別", desc: "説明", enabled: "有効状態" },
        msg: {
          reqModelName: "モデル名を入力してください", reqProvider: "プロバイダーを選択してください", reqApiUrl: "APIアドレスを入力してください", reqApiKey: "APIキーを入力してください",
          confirmSave: "モデル設定を保存しますか？", saveSuccess: "モデル設定を保存しました",
          reqContent: "プロンプト内容を入力してください", reqVersion: "バージョンを入力してください", confirmSavePrompt: "プロンプト設定を保存しますか？", savePromptSuccess: "プロンプトを保存しました",
          confirmToggle: "ツール「{name}」を{action}しますか？", toggleSuccess: "{action}済み"
        }
      },
      evaluation: {
        title: "AI評価",
        tab: { cases: "評価ケース", run: "評価実行", stats: "統計結果" },
        btn: { add: "ケース追加", start: "評価開始" },
        table: { id: "ケースID", question: "質問", expectedSource: "期待出典", expectedBehavior: "期待動作", operation: "操作", actualAnswer: "実際回答", actualSource: "実際出典", refValid: "引用有効", status: "ステータス", cost: "所要(ms)" },
        tag: { valid: "有効", invalid: "無効", pass: "合格" },
        scope: { all: "全ケース", reject: "拒答のみ", answer: "回答のみ" },
        label: { lastRun: "前回実行：", noResult: "結果なし。評価開始をクリックしてください。", total: "総ケース数", passCount: "合格数", failCount: "失敗数", passRate: "合格率", refAccuracy: "引用正確率", rejectAccuracy: "拒答正確率", relevance: "回答関連性", satisfaction: "満足度" },
        dialog: { edit: "ケース編集", add: "ケース追加" },
        form: { question: "質問", expectedSource: "期待出典", expectedBehavior: "期待動作" },
        placeholder: { question: "評価質問を入力", expectedSource: "例：学生手帳#12 / 拒答", behavior: "期待動作を選択" },
        behavior: { answer: "通常回答", reject: "拒答", transfer: "人工転送" },
        msg: {
          reqQuestion: "質問を入力してください", reqSource: "期待出典を入力してください", reqBehavior: "期待動作を選択してください",
          editSuccess: "編集成功", addSuccess: "追加成功",
          confirmDelete: "ケース#{id}を削除しますか？", deleteSuccess: "削除成功",
          confirmRun: "【{scope}】の評価を開始しますか？", runSuccess: "評価完了"
        }
      },
      knowledge: {
        title: "ナレッジベース",
        tab: { tasks: "入库タスク", search: "検索テスト", chunks: "ナレッジ片段" },
        table: { docName: "文書名", status: "ステータス", progress: "進捗", error: "エラー", operation: "操作", content: "片段内容", source: "出典文書", score: "類似度スコア", page: "ページ", titlePath: "タイトルパス", clauseNo: "条項番号", summary: "内容摘要" },
        btn: { retry: "再試行", search: "検索" },
        placeholder: { searchQuestion: "検索質問を入力", searchChunk: "片段を検索" },
        label: { noResult: "検索結果なし" },
        msg: {
          confirmRetry: "「{name}」を再入库しますか？", retrySuccess: "再入库タスクを送信しました", reqQuestion: "検索質問を入力してください"
        }
      },
      dashboard: {
        title: "データダッシュボード",
        subtitle: "全校の進学就職グローバルボード",
        updated: "更新 {time}",
        refresh: "更新",
        stats: {
          userScale: "ユーザー規模",
          totalUser: "総ユーザー",
          student: "学生",
          teacher: "教師",
          destination: "進路登録",
          logged: "登録済",
          employ: "就職",
          study: "進学",
          pending: "未登録",
          usage: "プラットフォーム利用",
          totalRun: "累計実行",
          recent7d: "直近7日",
          ratio: "進路比率",
          employRate: "就職率",
          studyRate: "進学率"
        },
        trend: { title: "進学と就職の月次推移", tip: "月次の就職・進学登録数" },
        pie: { title: "全校の進路分布", tip: "登録済学生の進路比率", pending: "未登録 {n} 人" },
        schoolRank: { title: "人気目標院校 Top10", tip: "出願/合格者数順", total: "計 {n} 校" },
        jobRank: { title: "人気職種 Top10", tip: "出願回数順", total: "計 {n} 種" }
      },
      knowledgeManage: {
        title: "ナレッジベース管理",
        subtitle: "アシスタントの RAG 用コーパス：アップロード後に自動で解析・分割・登録し、公開すると検索対象になります",
        add: "コーパスを追加",
        empty: "コーパスがありません。まずファイルをアップロードしてください",
        stats: {
          doc: "文書",
          published: "公開済み",
          chunk: "断片",
          vectorized: "ベクトル化済み"
        },
        filter: {
          status: "すべての状態",
          search: "タイトル / 文書番号 / 発行部署で検索"
        },
        cat: {
          all: "すべて",
          general: "総合",
          resume: "履歴書",
          employ: "就職政策",
          postgrad: "大学院入試",
          interview: "面接対策",
          abroad: "留学"
        },
        status: {
          uploaded: "待機中",
          processing: "処理中",
          pending_review: "公開待ち",
          published: "公開済み",
          failed: "失敗",
          archived: "アーカイブ"
        },
        source: {
          upload: "アップロード",
          article: "記事同期"
        },
        table: {
          doc: "文書",
          category: "分類",
          source: "ソース",
          words: "文字数",
          chunks: "断片",
          status: "状態",
          operation: "操作"
        },
        op: {
          chunks: "断片",
          publish: "公開",
          archive: "アーカイブ",
          more: "その他",
          edit: "編集",
          reprocess: "再登録",
          delete: "削除",
          published: "公開しました。学生側で検索できます",
          archived: "アーカイブしました",
          requeued: "再登録をキューに追加しました",
          deleted: "削除しました"
        },
        confirm: {
          delete: "断片とファイルもすべて削除され、元に戻せません。削除しますか？",
          archive: "アーカイブすると学生側の検索対象から外れます。続行しますか？"
        },
        distribution: {
          title: "コーパス分布",
          total: "全 {n} 件"
        },
        vector: {
          title: "検索モード",
          ready: "ベクトル検索",
          keyword: "キーワード検索",
          readyTip: "{n} 件の断片にベクトルがあり、コサイン類似度で並べ替えます",
          keywordTip: "ベクトル未生成のため、キーワード一致で検索します",
          noKey: "Embedding サービスが未設定です。設定後に「再登録」でベクトルを補えます",
          model: "モデル"
        },
        test: {
          title: "検索テスト",
          tip: "学生が聞きそうな質問で、RAG が召回する断片を確認します",
          placeholder: "例：面接でプロジェクトの難所を聞かれたら？",
          btn: "テスト",
          mode: {
            vector: "ベクトル",
            keyword: "キーワード"
          },
          took: "{ms}ms",
          empty: "一致する断片がありません。質問を変えるかコーパスを追加してください",
          includeDraft: "未公開を含む"
        },
        upload: {
          title: "コーパスを追加",
          file: "ファイル",
          drag: "ファイルをドロップ、またはクリックして選択",
          tip: "txt / md、{size} まで（PDF 解析は未対応）",
          docTitle: "タイトル",
          category: "分類",
          authority: "発行部署",
          docNo: "文書番号",
          version: "版",
          range: "有効期間",
          from: "開始日",
          to: "終了日",
          submit: "登録する",
          cancel: "キャンセル",
          required: "タイトルと発行部署は必須です",
          needFile: "ファイルを選択してください",
          success: "アップロードしました。バックグラウンドで処理中です"
        },
        edit: {
          title: "文書情報を編集",
          submit: "保存",
          success: "保存しました"
        },
        chunkDrawer: {
          title: "文書の断片",
          tip: "全 {n} 件（見出し・条項の境界で分割）",
          embedded: "ベクトル化済み",
          notEmbedded: "未ベクトル化",
          empty: "この文書に断片はありません"
        },
        job: {
          stage: {
            parsing: "解析中",
            chunking: "分割中",
            embedding: "ベクトル化中",
            finalizing: "書き込み中"
          }
        }
      },
      settings: {
        title: "システム設定",
        subtitle: "インフラとランタイム設定",
        service: { title: "サービス状態", desc: "接続性とリソース", tip: "Redis、AIエンジン、DBの接続性をプローブ", refresh: "更新", ok: "正常", loading: "プローブ中", jvmUsed: "JVM使用メモリ", jvmFree: "JVM空きメモリ", jvmTotal: "JVM総メモリ", users: "登録ユーザー", storage: "ファイルストレージ" },
        cache: { title: "キャッシュ管理", desc: "業務キャッシュドメイン", tip: "キャッシュドメインの確認とクリア", clear: "クリア" },
        info: { title: "システム情報", desc: "アーキテクチャとデモアカウント", tip: "システムバージョンと環境情報", version: "バージョン", env: "環境", rust: "Rustバージョン", db: "データベース", demoAccounts: "デモアカウント", demoPassword: "デモパスワード" }
      },
      monitor: {
        title: "実行監視",
        subtitle: "マルチエージェント実行記録とリプレイ",
        refresh: "更新",
        runList: "エージェント実行記録",
        records: "件",
        topology: "エージェントトポロジー",
        nodePath: "ノードパス",
        detail: "実行詳細",
        runId: "実行ID",
        input: "入力",
        result: "結果",
        timeline: "イベントタイムライン",
        timelineTip: "{n}件の主要イベント"
      },
      articles: {
        title: "政策記事",
        subtitle: "就業・考研・留学・指導記事を公開",
        publish: "記事公開",
        stats: { published: "公開済", reads: "累計閲覧" },
        filter: { status: "全状態", allStatus: "全て", search: "タイトル/概要を検索" },
        status: { published: "公開済", draft: "下書き", offline: "非公開" },
        cat: { all: "全て", employ: "就業政策", postgrad: "考研政策", abroad: "留学情報", guide: "指導記事" },
        table: { cover: "表紙", article: "記事", category: "分類", author: "作成者", reads: "閲覧数", status: "状態", publishTime: "公開日時", operation: "操作" },
        op: { edit: "編集", preview: "プレビュー", more: "その他" }
      }
    },
    repair: {
      title: "報修",
      tab: { submit: "報修提出", mine: "私の報修" },
      form: { category: "報修カテゴリ", campus: "キャンパス", building: "棟", room: "部屋番号", location: "場所詳細", description: "問題描述", attachment: "添付" },
      placeholder: { category: "カテゴリを選択", campus: "キャンパスを選択", building: "例：5号寮", room: "例：302", location: "例：トイレ、ベランダ", description: "故障状況を詳細に記入してください" },
      btn: { selectImage: "画像選択", submit: "報修提出", reset: "リセット", confirmComplete: "完了確認" },
      tip: { attachment: "故障現場の写真を最大3枚までアップロード可能（backend接続後に有効）" },
      table: { ticketNo: "工单番号", category: "カテゴリ", location: "場所", status: "ステータス", createdAt: "提出日時", operation: "操作" },
      dialog: { detail: "工单詳細" },
      detailForm: { ticketNo: "工单番号", category: "カテゴリ", building: "棟", room: "部屋", location: "場所詳細", description: "問題描述", status: "ステータス", createdAt: "提出日時" },
      label: { flowHistory: "流転履歴", noFlow: "流転記録なし" },
      msg: {
        reqCategory: "カテゴリを選択してください", reqCampus: "キャンパスを選択してください", reqBuilding: "棟を入力してください", reqRoom: "部屋番号を入力してください", reqDescription: "問題を記入してください",
        loadCategoryFail: "カテゴリの読み込みに失敗、backendサービスを確認してください",
        confirmSubmit: "報修工单を提出しますか？", submitConfirm: "提出確認", submitSuccess: "報修提出成功", submitFail: "提出失敗、後で再試行してください",
        loadFlowFail: "流転履歴の読み込みに失敗",
        confirmCancel: "工单{ticketNo}をキャンセルしますか？", cancelTitle: "工单キャンセル", cancelSuccess: "キャンセル済み", cancelFail: "キャンセル失敗",
        confirmComplete: "修繕完了を確認しますか？", completeTitle: "完了確認", completeSuccess: "完了確認済み", completeFail: "確認失敗"
      }
    },
    mine: {
      title: "私の申請",
      table: { index: "番号", type: "種別", title: "タイトル", status: "ステータス", createdAt: "提出日時", operation: "操作" },
      btn: { viewDetail: "詳細表示" },
      empty: "申請記録なし",
      dialog: { detail: "申請詳細" },
      form: { applyNo: "申請番号", type: "種別", title: "タイトル", status: "ステータス", createdAt: "提出日時", content: "申請内容" },
      label: { flowHistory: "処理履歴", operator: "操作者：" },
      statusFilter: { all: "全て" },
      msg: { loadListFail: "申請リストの読み込みに失敗", loadDetailFail: "詳細の読み込みに失敗" }
    },
    home: {
      welcome: "おかえりなさい、", student: "さん",
      card: { schedule: "今日の時間割", todo: "マイTo-Do", repair: "報修概要", notice: "キャンパス通知" },
      empty: { noClass: "今日は授業なし", noNotice: "通知なし" },
      todo: { uncompleted: "未完了リスト", pendingConfirm: "確認待ち工单" },
      repair: { pending: "受付待ち", processing: "処理中", pendingConfirm: "確認待ち" },
      quick: { ai: "AI相談", schedule: "時間割", repair: "報修", hall: "サービスホール" },
      label: { section: "第{start}-{end}節" },
      msg: { loadFail: "ホームデータの読み込みに失敗" }
    },
    profile: {
      label: { studentNo: "学籍番号：" },
      tab: { basic: "基本資料", courses: "私の课程", tickets: "私の工单", chats: "対話履歴", feedback: "フィードバック" },
      form: { nickname: "ニックネーム" },
      placeholder: { nickname: "ニックネームを入力" },
      table: {
        course: { index: "番号", name: "课程名", teacher: "担当教師", credit: "単位", location: "場所", time: "時間" },
        ticket: { ticketNo: "工单番号", title: "タイトル", type: "種別", status: "ステータス", createdAt: "作成日時" },
        chat: { index: "番号", topic: "会話テーマ", msgCount: "メッセージ数", lastTime: "最近日時" },
        feedback: { index: "番号", question: "質問", rating: "評価", remark: "備考", time: "日時" }
      },
      empty: { noCourse: "课程なし", noTicket: "工单なし", noChat: "対話記録なし", noFeedback: "フィードバック記録なし" },
      msg: { reqNickname: "ニックネームを入力してください", loadFail: "資料の読み込みに失敗", loadDataFail: "データの読み込みに失敗", saveSuccess: "保存成功", saveFail: "保存失敗" }
    },
    regulation: {
      title: "制度文書庫",
      placeholder: "キーワードで制度文書を検索",
      table: { title: "タイトル", publisher: "発行元", version: "バージョン", effectiveDate: "発効日", status: "ステータス", operation: "操作" },
      btn: { viewOriginal: "原文表示", askAi: "AIに質問" },
      empty: "制度文書なし",
      dialog: { detail: "制度文書詳細" },
      label: { basicInfo: "基本情報", contentPreview: "内容プレビュー", relatedClauses: "関連条項" },
      form: { title: "タイトル", publisher: "発行元", docNo: "文書番号", version: "バージョン", effectiveDate: "発効日" },
      category: { all: "全て", studentStatus: "学籍管理", exam: "試験管理", scholarship: "奨学金", dorm: "寮管理", leave: "休暇制度", graduation: "卒業関連" },
      statusText: { effective: "有効", repealed: "廃止", draft: "下書き" },
      msg: { loadFail: "制度文書の読み込みに失敗", loadDetailFail: "詳細の読み込みに失敗", askPrefix: "「{title}」に関する質問：" }
    },
    notice: {
      title: "通知公告",
      placeholder: { title: "公告タイトルで検索", publisher: "発行元", status: "有効ステータス" },
      statusOption: { valid: "有効", expired: "失効", draft: "下書き" },
      table: { title: "タイトル", publisher: "発行元", publishTime: "公開日時", validPeriod: "有効期間", status: "ステータス", operation: "操作" },
      btn: { view: "表示" },
      empty: "公告なし",
      dialog: { detail: "公告詳細" },
      label: { publishedAt: "公開", validUntil: "有効期限", read: "既読" },
      msg: { loadListFail: "公告リストの読み込みに失敗", loadDetailFail: "詳細の読み込みに失敗" }
    },
    apply: {
      result: { success: "申請提出成功", applyNo: "申請番号：", estimatedTime: "予想処理時間：" },
      btn: { viewProgress: "進捗表示", continue: "継続", selectFile: "ファイル選択", submit: "申請提出" },
      breadcrumb: { hall: "サービスホール", current: "現在事項" },
      card: { instruction: "事項説明", form: "申請フォーム" },
      tab: { intro: "事項簡介", process: "処理フロー", materials: "必要材料", notice: "注意事項" },
      placeholder: { date: "日付を選択", start: "開始日", end: "終了日", select: "選択してください", fileTip: "ファイルアップロード対応" },
      faq: "よくある質問", steps: "処理進捗"
    },
    ai: {
      btn: { clear: "メッセージクリア", submit: "送信" },
      dialog: { feedback: "フィードバック理由" },
      placeholder: { feedback: "改善点をお聞かせください" },
      msg: { sources: "引用出典 ({count})", page: "第{page}ページ", thinking: "AI考え中...", welcome: "AI相談員との対話を開始", like: "いいね", dislike: "よくない" },
      session: { title: "会話リスト", new: "新規対話", count: "メッセージ", empty: "会話なし", clear: "対話クリア" },
      studio: {
        name: "進学・就職エージェント",
        en: "CampusPilot Agent",
        newChat: "新しい会話",
        back: "コンソールに戻る",
        role: "学生",
        route: "5ノード協調 · supervisor 経路",
        idle: "待機",
        busy: "回答中",
        lead: "複数のエージェントが学校・求人・ナレッジを検索し、実行できる結論を返します。",
        placeholder: "進学や就職の質問を書いてください。検索してから回答します...",
        sendHint: "Enter で送信 · Shift+Enter で改行",
        send: "送信",
        notice: "検索結果にもとづく生成文です。重要な情報は確認してください。",
        count: "{n} 件",
        prompts: [
          "狙える 211 大学の情報系を分析して",
          "自分に合う募集中の職を見て",
          "2026 年の大学院入試登録の新しい方針は",
          "大学院受験の学習計画を作って"
        ],
        tags: ["偏差値", "募集職", "政策検索", "学習計画"],
        history: [
          "履歴書の解析に失敗したときの対処",
          "進学目標と今週の授業を比べて",
          "複数の内定を受け取ったときの確認",
          "バックエンド校内求人と技能差",
          "面接前のプロジェクト振り返り"
        ],
        when: ["20分前", "0日前", "1日前", "2日前", "3日前"]
      }
    },
    todo: {
      tab: { today: "今日のTo-Do", week: "今週のTo-Do", done: "完了済み" },
      title: "To-Doリスト", add: "To-Do追加", empty: "To-Doなし",
      collapse: { affairs: "事項リスト", manual: "手動追加" },
      table: { title: "タイトル", source: "出典", deadline: "期限", status: "ステータス", operation: "操作" },
      source: { affairs: "事項リスト", manual: "手動追加" },
      tag: { done: "完了", pending: "未完了" },
      emptyAffairs: "事項リストTo-Doなし", emptyManual: "手動To-Doなし",
      dialog: { add: "To-Do追加" },
      form: { title: "タイトル", deadline: "期限" },
      placeholder: { title: "To-Doタイトルを入力", deadline: "期限を選択" },
      msg: {
        reqTitle: "タイトルを入力してください", reqDeadline: "期限を選択してください", loadFail: "To-Doの読み込みに失敗",
        addSuccess: "追加成功", addFail: "追加失敗", doneSuccess: "完了済み", operationFail: "操作失敗",
        confirmDelete: "このTo-Doを削除しますか？", deleteSuccess: "削除成功", deleteFail: "削除失敗"
      }
    },
    hall: {
      title: "サービスホール", placeholder: "サービスを検索", empty: "サービスなし",
      label: { doneCount: "人完了" }, btn: { goApply: "申請へ" },
      msg: { loadCategoryFail: "カテゴリの読み込みに失敗", loadListFail: "事項の読み込みに失敗" }
    },
    schedule: {
      label: { section: "第{n}節", sectionRange: "第{start}-{end}節" },
      weekday: { mon: "月", tue: "火", wed: "水", thu: "木", fri: "金", sat: "土", sun: "日" }
    },
    adminIndex: { loading: "管理ダッシュボードに移動中..." }
  }
};