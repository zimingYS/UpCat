"""提示词库解析测试：管理端片段如何覆盖/追加代码默认值。

重点验证「提示词库不可用时绝不能影响对话」——空库必须完整回落到 `prompts.py`。
"""

import unittest

from app import promptlib
from app.promptlib import Library
from app.prompts import BASE_RULES, INTENT_PROMPTS, system_prompt


class BuildTest(unittest.TestCase):
    def test_splits_base_intent_and_extras(self):
        library = promptlib._build(
            [
                {"slug": "extra_two", "content": "第二条附加", "sort_order": 30},
                {"slug": "intent_study", "content": "升学侧重", "sort_order": 10},
                {"slug": "base", "content": "基础规则", "sort_order": 0},
                {"slug": "extra_one", "content": "第一条附加", "sort_order": 20},
            ]
        )
        self.assertEqual(library.base, "基础规则")
        self.assertEqual(library.intents, {"study": "升学侧重"})
        # extras 按 sort_order 排，不受接口返回顺序影响
        self.assertEqual(library.extras, ("第一条附加", "第二条附加"))

    def test_ignores_blank_rows(self):
        library = promptlib._build(
            [{"slug": "base", "content": "   "}, {"slug": "", "content": "x"}]
        )
        self.assertTrue(library.is_empty())

    def test_first_base_wins(self):
        library = promptlib._build(
            [
                {"slug": "base", "content": "第一条", "sort_order": 0},
                {"slug": "base", "content": "第二条", "sort_order": 5},
            ]
        )
        self.assertEqual(library.base, "第一条")


class PromptMergeTest(unittest.TestCase):
    def test_empty_library_equals_code_defaults(self):
        """空库必须与改造前逐字一致，否则「上库」就改变了回答风格。"""
        actual = system_prompt("study", "片段内容")
        expected_base = BASE_RULES
        self.assertTrue(actual.startswith(expected_base))
        self.assertIn(INTENT_PROMPTS["study"], actual)
        self.assertIn("【知识库片段】\n片段内容", actual)

    def test_library_overrides_base_and_intent(self):
        library = Library(
            base="新的基础规则",
            intents={"study": "新的升学侧重"},
            extras=("禁止回答与升学就业无关的问题",),
        )
        prompt = system_prompt("study", "", library)
        self.assertIn("新的基础规则", prompt)
        self.assertIn("新的升学侧重", prompt)
        self.assertIn("附加规则：\n- 禁止回答与升学就业无关的问题", prompt)
        self.assertNotIn(BASE_RULES, prompt)
        # 没有检索结果时必须保留「明确告知」的兜底话术（直答意图除外）
        self.assertIn("没有检索到可用片段", prompt)

    def test_unknown_intent_falls_back_to_general(self):
        prompt = system_prompt("unknown_intent", "x", Library())
        self.assertIn(INTENT_PROMPTS["general"], prompt)

    def test_missing_intent_uses_default_even_if_other_overrides_exist(self):
        library = Library(base="改过的基础规则", intents={"study": "学业侧重"})
        prompt = system_prompt("career", "", library)
        self.assertIn("改过的基础规则", prompt)
        self.assertIn(INTENT_PROMPTS["career"], prompt)


class SnapshotTest(unittest.TestCase):
    def setUp(self) -> None:
        promptlib.reset_cache()

    def tearDown(self) -> None:
        promptlib.reset_cache()

    def test_snapshot_empty_before_first_fetch(self):
        self.assertTrue(promptlib.snapshot().is_empty())

    def test_snapshot_serves_cached_copy(self):
        library = Library(base="缓存里的规则")
        promptlib._CACHE = (promptlib.time.time(), library)
        self.assertEqual(promptlib.snapshot().base, "缓存里的规则")

    def test_expired_snapshot_returns_empty(self):
        library = Library(base="过期规则")
        promptlib._CACHE = (promptlib.time.time() - promptlib.TTL_SECONDS - 1, library)
        self.assertTrue(promptlib.snapshot().is_empty())


if __name__ == "__main__":
    unittest.main()
