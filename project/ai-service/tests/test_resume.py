"""离线自测：简历文本抽取（老 .doc 编码 / 伪装格式 / 扫描件判定）。

运行：`python -m unittest discover -s tests -v`（工作目录 ai-service/）
"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from app.resume import ExtractError, _text_score, extract_document  # noqa: E402

_OLE_MAGIC = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"


def _ole_doc(body: str) -> bytes:
    """OLE 头 + 512 字节结构占位 + UTF-16LE 正文，模拟真实 .doc 的布局。"""
    return _OLE_MAGIC + b"\x00" * 512 + body.encode("utf-16-le")


class DocExtractTest(unittest.TestCase):
    def test_utf16_chinese_body(self):
        """Word 97 正文是 UTF-16LE：必须完整抽到中文，而不是 utf-8 猜出来的碎片。"""
        body = (
            "张三\r\n"
            "电话：13800138000\r\n"
            "邮箱：zhangsan@example.com\r\n"
            "教育经历：某某大学 计算机科学与技术 2022-2026\r\n"
            "技能：Rust、Python、Vue、MySQL"
        )
        result = extract_document("简历.doc", _ole_doc(body))
        self.assertEqual(result.kind, "doc")
        self.assertIn("张三", result.text)
        self.assertIn("计算机科学与技术", result.text)
        self.assertIn("13800138000", result.text)

    def test_doc_disguised_as_rtf(self):
        """有的 .doc 其实是 RTF：\\'xx 按 GB18030 还原中文。"""
        rtf = (
            r"{\rtf1\ansi\ansicpg936 {\fonttbl{\f0 SimSun;}}\f0 "
            r"\'d5\'c5\'c8\'fd\par \'bd\'cc\'d3\'fd\'be\'ad\'c0\'fa\par "
            r"\'bc\'bc\'c4\'dc\'a3\'baRust\'a1\'a2Python"
        )
        result = extract_document("resume.doc", rtf.encode("ascii"))
        self.assertIn("张三", result.text)
        self.assertIn("教育经历", result.text)

    def test_doc_disguised_as_html(self):
        html = (
            "<html><head><style>p{color:red}</style></head><body>"
            "<p>姓名：李四</p><p>电话：13900139000</p><p>专业：软件工程</p></body></html>"
        )
        result = extract_document("resume.doc", html.encode("utf-8"))
        self.assertIn("李四", result.text)
        self.assertIn("软件工程", result.text)

    def test_broken_doc_reports_legacy_code(self):
        """读不到正文时要给 LEGACY_DOC，而不是笼统的"解析失败"。"""
        with self.assertRaises(ExtractError) as ctx:
            extract_document("broken.doc", _OLE_MAGIC + b"\x00" * 800)
        self.assertEqual(ctx.exception.code, "LEGACY_DOC")

    def test_not_word_at_all(self):
        with self.assertRaises(ExtractError) as ctx:
            extract_document("x.doc", b"just plain text, not a word file at all")
        self.assertEqual(ctx.exception.code, "BAD_FILE")

    def test_prefixed_bad_extension(self):
        with self.assertRaises(ExtractError) as ctx:
            extract_document("x.txt", b"hello world")
        self.assertEqual(ctx.exception.code, "UNSUPPORTED_TYPE")

    def test_empty_file(self):
        with self.assertRaises(ExtractError) as ctx:
            extract_document("x.pdf", b"")
        self.assertEqual(ctx.exception.code, "EMPTY_FILE")


class ScoreTest(unittest.TestCase):
    def test_mixed_text_beats_pure_cjk_garbage(self):
        """GB 乱码会解出超长纯汉字串，不能让它压过真实正文。"""
        readable = "张三\r\n电话：13800138000\r\n教育经历：某某大学 计算机科学与技术"
        garbage = "汉" * 300
        self.assertGreater(_text_score(readable), _text_score(garbage))


class ScannedPdfTest(unittest.TestCase):
    def test_blank_pdf_raises_scanned_error(self):
        try:
            from pypdf import PdfWriter
        except ImportError:  # pragma: no cover - 本地没装 pypdf 时跳过
            self.skipTest("pypdf 未安装")
        import io

        writer = PdfWriter()
        writer.add_blank_page(width=595, height=842)
        buf = io.BytesIO()
        writer.write(buf)
        with self.assertRaises(ExtractError) as ctx:
            extract_document("scan.pdf", buf.getvalue())
        self.assertIn(ctx.exception.code, ("SCANNED_PDF", "EMPTY_TEXT"))


if __name__ == "__main__":
    unittest.main()
