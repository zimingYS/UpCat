# 升学猫 UpCat 团队协作与贡献指南

## 1. 协作模式

项目使用 Monorepo：前端、后端、数据库、脚本和文档在同一个 Git 仓库。不要在 `project/frontend/` 或 `project/backend/` 中再次初始化 Git。

团队当前角色：

- 项目负责人兼后端：架构、API 契约、数据库迁移协调、后端核心、集成与发布。
- 前端开发：Vue 页面、组件、API 客户端、类型与联调。
- 测试员：测试计划、API/功能/权限/异常/回归测试、Bug 跟踪。
- PPT/文档/汇报：项目资料、真实开发成果整理、演示脚本、PPT 和码道证据索引。

## 2. 分支策略

```text
main       稳定、可提交版本
  └── develop    日常集成分支
        ├── feature/backend-<task>
        ├── feature/frontend-<task>
        ├── feature/test-<task>
        └── feature/docs-<task>
```

团队可以保留少量长期功能分支，也可以按任务创建短期分支。每个 PR 尽量只处理一个功能或问题。所有功能先合并到 `develop`，通过集成验收后由项目负责人合并到 `main`。

## 3. 新建分支

```powershell
git switch develop
git pull origin develop
git switch -c feature/backend-BE01-bootstrap
```

分支命名格式：`feature/<area>-<task-id>-<short-name>`。示例：

- `feature/backend-BE01-bootstrap`
- `feature/frontend-FE02-student-layout`
- `feature/test-QA01-repair-cases`
- `feature/docs-DOC01-demo-script`

## 4. 提交规范

使用 Conventional Commits 风格：

```text
feat(schedule): add weekly schedule query
fix(repair): reject invalid ticket transition
refactor(agent): isolate tool execution
test(rag): verify source mapping
docs(api): clarify chat response
chore: update locked dependencies
```

上例中的 `test` 提交应写为 `test(rag): ...`，不要在提交类型前加入空格。

提交前检查：

```powershell
# backend 改动
cd project/backend
cargo fmt --all --check
cargo check --locked
cargo test --locked

# frontend 改动
cd project/frontend
npm ci
npm run build
```

如果当前任务不涉及相应端，不必重复执行全部命令；但 PR 描述必须报告实际执行过的检查。

### 4.1 GitHub Actions 质量门禁（2026-11-13 起）

推送到 `main` / `develop` 或向这两个分支提 PR，都会触发 `.github/workflows/ci.yml`。分支保护只需勾选一个 required check：**`CI 通过`**（各 job 的汇总）。完整说明见 [`../project/docs/CI-CD与依赖治理.md`](../project/docs/CI-CD与依赖治理.md)。

| Job | 检查内容 |
|---|---|
| 前端 | 只读 ESLint / oxlint、`type-check`、生产构建 |
| 后端 | `rustfmt`、migration 编号唯一性、`clippy -D warnings`、`cargo test --locked` |
| AI 服务 | `compileall` + `unittest` |
| 契约 | 路由 / 契约差集报告（**信息型，暂不阻断**） |
| Compose | 开发层 + 生产层 + GHCR 层配置可解析 |

CI **不跑** `npm run lint`（该脚本带 `--fix`，会自动改写文件并返回成功），本地提交前请改用只读命令；全部本地复现命令见 CI/CD 文档 §2.3。依赖更新由 Dependabot 每周一提 PR，同样必须过 `CI 通过`；发版由 tag `v*` 触发 CD 构建 GHCR 镜像。

## 5. Pull Request 规则

PR 描述至少包含：

- 任务编号和目标。
- 修改范围及主要文件。
- API、数据库或配置变更。
- 测试命令与实际结果。
- CI 门禁状态（`CI 通过` 是否为绿）与跳过理由。
- 截图或演示步骤（适用时）。
- 已知限制和未解决问题。

必须由非提交者审核关键变更。项目负责人重点审核：公共状态、路由、API DTO、错误结构、认证授权、数据库 migration、Agent 工具和依赖版本。

## 6. 冲突处理

- `Cargo.toml`、`Cargo.lock`、路由、共享 DTO 和 AppState 变更需先协调。
- migration 编号由后端负责人分配；多人不能自行使用同一编号。
- 前端不得私自改变接口字段，应先更新 `project/docs/contract/`（`01-接口通用约定.md` + `openapi.yaml`）并与后端确认。
- 发生冲突先更新 `develop`，再 rebase/merge 到个人分支；不要用 `git push --force` 覆盖他人共享分支。
- 不确定的业务规则写入 `project/docs/rebuild/08-后续使用与完善路线.md`，不要自行假定。

## 7. 完成定义

任务完成必须满足 `project/docs/rebuild/01-开发流程.md` 的 Definition of Done，并由测试员按验收标准检查。代码已写完但尚未集成、尚未测试或有阻塞问题时，不得标记 Done。
