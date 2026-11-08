# CampusLife 校智通

> 一站式 AI 智慧校园服务平台｜Rust + Axum + Vue 3 + PostgreSQL/pgvector

## 1. 项目状态（2026-11-08 体检基线）

| 模块 | 状态 |
|---|---|
| 认证与权限 | ✅ 登录/注册/验证码/登出/会话，Bearer 鉴权 + 角色范围（student/teacher/admin） |
| 院校库 | ✅ 院校/专业查询 |
| 求职 | ✅ 岗位发布/关闭/检索/分面，投递状态机 |
| 知识库 RAG | ✅ 文档上传→解析→切分→（可选）向量化，检索关键词兜底 |
| 通知 / 标签 / 学习目标 / 管理看板 | ✅ |
| 数据迁移 | ✅ 14 个迁移，启动时自动执行；支持 `MIGRATE_ONLY=1` 独立迁移模式 |
| AI 对话链路 | ⚠️ **缺口**：前端已调 `/ai/*`（含 SSE 流式），后端路由未实现；`chat_sessions` 表已就绪，事件契约见 `project/docs/contract/02-事件契约.md` |

接口总数与字段以 `project/docs/contract/openapi.yaml` 为准（当前覆盖 43 个路由操作，
可用 `project/docs/contract/check_routes.py` 与 `src/api/router.rs` 双向比对）。

## 2. 快速开始（先同步数据库 → 再构建 → 再起服务）

```powershell
# 日常同步（git pull 后执行）：起数据库 → 构建镜像 → 显式执行迁移 → 起全栈
.\project\scripts\sync.ps1

# 只同步数据库结构（不起业务服务）
.\project\scripts\sync.ps1 -Action db-sync
```

首次 clone 如需演示数据，可从快照恢复（**覆盖现有数据**）：

```powershell
.\project\scripts\sync.ps1 -Action db-restore -File project\backend\test-data\snapshots\campuslife_20261104_234221.dump
```

| 入口 | 地址 | 说明 |
|---|---|---|
| 前端 | http://localhost | Nginx 静态服务，`/api` 反代到 backend |
| 后端 | http://localhost:8080 | 直连调试用 |
| 数据库 | localhost:15432 | 全栈编排端口；仅数据库沙箱为 5432 |

演示账号（仅演示数据，`SEED_DEMO_ON_START=true` 时启动装载，幂等）：
`student` / `teacher` / `admin`，口令 `abc123456`。

> 所有 `docker compose` 命令**必须在 `project/deploy/` 目录执行**——compose 的 include 与
> build 相对路径按 CWD 解析，在仓库根执行必失败。`project/scripts/sync.ps1` 已内置此规则。

## 3. 仓库结构

```text
├── AGENTS.md                  # 编程 Agent 项目级指令
├── CONTRIBUTING.md            # 分支/提交/PR 规范
├── README.md                  # 本文件
├── .github/workflows/ci.yml   # CI：fmt/clippy/test + 类型/lint/构建 + compose 校验
├── ppt/                       # 作品整体介绍 PPT（比赛提交）
├── readme/                    # 作品说明文档：环境依赖/部署步骤/数据集与开源组件/码道应用总结（比赛提交）
├── codedao_proof/             # 码道开发过程证据（比赛材料）
└── project/
    ├── backend/               # Rust 服务端
    │   ├── src/               #   api / application / domain / infrastructure 分层
    │   ├── migrations/        #   SQLx 迁移（编译期嵌入二进制）
    │   ├── tests/             #   集成测试（无需真实数据库）
    │   └── test-data/snapshots/  # 数据库快照（团队同步用，勿提交其他位置 .dump）
    ├── frontend/              # Vue 3 前端
    ├── deploy/                # Dockerfile、compose（开发/生产）、部署文档
    ├── scripts/sync.ps1       # 统一同步构建工作流（先同步数据库再构建）
    └── docs/                  # contract/（接口契约）+ rebuild/（重建系列设计）
```

## 4. 开发命令

```powershell
# 后端（project/backend）
cargo fmt --all --check     # 格式
cargo clippy --all-targets -- -D warnings
cargo test --locked         # 集成测试不依赖真实数据库；需真库用例以 #[ignore] 标注

# 前端（project/frontend）
npm ci
npm run type-check          # vue-tsc
npm run lint                # oxlint + eslint
npm run build               # 类型检查 + vite build
```

> 本机 C: 盘空间紧张时，cargo 临时目录可指到其他盘：
> `$env:TMP='E:\tmp'; $env:TEMP='E:\tmp'; cargo test`。

## 5. 文档导航

| 文档 | 内容 |
|---|---|
| `project/docs/contract/00-契约文档总索引.md` | 契约体系总索引（为什么需要 5 类契约） |
| `project/docs/contract/01-接口通用约定.md` + `openapi.yaml` | 接口唯一事实来源；改接口先改这里 |
| `project/docs/contract/02-事件契约.md` | SSE 七事件/WS/重连（AI 模块依据） |
| `project/docs/contract/03-状态机契约.md` / `04-枚举字典.md` | 五类对象合法流转 / 枚举映射 |
| `project/docs/rebuild/02-数据库设计.md` | 建表顺序与关系（业务表 38 张，2026-11-08 实测） |
| `project/docs/rebuild/06-功能实现方案.md` | 产品定位与功能范围 |
| `project/deploy/README.md` | 容器化交付、迁移排障、实测记录 |
| `readme/` | 作品说明文档四件套（比赛提交：环境依赖/部署/数据集与开源组件/码道应用总结） |

## 6. 已知缺口

- **AI 对话链路**：后端 `/ai/*` 路由未实现（前端 `src/api/ai.ts` 已就绪）。
  建议按 `contract/02-事件契约.md` 补齐：`chat_sessions` 表已存在，先做非流式
  `POST /ai/chat`，再接 SSE。
- 详见 `project/docs/rebuild/08-后续使用与完善路线.md`。

## 7. 分支与协作

`main`（稳定）← `develop`（集成）← `feature/<area>-<task>-<name>`。
提交规范、PR 要求见 `CONTRIBUTING.md`；Agent 协作规则见 `AGENTS.md`。
