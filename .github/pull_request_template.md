## 变更说明

<!-- 任务编号、目标、改了什么、为什么 -->

## 影响范围

- [ ] 前端 `project/frontend/`
- [ ] 后端 `project/backend/`
- [ ] AI 服务 `project/ai-service/`
- [ ] 部署编排 `project/deploy/`
- [ ] 文档 / 契约 `project/docs/`、`readme/`
- [ ] 仅 CI / 依赖更新

## 契约与数据

- [ ] 新增或修改了 API 路径、字段、状态码 → 已同步 `project/docs/contract/openapi.yaml`
- [ ] 新增或修改了数据库 migration → 编号已与后端负责人确认，且未复用已有编号
- [ ] 新增或修改了环境变量 → 已同步 `project/deploy/.env.example` 与部署文档
- [ ] 不涉及上述变更

## 本地验证

> CI 会跑：前端只读 lint + type-check + build、后端 fmt + clippy + test、AI unittest、Compose 配置校验。
> 本地复现命令见 `project/docs/CI-CD与依赖治理.md`。

```text
# 贴出实际执行过的命令与结果，例如：
cd project/frontend && npm run type-check && npm run build-only
cd project/backend && cargo test --locked
cd project/ai-service && python -m unittest discover -s tests -v
```

- [ ] 上述命令已实际执行且通过
- [ ] 仅文档 / 配置变更，说明跳过理由：

## 演示与风险

- 复现步骤或截图（涉及 UI 时必填）：
- 已知限制 / 未解决项：
- 回滚方式：

## 合并前检查

- [ ] `CI 通过` required check 为绿
- [ ] 依赖 PR（Dependabot）已确认 major 升级的破坏性变更
- [ ] 由非提交者完成 review（关键变更：路由、DTO、认证、migration、依赖版本）
