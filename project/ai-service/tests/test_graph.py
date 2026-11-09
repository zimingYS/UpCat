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
        internal_token="test-token",
        rag_url="http://backend:8080/internal/tools/rag",
        rag_timeout=4,
        rag_limit=3,
        history_limit=8,
        max_input_chars=2000,
    )


async def retriever_hit(query: str, limit: int) -> list[dict]:
    assert query
    return [
        {
            "chunk_id": "c1",
            "document_id": "d1",
            "document_title": "学生宿舍管理规定",
            "excerpt": "宿舍熄灯时间为 23:00，周末延长至 23:30。",
            "score": 0.87,
            "heading_path": "第三章",
            "category": "policy",
        }
    ]


async def retriever_down(_query: str, _limit: int) -> list[dict]:
    raise RuntimeError("tool unavailable")


class ClassifyTest(unittest.TestCase):
    def test_campus_keywords(self) -> None:
        self.assertEqual(classify_with_reason("宿舍几点熄灯？")[0], "campus")
        self.assertEqual(classify_with_reason("奖学金怎么申请")[0], "campus")

    def test_career_keywords(self) -> None:
        self.assertEqual(classify_with_reason("简历要写几页")[0], "career")

    def test_unknown_falls_back_to_general(self) -> None:
        self.assertEqual(classify_with_reason("你好")[0], "general")
        self.assertIn("未命中", classify_with_reason("你好")[1])
        self.assertEqual(classify_with_reason("考研政策")[0], "study")


class GraphTest(unittest.TestCase):
    def test_graph_collects_citations_and_stats(self) -> None:
        state = asyncio.run(
            run_graph(settings(), None, "宿舍几点熄灯", [], retriever=retriever_hit)
        )
        self.assertEqual(state["intent"], "campus")
        self.assertEqual(len(state["citations"]), 1)
        self.assertIn("[1]《学生宿舍管理规定》", state["context"])
        nodes = [item["node"] for item in state["node_stats"]]
        self.assertEqual(nodes, ["router", "retrieve_knowledge", "compose_prompt"])
        self.assertIn("资料里没有写明", state["system_prompt"])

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
                settings(), None, "宿舍几点熄灯", [], retriever=retriever_hit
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
        self.assertEqual(route_stat["detail"]["route"], "campus")
        self.assertIn("宿舍", route_stat["detail"]["reason"])
        self.assertEqual(events[4][1][0]["title"], "学生宿舍管理规定")
        final = events[-1][1]
        self.assertEqual(final["intent"], "campus")

    def test_messages_keep_history_order(self) -> None:
        state = {"system_prompt": "S", "question": "Q"}
        messages = build_messages(
            {**state, "history": [{"role": "user", "content": "上一句"}, {"role": "tool", "content": "忽略"}]}
        )
        self.assertEqual([m["role"] for m in messages], ["system", "user", "user"])
        self.assertEqual(messages[-1]["content"], "Q")


if __name__ == "__main__":
    unittest.main()
