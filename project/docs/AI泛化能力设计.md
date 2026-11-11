# AI 泛化能力设计（升学猫 UpCat）

> 版本：v1.1（2026-11）　适用范围：`ai-service/`（LangGraph 编排）、`backend/`（检索与工具）、`frontend/src/views/ai/`（执行过程可视化）
>
> 本文回答一个问题：**如何让一条 AI 对话链路不再"写死"，而是随问题类型自适应**——节点数浮动、Agent 身份随意图切换、检索来源按需触发、引用条数由数据质量决定，且全过程对用户可解释。
>
> v1.1 变更：新增 §10「Agent 与工具扩展设计」——把扩展方式从"加关键词"升级为"Agent 注册表 + 工具契约 + 二维路由"，给出 16 个 Agent 与 19 个工具的具体设计；§5 同步为已落地的轨迹持久化与固定标题口径。

---

## 1. 背景与问题定义

### 1.1 改造前的固定流水线

早期版本的对话链路是一条**固定 5 节点流水线**：

```
意图识别 → 知识库检索 → 联网搜索 → 装配提示词 → 生成回答
```

存在三个"写死"问题：

| 问题 | 表现 | 根因 |
| --- | --- | --- |
| 节点数固定 | 无论问"你好"还是"清华分数线"都显示"执行过程·5个节点" | 图拓扑静态编译，无条件分支 |
| Agent 身份单一 | 卡片标题永远是同一个名字 | 标题硬编码，与意图无关 |
| 引用凑满 | 检索来源永远命中 5 条，低质片段也进上下文 | pgvector `ORDER BY <=> LIMIT k` 无相似度阈值 |
| 院校按钮常驻 | 回复卡片上永远挂着"院校 2 所"按钮 | 院校预查不区分意图，全量触发 |

### 1.2 泛化目标

1. **链路自适应**：意图决定走哪条子图，节点数随实际执行浮动（实测 2 / 4 / 5 / 6）。
2. **身份自适应**：Agent 显示名随意图切换（升学规划 Agent / 院校库 Agent / 就业辅导 Agent / 通用咨询 Agent）。
3. **工具按需触发**：院校库检索只在问院校时发生，不再常驻按钮、不再预查。
4. **检索质量可控**：命中条数由相似度阈值 + 文档去重决定，不凑满。
5. **全程可解释**：每个节点的开始/结束/耗时/命中明细实时可视，检索来源抽屉结构化展示三类来源。

**一句话概括泛化模型**：`问题 → 意图 → 子图（节点集合）→ 工具集合 → 引用集合`，每一层都是**配置驱动、可插拔**，而不是硬编码。

---

## 2. 总体架构

```
┌─────────────────────────── ai-service (Python/FastAPI + LangGraph) ───────────────────────────┐
│                                                                                               │
│   INTENT_RULES（关键词路由，零 token）        意图子图（build_graph 按意图+开关动态编译）          │
│  ┌──────────────────────────────┐   ┌────────────────────────────────────────────────────┐   │
│  │ campus   校内事务(范围外)     │   │  直答子图:   router ────────────────► END          │   │
│  │ chitchat 问候/身份(直答)      │──►│             (system prompt 在 router 就地产出)   │   │
│  │ school   院校/分数线/位次     │   │  普通子图:   router → retrieve → compose → END    │   │
│  │ study    考研/保研/留学       │   │  院校子图:   router → retrieve → school ─┐        │   │
│  │ career   简历/面试/offer      │   │                        ▲(联网开) │        │        │   │
│  │ general  兜底                │   │                              web → compose → END │   │
│  └──────────────────────────────┘   └────────────────────────────────────────────────────┘   │
│            │ AGENT_LABELS 意图→Agent名                    │ 节点 start/end 事件流(队列实时转发)  │
└────────────┼──────────────────────────────────────────────┼───────────────────────────────────┘
             │ 回调（X-Internal-Token 服务令牌）              │ SSE: node/citations/state/chunk
┌────────────▼────────────── backend (Rust/Axum) ────────────▼───────────────────────────────────┐
│  POST /internal/tools/rag        向量+关键词 RRF 融合 → 阈值门控 → 文档去重 → 裁条数              │
│  POST /internal/tools/schools    word_similarity 院校匹配 + LATERAL 取录取位次/分数（结构化）      │
│  /api/v1/ai/chat/stream          SSE 代理：逐 token 上屏、会话落库、每轮写 agent_runs             │
└───────────────────────────────────────────────────────────────────────────────────────────────┘
             │
┌────────────▼──────────── frontend (Vue3 /ai 页) ───────────────────────────────────────────────┐
│  TraceCard：动态 Agent 标题 + 节点流水线逐个点亮 + 「检索来源·N 条数据」触发行                     │
│  来源抽屉：知识库片段(溯源/相似度条) · 院校数据(层级徽标/位次/相似度) · 网络结果(直链)              │
└───────────────────────────────────────────────────────────────────────────────────────────────┘
```

分工边界（沿用既有约定）：**图只装配上下文，不做持久化**。事件流由 `main.py` 边生成边下发，Rust 侧负责转发、落库与记账（`agent_runs`）；答案生成在图外直连 `/chat/completions` 流式读取，保证 token 逐块上屏。

> 图中 tools 只画了已上线的两个。v1.1 把工具层规划为三层共 19 个（L1 公共事实 / L2 个人上下文 / L3 角色聚合），见 §10.4；新增工具不改变上图结构——它们都是 `/internal/tools/*` 下的同构接口。

---

## 3. 意图子图设计（核心泛化机制）

### 3.1 意图路由层

`ai-service/app/graph.py` 中三张配置表承载全部路由决策：

```python
# ① 关键词路由：零额外 token 开销，可预测、可测试。顺序即优先级。
INTENT_RULES = [
    ("campus",   ("请假", "宿舍", "奖学金", …)),        # 校内事务 → 范围外声明
    ("chitchat", ("你好", "你是谁", "你能做什么", …)),   # 闲聊 → 直答
    ("school",   ("院校", "分数线", "位次", "冲稳保", …)),# 触发院校库检索
    ("study",    ("考研", "保研", "推免", …)),
    ("career",   ("简历", "面试", "offer", …)),
]
# ② 直答意图：跳过检索与联网，router 节点就地产出 system prompt，全链路 2 节点
DIRECT_INTENTS = frozenset({"campus", "chitchat"})
# ③ 意图 → Agent 显示名（执行过程卡标题 + meta 帧）
AGENT_LABELS = {"school": "院校库 Agent", "study": "升学规划 Agent",
                "career": "就业辅导 Agent", "campus/chitchat/general": "通用咨询 Agent"}
```

设计取舍：

- **关键词路由而非 LLM 分类**：路由发生在每个请求的最前面，用关键词判定零额外 token、零额外延迟，且结果可预测、可单测。泛化能力来自"规则可配置 + 兜底意图"，而非模型自由发挥。
- **泛词不进 campus**：`流程`、`报到` 这类词曾导致"考研报名的流程"被误判为校内事务直答——**关键词清单只放强信号词**，模糊词宁可落到 `general` 走完整链路。
- `classify_with_reason` 同时产出人可读依据（"命中领域关键词：分数线、位次"），进入意图识别节点的 `detail`，供执行过程卡展示。

### 3.2 子图拓扑：节点数随意图浮动

`build_graph` 按意图与运行时开关**动态编译**出不同拓扑（LangGraph 条件边）：

| 意图 | 联网开关 | 实际链路 | 节点数（实测） |
| --- | --- | --- | --- |
| chitchat（"你好"） | 任意 | router → 生成 | **2** |
| campus（"请假三天"） | 任意 | router → 生成（范围外声明） | **2** |
| study / career / general | 关 | router → retrieve → compose → 生成 | **4** |
| study / career / general | 开 | router → retrieve → web → compose → 生成 | **5** |
| school（"清华分数线"） | 开 | router → retrieve → school → web → compose → 生成 | **6** |

关键实现点：

1. **直答意图的 prompt 内联**：`DIRECT_INTENTS` 的 system prompt 在 `route_node` 内直接产出（`compose` 零 IO），省掉装配节点，链路收敛为 2 节点；同时直答意图的 prompt **不带**「没有检索到片段」占位——问候/范围外本就不依赖检索资料，不误导模型。
2. **条件边而非硬连线**：`_after_retrieve` 根据 `intent == "school"` 与 `state.web_search` 决定下一跳；`school_search`/`web_search` 节点仅在对应 searcher 存在时才加入图——**工具未配置 = 节点不存在**，而不是"节点空跑"。
3. **执行过程实时点亮**：`on_node_start` 钩子在节点开始前入队 `("node", {status:"start"})` 事件；节点完成后由 `node_stats` 携带耗时与 detail（`status=end/error`）。SSE 消费方据此先播"思索过程"动画、卡片播完才放行打字机。

### 3.3 新增一个 Agent 要改什么（扩展成本）

| 步骤 | 位置 | 动作 |
| --- | --- | --- |
| 1 | `graph.py INTENT_RULES` | 加一行意图关键词 |
| 2 | `graph.py AGENT_LABELS` | 加显示名（前端 i18n `agents` map 同步） |
| 3 | `prompts.py INTENT_PROMPTS` | 加该意图的领域侧重提示 |
| 4 | （可选）新工具 | 实现一个 `async (state) -> ChatState` 节点 + 一个内网工具接口，条件边接入 |
| 5 | （可选）直答 | 加入 `DIRECT_INTENTS` 即享 2 节点直答 |

不需要动前端拓扑渲染、不需要动 Rust 转发层——**节点数、标题、来源类型全部由事件流自描述**。

> 上表是"最小扩展路径"。当 Agent 数量超过 6~8 个、且开始接个人数据时，分散的四处配置会变得难以维护——§10 把它收敛为一种注册表模型，扩展成本降为"一个字典条目 + 一个工具 + 一段提示词"。

---

## 4. 检索质量泛化：阈值门控 + 文档去重

### 4.1 问题：`LIMIT k` 的"凑满"语义

pgvector 原生 `ORDER BY embedding <=> $query LIMIT 5` 是**无阈值的 top-k**：哪怕库里没有相关内容，也会凑满 5 条低质片段塞进上下文——这是"检索来源永远 5 条"的根因，也直接污染回答质量。

### 4.2 方案：`RAG_MIN_SCORE` 门控 + `dedup_by_document`

`backend/src/application/knowledge.rs` 检索管线升级为：

```
向量召回(bge-m3, 1024维, HNSW) ─┐
                               ├─ RRF 融合（候选上限 limit×3）
关键词召回(word_similarity)    ─┘
        → gate_by_score(min_score)   只滤向量路（关键词路量纲不同，SQL 自带 >0.5 守卫）
        → dedup_by_document()        同文档只保留最高分片段
        → 裁剪至 rag_limit
        → 两路全空时保留向量 top-1 兜底（保证模型总有可依据材料并如实声明）
```

- **阈值取值**：`RAG_MIN_SCORE=0.45`（余弦相似度）。实测 bge-m3 分数集中在 0.40~0.60，超过 0.55 开始误杀可用片段，0.45 是"挡住不相关、放过边缘相关"的平衡点；通过 env 可调，改完重启 backend 即生效。
- **条数随问题浮动**（实测）：考研口语类问题命中 4 条；生僻问题走 top-1 兜底（分数 0.417）；推免材料类命中 6 条（去重后仍超过默认 limit，说明语料确实丰富）。
- **文档去重的意义**：一篇长文被切成多个 chunk 后容易霸屏引用列表；按 `document_id` 保首条让"来源多样性"替代"来源重复度"。

### 4.3 院校库按需检索（结构化工具调用）

新增内网工具 `POST /internal/tools/schools`，与 RAG 通道并列：

- **触发条件**：意图为 `school` 时才走 `school_search` 节点，查 `admission_records` / `institutions`。
- **匹配方式**：`word_similarity(name, :query) > 0.3` 模糊匹配院校名（实测"清华"以 0.8 相似度命中"清华大学"），`LATERAL` 关联取最近一次录取的最低位次与最低分。
- **上下文注入**：结构化事实以 `【院校库数据】` 块插入，位置在知识库片段之后、网络结果之前——**结构化事实 > 库内文本 > 网页摘要** 的优先级。
- **降级语义**：接口失败或未配置 `SCHOOLS_URL` 时静默降级为普通升学链路，模型按通用建议作答、不编造。
- **可解释**：院校引用卡带层级徽标（985/211/双一流）、省份城市、最低位次与分数、相似度百分比，进来源抽屉。

配套移除了旧设计的**常驻"院校 2 所"按钮与关键词预查**：院校数据不再无条件预查，而是意图驱动、随引用卡出现。

---

## 5. 可解释性设计：执行过程卡 + 来源抽屉

泛化的前提是**用户能看懂这次 AI 是怎么回答的**。前端 `TraceCard.vue` 三层呈现：

### 5.1 固定标题 + 动态 Agent 行

- 卡片标题固定为 **UpCat Agent**（`studio.en`），不随意图改名——一张卡片代表"这次 UpCat 为你跑了什么"，身份信息下沉到轨迹首行。
- **工具链行**：实时轨迹第一行 = 本次命中的 Agent（`AGENT_LABELS[intent]` + 「工具链」徽标 + 该 Agent 的入口按钮），只有真正路由到该意图时才出现；回答下方不再有常驻静态按钮。
- 运行中副标题"执行中 · {当前节点}"；完成后为 `N 个节点 · 链路耗时 {totalElapsed}`。
- Agent 名仍由 meta 帧的 `intent` 经前端 i18n `agents` map 翻译，**后端只发语义、前端管文案**（三语言自动生效）。

### 5.2 节点流水线实时点亮

每个节点携带 `{node, label, status: start|end|error, elapsed_ms, detail}`；G6 拓扑 + 节拍化时间线逐节点点亮，`detail` 支撑意图识别（命中关键词）、检索（mode/hits）、联网（provider/hits）、院校（hits）等明细行。

**轨迹持久化（迁移 `0030_chat_trace.sql`）**：`chat_messages` 新增 `trace jsonb`，只存 `{intent, nodes}`（引用明细仍走 `citations` 列，不双写，读取时合并）。Python 的 `node_stats` 是 start/end 成对上报的，落库前由 `compact_nodes` 压缩为每节点一条终态并保序——刷新页面后 `GET /ai/sessions/{id}` 返回的轨迹与实时流口径一致，卡片不消失；历史消息以 `instant` 模式直接铺终态，不重播动画。完整事件回放仍在 `agent_runs`（管理端监控页）。

### 5.3 检索来源抽屉（结构化卡片）

回复卡片上原来的常驻按钮改为**触发行**：`检索来源 · N 条数据（N KB · N 校 · N web）`，点击开右侧抽屉：

| 来源类型 | 卡片内容 |
| --- | --- |
| 知识库片段 | 标题 + 片段摘录 + 相似度分数条 + 「知识溯源」跳转 |
| 院校数据 | 院校名 + 层级徽标（985/211/双一流）+ 省市 + 最低位次/分数 + 相似度 |
| 网络结果 | 标题 + 摘要 + 站点 + 直链 |

三类引用在后端按 `knowledge → school → web` 顺序合并（`citations` 增量流 + done 帧全量），前端按 `category` 分型渲染。

---

## 6. 提示词层泛化：身份边界 + 分意图侧重 + 热更新

`ai-service/app/prompts.py` 三层结构：

1. **BASE_RULES（身份与边界）**：明确"升学猫 UpCat · 升学与就业 AI 顾问"，主战场只有升学与就业两块；校内行政事务（请假/宿舍/报销等）不编造流程，一句话声明范围并指引辅导员。这是泛化的**护栏**：能力圈外不装懂。
2. **INTENT_PROMPTS（分意图侧重）**：每个意图一段领域指令（school 意图强制"数字逐字来自片段原文，禁止推算"；general 意图"先确认最关键前提，给最短可行路径"）。泛化不等于漫无边际——每个子图有自己的"性格"。
3. **promptlib 管理端热更**：可编辑版本存管理端提示词库（60s 缓存快照），`system_prompt()` 未命中时全部回落代码默认值——**后台改措辞与默认行为互不干扰**，改坏也有兜底。

---

## 7. 配置项与调优入口

| 配置 | 位置 | 默认 | 说明 |
| --- | --- | --- | --- |
| `RAG_MIN_SCORE` | backend env | `0.45` | 向量路相似度门控阈值；>0.55 开始误杀 |
| `RAG_LIMIT` | backend env | `5` | 融合去重后的最终条数上限 |
| `SCHOOLS_URL` / `SCHOOL_LIMIT` | ai-service env | — / `3` | 院校工具地址与条数；未配置则 school 意图退回普通链路 |
| `INTERNAL_TOKEN` | 双侧 env | — | 内网工具服务令牌（刻意不入库） |
| `WEB_SEARCH_ENABLED` | ai-service env | `true` | 关闭后图里不存在 web 节点（4 节点链路） |
| `TOOL_TIMEOUT_MS` | ai-service env | `800` | 单个工具节点超时；超时按"零命中"降级，不中断回答 |
| `TOOL_BUDGET` | ai-service env | `3` | 单轮最多执行的工具节点数；超出按"结构化 > 个人 > 网页"优先级裁剪 |
| `CONTEXT_TOKEN_TTL` | backend env | `60s` | 用户上下文令牌有效期（§10.7），过期即拒 |
| 提示词库 | 管理端 `/admin/monitor` | 代码默认 | 基础规则 / 分意图提示 / 附加规则热更 |
| 意图关键词 | `graph.py INTENT_RULES` | — | 修改后重启 ai-service；需补对应单测 |

---

## 8. 验证与实测记录

- **测试**：Rust 142 个单测全过（含 gate_by_score/dedup 6 个新用例）；Python 74 个单测全过（含直答 2 节点、school 子图拓扑断言）；前端构建通过。
- **端到端实测**（浏览器零 pageerror）：
  - "你好" → router→answer，**2 节点**，标题"通用咨询 Agent"；
  - "考研报名流程" → **5 节点**（联网开），标题"升学规划 Agent"；
  - "清华分数线" → **6 节点**，标题"院校库 Agent"，word_similarity 0.8 命中，最低位次与院线分数进上下文，回答输出院线表格，来源抽屉展示带 985 徽标的院校卡；
  - 检索条数浮动 4 / 1（兜底 0.417）/ 6，不再恒为 5；
  - "请假三天" → 2 节点直答，正确声明范围外并指引辅导员。
- **回归修复**：`考研报名的流程`曾命中 campus 泛词"流程"被误判直答 → 泛词已从清单移除。

---

## 9. 后续泛化路线（结合三端功能扩展）

当前子图的工具层只有两个"公共"数据源（知识库、院校库）。下一阶段的泛化方向是：**把三端已有业务数据变成意图子图可调用的工具**，让 AI 回答从"通用建议"升级为"基于我的数据"。扩展统一遵循一条铁律：

> **新工具 = 一个内网接口 + 一个图节点 + 一类引用卡**，且必须携带 `user_id` 做行级鉴权过滤（学生只能查到自己的数据），调用记录进 `agent_runs` 可审计。

### 9.1 AI 引擎侧（既有方向，优先级不变）

| 方向 | 内容 | 优先级 |
| --- | --- | --- |
| **B. 联网升级** | 搜索只取 URL，正文由服务端直读后注入上下文（当前仅摘要，长文信息损失大）；豆包搜索每月 500 次限额已自动降级抓取 | 高 |
| **C. 高考分数线入库** | `admission_records.exam_type` 目前仅 kaoyan/baoyan/liuxue，高考数据需独立入库或扩枚举，school 意图才能覆盖本科择校 | 中 |
| **意图分类升级** | 关键词路由 → 小模型/embedding 意图分类（保留关键词做快路径与兜底），解决同义改写漏召回 | 中 |
| **多意图复合** | "清华的就业情况"同时命中 school+career，可考虑意图加权融合两个子图的检索结果 | 低 |

### 9.2 学生端联动：AI 问答接"我的数据"

| 新工具节点 | 数据来源（已有功能） | 触发场景与效果 | 优先级 |
| --- | --- | --- | --- |
| `profile_context` | 学生档案（`student_profiles`、技能标签） | career/study 意图自动注入"软件工程·2023 级·技能：Java/Redis…"，回答自动个性化（"以你的技术栈…"），不用反复追问背景 | **高** |
| `job_match` | 人岗双向匹配（匹配分/命中技能/待补技能） | "有什么适合我的岗位" → 引用卡带匹配分与命中技能，动作卡片跳 `/jobs` | **高** |
| `resume_diagnosis` | 简历中心 + AI 简历解析 | "我的简历怎么改" → 按已存简历分区给诊断，与教师批注呼应 | 中 |
| `plan_progress` | 升学规划 + 备考打卡/模考记录 | study 意图带"你本周打卡 3/5、距离初试 45 天"，规划建议落在真实进度上 | 中 |
| `assessment_context` | 霍兰德六维测评结果 | career 意图注入 RIASEC 代码，岗位建议与测评结论互相印证 | 中 |
| `application_status` | 投递/面试/Offer 状态机 | "我投到哪一步了" → 时间线引用卡 + 下一步动作提醒（面试改期、Offer 截止） | 低 |

### 9.3 教师端联动：AI 作为辅导效率工具

| 新能力 | 数据来源（已有功能） | 触发场景与效果 | 优先级 |
| --- | --- | --- | --- |
| 简历 AI 预审意见 | 教师简历审核队列（待审列表） | 教师打开审核详情前，AI 已生成结构化预审意见（分区完整性、表述问题、与目标岗位的匹配缺口），教师复核后采纳/驳回——`agent_runs` 天然承载审核链 | **高** |
| 推荐理由生成 | 教师按职位推荐学生 | 生成推荐语草稿（命中技能、项目亮点），教师编辑后提交，替代空白模板 | 中 |
| 学情问答 | 教师工作台看板聚合 | "哪些学生投递停滞超过两周" → rule 引擎聚合结果直接作答，复用报告 `pending/running/done` 状态机 | 中 |
| 咨询回复辅助 | 师生咨询会话 | 会话摘要 + 建议回复要点（教师侧草稿，不代发） | 低 |

### 9.4 管理端联动：AI 治理 AI

| 新能力 | 数据来源（已有功能） | 触发场景与效果 | 优先级 |
| --- | --- | --- | --- |
| 报告 `llm` 引擎 | 分析报告（`engine` 字段已预留 `rule`/`llm`） | 大盘 + 简历聚合喂给 LLM 生成叙事化报告，与 rule 引擎并存可切换 | **高** |
| 检索质量看板 | `agent_runs`（node_stats 含 hits/score） | 聚合"低分命中/零命中"查询 Top N → 提示管理员补充语料或调整 `RAG_MIN_SCORE`，形成检索质量闭环 | 中 |
| 标签治理建议 | 对话语料 + 标签字典（skill 分类） | 从对话中挖掘高频未收录技能词 → 管理端提示"建议新增标签"，一键入 `tags` | 中 |
| 意图路由回归评测 | `INTENT_RULES` + 真实问答样本 | 管理端跑批评测意图分类准确率，改动关键词前先看回归结果 | 低 |

### 9.5 优先级总览与依赖

```
第 1 批（个性化地基）：profile_context → B. 正文直读 → 报告 llm 引擎 / 简历 AI 预审
第 2 批（数据工具化）：job_match → plan_progress → assessment_context → 检索质量看板
第 3 批（智能增强）  ：意图分类升级 → 多意图复合 → C. 高考入库 → 其余低优项
```

依赖关系：`profile_context` 是 career/study 全部个性化工具的**前置**（提供用户画像底座）；`job_match` 依赖组合推荐接口暴露为内网工具；教师端能力依赖 `agent_runs` 审计与状态机复用，均不阻塞 AI 引擎侧的 B/C 两项。

**角色边界原则**（与 §11 呼应）：同一条意图子图服务三类角色，差异只体现在**上下文注入与工具白名单**——学生注入个人画像、教师注入班级聚合视图、管理员注入全量审计视角；子图拓扑与可解释呈现（§5）保持一致，不为角色另建图。

> 本章是路线级清单；**每个 Agent 的触发词、工具链、引用卡、权限与落地批次**在 §10 给出可执行设计。

---

## 10. Agent 与工具扩展设计（v1.1）

§9 回答了"要接哪些数据"，本章回答**"怎么组织这些能力"**：Agent 不再是散落在四处的配置，而是一条注册表记录；工具不再是特例代码，而是一份契约。目标是把扩展成本从"改 5 个地方"降到"加 1 条记录"。

### 10.0 注册表模型：一个 Agent 是什么

现状是"意图、显示名、提示词、工具、前端按钮"分散在 Python 与 Vue 两侧；Agent 一多就会互相牵连。收敛为单一注册表：

```python
@dataclass(frozen=True)
class AgentSpec:
    label: str                  # 显示名（前端 i18n agents.<intent> 同步）
    keywords: tuple[str, ...]   # 触发信号（强信号词，泛词不入）
    tools: tuple[str, ...]      # 工具白名单，空 = 直答
    prompt: str                 # prompts.py 的 INTENT_PROMPTS key
    citations: tuple[str, ...]  # 该 Agent 会产出的引用类别（决定抽屉分型）
    actions: tuple[dict, ...]   # 入口按钮（label_key + path），随 meta 帧下发
    roles: tuple[str, ...]      # 可见角色：student / teacher / admin
    tier: str                   # L0 直答 / L1 单源 / L2 多源 / L3 循环

AGENTS: dict[tuple[str, str], AgentSpec] = {
    ("student", "job"): AgentSpec(
        label="岗位匹配 Agent",
        keywords=("有什么岗位", "招什么", "在招", "薪资", "实习岗位", "适合我", "匹配"),
        tools=("profile_context", "job_match"),
        prompt="job",
        citations=("job",),
        actions=({"label_key": "actions.browseJobs", "path": "/jobs"},),
        roles=("student",),
        tier="L2",
    ),
    # …其余 15 个见 §10.1
}
```

`build_graph` 由图遍历注册表生成节点与条件边，`INTENT_RULES` / `AGENT_LABELS` / `DIRECT_INTENTS` 全部由 `AGENTS` **派生**（不再手写三份）：

```python
spec = AGENTS.get((role, intent)) or AGENTS[(role, "general")]
for name in spec.tools:                    # 工具即节点：白名单决定拓扑
    graph.add_node(name, wrap(name, TOOL_LABELS[name], tool_node(TOOLS[name])))
```

**复杂度分级**（决定节点数与前端观感）：

| 级别 | 链路形态 | 节点数 | 典型 |
| --- | --- | --- | --- |
| **L0 直答** | router → answer | 2 | 问候、身份、范围外事务 |
| **L1 单源** | router → retrieve → compose → answer | 4 | 通用咨询、就业方法类 |
| **L2 多源** | router → retrieve → tool(并行) → compose → answer | 5~6 | 院校库、岗位匹配、简历诊断 |
| **L3 循环** | router → tool → 追问 → tool → compose | 7+ | 面试陪练（多轮问答） |

> 分级不是标签，而是**成本契约**：L2 每轮工具调用 ≤3、注入上下文 ≤1500 字/工具；L3 必须有轮次上限（默认 3 轮）与显式中止按钮。

### 10.1 Agent 全景：16 个（现有 4 + 新增 12）

学生端 11 个（含 4 个现有）、教师端 3 个、管理端 2 个。下表 17 行——「通用咨询 Agent」占了 `general` 与 `chitchat/campus` 两种意图，是同一个 Agent 的两条链路。`状态`列：已上线 / A 批 / B 批 / C 批（批次见 §10.9）。

| # | Agent | 意图 | 角色 | 触发信号（示例） | 工具链 | 引用卡 | 分级 | 状态 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 通用咨询 Agent | `general` | 全 | 未命中领域词 | `rag` | knowledge | L1 | 已上线 |
| 2 | 通用咨询 Agent | `chitchat` / `campus` | 全 | 你好 / 请假 / 宿舍 | —（直答，范围外声明） | — | L0 | 已上线 |
| 3 | 院校库 Agent | `school` | 全 | 清华分数线 / 位次 / 冲稳保 | `schools` → `school_majors` → `admission_trend` | school | L2 | 已上线（专业线/趋势为 A、B 批） |
| 4 | 升学规划 Agent | `study` | 学生 | 考研 / 保研 / 推免 / 留学 | `rag` → `plan_progress` →（`schools`） | plan / knowledge | L2 | 已上线（`plan_progress` 为 B 批） |
| 5 | 就业辅导 Agent | `career` | 学生 | 简历怎么写 / 面试技巧 / 三方 | `rag` →（`holland_context`） | knowledge | L1 | 已上线 |
| 6 | **岗位匹配 Agent** | `job` | 学生 | 有什么岗位 / 在招 / 薪资 / 适合我 | `profile_context` ∥ `job_match` | job | L2 | **A 批** |
| 7 | **简历诊断 Agent** | `resume` | 学生 / 教师 | 我的简历怎么改 / 匹配度 / 哪里弱 | `resume_context` →（`job_match`） | resume | L2 | **B 批** |
| 8 | **面试陪练 Agent** | `interview` | 学生 | 模拟面试 / 面试题 / 追问 / 紧张 | `rag`(题库) → `interview_schedule` → 多轮追问 | interview | L3 | **C 批** |
| 9 | **测评解读 Agent** | `assessment` | 学生 | 霍兰德 / 职业倾向 / 我适合什么 | `holland_context` → `job_match` | assessment / job | L2 | **B 批** |
| 10 | **政策情报 Agent** | `policy` | 全 | 政策 / 通知 / 报名截止 / 时间节点 | `policy_search` →（`web_search`） | policy | L2 | **B 批** |
| 11 | **档案助手 Agent** | `profile` | 学生 | 我的档案 / 完善资料 / 我够格吗 | `profile_context` →（`rag`） | profile | L1~L2 | **A 批** |
| 12 | **去向登记 Agent** | `destination` | 学生 | 毕业去向 / 三方 / 档案派遣 | `destination_status` → `rag` | destination | L1 | **C 批** |
| 13 | **简历预审 Agent** | `resume_review` | 教师 | 预审一下 / 这条简历 / 建议通过吗 | `review_queue` → `resume_context` → `job` 要求 | review | L2 | **B 批** |
| 14 | **学情分析 Agent** | `class_insight` | 教师 | 哪些学生停滞 / 通过率 / 班里情况 | `class_stats` →（`kb_gap`） | stats | L2 | **C 批** |
| 15 | **咨询辅助 Agent** | `consult_assist` | 教师 | 怎么回复他 / 会话摘要 / 这个学生情况 | `consultation_thread` →（`class_stats`） | consult | L1~L2 | **C 批** |
| 16 | **知识治理 Agent** | `kb_governance` | 管理员 | 哪些问题答不上 / 该补什么文档 | `kb_gap` → 标签建议 | gap | L2 | **B 批** |
| 17 | **运营分析 Agent** | `ops_insight` | 管理员 | 用量 / 意图分布 / 成本 | `runs_stats` → `reports`(llm) | runs | L2 | **C 批** |

### 10.2 三个关键拆分

新增 Agent 不是"再堆一个名字"，每一处拆分都对应现有路由的真实缺陷：

1. **`career` 拆出 `job`**：现有 `career` 关键词含"岗位 / 招聘 / 秋招 / 实习"，"简历怎么写"和"有什么岗位适合我"落进同一个 Agent，但前者只需要知识库、后者需要人岗匹配数据。拆分口径：**方法类留在 `career`，检索类进 `job`**；同时把"岗位/在招/薪资/实习岗位/适合我"从 `career` 清单移出（顺序上 `job` 在 `career` 之前），否则会被旧清单吃掉。
2. **`resume` 与 `resume_review` 按角色分流**：同为"简历"，学生问的是"怎么改"，教师问的是"该不该通过"。二者的工具白名单、提示词、落库副作用完全不同，**用角色维度区分，而不是在同一个 Agent 里 if/else**。
3. **`policy` 独立于 `study`**：政策类问题的价值在"生效时间 / 适用人群 / 截止日"三个结构化字段，与"考研怎么复习"的方法论回答不是一类；独立后引用卡可以做成条款卡（带时间轴），而不是普通知识库片段。

### 10.3 工具契约：一份 ToolSpec 管到底

所有工具走同一形状，Python 侧一张表、Rust 侧一个路由：

```python
@dataclass(frozen=True)
class ToolSpec:
    name: str                # 同时是节点名，前端直接展示
    label: str               # 「岗位匹配」等人可读名
    layer: str               # L1 公共事实 / L2 个人上下文 / L3 角色聚合
    endpoint: str            # /internal/tools/{name}
    citation: str | None     # 产出的引用 category，None = 不产引用
    scope: str               # public / self / teacher_scope / admin
    timeout_ms: int = 800
    max_items: int = 3       # 注入条数上限（不是检索条数）
    priority: int = 50       # 预算裁剪时的保留优先级，数字越小越先保留
```

统一协议：

```
POST /internal/tools/{name}
Header  X-Internal-Token: <服务令牌>        # 服务身份
        X-Context-Token: <用户上下文令牌>   # 用户身份（§10.7）
Body    { "query"?: str, "limit"?: int, "filters"?: {...} }
Resp    { "data": { "hits": [ ... ], "meta": { "count": n, "ms": n, "degraded": bool } } }
```

四条硬约束：

- **`user_id` 永不来自 body**，只从 `X-Context-Token` 解出——避免 Python 侧传任意 uid 越权读数据。
- **失败返回空 hits + `degraded:true`，不返回 5xx**：工具挂了要能继续回答（沿用现有 web/school 的静默降级语义）。
- **`max_items` 是注入上限而非检索上限**：检 8 条、只喂 3 条，余量留给抽屉展示。
- **一个工具只产出一类引用**：引用粒度 = 工具粒度 = 权限粒度，三者不能错位。

### 10.4 工具全景：三层 19 个

#### L1 公共事实层（无用户身份，可缓存）

| 工具 | 数据来源 | 入参 → 出参要点 | 引用 | 状态 |
| --- | --- | --- | --- | --- |
| `rag` | `documents` / `document_chunks` | query, limit → 片段/标题/score | knowledge | 已上线 |
| `schools` | `institutions` ⨝ `admission_records`(LATERAL) | query, limit → 院校/层级/最低位次/最低分 | school | 已上线 |
| `school_majors` | `majors` ⨝ `admission_records` | query(院校+专业), year → 专业线/计划数/报录比 | school_major | A |
| `admission_trend` | `admission_records` 按 year 序列 | institution_id, major_id → 近 3 年分数/位次序列 | trend | B |
| `policy_search` | `articles` / `announcements` + `tags(article_category)` | query, deadline_from → 标题/生效时间/适用人群/链接 | policy | B |
| `web_search` | 外部搜索 + 抓取 | query → 标题/摘要/URL/site | web | 已上线 |

#### L2 个人上下文层（必须带 `self` 作用域）

| 工具 | 数据来源 | 入参 → 出参要点 | 引用 | 状态 |
| --- | --- | --- | --- | --- |
| `profile_context` | `student_profiles` + `users` + `tags(kind=skill)` | ctx.uid → 年级/专业/班级/GPA/目标方向/技能[] | profile | A |
| `job_match` | `jobs.skills` × 学生技能标签 + 匹配打分 | ctx.uid, query, limit → 岗位/匹配分/命中技能/待补技能/截止 | job | A |
| `resume_context` | `resumes.content` + `resume_reviews` | ctx.uid, resume_id? → 主简历分区/版本/教师批注 | resume | B |
| `plan_progress` | `study_plans` + `study_targets` + `plan_checkins` | ctx.uid → 目标任务/本周打卡/模考曲线/初试倒计时 | plan | B |
| `holland_context` | `holland_results` | ctx.uid → RIASEC 六维/代码/测评时间 | assessment | B |
| `interview_schedule` | `interviews` | ctx.uid → 轮次/时间/方式/改期次数/反馈 | interview | C |
| `application_status` | `applications` + `application_events` + `offers` | ctx.uid, job_id? → 状态流水/面试安排/Offer 截止 | application | C |
| `destination_status` | `career_outcomes` | ctx.uid → 去向类型/审核状态/驳回原因/缺材料 | destination | C |

#### L3 角色聚合层（作用域收窄到"本人管辖范围"）

| 工具 | 数据来源 | 入参 → 出参要点 | 引用 | 状态 |
| --- | --- | --- | --- | --- |
| `review_queue` | `resumes(status=submitted)` ⨝ `jobs(publisher_id=ctx.uid)` | ctx.uid, limit → 待审简历/目标岗位/等待时长 | queue | B |
| `class_stats` | `applications` / `interviews` / `offers` 聚合 | ctx.uid(教师), range → 停滞学生/面试通过率/去向分布 | stats | C |
| `consultation_thread` | `consultations` + `consultation_messages` | consultation_id → 最近 N 条 + 主题 | consult | C |
| `kb_gap` | `agent_runs.node_stats` 聚合 | range, top → 零命中/低分查询 Top N | gap | B |
| `runs_stats` | `agent_runs` | range → 意图分布/工具耗时/错误率/token | runs | C |

### 10.5 编排策略：确定性工具路由

**不用 LLM 自由 function calling**，是本文最重要的一个取舍，三条理由：

| 维度 | 确定性路由（注册表白名单） | LLM 自主选工具 |
| --- | --- | --- |
| 可预测性 | 同样的问题必然走同样的节点，可写单测断言拓扑 | 同问两次可能走不同路径，回归难 |
| 成本/延迟 | 0 额外 token，工具数在编译期确定 | 每次至少 1 次额外推理，延迟 +300~800ms |
| 可解释性 | 轨迹图就是执行路径，用户看得懂 | 需要额外解释"为什么调这个工具" |

折中：**`general` 意图保留一个轻量 `tool_planner`**（≤300 token 的选择调用，只能在白名单内挑，挑不中就按 L1 单源走）。它只影响"选哪些工具"，不改变"工具能做什么"，风险可控。

**并行编排**：无依赖的工具并行，有依赖的串行。例如"有什么岗位适合我"：

```
router ─┬─► profile_context ─┐
        └─► job_match ───────┴─► compose_prompt ─► answer
```

LangGraph 中两条边汇入同一节点即为 join（等最慢的分支）。两个要点：

1. **耗时口径必须改**：现有前端把 `elapsed_ms` 求和作为"链路耗时"，并行后会双计。改为**关键路径**：`max(started_at + elapsed_ms) - min(started_at)`，`agent_runs.total_cost_ms` 也用同一口径。
2. **轨迹行不合并**：并行工具各占一行、同一 tick 点亮，用户能看出"这两件事是同时做的"——合并成一行反而丢失了并行的信息。

**依赖与预算**：`job_match` 依赖 `profile_context` 的技能标签，但为了并行，让 `job_match` 自己在 Rust 侧读一次画像（服务端 join），**用一次重复读换掉一个串行节点**——工具之间不共享内存状态，是并行编排的前提。

### 10.6 上下文装配顺序与预算

多工具命中时的注入顺序固定为（沿用 §4.3 的"结构化优先"原则）：

```
【个人档案】>【院校库数据】>【岗位匹配】>【规划进度】>【知识库片段】>【政策条款】>【网络检索结果】
```

理由：越靠前越"确定且属于你"，模型对个人事实的引用优先级应高于通用语料；网络结果永远垫底（时效补充）。

预算（单轮）：总注入 ≤4000 字；单工具 ≤1500 字；超预算按工具 `priority` 逆序丢弃整块，**不做截断拼接**（半截数据比没有数据更危险）。丢弃后 `node_stats[i].detail.truncated = true`，抽屉仍展示完整 hits。

### 10.7 权限与审计：用户上下文令牌

**现状缺口**：内网工具只有 `INTERNAL_TOKEN`（服务级、全局共享），Python 侧若传 `user_id` 即可读任意学生数据——一旦 AI 服务被攻破或提示词注入诱导工具调用，就是横向越权。

**方案**：Rust 在处理 `chat/stream` 时签发短时令牌，Python 原样透传：

```
X-Context-Token = base64(payload) + "." + HMAC-SHA256(secret, payload)
payload = { "uid": "...", "roles": ["student"], "exp": now+60s, "jti": "..." }
```

- 内网工具**验签后只接受 token 里的 `uid`**，body 里的任何用户标识一律忽略（并记审计告警）。
- `scope` 校验在工具内完成：`self` 校验 `uid == 目标学生`；`teacher_scope` 校验该学生确在教师的指导/投递关系内；`admin` 校验 `roles` 含 admin。
- `exp` 60 秒，仅够一次会话内多工具调用；泄露窗口极小。

**审计**：每个工具节点在 `agent_runs.node_stats[i].detail` 写 `{tool, hits, ms, status, scope, truncated}`。前端抽屉的每条来源带 `tool` 字段，可从"这条引用"回溯到"哪次调用、什么作用域"——这是 AI 回答可追责的最小闭环。

### 10.8 前端配合：三处改动

Registry 驱动后，前端工作量被压到最低：

1. **抽屉分型**：`category` 新增 `job / resume / plan / assessment / interview / policy / destination / queue / stats`。复用现有卡片骨架（标题 + 徽标 + 摘要 + 分数条 + 跳转），每类只写一份 3~5 行的字段映射，不新建组件。
2. **工具行**：一次调用一行（工具名 + 命中数 + 耗时），`detail.degraded` 时显示"降级"灰色小字；并行时同 tick 出现。
3. **`actions` 由 meta 帧下发**：替代前端 `ACTION_LINKS` 硬编码——入口按钮变成后端配置（`label_key + path`），加 Agent 不用改前端；i18n key 随 payload 给，前端只负责渲染。

### 10.9 分批落地与依赖

```
Wave A（个人底座，必须先做）
  Context-Token 验签 → profile_context → 档案助手 Agent → job_match → 岗位匹配 Agent
                                        ↘ school_majors（院校库扩专业线）

Wave B（闭环与治理）
  简历诊断 Agent（resume_context）→ 简历预审 Agent（review_queue）
  测评解读 Agent（holland_context）→ 政策情报 Agent（policy_search）
  知识治理 Agent（kb_gap）

Wave C（角色扩展）
  面试陪练（L3，需轮次管理）→ 学情分析（class_stats）→ 咨询辅助 → 去向登记 → 运营分析
```

依赖关系（只列硬依赖，其余可并行）：

| 能力 | 硬依赖 | 说明 |
| --- | --- | --- |
| 任何 L2 个人工具 | `Context-Token` | 没有行级鉴权就不允许上线个人数据工具 |
| 岗位匹配 / 简历诊断 / 测评解读 | `profile_context` | 画像与技能标签是匹配打分与诊断基线 |
| 简历预审 | `review_queue` 的教师作用域 | 只能审"本人发布职位收到的简历" |
| 学情分析 / 运营分析 | `agent_runs` 工具字段（§10.7） | 没有工具级明细就无法聚合质量指标 |
| 面试陪练 | 轮次上限 + 中止按钮 | L3 是唯一有循环的形态，必须先有刹车 |

### 10.10 不做什么（边界）

| 不做 | 原因 |
| --- | --- |
| 开放式自主 Agent（ReAct 无限循环） | 延迟、成本、审计三不可控；学生场景要求"看得懂为什么这么答" |
| 跨用户数据工具 | 教师只能看本人指导学生；管理员只看聚合，不看明文简历 |
| 写入型工具自动执行 | 档案/去向/简历修改只产出**草稿**，用户确认后走原业务 API（AI 不直接落库） |
| "万能工具"（一个接口返回所有字段） | 工具粒度 = 引用卡粒度 = 权限粒度，合并三者会同时损失可解释性与安全性 |
| 工具内做业务决策 | 匹配分、审核结论由业务层算，AI 只负责解释与组织语言（避免"AI 说了算"） |

### 10.11 度量口径

上线后按周看，指标全部可从 `agent_runs` 与 `chat_feedbacks` 算出：

| 指标 | 定义 | 目标 | 数据源 |
| --- | --- | --- | --- |
| 工具命中率 | `hits > 0` 的工具调用占比 | ≥ 60% | `node_stats.detail.hits` |
| 零命中率 | 执行了工具但 0 命中的占比 | ≤ 25% | 同上 |
| 链路耗时 P95 | 关键路径耗时（非求和） | ≤ 6s | `total_cost_ms` |
| 工具错误率 | `status=error` 占比 | ≤ 3% | `node_stats.detail.status` |
| 每轮工具数 | 平均调用工具节点数 | ≤ 3 | `agent_runs` 计数 |
| 意图准确率 | 人工抽检 100 条 | ≥ 90% | 抽样标注 |
| 引用点击率 | 抽屉打开 / 有引用的回答 | ≥ 15% | 前端埋点 |

---

## 11. 设计总结

本设计的泛化能力可归纳为六条原则，后续扩展请遵守：

1. **配置优于硬编码**：意图、Agent 名、直答集合、工具白名单、入口按钮全部是注册表（§10.0），新增能力不加分支。
2. **按需而非常驻**：工具节点仅在意图命中且服务可用时存在于图中；引用卡随数据出现，不预查、不占位。
3. **质量优于数量**：检索宁缺毋滥（阈值门控 + 去重 + 兜底声明），来源条数反映真实命中。
4. **可解释贯穿全程**：每个决策（意图依据、节点耗时、每条来源、每次工具调用）都有面向用户的呈现；解释不了的能力不做。
5. **角色约束工具面**：三端共享同一套子图拓扑，差异只体现在上下文注入与工具白名单；所有个人数据工具必须带用户上下文令牌做行级鉴权（§10.7）并进 `agent_runs` 审计。
6. **工具即产品面**：工具的输出形状直接决定引用卡与可行动作——**工具粒度 = 引用粒度 = 权限粒度**，三者一旦错位，可解释性与安全性会同时受损。

> 演进路线：v1.0 解决"一条链路自适应"，v1.1（§10）解决"能力怎样低成本、安全地长出来"。下一步的关键不是加更多 Agent，而是把 `Context-Token` 与工具指标闭环落地——前者决定能不能接个人数据，后者决定该不该继续加工具。
