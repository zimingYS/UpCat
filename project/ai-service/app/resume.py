"""简历文件文本抽取 + LLM 结构化解析 / 诊断建议。

职责：
- `extract_document`：把 PDF / DOCX / DOC 原始字节抽成文本；扫描件返回页面图片待 OCR。
- `ocr`（见 ocr.py）：用视觉模型把扫描件图片转成文字。
- `parse_prompt / advise_prompt`：构造提示词，要求模型只输出 JSON。
- 不碰业务表、不做鉴权（由 main.py 的 `_authorize` 负责）。
"""

from __future__ import annotations

import base64
import logging
import re
from dataclasses import dataclass, field
from typing import Any

logger = logging.getLogger("upcat.ai.resume")

MAX_TEXT_CHARS = 12_000  # 超长简历截断，避免 prompt 爆炸
MAX_SUGGESTIONS = 8

_PARSE_SYSTEM = """你是专业的简历解析引擎。把给定文本解析成结构化简历，并给出诊断建议。

输出要求（只输出一个 JSON 对象，禁止 Markdown 代码块以外的解释文字）：
{
  "sections": [
    {"title": "基本信息", "items": ["姓名：…", "电话：…", "邮箱：…", "求职意向：…"]},
    {"title": "教育经历", "items": [{"school":"…","major":"…","degree":"…","range":"…","gpa":"…"}]},
    {"title": "实践与实习经历", "items": [{"org":"…","role":"…","range":"…","desc":"…"}]},
    {"title": "项目经历", "items": [{"name":"…","role":"…","range":"…","desc":"…","stack":["…"]}]},
    {"title": "技能", "items": ["…"]}
  ],
  "ai": {
    "score": 0-100 的整数,
    "summary": "一句话整体评价",
    "suggestions": [
      {"severity": "high|medium|low", "title": "建议标题", "detail": "具体怎么改"}
    ]
  }
}

规则：
1. 只依据原文抽取，缺失字段留空字符串或空数组，绝不编造。
2. sections 里没有内容的分区直接省略；原文没有任何可用信息时 sections 返回空数组。
3. suggestions 最多 6 条，按严重程度排序，聚焦内容质量（量化成果、动词开头、技能匹配等）。
4. 原文是英文时各字段值保持英文，title 保持中文。"""

_ADVISE_SYSTEM = """你是资深 HR 与简历优化顾问。针对给定结构化简历，输出诊断与优化稿。

输出要求（只输出一个 JSON 对象）：
{
  "score": 0-100 的整数（整体竞争力）,
  "summary": "一句话整体评价（不超过 60 字）",
  "dimensions": {
    "complete": 0-100 的整数（信息完整度：关键模块与人岗信息是否齐全）,
    "impact": 0-100 的整数（成果量化：是否用数据说明结果）,
    "match": 0-100 的整数（岗位匹配：技能与经历是否指向求职意向）,
    "clarity": 0-100 的整数（表达规范：结构、动词开头、术语一致性）
  },
  "highlights": ["已在简历中做得好、可保留的 2-3 个亮点"],
  "missing_keywords": ["目标岗位常见但简历缺失的关键词，最多 6 个"],
  "suggestions": [
    {"severity": "high|medium|low", "title": "建议标题（动作短语）", "detail": "具体怎么改：指出位置 + 改成什么样 + 为什么"}
  ],
  "optimized_sections": [
    {"title": "与输入一致的分区标题", "items": [优化后的条目，结构与输入一致]}
  ]
}

规则：
1. optimized_sections 必须覆盖输入的全部分区，标题保持一致、顺序可调整。
2. 优化以重写表述为主：量化成果、动词开头、突出技术关键词；不得编造经历与数字。
3. suggestions 按 severity 从高到低排列，最多 6 条；每条 detail 不少于 40 字，中文作答。
4. dimensions 的四个分值要与 score 大体自洽（score 可视为加权总分），不要全部给同一个数。
5. missing_keywords 只给与求职意向相关的关键词，不要罗列无关技术热点。"""

# 分区标题 → 关键词映射，用于把模型输出归一到前端认识的五个分区
_CANON_TITLES = [
    ("基本信息", ("基本信息", "basic", "个人")),
    ("教育经历", ("教育", "education", "学业")),
    ("实践与实习经历", ("实践", "实习", "practice", "工作")),
    ("项目经历", ("项目", "project")),
    ("技能", ("技能", "skill")),
]


@dataclass
class ExtractResult:
    """抽取结果。`ocr_images` 非空表示是扫描件，需要视觉模型接手。"""

    text: str
    kind: str  # pdf / docx / doc / scanned_pdf
    pages: int = 0
    ocr_images: list[tuple[str, bytes]] = field(default_factory=list)
    warning: str = ""

    @property
    def needs_ocr(self) -> bool:
        return bool(self.ocr_images)


class ExtractError(ValueError):
    """受控的抽取失败：`code` 供 Rust / 前端给出针对性引导，而不是一句"解析失败"。"""

    def __init__(self, code: str, message: str) -> None:
        super().__init__(message)
        self.code = code
        self.message = message


# 文本少于这个字数就认定"没抽出东西"（页眉页脚、页码不算内容）
_MIN_TEXT_CHARS = 20
# 少于此字数且带页面图片 → 判定为扫描件，走 OCR
_OCR_TEXT_THRESHOLD = 80
# 扫描件最多识别页数与单图体积上限（控制耗时与请求体）
MAX_OCR_PAGES = 3
_MAX_IMAGE_BYTES = 6 * 1024 * 1024
# 送视觉模型前把整页图缩到长边 1600px（A4 正文仍清晰，请求体小一个量级）
_MAX_IMAGE_EDGE = 1600


def extract_document(file_name: str, data: bytes) -> ExtractResult:
    """从 PDF / DOCX / DOC 抽取文本。

    - 可复制文本的 PDF / Word：直接抽文本，返回 `ocr_images=[]`
    - 扫描版 PDF：返回页面图片，由调用方交给视觉模型 OCR
    - 老式 .doc：按 UTF-16LE / GB18030 双解码 + 片段清洗（而不是 utf-8 猜）
    """
    name = (file_name or "").lower()
    if not data:
        raise ExtractError("EMPTY_FILE", "文件内容为空")
    if name.endswith(".pdf"):
        return _pdf_document(data)
    if name.endswith(".docx"):
        return ExtractResult(text=_finalize(_docx_text(data)), kind="docx")
    if name.endswith(".doc"):
        return ExtractResult(text=_finalize(_doc_text(data)), kind="doc")
    raise ExtractError("UNSUPPORTED_TYPE", "仅支持 PDF / Word 文件")


def _finalize(text: str) -> str:
    """压掉重复空白与空行，并做长度校验。"""
    text = text.replace("\r\n", "\n").replace("\r", "\n").replace("\x0b", "\n")
    text = re.sub(r"[ \t\u3000]+", " ", text)
    text = re.sub(r"\n{2,}", "\n", text).strip()
    if len(text) < _MIN_TEXT_CHARS:
        raise ExtractError(
            "EMPTY_TEXT",
            "未能从文件中提取到有效文本（文件可能是空的，或内容是纯图片）",
        )
    return text[:MAX_TEXT_CHARS]


def _pdf_document(data: bytes) -> ExtractResult:
    try:
        from pypdf import PdfReader
        from pypdf.errors import PdfReadError
    except ImportError as exc:  # pragma: no cover
        raise ExtractError("DEPENDENCY_MISSING", "服务端缺少 pypdf 依赖") from exc

    try:
        reader = PdfReader(io_bytes(data))
    except PdfReadError as exc:
        raise ExtractError("BAD_FILE", "PDF 文件损坏，无法解析") from exc

    if reader.is_encrypted:
        # 空密码加密（只限制编辑/打印）很常见，先试一次
        try:
            reader.decrypt("")
        except Exception as exc:  # noqa: BLE001
            raise ExtractError("ENCRYPTED_PDF", "PDF 已加密，请取消密码后重新上传") from exc

    try:
        pages = list(reader.pages)
        raw = "\n".join((page.extract_text() or "") for page in pages)
    except Exception as exc:  # noqa: BLE001 - pypdf 对畸形 PDF 会抛各种异常
        raise ExtractError("BAD_FILE", "PDF 内容无法读取，请另存后重试") from exc

    text = re.sub(r"[ \t\u3000]+", " ", raw).strip()
    if len(text) >= _OCR_TEXT_THRESHOLD:
        return ExtractResult(text=_finalize(text), kind="pdf", pages=len(pages))

    # 文本几乎为空 → 大概率是扫描件：把页面图片取出来交给视觉模型
    images = _pdf_page_images(pages)
    if images:
        logger.info("pdf_scanned pages=%s images=%s", len(pages), len(images))
        return ExtractResult(
            text=text,
            kind="scanned_pdf",
            pages=len(pages),
            ocr_images=images,
            warning="检测到扫描版 PDF（无文字层），已转视觉模型识别",
        )
    if len(text) >= _MIN_TEXT_CHARS:
        return ExtractResult(text=_finalize(text), kind="pdf", pages=len(pages))
    raise ExtractError(
        "SCANNED_PDF",
        "这是扫描版 PDF（整页是图片且没有文字层）。请上传可复制文字的 PDF，"
        "或把简历内容粘贴到编辑区后再生成 AI 建议",
    )


def _pdf_page_images(pages: list[Any]) -> list[tuple[str, bytes]]:
    """取前几页的内嵌图片（扫描件通常一页一张整幅图），并压缩到视觉模型友好尺寸。"""
    picked: list[tuple[str, bytes]] = []
    for page in pages[:MAX_OCR_PAGES]:
        best: tuple[str, bytes] | None = None
        try:
            images = list(page.images)
        except Exception as exc:  # noqa: BLE001 - 缺 Pillow / 图片字典畸形
            logger.info("pdf_images_unavailable err=%s", exc)
            continue
        for image in images:
            try:
                blob = image.data
            except Exception:  # noqa: BLE001
                continue
            if not blob or len(blob) < 8192 or len(blob) > _MAX_IMAGE_BYTES:
                continue
            name = str(getattr(image, "name", "") or "").lower()
            mime = "image/png" if name.endswith(".png") else "image/jpeg"
            # 一页只取体积最大的那张，避免把小图标/水印当正文
            if best is None or len(blob) > len(best[1]):
                best = (mime, blob)
        if best:
            picked.append(_shrink_image(*best))
    return picked


def _shrink_image(mime: str, blob: bytes) -> tuple[str, bytes]:
    """把整页图缩到长边 1600px、JPEG 质量 82：请求体更小，OCR 耗时更稳。

    没有 Pillow 时原样返回（仍可识别，只是慢一些）。
    """
    try:
        import io as _io

        from PIL import Image
    except ImportError:  # pragma: no cover - 镜像里已带 Pillow
        return mime, blob
    try:
        with Image.open(_io.BytesIO(blob)) as img:
            img = img.convert("RGB")
            img.thumbnail((_MAX_IMAGE_EDGE, _MAX_IMAGE_EDGE))
            buf = _io.BytesIO()
            img.save(buf, "JPEG", quality=82, optimize=True)
        return "image/jpeg", buf.getvalue()
    except Exception as exc:  # noqa: BLE001 - 个别 CMYK / 畸形图不动它
        logger.info("pdf_image_shrink_failed err=%s", exc)
        return mime, blob


def _docx_text(data: bytes) -> str:
    try:
        import io as _io
        from docx import Document
    except ImportError as exc:  # pragma: no cover
        raise ExtractError("DEPENDENCY_MISSING", "服务端缺少 python-docx 依赖") from exc
    try:
        doc = Document(_io.BytesIO(data))
        parts = [p.text for p in doc.paragraphs]
        for table in doc.tables:
            for row in table.rows:
                parts.append(" | ".join(cell.text for cell in row.cells))
        return "\n".join(parts)
    except Exception as exc:  # noqa: BLE001 - docx 解析失败统一按坏文件处理
        raise ExtractError("BAD_FILE", "Word 文件损坏，无法解析") from exc


def _doc_text(data: bytes) -> str:
    """老式 Word 97-2003（OLE 复合文档）文本抽取。

    正文以 UTF-16LE 存放在 `WordDocument` 流里，但整个文件还混着大量二进制结构，
    所以不能整块 `utf-8` 解码（中文会成片丢字），而是：按 UTF-16LE / GB18030 各解一遍，
    从噪声里挑出真正像文本的片段，再按"中文密度"选更可信的那份。
    """
    # 有些 .doc 其实是改了扩展名的 RTF / docx / HTML，先按内容嗅探
    head = data[:2048]
    if data[:5] == b"{\\rtf":
        return _rtf_text(data)
    if data[:2] == b"PK":
        return _docx_text(data)
    if b"<html" in head.lower() or b"<!doctype" in head.lower():
        return _html_text(data)
    if not data.startswith(b"\xd0\xcf\x11\xe0"):
        raise ExtractError("BAD_FILE", "文件不是有效的 Word 文档，请确认是 .doc 或 .docx")

    # 1) 正统路径：OLE 复合文档 → WordDocument 流 → FIB / CLX 片段表
    text = _doc_from_ole(data)
    if text:
        return text

    # 2) 兜底路径：OLE 结构异常时按字节扫描（UTF-16LE 双对齐 + GB18030）
    candidates = [
        _clean_doc_lines(_utf16_runs(data, 0)),
        _clean_doc_lines(_utf16_runs(data, 1)),
        _clean_doc_lines(data.decode("gb18030", errors="ignore")),
    ]

    best = max(candidates, key=_text_score, default="")
    if len(best) < _MIN_TEXT_CHARS:
        raise ExtractError(
            "LEGACY_DOC",
            "旧版 .doc 里没读到可用文字（可能是加密文档或纯图片）。"
            "请用 Word 打开后「另存为 .docx」再上传，识别效果最好",
        )
    return best


def _u16(data: bytes, offset: int) -> int:
    return int.from_bytes(data[offset : offset + 2], "little")


def _u32(data: bytes, offset: int) -> int:
    return int.from_bytes(data[offset : offset + 4], "little")


def _doc_from_ole(data: bytes) -> str:
    """读 OLE 里的 `WordDocument` 流，按 FIB 定位正文。

    两条路：`fcMin/fcMac` 连续正文（老格式常见），以及碎片表 CLX（Word 97+ 标准）。
    任一条读出足够文字就返回，读不到返回空串让调用方走兜底。
    """
    try:
        import olefile
    except ImportError:  # pragma: no cover - 依赖缺失时静默降级到启发式
        logger.warning("olefile_missing hint=pip install olefile")
        return ""

    try:
        with olefile.OleFileIO(io_bytes(data)) as ole:
            if not ole.exists("WordDocument"):
                return ""
            word = ole.openstream("WordDocument").read()
            if len(word) < 0x20:
                return ""
            flags = _u16(word, 0x0A)
            if (flags >> 8) & 1:
                raise ExtractError(
                    "ENCRYPTED_DOC",
                    "这个 .doc 设了打开密码，无法读取内容。请取消密码后另存为 .docx 再上传",
                )
            table_name = "1Table" if (flags >> 9) & 1 else "0Table"
            table = ole.openstream(table_name).read() if ole.exists(table_name) else b""

            pieces = _doc_pieces(word, table)
            if pieces:
                cleaned = _clean_doc_lines(_doc_normalize(pieces))
                if len(cleaned) >= _MIN_TEXT_CHARS:
                    return cleaned

            # 退化：fcMin..fcMac 是连续正文（Word 6/95 与部分转换工具）
            fc_min, fc_mac = _u32(word, 0x18), _u32(word, 0x1C)
            if 0 < fc_min < fc_mac <= len(word):
                raw = word[fc_min:fc_mac]
                cleaned = _clean_doc_lines(_doc_normalize(raw.decode("utf-16-le", errors="ignore")))
                if len(cleaned) >= _MIN_TEXT_CHARS:
                    return cleaned
            return ""
    except ExtractError:
        raise
    except Exception as exc:  # noqa: BLE001 - 畸形 OLE 不阻断，交给兜底
        logger.info("doc_ole_parse_failed err=%s", exc)
        return ""


def _doc_normalize(text: str) -> str:
    """Word 的段落/单元格标记转成可读分隔符。"""
    text = text.replace("\r", "\n").replace("\x0b", "\n").replace("\x07", " | ")
    return re.sub(r"[\x00-\x08\x0e-\x1f]", "", text)


def _doc_pieces(word: bytes, table: bytes) -> str:
    """解析 CLX 片段表：每段记录字符数与其在 WordDocument 里的字节位置。"""
    if len(word) < 0x1AA or len(table) < 8:
        return ""
    fc_clx, lcb_clx = _u32(word, 0x1A2), _u32(word, 0x1A6)
    if not (0 < lcb_clx <= len(table) - fc_clx):
        return ""
    clx = table[fc_clx : fc_clx + lcb_clx]

    # 0x01 开头是 Prc（属性修饰），跳过；0x02 才是 Pcdt（片段表）
    pos = 0
    while pos < len(clx) and clx[pos] == 0x01:
        pos += 3 + _u16(clx, pos + 1)
    if pos >= len(clx) or clx[pos] != 0x02:
        return ""
    lcb = _u32(clx, pos + 1)
    pcdt = clx[pos + 5 : pos + 5 + lcb]
    if len(pcdt) < 4:
        return ""

    count = _u32(pcdt, 0)
    if count <= 0 or count > 100_000:
        return ""
    cps_end = 4 + 4 * (count + 1)
    if len(pcdt) < cps_end + 8 * count:
        return ""

    out: list[str] = []
    for index in range(count):
        cp_start, cp_end = _u32(pcdt, 4 + 4 * index), _u32(pcdt, 4 + 4 * (index + 1))
        chars = cp_end - cp_start
        if chars <= 0:
            continue
        pcd = pcdt[cps_end + 8 * index : cps_end + 8 * index + 8]
        fc = _u32(pcd, 2)
        compressed = bool(fc & 0x40000000)
        fc &= 0x3FFFFFFF
        if compressed:
            # 单字节存的段落：偏移按 2 倍压缩
            raw = word[fc // 2 : fc // 2 + chars]
            out.append(raw.decode("cp1252", errors="ignore"))
        else:
            raw = word[fc : fc + chars * 2]
            out.append(raw.decode("utf-16-le", errors="ignore"))
    return "".join(out)


def _utf16_runs(data: bytes, offset: int) -> str:
    """按 2 字节一个字符切，只收集"像正文"的连续单元。

    比整块 `decode('utf-16-le')` 稳：二进制结构解出来的控制符会直接打断片段，
    不会把乱码混进正文。
    """
    lines: list[str] = []
    buf: list[str] = []
    # 从 offset 开始两两配对，末尾若剩 1 字节不影响
    for i in range(offset, len(data) - 1, 2):
        code = data[i] | (data[i + 1] << 8)
        ch: str | None = None
        if 0x20 <= code <= 0x7E:  # 可见 ASCII
            ch = chr(code)
        elif 0x4E00 <= code <= 0x9FFF:  # 常用汉字
            ch = chr(code)
        elif 0x3000 <= code <= 0x303F or 0xFF01 <= code <= 0xFF65:  # 中文标点 / 全角
            ch = chr(code)
        elif code in (0x0D, 0x0A, 0x0B):
            ch = "\n"
        elif code == 0x09:
            ch = " "

        if ch is None:
            if len(buf) >= 2:
                lines.append("".join(buf))
            buf = []
        else:
            buf.append(ch)
    if len(buf) >= 2:
        lines.append("".join(buf))
    return "\n".join(lines)


# 文档结构残留（域代码、样式名、字体名）——出现这些的片段基本不是正文
_DOC_NOISE = re.compile(
    r"(?:Microsoft|Normal\.dot|Times New Roman|Calibri|SimSun|Wingdings|"
    r"HYPERLINK|EMBED|MERGEFORMAT|ObjectPool|WordDocument|Root Entry|"
    r"CompObj|SummaryInformation|Table\b|Data\b)"
)
_CJK = re.compile(r"[\u4e00-\u9fa5]")
_PUNCT = re.compile(r"[，。、；：（）,.;:()@/\\\-|%!?！？]")


def _clean_doc_lines(raw: str) -> str:
    """逐行过滤：去掉结构残留、太短的碎片、没有任何实义字符的行。

    先把控制字符（`\\x00` 等二进制残留）当成分隔符——否则 GB18030 解二进制时
    会解出一条几万字的"超长乱码行"，把真实正文挤下去。
    """
    raw = re.sub(r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]+", "\n", raw)
    kept: list[str] = []
    for line in raw.replace("\r", "\n").split("\n"):
        line = re.sub(r"[ \t\u3000]+", " ", line).strip()
        # 姓名、电话这类短行必须保留（"张三"只有两个字），但要真有实义字符
        if len(line) < 2 or _DOC_NOISE.search(line):
            continue
        cjk = len(_CJK.findall(line))
        latin = len(re.findall(r"[A-Za-z]", line))
        digits = len(re.findall(r"\d", line))
        # 一行正文至少有 2 个汉字，或 5 个字母/数字
        if cjk < 2 and latin + digits < 5:
            continue
        kept.append(line)
    return "\n".join(kept)


def _text_score(text: str) -> tuple[int, int]:
    """给候选文本打分：真实正文是"汉字 + 数字 + 标点 + 换行"混合，
    GB 乱码则是没有数字标点、没有换行的超长汉字串——用这个特征压掉误判。
    """
    if not text:
        return (0, 0)
    cjk = len(_CJK.findall(text))
    alnum = len(re.findall(r"[A-Za-z0-9]", text))
    punct = len(_PUNCT.findall(text))
    lines = text.count("\n")
    if cjk + alnum == 0:
        return (0, 0)
    # 乱码特征：汉字很多但完全没有数字、字母、标点
    if cjk > 40 and alnum == 0 and punct == 0:
        return (cjk // 10, 0)
    return (cjk * 2 + alnum * 3 + punct * 2 + lines * 2, len(text))


def _rtf_text(data: bytes) -> str:
    """RTF：去掉控制字，`\\'xx` 按 GB18030 还原（中文 RTF 常见写法）。"""
    raw = data.decode("latin-1", errors="ignore")

    def _hex_run(match: re.Match[str]) -> str:
        # 必须整段一起解码：中文是双字节，单个 \'xx 解不出字
        blob = bytes(int(h, 16) for h in re.findall(r"\\'([0-9a-fA-F]{2})", match.group(0)))
        return blob.decode("gb18030", errors="ignore")

    raw = re.sub(r"(?:\\'[0-9a-fA-F]{2})+", _hex_run, raw)
    raw = re.sub(r"\\u(-?\d+)\??", lambda m: chr(int(m.group(1)) % 65536), raw)
    # 段落/换行控制字先变成真换行，避免整份文档粘成一行
    raw = re.sub(r"\\(?:par|line|pard)\b ?", "\n", raw)
    raw = re.sub(r"\\[a-zA-Z]+-?\d* ?", " ", raw)
    raw = raw.replace("\\{", "{").replace("\\}", "}").replace("\\\\", "\\")
    return re.sub(r"[{}]", "", raw)


def _html_text(data: bytes) -> str:
    """伪装的 HTML 版 .doc（很多教务系统导出就是这种）。"""
    raw = data.decode("utf-8", errors="ignore")
    raw = re.sub(r"(?is)<(script|style)[^>]*>.*?</\1>", " ", raw)
    raw = re.sub(r"(?i)<br\s*/?>|</p>|</div>|</tr>", "\n", raw)
    raw = re.sub(r"<[^>]+>", " ", raw)
    import html as _html

    return _html.unescape(raw)


def io_bytes(data: bytes):
    import io
    return io.BytesIO(data)


def _canon_title(title: str) -> str:
    for canon, keys in _CANON_TITLES:
        if any(k in (title or "") for k in keys):
            return canon
    return title or "其他"


def normalize_sections(raw: Any) -> list[dict[str, Any]]:
    """把模型输出的 sections 归一成 [{title, items}]，防止结构漂移。"""
    sections: list[dict[str, Any]] = []
    if not isinstance(raw, list):
        return sections
    for item in raw:
        if not isinstance(item, dict):
            continue
        title = str(item.get("title") or "").strip()
        if not title:
            continue
        items = item.get("items")
        sections.append({"title": title, "items": items if isinstance(items, list) else []})
    return sections


def normalize_ai(raw: Any) -> dict[str, Any]:
    """归一 ai 诊断块：score / summary / suggestions / dimensions / highlights / keywords。"""
    if not isinstance(raw, dict):
        raw = {}
    try:
        score = int(raw.get("score"))
        score = max(0, min(100, score))
    except (TypeError, ValueError):
        score = None
    suggestions = []
    for s in (raw.get("suggestions") or [])[:MAX_SUGGESTIONS]:
        if isinstance(s, dict) and s.get("title"):
            suggestions.append({
                "severity": str(s.get("severity") or "medium"),
                "title": str(s.get("title"))[:80],
                "detail": str(s.get("detail") or "")[:500],
            })
    # 四维评分：缺项就不返回该键，前端按缺失跳过，避免显示 0 分误导
    dimensions: dict[str, int] = {}
    src_dims = raw.get("dimensions")
    if isinstance(src_dims, dict):
        for key in ("complete", "impact", "match", "clarity"):
            try:
                value = int(src_dims.get(key))
            except (TypeError, ValueError):
                continue
            dimensions[key] = max(0, min(100, value))
    return {
        "score": score,
        "summary": str(raw.get("summary") or "")[:300],
        "dimensions": dimensions,
        "highlights": _str_list(raw.get("highlights"), 3, 120),
        "missing_keywords": _str_list(raw.get("missing_keywords"), 8, 40),
        "suggestions": suggestions,
    }


def _str_list(raw: Any, limit: int, max_len: int) -> list[str]:
    """把模型给的字符串数组裁成干净列表（去空、截断、限量）。"""
    if not isinstance(raw, list):
        return []
    out: list[str] = []
    for item in raw[:limit]:
        if isinstance(item, str) and item.strip():
            out.append(item.strip()[:max_len])
    return out


def parse_prompt(text: str) -> list[dict[str, str]]:
    return [
        {"role": "system", "content": _PARSE_SYSTEM},
        {"role": "user", "content": "【简历原文】\n" + text},
    ]


def advise_prompt(sections: list[dict[str, Any]]) -> list[dict[str, str]]:
    import json as _json
    return [
        {"role": "system", "content": _ADVISE_SYSTEM},
        {"role": "user", "content": "【当前简历结构化内容】\n" + _json.dumps(sections, ensure_ascii=False)},
    ]


def decode_b64(content_b64: str) -> bytes:
    try:
        return base64.b64decode(content_b64, validate=False)
    except Exception as exc:  # noqa: BLE001
        raise ValueError("文件内容 base64 解码失败") from exc
