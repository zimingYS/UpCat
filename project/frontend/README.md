# CampusLife 前端（project/frontend）

> Vue 3 + TypeScript + Vite。当前为官方脚手架，仅含示例页面，业务页面尚未创建。

## 当前状态

- `src/main.ts`、`src/App.vue` 以及 `router/`、`stores/` 为脚手架示例。
- 依赖：`vue ^3.5`、`pinia ^4`、`vue-router ^5`（以 `package.json` / `package-lock.json` 为准）。
- 未安装 vitest / jsdom / @vue/test-utils，`vite.config.ts` 未配置 API proxy。
- `src/api/`、`src/types/`、`src/pages/`、`src/composables/` 等为目标结构，尚未创建。

## 开发与构建

```powershell
cd project/frontend
npm ci
npm run dev
npm run build
```

接口契约见 `project/docs/plans/API接口契约.md`；开发规范见 `project/docs/plans/开发规范.md`。