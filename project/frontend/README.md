# 升学猫 UpCat 前端（project/frontend）

> Vue 3.5 + TypeScript + Vite 8。智慧校园升学就业系统前端：学生 / 教师 / 管理员三端完整业务页面。

## 当前状态

- 完整业务页面：学生端（个人档案、院校库、备考打卡、简历、求职、咨询、AI 工作台）、教师端（学生管理、简历审核、招聘流程、文章、咨询）、管理端（账号、院校专业、知识库、运维监控、ECharts 数据看板）。
- `vite.config.ts` 已配置 API proxy：`/api/v1` → `VITE_SERVER || http://localhost:8080`，含 WebSocket 升级（`/ws/notifications` 通知通道）。
- 构建脚本齐备：`npm run build`（type-check 与 vite build 并行）、`npm run lint`（oxlint + eslint）、`npm run format`（prettier）。
- 标题经 `VITE_WEB_TITLE` 注入（`升学猫 UpCat · 智慧校园升学就业系统`），开发/生产构建口径一致。

## 技术栈（以 `package.json` 为准）

- 核心：Vue 3.5、Vite 8、TypeScript 6、Vue Router 5、Pinia 4（`pinia-plugin-persistedstate`）
- UI：Element Plus 2、`@element-plus/icons-vue`、UnoCSS、Sass
- 可视化：AntV G6 5（AI 执行过程流水线拓扑）、ECharts 6（数据看板）
- 内容与网络：markdown-it（Markdown 渲染）、vue-i18n（多语言）、animate.css、axios
- 工程化：vue-tsc、ESLint 10 + oxlint、Prettier、`vite-plugin-vue-devtools`、本地 `upcat:svg-sprite` Vite 插件（不依赖 `vite-plugin-svg-icons`）

## 开发与构建

```powershell
cd project/frontend
npm ci
npm run dev
npm run build
```

Node 版本须满足 `engines: ^22.18.0 || >=24.12.0`。

接口契约见 `project/docs/contract/`（`01-接口通用约定.md` + `openapi.yaml`）；开发流程见 `project/docs/rebuild/01-开发流程.md`。