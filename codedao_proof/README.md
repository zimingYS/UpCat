# 码道（CodeArts Doer）使用证明材料

本目录收录 CampusLife（校智通）项目使用**华为云 CodeArts 码道**进行开发的证明材料，对应比赛提交要求的第 3 项交付物：

> `codedao_proof/`：① IDE 插件使用记录截图 ② 核心功能开发的 AI 交互对话与 Prompt 截图 ③ 代码生成、重构、排错的过程记录 ④ 码道控制台使用数据截图

---

## 一、四项要求 ↔ 材料映射

| 要求 | 材料位置 | 状态 |
|---|---|---|
| ① IDE 插件使用记录截图 | `01-ide-plugin/`（拍摄指南 + 截图存放位） | **待采集**：需在本机 IDE 内实操截图，指南见该目录 README |
| ② AI 交互对话与 Prompt 截图 | `02-ai-interactions/prompt-records.md`（9 项特性的真实任务指令全文摘录） | **文字证据已归档**；对话截图待采集 |
| ③ 代码生成、重构、排错过程记录 | `03-dev-process/`（规格三件套 26 份原件 + Git 变更轨迹） | **已归档**：规格文档为码道生成的过程产物，可直接查阅 |
| ④ 码道控制台使用数据截图 | `04-console-usage/`（拍摄指南 + 截图存放位） | **待采集**：需登录华为云 CodeArts 控制台导出，指南见该目录 README |

> **如实说明**：本目录中标注「待采集」的材料需要团队成员在本机环境实操截图后放入；已归档材料均为开发过程中产生的真实文件，未做任何美化或伪造。

---

## 二、目录结构

```text
codedao_proof/
├── README.md                    ← 本文件（总指南）
├── evidence-index.md            ← 证据索引（9 项特性 × 码道使用记录，含检查清单）
├── templates/
│   └── evidence-record-template.md   ← 证据记录模板（供队员补充时使用）
├── 01-ide-plugin/
│   └── README.md                ← IDE 插件截图拍摄指南（待采集）
├── 02-ai-interactions/
│   ├── README.md                ← AI 交互证据说明（待采集项 + 已归档项）
│   └── prompt-records.md        ← 9 项特性 Prompt/任务指令原文摘录（已归档）
├── 03-dev-process/
│   ├── README.md                ← 开发过程证据说明
│   ├── git-history.md           ← Git 提交轨迹与特性对应关系（已归档）
│   └── specs/                   ← 规格驱动开发（SDD）三件套原件 26 份（已归档）
│       ├── backend_foundation/      （spec.md / design.md / tasks.md）
│       ├── auth_and_permission/
│       ├── schedule_query/
│       ├── repair_ticket/
│       ├── repair_workflow_p1/
│       ├── dashboard_summary/
│       ├── infra_hardening/
│       ├── docker_configuration/
│       └── knowledge_ingestion/
└── 04-console-usage/
    └── README.md                ← 控制台用量数据截图指南（待采集）
```

---

## 三、我们如何用码道做开发（方法论）

本项目采用码道主推的**规格驱动开发（Spec-Driven Development, SDD）**：每个功能特性在写第一行代码之前，先由码道协助产出三份规格文档，人审通过后才进入编码：

```text
需求输入（契约文档 + 任务看板）
    ↓ 码道协助撰写 + 人工审核
spec.md    —— 做什么（需求规格：边界、验收标准、禁止项）
    ↓ 码道协助撰写 + 人工审核
design.md  —— 怎么设计（架构决策、模块划分、数据流）
    ↓ 码道协助撰写 + 人工审核
tasks.md   —— 按什么顺序做（任务拆分、依赖顺序、验收方式、现状复核、硬约束）
    ↓ 人工/码道执行
代码 + 迁移 + 测试
```

关键纪律（写入每份 tasks.md 的「边界与安全红线」）：

1. **不改契约**：`project/docs/` 下的 API/数据库/架构契约为唯一基准，规格只做引用不改写。
2. **现状先复核**：每份 tasks.md 开头都有「现状复核表」，实测当前仓库状态后才定义任务范围——不凭空假设。
3. **如实标注阻塞**：环境不允许的验证项（如 Docker daemon 不可达时的容器实测）明确标注「阻塞/未执行」，**禁止伪造构建/运行/测试结论**。
4. **密钥零硬编码**：密钥只走环境变量/Secret，`.env` 不入镜像。

这套流程的完整原始记录见 `03-dev-process/specs/`（9 个特性、26 份文档、约 1.4MB），其中 `tasks.md` 的「现状复核表」「依赖顺序总览」「边界与安全红线」三节是码道参与过程的最直接证据。

---

## 四、截图拍摄通用指引

### 4.1 拍摄原则

1. **真实**：截图必须来自真实操作过程，禁止 PS 拼接或摆拍伪造。
2. **完整**：截图需包含 IDE 窗口/浏览器地址栏/控制台页面等上下文，能看出"在用码道做什么"。
3. **聚焦**：一张截图讲一件事；关键区域可用红框标注，但不得涂抹篡改内容。
4. **可追溯**：截图文件名建议 `序号-特性-环节-日期.png`（如 `03-docker_configuration-代码生成-20261108.png`），并在 `evidence-index.md` 登记。

### 4.2 隐私脱敏清单（拍摄前必查）

- [ ] 遮挡/移除：华为云账号名、手机号、邮箱、真实姓名
- [ ] 遮挡/移除：API Key、Token、数据库口令（截图里出现 `password=xxx` 一律打码）
- [ ] 遮挡/移除：学生真实姓名、学号、手机号等个人隐私信息
- [ ] 确认截图中不包含私有仓库的敏感分支名或内部域名

### 4.3 截图存放位置

| 要求 | 截图目录 | 命名规范 |
|---|---|---|
| ① IDE 插件使用记录 | `codedao_proof/01-ide-plugin/screenshots/` | `01-ide-<环节>-<日期>.png` |
| ② AI 对话与 Prompt | `codedao_proof/02-ai-interactions/screenshots/` | `02-chat-<特性>-<日期>.png` |
| ④ 控制台用量数据 | `codedao_proof/04-console-usage/screenshots/` | `04-console-<页面>-<日期>.png` |

各子目录 README 中有对应的**分步拍摄清单**，照做即可。

---

## 五、提交前检查清单

- [ ] `01-ide-plugin/` 至少 3 张截图：码道插件打开界面、一次对话/问答界面、一次代码生成结果界面
- [ ] `02-ai-interactions/` 至少 2 张对话截图 + `prompt-records.md`（已归档）对应
- [ ] `03-dev-process/specs/` 26 份规格文件齐全，`git-history.md` 提交哈希可在仓库 `git log` 复现
- [ ] `04-console-usage/` 至少 1 张控制台用量/额度页面截图
- [ ] 所有截图通过隐私脱敏清单检查
- [ ] `evidence-index.md` 中每条证据的路径真实存在、Commit 哈希可复现
- [ ] 无任何"示例-勿作为真实证据"残留行

---

## 六、材料真实性声明

1. `03-dev-process/specs/` 下 26 份规格文档为项目开发过程中由码道协作产出的**真实原件**，从仓库 `.codeartsdoer/specs/` 原样复制，未修改内容。
2. `git-history.md` 中的提交哈希、日期、变更文件列表均来自 `git log` 实测输出。
3. 规格文档中如实标注的「阻塞/未执行」项（如 Docker daemon 不可达时的容器实测）是**真实性的一部分**，未为了 presentation 而美化。
4. 待采集的截图在采集完成后，需按 `evidence-index.md` 模板登记编号、日期、关联特性与 Commit。
