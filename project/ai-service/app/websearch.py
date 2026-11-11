"""联网搜索：搜索 API 优先 + 多引擎抓取兜底 + 相关性排序。

两条通路，用 ``WEB_SEARCH_PROVIDER`` 切换（``configure()`` 注入）：

- ``doubao``：火山引擎「豆包搜索」API（``open.feedcoopapi.com``）。**有授权、有配额、
  有明确错误码**，摘要直接是正文级内容，不再解析 HTML，也就没有「改版即失效」和
  「摘要串到别的院校」这两类问题。每月 500 次免费额度。
- ``scrape``：360/搜狗/百度/Bing 抓取（见下），零成本但 IP 级风控不可控。
- ``auto``（默认）：先打 API；API 结果不足时才用抓取补齐；没配密钥时等同 ``scrape``。

密钥**不写死在代码里**：优先读管理端（``api_keys`` 表，经 Rust 内网接口），
环境变量兜底，60 秒缓存——后台改密钥不用重启服务。

抓取引擎质量实测（中文长尾 query，2026-11）：

- 360 搜索（so.com）：结果容器 ``<li class="res-list">``，标题链接带 ``data-mdurl``
  **真实地址**（不用再请求跳转页解析），摘要 ``<p class="res-desc">`` 内容完整，
  实测 0.4~1.0s 返回、连续请求不触发验证 → **主引擎**。
- 搜狗（sogou.com）：质量好，但摘要藏在 ``div.fz-mid.space-txt``（早期版本误抓
  ``<p>`` 会串到别的院校内容）；短时高频会弹验证页。
- 百度（baidu.com）：质量好，但摘要常为空，单 IP 连续请求即返回「安全验证」页。
- Bing（cn.bing.com）：对无 cookie 抓取降权成「地名级」泛结果（问院校分数线会返回
  「2025年」的百科条目）→ 仅作最后兜底。

因此**不再「首个命中即返回」**：主引擎结果不足时并行补其他引擎，按「相关性 +
站点权威度」统一排序合并，避免把一页垃圾结果当成唯一答案。

另外两道保险，专治「连着问几次就全没数据」：

- 单引擎返回 0 条 → 进入冷却期（``_COOLDOWN_SEC``），期内不再请求它；
- 同一 query 结果缓存 10 分钟，追问同一话题不再打搜索引擎。

结果结构：``{"title", "url", "snippet", "site", "engine"}``。
"""

from __future__ import annotations

import asyncio
import re
import time
from collections import OrderedDict
from typing import Any
from urllib.parse import urlsplit

from . import keys

_HEADERS = {
    # 搜索引擎对无 UA 的请求会返回验证页，这里伪装普通浏览器
    "User-Agent": (
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
        "(KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36"
    ),
    "Accept-Language": "zh-CN,zh;q=0.9",
}

# ---------- 360 搜索 ----------
# 结果项起点：<li class="res-list" data-result-type="normal" data-result-pos="3">
_360_ITEM_OPEN = re.compile(r'<li class="res-list"')
# 标题：<h3 class="res-title ">…</h3>
_360_H3 = re.compile(r'<h3 class="res-title[^"]*"[^>]*>(.*?)</h3>', re.S)
# 摘要：<p class="res-desc"><span data-result-summary>…</span></p>
_360_DESC = re.compile(r'<p class="res-desc">(.*?)</p>', re.S)
# 站点：<cite><a class="g-linkinfo-a">www.gk100.com</a></cite>
_360_CITE = re.compile(r"<cite>\s*<a[^>]*>([^<]*)</a>")

# ---------- Bing ----------
# <li class="b_algo">…</li>：Bing 自然结果条目
_RESULT_BLOCK = re.compile(r'<li class="b_algo[^"]*"(?![^>]*b_noHint)(.*?)</li>', re.S)
# 标题：<h2><a href="URL" …>TITLE</a></h2>
_TITLE = re.compile(r'<h2[^>]*>\s*<a[^>]+href="([^"]+)"[^>]*>(.*?)</a>', re.S)
# 摘要：优先 b_caption 容器里的 <p>，退化取第一个 <p>
_SNIPPET = re.compile(r"<p[^>]*>(.*?)</p>", re.S)

# ---------- 百度 ----------
# 标题：<h3 …><a href="URL" …>TITLE</a></h3>（新版用 cosc-title 类，href 可能是跳转链接）
_BAIDU_TITLE = re.compile(r'<h3[^>]*>\s*<a[^>]+href="([^"]+)"[^>]*>(.*?)</a>', re.S)
# 真实链接：结果容器上的 mu 属性（跳转链接会 302 到这里）
_BAIDU_MU = re.compile(r'mu="([^"]+)"')
# 摘要：新版 content-right_*，老版 c-abstract，兜底取第一个 <p>
_BAIDU_SNIPPET = re.compile(
    r'<(?:span|div)[^>]*class="[^"]*(?:content-right|c-abstract|c-span-text)[^"]*"[^>]*>(.*?)</(?:span|div)>',
    re.S,
)
_BAIDU_P = re.compile(r"<p[^>]*>(.*?)</p>", re.S)

# ---------- 搜狗 ----------
# 标题：h3 > a，href 是站内跳转 /link?url=…
_SOGOU_TITLE = re.compile(r'<h3[^>]*>\s*<a[^>]+href="(/link\?url=[^"]+)"[^>]*>(.*?)</a>', re.S)
# 摘要真身：<div class="fz-mid space-txt" vrsid="…">摘要…</div>
_SOGOU_DESC = re.compile(r'<div[^>]*class="[^"]*space-txt[^"]*"[^>]*>(.*?)</div>', re.S)
# 跳转页里 window.location.replace("真实URL") / META refresh
_SOGOU_REDIRECT = re.compile(r'window\.location\.replace\("([^"]+)"\)|URL=\'([^\']+)\'')
_SOGOU_P = re.compile(r"<p[^>]*>(.*?)</p>", re.S)

_ATTR_MDURL = re.compile(r'data-mdurl="([^"]+)"')
_ATTR_HREF = re.compile(r'href="([^"]+)"')
_ANCHOR = re.compile(r"<a([^>]*)>(.*?)</a>", re.S)

_TAG = re.compile(r"<[^>]+>")
_ENTITY = re.compile(r"&(#x?[0-9a-fA-F]+|[a-zA-Z]+);")

_ENTITIES = {
    "&amp;": "&",
    "&lt;": "<",
    "&gt;": ">",
    "&quot;": '"',
    "&#39;": "'",
    "&nbsp;": " ",
    "&hellip;": "…",
    "&mdash;": "—",
    "&ndash;": "–",
    "&ldquo;": "“",
    "&rdquo;": "”",
    "&lsquo;": "‘",
    "&rsquo;": "’",
}


def _strip_tags(raw: str) -> str:
    text = _TAG.sub("", raw)
    text = _ENTITY.sub(lambda m: _ENTITIES.get(m.group(0), " "), text)
    return re.sub(r"\s+", " ", text).strip()


def _host_of(url: str) -> str:
    try:
        host = urlsplit(url).netloc
        return host.removeprefix("www.") or host
    except ValueError:  # pragma: no cover - urlsplit 极少抛
        return ""


# ---------------- 解析器 ----------------


def parse_360(html: str, limit: int) -> list[dict[str, Any]]:
    """从 360 结果页抽取结果。

    标题链接上的 ``data-mdurl`` 是真实落地地址，优先用它；取不到时才退回
    ``href``，但 ``so.com/link`` 站内跳转对用户没有意义，直接丢弃。
    """
    starts = [m.start() for m in _360_ITEM_OPEN.finditer(html)]
    results: list[dict[str, Any]] = []
    for pos, start in enumerate(starts):
        end = starts[pos + 1] if pos + 1 < len(starts) else start + 8000
        block = html[start:end]
        heading = _360_H3.search(block)
        if not heading:
            continue
        anchor = _ANCHOR.search(heading.group(1))
        if not anchor:
            continue
        attrs, label = anchor.group(1), anchor.group(2)
        title = _strip_tags(label)
        if not title:
            continue
        md = _ATTR_MDURL.search(attrs)
        href = _ATTR_HREF.search(attrs)
        url = (md.group(1) if md else (href.group(1) if href else "")).strip()
        if not url.startswith("http") or "so.com/link" in url:
            continue
        desc = _360_DESC.search(block)
        snippet = _strip_tags(desc.group(1)) if desc else ""
        cite = _360_CITE.search(block)
        site = _strip_tags(cite.group(1)) if cite else ""
        results.append(
            {
                "title": title[:120],
                "url": url,
                "snippet": snippet[:300],
                "site": site or _host_of(url),
                "engine": "so360",
            }
        )
        if len(results) >= limit:
            break
    return results


def parse_results(html: str, limit: int) -> list[dict[str, Any]]:
    """从 Bing 结果页 HTML 抽取 `(title, url, snippet, site, engine)` 列表。"""
    results: list[dict[str, Any]] = []
    for block in _RESULT_BLOCK.findall(html):
        title_match = _TITLE.search(block)
        if not title_match:
            continue
        url = title_match.group(1).strip()
        title = _strip_tags(title_match.group(2))
        if not title or not url.startswith("http"):
            continue
        snippet = ""
        for candidate in _SNIPPET.findall(block):
            text = _strip_tags(candidate)
            if len(text) > len(snippet):
                snippet = text
        results.append(
            {
                "title": title[:120],
                "url": url,
                "snippet": snippet[:300],
                "site": _host_of(url),
                "engine": "bing",
            }
        )
        if len(results) >= limit:
            break
    return results


def parse_baidu(html: str, limit: int) -> list[dict[str, Any]]:
    """从百度结果页 HTML 抽取结果列表。

    百度标题链接多是 `baidu.com/link?url=…` 跳转链接，结果容器的 `mu` 属性
    才是真实地址；取不到 mu 时保留跳转链接（浏览器会自动 302，可用）。
    百度自家聚合卡（"招生资讯"/"院校精选视频"等，站点是 baidu.com）不是
    真实第三方结果，一律过滤。
    """
    results: list[dict[str, Any]] = []
    titles = list(_BAIDU_TITLE.finditer(html))
    for pos, match in enumerate(titles):
        href = match.group(1).strip()
        title = _strip_tags(match.group(2))
        if not title:
            continue
        # 真实链接：向前取**最近**一个 mu 属性再校验（跳过顶栏热榜等非结果容器）
        url = href
        nearest_mu = ""
        for mu in _BAIDU_MU.finditer(html, 0, match.start()):
            nearest_mu = mu.group(1).strip()
        if (
            nearest_mu.startswith("http")
            and "baidu.com" not in urlsplit(nearest_mu).netloc
        ):
            url = nearest_mu
        if not url.startswith("http"):
            continue
        host = _host_of(url)
        # 过滤百度自家聚合卡与站内页：只保留第三方真实结果
        if not host or host == "baidu.com" or host.endswith(".baidu.com"):
            continue
        # 摘要：本条与下一条标题之间的结构化文本，兜底取第一个 <p>
        region_end = titles[pos + 1].start() if pos + 1 < len(titles) else match.end() + 3000
        region = html[match.end() : region_end]
        snippet = ""
        for pattern in (_BAIDU_SNIPPET, _BAIDU_P):
            for candidate in pattern.findall(region):
                text = _strip_tags(candidate)
                if len(text) > len(snippet):
                    snippet = text
            if snippet:
                break
        results.append(
            {
                "title": title[:120],
                "url": url,
                "snippet": snippet[:300],
                "site": host,
                "engine": "baidu",
            }
        )
        if len(results) >= limit:
            break
    return results


def parse_sogou(
    html: str, limit: int, resolved_urls: dict[str, str] | None = None
) -> list[dict[str, Any]]:
    """从搜狗结果页 HTML 抽取结果；`resolved_urls` 是跳转链接 → 真实 URL 的映射。

    摘要优先取 ``div.fz-mid.space-txt``（搜狗真正的摘要容器）；早期实现只认
    ``<p>``，在这个容器缺位时会退化成「整页最长段落」，把视频号、其他院校的
    投档线串进来。仅当 space-txt 缺失或过短时才退回 ``<p>``。
    """
    real = resolved_urls or {}
    results: list[dict[str, Any]] = []
    titles = list(_SOGOU_TITLE.finditer(html))
    for pos, match in enumerate(titles):
        link = match.group(1).strip()
        title = _strip_tags(match.group(2))
        if not title:
            continue
        url = real.get(link, _absolute_url(link))
        # 摘要：本条与下一条标题之间的区域
        region_end = titles[pos + 1].start() if pos + 1 < len(titles) else match.end() + 3000
        region = html[match.end() : region_end]
        snippet = ""
        desc = _SOGOU_DESC.search(region)
        if desc:
            snippet = _strip_tags(desc.group(1))
        if len(snippet) < 20:
            for candidate in _SOGOU_P.findall(region):
                text = _strip_tags(candidate)
                if len(text) > len(snippet):
                    snippet = text
        results.append(
            {
                "title": title[:120],
                "url": url,
                "snippet": snippet[:300],
                "site": _host_of(url),
                "engine": "sogou",
            }
        )
        if len(results) >= limit:
            break
    return results


# ---------------- 豆包搜索（火山引擎 API）----------------

DOUBAO_DEFAULT_URL = "https://open.feedcoopapi.com/search_api/web_search"

# 供应商配置（`configure()` 注入，进程内一份）
_PROVIDER = "auto"
_DOUBAO_KEY = ""
_DOUBAO_URL = DOUBAO_DEFAULT_URL
# 最近一次解析结果是否「根本没有密钥」——决定 doubao 模式要不要降级到抓取
_DOUBAO_MISSING = False


def configure(
    *,
    provider: str = "auto",
    api_key: str = "",
    api_url: str = "",
) -> None:
    """注入搜索供应商配置；由 `graph._default_searcher` 在建图时调用。

    真正的密钥不在这里定死：`_doubao_key()` 统一走 `keys.resolve("search")`
    （管理端为准、env 兜底、带 TTL 缓存）。
    """
    global _PROVIDER, _DOUBAO_KEY, _DOUBAO_URL, _DOUBAO_MISSING

    provider = (provider or "auto").strip().lower()
    api_key = (api_key or "").strip()
    api_url = (api_url or DOUBAO_DEFAULT_URL).strip()
    if (provider, api_key, api_url) == (_PROVIDER, _DOUBAO_KEY, _DOUBAO_URL):
        return
    _PROVIDER, _DOUBAO_KEY, _DOUBAO_URL = provider, api_key, api_url
    _DOUBAO_MISSING = False


async def _doubao_key(client) -> str:
    """取豆包搜索密钥：管理端优先（后台可轮换）→ 环境变量兜底（首次部署）。"""
    global _DOUBAO_MISSING
    key = await keys.resolve(client, "search", _DOUBAO_KEY)
    _DOUBAO_MISSING = not key
    return key


def _doubao_configured() -> bool:
    """是否配置了 API 通路（未探测过时按「已配置」处理，让 fetch 去试一次）。"""
    return _PROVIDER in ("auto", "doubao")


def parse_doubao(payload: dict[str, Any], limit: int) -> list[dict[str, Any]]:
    """解析豆包搜索返回体。

    结构：``Result.WebResults[]``，字段 ``Title/Url/SiteName/Snippet/Summary/Content``
    （三者内容常常相同，取最长的一个）。``Url`` 为空的是站内「如意」结构化卡
    （``RuyiInfo``，如高考录取分数据集），**没有可点击来源，不进引用**——宁可少一条，
    也不给出假链接。

    ``AuthInfoLevel`` 是火山给的权威度（1 非常权威 / 2 正常权威），带进打分，
    让学校官网、省考试院这类结果排到聚合站前面。
    """
    result = payload.get("Result") or {}
    items = result.get("WebResults") or []
    if not isinstance(items, list):
        return []

    out: list[dict[str, Any]] = []
    for item in items:
        if not isinstance(item, dict):
            continue
        title = str(item.get("Title") or "").strip()
        url = str(item.get("Url") or "").strip()
        if not title or not url.startswith("http"):
            continue
        text = ""
        for field in ("Snippet", "Summary", "Content"):
            candidate = str(item.get(field) or "").strip()
            if len(candidate) > len(text):
                text = candidate
        site = str(item.get("SiteName") or "").strip() or _host_of(url)
        try:
            quality = int(item.get("AuthInfoLevel") or 0)
        except (TypeError, ValueError):
            quality = 0
        out.append(
            {
                "title": title[:120],
                "url": url,
                "snippet": _clean_text(text)[:400],
                "site": site,
                "engine": "doubao",
                "quality": quality,
            }
        )
        if len(out) >= limit:
            break
    return out


def _clean_text(raw: str) -> str:
    """API 摘要自带 markdown 标题井号与换行，压成一行更省上下文。"""
    text = re.sub(r"^#{1,6}\s*", "", raw, flags=re.M)
    return re.sub(r"\s+", " ", text).strip()


# ---------------- 打分与合并 ----------------

_NGRAM = 4


def _ngrams(text: str, n: int = _NGRAM) -> set[str]:
    """中文没有空格分词，用 n-gram 近似「关键词命中率」。"""
    flat = re.sub(r"\s+", "", text)
    if len(flat) <= n:
        return {flat} if flat else set()
    return {flat[i : i + n] for i in range(len(flat) - n + 1)}


def _relevance(text: str, grams: set[str]) -> float:
    if not text or not grams:
        return 0.0
    return sum(1 for gram in grams if gram in text) / len(grams)


def _score(item: dict[str, Any], grams: set[str]) -> float:
    """相关性 + 权威度打分。

    权重刻意简单：能把「官网/权威站 + 标题命中」的结果顶上来即可，
    不做语义模型那种重型排序。
    """
    host = (item.get("site") or "").lower()
    score = 1.0
    if host.endswith(".edu.cn") or host.endswith(".edu"):
        score += 2.5
    elif host.endswith(".gov.cn") or host.endswith(".gov"):
        score += 2.0
    # 搜索引擎自己给的权威度（豆包 API 的 AuthInfoLevel）：官网/考试院优先
    quality = item.get("quality")
    if isinstance(quality, int):
        score += {1: 1.5, 2: 0.5}.get(quality, 0.0)
    title = item.get("title") or ""
    snippet = item.get("snippet") or ""
    score += 3.0 * _relevance(title, grams)
    score += 2.0 * _relevance(snippet, grams)
    if len(snippet) >= 40:
        score += 1.0
    elif not snippet:
        # 只有标题没有摘要，价值打折但不丢弃（标题里常直接带答案）
        score -= 0.5
    return score


def _url_key(url: str) -> str:
    try:
        parts = urlsplit(url)
    except ValueError:  # pragma: no cover
        return url
    host = parts.netloc.lower().removeprefix("www.")
    return host + parts.path.rstrip("/")


def _merge(pool: list[dict[str, Any]], grams: set[str], limit: int) -> list[dict[str, Any]]:
    """按 URL 去重后打分排序，取前 limit 条。"""
    seen: set[str] = set()
    scored: list[tuple[float, dict[str, Any]]] = []
    for item in pool:
        key = _url_key(item.get("url") or "")
        if not key or key in seen:
            continue
        seen.add(key)
        scored.append((_score(item, grams), item))
    scored.sort(key=lambda pair: pair[0], reverse=True)
    return [item for _, item in scored[:limit]]


# ---------------- 缓存与引擎冷却 ----------------

_CACHE_TTL = 600.0
_CACHE_MAX = 64
_CACHE: "OrderedDict[str, tuple[float, list[dict[str, Any]]]]" = OrderedDict()

_COOLDOWN_SEC = 90.0
_COOLDOWN: dict[str, float] = {}

# 抓取引擎（无授权、有风控）；API 引擎（doubao）单独看待
_SCRAPE_ENGINES = ("so360", "sogou", "baidu", "bing")


def _cache_get(query: str) -> list[dict[str, Any]] | None:
    hit = _CACHE.get(query)
    if not hit:
        return None
    stamp, value = hit
    if time.time() - stamp > _CACHE_TTL:
        _CACHE.pop(query, None)
        return None
    _CACHE.move_to_end(query)
    return [dict(item) for item in value]


def _cache_put(query: str, value: list[dict[str, Any]]) -> None:
    _CACHE[query] = (time.time(), [dict(item) for item in value])
    _CACHE.move_to_end(query)
    while len(_CACHE) > _CACHE_MAX:
        _CACHE.popitem(last=False)


def _ready(name: str) -> bool:
    return _COOLDOWN.get(name, 0.0) <= time.time()


# ---------------- 抓取 ----------------


def _absolute_url(href: str) -> str:
    """搜狗的站内跳转链接拼上域名；已是绝对地址则原样返回。"""
    if href.startswith("http"):
        return href
    return "https://www.sogou.com" + (href if href.startswith("/") else "/" + href)


async def _resolve_sogou_link(client, link: str, timeout: float) -> str:
    """解析搜狗跳转页拿到真实 URL；失败返回跳转链接本身（浏览器仍可打开）。"""
    try:
        response = await client.get(_absolute_url(link), timeout=timeout)
        match = _SOGOU_REDIRECT.search(response.text[:2000])
        if match:
            url = (match.group(1) or match.group(2) or "").strip()
            if url.startswith("http"):
                return url
    except Exception:  # noqa: BLE001
        pass
    return _absolute_url(link)


async def _fetch_360(client, query: str, limit: int, timeout: float) -> list[dict[str, Any]]:
    """360 搜索（主引擎）：无需 cookie，标题自带真实 URL，无额外请求。"""
    try:
        response = await client.get(
            "https://www.so.com/s",
            params={"q": query[:80]},
            headers=_HEADERS,
            timeout=timeout,
            follow_redirects=True,
        )
        if response.status_code != 200:
            return []
        return parse_360(response.text, limit)
    except Exception:  # noqa: BLE001 - 搜索是增强能力，失败静默降级
        return []


async def _fetch_sogou(client, query: str, limit: int, timeout: float) -> list[dict[str, Any]]:
    try:
        response = await client.get(
            "https://www.sogou.com/web",
            params={"query": query[:80]},
            headers=_HEADERS,
            timeout=timeout,
            follow_redirects=True,
        )
        if response.status_code != 200:
            return []
        # 只解析跳转需要的前 2N 条，并发换取真实站点域名
        links = [m.group(1) for m in _SOGOU_TITLE.finditer(response.text)][: limit * 2]
        resolved = dict(
            zip(links, await asyncio.gather(*[_resolve_sogou_link(client, link, timeout) for link in links]))
        )
        return parse_sogou(response.text, limit, resolved)
    except Exception:  # noqa: BLE001
        return []


async def _fetch_bing(client, query: str, limit: int, timeout: float) -> list[dict[str, Any]]:
    try:
        response = await client.get(
            "https://cn.bing.com/search",
            params={"q": query[:80], "setlang": "zh-CN", "count": str(max(limit, 4))},
            headers=_HEADERS,
            timeout=timeout,
            follow_redirects=True,
        )
        if response.status_code != 200:
            return []
        return parse_results(response.text, limit)
    except Exception:  # noqa: BLE001 - 搜索是增强能力，失败静默降级
        return []


async def _fetch_baidu(client, query: str, limit: int, timeout: float) -> list[dict[str, Any]]:
    try:
        response = await client.get(
            "https://www.baidu.com/s",
            params={"wd": query[:80], "rn": str(max(limit, 4))},
            headers=_HEADERS,
            timeout=timeout,
            follow_redirects=True,
        )
        if response.status_code != 200:
            return []
        return parse_baidu(response.text, limit)
    except Exception:  # noqa: BLE001
        return []


async def _fetch_doubao(client, query: str, limit: int, timeout: float) -> list[dict[str, Any]]:
    """豆包搜索 API（主通路）：一次 POST 拿结构化 JSON，不解析 HTML。"""
    key = await _doubao_key(client)
    if not key:
        return []
    try:
        response = await client.post(
            _DOUBAO_URL,
            # 字段名用大驼峰：与官方文档一致，小写会被判「query or search type is empty」
            json={"Query": query[:80], "SearchType": "web", "Count": max(limit, 5)},
            headers={
                "Authorization": f"Bearer {key}",
                "Content-Type": "application/json",
            },
            timeout=timeout,
        )
        if response.status_code != 200:
            return []
        payload = response.json()
        # 火山把「key 无效 / 超额」放在 ResponseMetadata.Error 里，HTTP 仍是 200
        error = ((payload.get("ResponseMetadata") or {}).get("Error") or {})
        if error.get("Code"):
            return []
        return parse_doubao(payload, limit)
    except Exception:  # noqa: BLE001 - 搜索是增强能力，失败静默降级
        return []


_FETCHERS = {
    "doubao": _fetch_doubao,
    "so360": _fetch_360,
    "sogou": _fetch_sogou,
    "baidu": _fetch_baidu,
    "bing": _fetch_bing,
}


async def _run_engine(
    name: str, client, query: str, limit: int, timeout: float
) -> list[dict[str, Any]]:
    """跑一个引擎；0 条结果进冷却，避免连续追问把自己打进风控。"""
    try:
        results = await _FETCHERS[name](client, query, limit, timeout)
    except Exception:  # noqa: BLE001 - 单引擎故障不影响其他引擎
        results = []
    if results:
        _COOLDOWN.pop(name, None)
    else:
        _COOLDOWN[name] = time.time() + _COOLDOWN_SEC
    return results


def _enough(results: list[dict[str, Any]]) -> bool:
    """结果是否够用：至少 2 条，且有一条带实质摘要。"""
    if len(results) < 2:
        return False
    return any(len(item.get("snippet") or "") >= 30 for item in results)


async def _scrape_pool(
    client, query: str, limit: int, timeout: float
) -> list[dict[str, Any]]:
    """抓取链路：360 主引擎 → 结果不足时并行补搜狗/百度/Bing。"""
    # 全部引擎都在冷却：清掉主引擎冷却，至少保留一条可用通路
    if not any(_ready(name) for name in _SCRAPE_ENGINES):
        _COOLDOWN.pop("so360", None)

    pool: list[dict[str, Any]] = []
    if _ready("so360"):
        pool = await _run_engine("so360", client, query, limit, timeout)

    if not _enough(pool):
        backups = [name for name in _SCRAPE_ENGINES if name != "so360" and _ready(name)]
        if backups:
            chunks = await asyncio.gather(
                *[_run_engine(name, client, query, limit, timeout) for name in backups]
            )
            for chunk in chunks:
                pool = [*pool, *chunk]
    return pool


async def search_web(
    client,
    query: str,
    limit: int,
    timeout: float,
) -> list[dict[str, Any]]:
    """搜索并排序返回。

    流程：缓存 → API 主通路（配了密钥时）→ 结果不足再按需抓取 → 打分合并。
    ``WEB_SEARCH_PROVIDER`` 决定兜底尺度：

    - ``auto``：API 不足就用抓取补齐，质量优先；
    - ``doubao``：只用 API；**只有完全没配密钥**时才降级抓取，避免功能直接哑掉；
    - ``scrape``：完全不走 API（无 key 的环境，行为与改造前一致）。

    任何环节失败都返回已有结果或空列表，绝不抛异常打断对话。
    """
    q = (query or "").strip()[:80]
    if not q:
        return []

    cached = _cache_get(q)
    if cached is not None:
        return cached[:limit]

    pool: list[dict[str, Any]] = []
    if _doubao_configured():
        pool = await _run_engine("doubao", client, q, limit, timeout)

    if _PROVIDER == "scrape":
        use_scrape = True
    elif _PROVIDER == "doubao":
        # 显式指定 API：没有密钥才降级（否则每次都白等一轮抓取）
        use_scrape = _DOUBAO_MISSING
    else:
        use_scrape = not _enough(pool)

    if use_scrape:
        pool = [*pool, *await _scrape_pool(client, q, limit, timeout)]

    merged = _merge(pool, _ngrams(q), limit)
    if merged:
        _cache_put(q, merged)
    return merged
