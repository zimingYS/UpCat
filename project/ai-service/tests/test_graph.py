"""离线自测：不联网、不连库，验证路由、图装配与提示词拼装。

运行：`python -m unittest discover -s tests -v`（工作目录 ai-service/）
"""

from __future__ import annotations

import asyncio
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from app.config import Settings  # noqa: E402
from app.graph import build_messages, classify_with_reason, run_graph, stream_graph  # noqa: E402


def settings() -> Settings:
    return Settings(
        host="127.0.0.1",
        port=8000,
        llm_base_url="https://api.deepseek.com/v1",
        llm_api_key="",
        llm_model="deepseek-chat",
        llm_timeout=30,
        llm_max_tokens=512,
        vlm_base_url="",
        vlm_api_key="",
        vlm_model="",
        internal_token="test-token",
        rag_url="http://backend:8080/internal/tools/rag",
        rag_timeout=4,
        rag_limit=3,
        schools_url="",
        school_limit=5,
        # 联网搜索关闭：图里不建 web_search 节点，单测只覆盖知识库链路
        web_search_enabled=False,
        web_search_timeout=6,
        web_search_limit=4,
        web_search_provider="scrape",
        doubao_search_api_key="",
        doubao_search_url="https://open.feedcoopapi.com/search_api/web_search",
        api_key_url="",
        prompts_url="",
        history_limit=8,
        max_input_chars=2000,
    )


async def retriever_hit(query: str, limit: int) -> list[dict]:
    assert query
    return [
        {
            "chunk_id": "c1",
            "document_id": "d1",
            "document_title": "推免材料清单",
            "excerpt": "推免申请需提交成绩单、专业排名证明与两封副教授以上推荐信。",
            "score": 0.87,
            "heading_path": "第三章",
            "category": "policy",
        }
    ]


async def retriever_down(_query: str, _limit: int) -> list[dict]:
    raise RuntimeError("tool unavailable")


class ClassifyTest(unittest.TestCase):
    def test_out_of_scope_questions_fall_back_to_general(self) -> None:
        # 校内行政事务不设独立意图：不触发直答，按通用咨询走完整检索链路，
        # 由基础规则里的服务边界条款收口。
        self.assertEqual(classify_with_reason("宿舍几点熄灯？")[0], "general")
        self.assertEqual(classify_with_reason("奖学金怎么申请")[0], "general")

    def test_career_keywords(self) -> None:
        self.assertEqual(classify_with_reason("简历要写几页")[0], "career")

    def test_chitchat_goes_direct(self) -> None:
        # 问候/身份类问题走直答链路，不再按 general 跑全量检索
        self.assertEqual(classify_with_reason("你好")[0], "chitchat")
        self.assertEqual(classify_with_reason("你是谁")[0], "chitchat")

    def test_school_intent(self) -> None:
        # 院校/分数线/位次类问题触发院校库检索意图
        self.assertEqual(classify_with_reason("清华大学计算机分数线是多少")[0], "school")
        self.assertEqual(classify_with_reason("两所211院校怎么择校")[0], "school")
        self.assertEqual(classify_with_reason("考研政策")[0], "study")

    def test_unknown_falls_back_to_general(self) -> None:
        self.assertEqual(classify_with_reason("附近有什么好吃的")[0], "general")
        self.assertIn("未命中", classify_with_reason("附近有什么好吃的")[1])


async def school_hit(_query: str, limit: int) -> list[dict]:
    assert limit
    return [
        {
            "institution_id": "i1",
            "name": "清华大学",
            "level": "985",
            "province": "北京市",
            "city": "北京",
            "score": 0.71,
            "min_rank": 120,
            "min_rank_year": 2025,
            "latest_major": "计算机科学与技术",
            "latest_exam_type": "kaoyan",
            "latest_year": 2025,
            "latest_min_score": 353,
        }
    ]


class GraphTest(unittest.TestCase):
    def test_study_question_runs_retrieval_pipeline(self) -> None:
        state = asyncio.run(
            run_graph(settings(), None, "绩点怎么算", [], retriever=retriever_hit)
        )
        self.assertEqual(state["intent"], "study")
        self.assertEqual(len(state["citations"]), 1)
        self.assertIn("[1]《推免材料清单》", state["context"])
        nodes = [item["node"] for item in state["node_stats"]]
        self.assertEqual(nodes, ["router", "retrieve_knowledge", "compose_prompt"])
        self.assertIn("对等的资料来源", state["system_prompt"])
        self.assertNotIn("没有检索到可用片段", state["system_prompt"])

    def test_chitchat_goes_direct_without_retrieval(self) -> None:
        """直答链路：问候语只有路由一个图节点，且不产生引用。"""
        state = asyncio.run(
            run_graph(settings(), None, "你好", [], retriever=retriever_hit)
        )
        self.assertEqual(state["intent"], "chitchat")
        nodes = [item["node"] for item in state["node_stats"]]
        self.assertEqual(nodes, ["router"], "直答路径只应有路由节点，答案节点在图外")
        self.assertEqual(state["citations"], [])
        self.assertIn("对等的资料来源", state["system_prompt"])
        self.assertNotIn("没有检索到可用片段", state["system_prompt"], "直答意图不该带检索占位")

    def test_school_intent_runs_school_search_node(self) -> None:
        """院校意图：检索之后追加院校库节点，数据并入上下文与引用。"""
        state = asyncio.run(
            run_graph(
                settings(), None, "清华大学计算机分数线", [],
                retriever=retriever_hit, school_searcher=school_hit,
            )
        )
        self.assertEqual(state["intent"], "school")
        nodes = [item["node"] for item in state["node_stats"]]
        self.assertEqual(
            nodes, ["router", "retrieve_knowledge", "school_search", "compose_prompt"]
        )
        self.assertIn("【院校库数据】", state["context"])
        self.assertIn("[校1] 清华大学（985·北京市、北京）", state["context"])
        self.assertIn("最低分 353", state["context"])
        school_cites = [c for c in state["citations"] if c.get("category") == "school"]
        self.assertEqual(len(school_cites), 1)
        self.assertEqual(school_cites[0]["title"], "清华大学")
        self.assertEqual(school_cites[0]["min_rank"], 120)

    def test_retriever_failure_degrades_instead_of_raising(self) -> None:
        state = asyncio.run(
            run_graph(settings(), None, "怎么办", [], retriever=retriever_down)
        )
        self.assertEqual(state["citations"], [])
        retrieve_stats = [s for s in state["node_stats"] if s["node"] == "retrieve_knowledge"]
        self.assertEqual(retrieve_stats[0]["status"], "error")
        self.assertIn("没有检索到可用片段", state["system_prompt"])

    def test_stream_graph_emits_events_in_order(self) -> None:
        """流式执行：节点事件按完成顺序产出，引用在检索节点后立即下发。"""
        async def collect() -> list[tuple[str, object]]:
            events = []
            async for kind, data in stream_graph(
                settings(), None, "绩点怎么算", [], retriever=retriever_hit
            ):
                events.append((kind, data))
            return events

        events = asyncio.run(collect())
        kinds = [kind for kind, _ in events]
        # 每个节点 start + end 各一次；引用在检索节点完成后、装配节点开始前下发
        self.assertEqual(kinds, ["node"] * 4 + ["citations"] + ["node"] * 2 + ["state"])
        started = [d for k, d in events if k == "node" and d["status"] == "start"]
        ended = [d for k, d in events if k == "node" and d["status"] == "end"]
        self.assertEqual([s["node"] for s in started], ["router", "retrieve_knowledge", "compose_prompt"])
        self.assertEqual([e["node"] for e in ended], ["router", "retrieve_knowledge", "compose_prompt"])
        self.assertEqual(kinds.index("citations"), 4)
        route_stat = ended[0]
        self.assertEqual(route_stat["detail"]["route"], "study")
        self.assertIn("绩点", route_stat["detail"]["reason"])
        self.assertEqual(events[4][1][0]["title"], "推免材料清单")
        final = events[-1][1]
        self.assertEqual(final["intent"], "study")

    def test_messages_keep_history_order(self) -> None:
        state = {"system_prompt": "S", "question": "Q"}
        messages = build_messages(
            {**state, "history": [{"role": "user", "content": "上一句"}, {"role": "tool", "content": "忽略"}]}
        )
        self.assertEqual([m["role"] for m in messages], ["system", "user", "user"])
        self.assertEqual(messages[-1]["content"], "Q")


if __name__ == "__main__":
    unittest.main()
