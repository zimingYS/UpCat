# CampusLife 前端（project/frontend）

> Vue 3.5 + TypeScript + Vite 8 + Element Plus + UnoCSS + Pinia + vue-i18n（中/英/日）。

## 1. 结构

```text
src/
├── api/           # 接口客户端（axios 封装，按业务域分文件；ai.ts 含 SSE 流式）
├── assets/        # 静态资源（icons 经 vite-plugin-svg-icons 注册为符号图标）
├── components/    # 通用组件
├── composables/   # 组合式函数（useAuthRules 等登录/注册共用校验工厂）
├── config/        # 全局配置（GLOBAL_STORE_KEY 单一来源）
├── dict/          # 字典/枚举
├── directives/    # 自定义指令
├── languages/     # i18n 语言包（zh/en/ja）
├── layouts/       # 布局骨架
├── router/        # 路由（vue-router）
├── stores/        # Pinia（persistedstate 持久化）
├── styles/        # 全局样式（scss 变量经 additionalData 自动注入）
├── types/         # 全局类型
├── utils/         # 工具函数（lang.ts 等叶子模块）
└── views/         # 页面（17 个业务目录，39 个 .vue）
```

## 2. 开发与构建

```powershell
cd project/frontend
npm ci
npm run dev           # 开发服务器 5173，/api 代理到 VITE_SERVER（默认 localhost:8080）
npm run type-check    # vue-tsc
npm run lint          # oxlint + eslint
npm run build         # 类型检查 + vite build（产物 dist/）
```

CI 门槛同上（`.github/workflows/ci.yml`），Node 版本见仓库根 `.nvmrc`（^22.18.0，Docker 构建用 node:24）。

## 3. 环境变量

| 变量 | 文件 | 说明 |
|---|---|---|
| `VITE_WEB_TITLE` | 两个环境都有 | 站点标题 |
| `VITE_WEB_BASE_API` | 两个环境都有 | 接口前缀（`/api/v1`），dev 下同时作为 proxy 路径 |
| `VITE_SERVER` | **仅 `.env.development`** | dev-server 代理目标（`http://localhost:8080`）。生产由 Nginx 反代，代理配置不参与生产构建，故 `.env.production` 不配置 |

注意：`vite.config.ts` 的 `transformIndexHtml` 把 `src/config/index.ts` 的 `GLOBAL_STORE_KEY`
注入 `index.html` 的首屏防闪烁脚本——改主题存储 key 只改 config 一处，不要手改 `index.html`。

## 4. 接口约定

- 路径、字段、错误码以 `../docs/contract/openapi.yaml` 为唯一事实来源；改接口先改契约。
- 身份信息一律从登录态/服务端上下文获取，不信任页面传参。
- **AI 对话链路待后端补齐**：`src/api/ai.ts` 已调 `/ai/*`（含 SSE），后端路由未实现，
  联调前见 `../docs/contract/02-事件契约.md`。

## 5. 页面与 mock 纪律

业务页面必须接真实 API；不得用固定假数据伪装已完成功能（AGENTS.md 第 4 节）。
测试账号与演示数据以后端种子为准（`student`/`teacher`/`admin`，见仓库根 README）。
