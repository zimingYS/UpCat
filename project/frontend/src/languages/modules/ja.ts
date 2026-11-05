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
      dictionaries: "辞書管理",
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
      dictionary: {
        title: "辞書管理", addCategory: "カテゴリ追加", addItem: "項目追加",
        cardCategory: "辞書カテゴリ", cardItem: "左のカテゴリを選択",
        table: { name: "名称", code: "code", system: "システム", label: "ラベル", sortOrder: "ソート", status: "ステータス", operation: "操作" },
        dialog: { editCategory: "カテゴリ編集", addCategory: "カテゴリ追加", editItem: "項目編集", addItem: "項目追加" },
        form: { code: "code", name: "名称", description: "説明", sortOrder: "ソート", label: "ラベル", enabled: "有効" },
        placeholder: { name: "表示名", description: "任意", label: "表示ラベル、例：高", code: "英語識別子、例：priority", value: "英語識別子、例：high" },
        msg: {
          loadFail: "辞書の読み込みに失敗", loadItemFail: "項目の読み込みに失敗",
          reqCode: "codeを入力してください", reqName: "名称を入力してください", reqValue: "valueを入力してください", reqLabel: "ラベルを入力してください",
          categoryProtected: "カテゴリ編集は利用できません（システムカテゴリ保護）", createSuccess: "作成成功", updateSuccess: "更新成功",
          confirmDelete: "項目{value}（{label}）を削除しますか？", deleteSuccess: "削除成功", deleteFail: "削除失敗"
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
        title: "ワークベンチ",
        card: { docTasks: "最近の文書処理タスク", recentRepairs: "最近の工单", aiStats: "AI Q&A統計" },
        table: { docName: "文書名", status: "ステータス", processTime: "処理日時", ticketNo: "工单番号", category: "カテゴリ", createdAt: "提出日時" },
        stats: { docTotal: "文書総数", chunkCount: "ナレッジ片段数", pendingReview: "審査待ち文書", qaCount: "Q&A回数", pendingRepair: "受付待ち工单", processingRepair: "処理中工单" },
        aiStats: { total: "総Q&A回数", dailyAvg: "日均Q&A", avgResponse: "平均応答(ms)", satisfaction: "満足度" },
        label: { period: "統計期間：直近7日 · 更新日時：" }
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
      session: { title: "会話リスト", new: "新規対話", count: "メッセージ", empty: "会話なし", clear: "対話クリア" }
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