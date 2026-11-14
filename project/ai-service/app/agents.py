"""Agent 注册表（`docs/AI泛化能力设计.md` §10.0 / §10.1）。

一个 Agent 就是一条 `AgentSpec`：显示名、触发词、工具白名单、提示词 key、引用类别、
入口按钮、可见角色、复杂度分级。`INTENT_RULES` / `AGENT_LABELS` / `DIRECT_INTENTS`
全部由注册表**派生**，不再手写三份——新增 Agent 只加一条记录。

路由仍是确定性关键词（零 token、可单测）：顺序即优先级，`general` 兜底。
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any


@dataclass(frozen=True)
class AgentSpec:
    intent: str
    label: str
    keywords: tuple[str, ...] = ()
    tools: tuple[str, ...] = ()
    prompt: str = "general"
    citations: tuple[str, ...] = ()
    actions: tuple[dict[str, str], ...] = field(default_factory=tuple)
    roles: tuple[str, ...] = ("student", "teacher", "admin")
    tier: str = "L1"
    direct: bool = False


# 顺序即路由优先级。泛词不入关键词表（宁可落到 general 走完整链路）。
AGENTS: tuple[AgentSpec, ...] = (
    AgentSpec(
        intent="chitchat",
        label="通用咨询 Agent",
        keywords=(
            "你好", "您好", "嗨", "hi", "hello", "在吗", "谢谢", "感谢", "再见", "拜拜",
            "你是谁", "你叫什么", "你能做什么", "你会什么", "早上好", "中午好", "下午好",
            "晚上好", "晚安",
        ),
        tools=(),
        prompt="chitchat",
        tier="L0",
        direct=True,
    ),
    AgentSpec(
        intent="profile",
        label="档案助手 Agent",
        keywords=("我的档案", "我的资料", "我的信息", "完善资料", "补齐资料", "我够格吗", "我的技能"),
        tools=("profile_context",),
        prompt="profile",
        citations=("profile",),
        actions=({"label_key": "views.ai.studio.actions.profile", "path": "/profile"},),
        roles=("student",),
        tier="L1",
    ),
    AgentSpec(
        intent="school",
        label="院校库 Agent",
        keywords=(
            "院校", "分数线", "录取线", "录取分", "投档线", "位次", "985", "211", "双一流",
            "择校", "冲稳保", "冲一冲", "稳一稳", "保一保", "报录比", "招生简章", "大学", "学校",
        ),
        tools=("rag", "schools"),
        prompt="school",
        citations=("school",),
        actions=({"label_key": "views.ai.studio.actions.schools", "path": "/schools"},),
        tier="L2",
    ),
    AgentSpec(
        intent="study",
        label="升学规划 Agent",
        keywords=(
            "考研", "保研", "推免", "留学", "雅思", "托福", "绩点", "gpa", "选课",
            "挂科", "重修", "论文", "答辩", "毕业", "实习学分",
        ),
        tools=("rag",),
        prompt="study",
        actions=(
            {"label_key": "views.ai.studio.actions.plan", "path": "/plan"},
            {"label_key": "views.ai.studio.actions.schools", "path": "/schools"},
        ),
        tier="L1",
    ),
    AgentSpec(
        intent="job",
        label="岗位匹配 Agent",
        keywords=(
            "岗位", "在招", "招什么", "招聘", "薪资", "实习岗位", "适合我", "匹配",
            "秋招", "春招", "有什么工作", "转正",
        ),
        tools=("profile_context", "job_match"),
        prompt="job",
        citations=("job",),
        actions=(
            {"label_key": "views.ai.studio.actions.jobs", "path": "/jobs"},
            {"label_key": "views.ai.studio.actions.resume", "path": "/resume"},
        ),
        roles=("student",),
        tier="L2",
    ),
    AgentSpec(
        intent="career",
        label="就业辅导 Agent",
        keywords=("简历", "面试", "offer", "求职", "三方", "签约", "投递", "职业规划", "自我介绍"),
        tools=("rag",),
        prompt="career",
        actions=(
            {"label_key": "views.ai.studio.actions.resume", "path": "/resume"},
            {"label_key": "views.ai.studio.actions.interview", "path": "/interview"},
        ),
        tier="L1",
    ),
    AgentSpec(
        intent="general",
        label="通用咨询 Agent",
        tools=("rag",),
        prompt="general",
        actions=(
            {"label_key": "views.ai.studio.actions.news", "path": "/news"},
            {"label_key": "views.ai.studio.actions.consult", "path": "/consult"},
        ),
        tier="L1",
    ),
)

FALLBACK_INTENT = "general"

INTENT_RULES: list[tuple[str, tuple[str, ...]]] = [
    (spec.intent, spec.keywords) for spec in AGENTS if spec.keywords
]

AGENT_LABELS: dict[str, str] = {spec.intent: spec.label for spec in AGENTS}

DIRECT_INTENTS = frozenset(spec.intent for spec in AGENTS if spec.direct)

BY_INTENT: dict[str, AgentSpec] = {spec.intent: spec for spec in AGENTS}


def agent_for(intent: str, role: str = "student") -> AgentSpec:
    """取 Agent 规格；角色不在 `roles` 内时回落 `general`（学生专属能力不给教师用）。"""
    spec = BY_INTENT.get(intent) or BY_INTENT[FALLBACK_INTENT]
    if role not in spec.roles:
        return BY_INTENT[FALLBACK_INTENT]
    return spec


def plan_for(intent: str, role: str = "student") -> tuple[str, ...]:
    """该意图要执行的工具链（顺序即执行顺序）。"""
    return agent_for(intent, role).tools


def meta_actions(intent: str, role: str = "student") -> list[dict[str, Any]]:
    """入口按钮随 meta 帧下发：前端不再硬编码 `ACTION_LINKS`。"""
    return [dict(item) for item in agent_for(intent, role).actions]
