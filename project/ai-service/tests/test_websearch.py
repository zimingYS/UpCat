"""联网搜索结果解析测试（离线 HTML 夹具，不打真实网络）。"""

from __future__ import annotations

import unittest

from app.websearch import (
    _merge,
    _ngrams,
    parse_360,
    parse_baidu,
    parse_doubao,
    parse_results,
    parse_sogou,
)

HTML = """
<ol id="b_results">
  <li class="b_algo" data-id="1">
    <h2><a href="https://yz.chsi.com.cn/kyzx/zt/2026bm" h="ID=SERP,5144.1">2026 年考研<b>报名</b>今日启动</a></h2>
    <div class="b_caption">
      <p>2026 年全国硕士研究生招生考试网上报名时间为 10 月 28 日至 11 月 5 日，&quot;中国研究生招生信息网&quot;为唯一官方渠道。</p>
    </div>
  </li>
  <li class="b_algo">
    <h2><a href="https://www.moe.gov.cn/jyb_xxgk/s5743/s5744/202610/t.html">教育部：做好 2026 招生工作</a></h2>
    <div class="b_caption"><p>各地各校要严格落实招生计划，确保公平公正。</p></div>
  </li>
  <li class="b_algo">
    <div>没有标题的坏数据，应被跳过</div>
  </li>
</ol>
"""


class WebSearchParseTest(unittest.TestCase):
    def test_extracts_title_url_snippet_site(self):
        results = parse_results(HTML, 5)
        self.assertEqual(len(results), 2)
        first = results[0]
        self.assertIn("考研", first["title"])
        self.assertTrue(first["url"].startswith("https://"))
        self.assertIn("报名", first["snippet"])
        self.assertEqual(first["site"], "yz.chsi.com.cn")

    def test_html_entities_and_tags_are_cleaned(self):
        results = parse_results(HTML, 5)
        snippet = results[0]["snippet"]
        self.assertNotIn("<b>", snippet)
        self.assertIn('"', snippet)

    def test_limit_is_respected(self):
        self.assertEqual(len(parse_results(HTML, 1)), 1)

    def test_empty_html_returns_empty(self):
        self.assertEqual(parse_results("", 5), [])
        self.assertEqual(parse_results("<ol></ol>", 5), [])


BAIDU_HTML = """
<div class="result c-container" mu="https://www.moe.gov.cn/zhengce/zhengceku">
  <h3 class="cosc-title t"><a href="http://www.baidu.com/link?url=abc" class="cosc-title-a">教育部：2026 年<b>资助</b>政策要点</a></h3>
  <span class="content-right_8Zs40">国家奖学金每年 8000 元，&quot;覆盖面扩大至 3.3%&quot;。</span>
</div>
<div class="result c-container" mu="http://nourl.ubs.baidu.com/61344">
  <h3 class="cosc-title t"><a href="http://www.baidu.com/link?url=xyz">顶栏热榜：无有效外链</a></h3>
  <span class="content-right_8Zs40">内部链接应被保留为跳转链接。</span>
</div>
<div class="result c-container">
  <h3 class="cosc-title t"><a href="https://www.chsi.com.cn/xlcx/">学信网官方查询入口</a></h3>
  <p class="c-abstract">登录学信档案即可查询学籍与学历。</p>
</div>
"""


class BaiduParseTest(unittest.TestCase):
    def test_extracts_results_with_engine_field(self):
        results = parse_baidu(BAIDU_HTML, 5)
        self.assertEqual(len(results), 2)
        self.assertEqual(results[0]["engine"], "baidu")

    def test_mu_attr_wins_over_redirect_link(self):
        results = parse_baidu(BAIDU_HTML, 5)
        self.assertEqual(results[0]["url"], "https://www.moe.gov.cn/zhengce/zhengceku")
        self.assertEqual(results[0]["site"], "moe.gov.cn")

    def test_baidu_aggregation_cards_are_filtered(self):
        results = parse_baidu(BAIDU_HTML, 5)
        # mu 是百度内部域名 → 跳转链接也是 baidu.com → 整条聚合卡被过滤
        self.assertEqual(len(results), 2)
        self.assertTrue(all("baidu.com" not in r["site"] for r in results))

    def test_snippet_from_structured_block(self):
        results = parse_baidu(BAIDU_HTML, 5)
        self.assertIn("8000", results[0]["snippet"])
        self.assertIn("学信", results[1]["snippet"])


SOGOU_HTML = """
<div class="vrwrap">
  <h3 class="vr-title"><a id="sogou_vr_x" href="/link?url=abc123" target="_blank">2025江苏师范大学<b>科文学院</b>录取分数线(含历年)_大学生必备网</a></h3>
  <div class="ft"><p class="star-wiki">文科最低 489 分，理科最低 462 分，&quot;位次&quot;约 12 万名以内。</p></div>
</div>
<div class="vrwrap">
  <h3 class="vr-title"><a href="/link?url=def456">江苏师范大学科文学院各专业在江苏录取分数线_掌上高考</a></h3>
  <div class="ft"><p>2025 年最低分 470，含各省各专业历年数据。</p></div>
</div>
"""


class SogouParseTest(unittest.TestCase):
    def test_extracts_results_with_resolved_urls(self):
        resolved = {"/link?url=abc123": "https://www.dxsbb.com/news/33082.html"}
        results = parse_sogou(SOGOU_HTML, 5, resolved)
        self.assertEqual(len(results), 2)
        self.assertEqual(results[0]["engine"], "sogou")
        self.assertEqual(results[0]["url"], "https://www.dxsbb.com/news/33082.html")
        self.assertEqual(results[0]["site"], "dxsbb.com")

    def test_unresolved_link_falls_back_to_sogou_jump(self):
        results = parse_sogou(SOGOU_HTML, 5, {})
        self.assertTrue(results[1]["url"].startswith("https://www.sogou.com/link?url=def456"))

    def test_snippet_extracted(self):
        results = parse_sogou(SOGOU_HTML, 5, {})
        self.assertIn("489", results[0]["snippet"])
        self.assertNotIn("<b>", results[0]["title"])


S360_HTML = """
<ul class="result">
  <li class="res-list" data-result-type="normal" data-result-pos="1">
    <h3 class="res-title " >
      <a  href="https://www.so.com/link?m=abc" data-mdurl="https://www.gk100.com/read_949.htm" target="_blank"><em>江苏师范大学科文学院2025录取分数线</em>(全国各省最低分汇总)-高考100</a></h3>
    <p class="res-desc"><span data-result-summary><em>2025年</em>江苏师范大学<em>科文</em>学院全国录取分数线是311分到532分,录取最低在新疆理...</span></p>
    <p class="g-linkinfo"><cite><a href="https://www.so.com/link?m=xyz" target="_blank" class="g-linkinfo-a">www.gk100.com</a></cite></p>
  </li>
  <li class="res-list" data-result-type="normal" data-result-pos="2">
    <h3 class="res-title ">
      <a  href="https://www.so.com/link?m=only" target="_blank">没有真实地址的站内结果</a></h3>
    <p class="res-desc">这条的 URL 只有跳转链接，应被丢弃。</p>
  </li>
  <li class="res-list" data-result-type="normal" data-result-pos="3">
    <h3 class="res-title ">
      <a  href="https://www.so.com/link?m=def" data-mdurl="https://kwxy.jsnu.edu.cn/info/1024/1234.htm" target="_blank">江苏师范大学科文学院2025年普通类专业最低录取分</a></h3>
    <p class="g-linkinfo"><cite><a href="#" class="g-linkinfo-a">kwxy.jsnu.edu.cn</a></cite></p>
  </li>
  <li class="res-list" data-result-type="related">
    <h3 class="title">其他人还搜了</h3>
  </li>
</ul>
"""


class S360ParseTest(unittest.TestCase):
    def test_extracts_results_with_engine_field(self):
        results = parse_360(S360_HTML, 5)
        self.assertEqual(len(results), 2)
        self.assertEqual(results[0]["engine"], "so360")

    def test_data_mdurl_wins_over_jump_link(self):
        results = parse_360(S360_HTML, 5)
        self.assertEqual(results[0]["url"], "https://www.gk100.com/read_949.htm")
        # 只有 so.com/link 跳转链接的条目直接丢弃（对用户无意义）
        self.assertTrue(all("so.com/link" not in r["url"] for r in results))

    def test_snippet_and_site(self):
        results = parse_360(S360_HTML, 5)
        self.assertIn("311", results[0]["snippet"])
        self.assertNotIn("<em>", results[0]["snippet"])
        self.assertEqual(results[0]["site"], "www.gk100.com")

    def test_missing_snippet_keeps_title_only(self):
        results = parse_360(S360_HTML, 5)
        official = [r for r in results if "jsnu.edu.cn" in r["url"]]
        self.assertEqual(len(official), 1)
        self.assertEqual(official[0]["snippet"], "")

    def test_noise_block_skipped_and_limit_respected(self):
        self.assertEqual(len(parse_360(S360_HTML, 1)), 1)
        self.assertEqual(parse_360("", 5), [])


SOGOU_SPACE_TXT_HTML = """
<div class="vrwrap">
  <h3 class="vr-title"><a href="/link?url=a1">江苏师范大学科文学院各专业在江苏录取分数线_2025年更新</a></h3>
  <div class="fz-mid space-txt" vrsid="otherLayout.ab">一、江苏师范大学科文学院各专业在江苏录取分数线 江苏：年份 专业名称 最低分 2024 ...</div>
  <p class="noise">视频号·江苏师范大学科文学院招生办公室</p>
</div>
"""


class SogouDescTest(unittest.TestCase):
    def test_space_txt_wins_over_noise_paragraph(self):
        results = parse_sogou(SOGOU_SPACE_TXT_HTML, 5, {})
        self.assertEqual(len(results), 1)
        snippet = results[0]["snippet"]
        self.assertIn("最低分", snippet)
        # 早期实现会抓到右侧的"视频号"噪声
        self.assertNotIn("视频号", snippet)


DOUBAO_PAYLOAD = {
    "ResponseMetadata": {"RequestId": "2026111020511628A6B301D8BB06534CD2"},
    "Result": {
        "ResultCount": 3,
        "WebResults": [
            {
                # 站内「如意」结构化卡：Url 为空，不能生成引用
                "Title": "2025 江苏师范大学科文学院 高考录取分",
                "Url": "",
                "SiteName": "火山如意",
                "Snippet": "# 2025 江苏师范大学科文学院 高考录取分\n\n- 河北 本科批 510",
                "AuthInfoLevel": "1",
                "RuyiInfo": '{"Type": "gaokao_admit_score"}',
            },
            {
                "Title": "江苏师范大学科文学院2025年普通类专业最低录取分",
                "Url": "http://kwxy.jsnu.edu.cn/_t372/4d/b4/page.htm",
                "SiteName": "江苏师范大学科文学院",
                "Snippet": "历史类 03 组 502",
                "Summary": "历史类 01 组 507 历史类 02 组 508 历史类 03 组 502",
                "Content": "历史类 01 组 507",
                "AuthInfoLevel": "1",
            },
            {
                "Title": "江苏师范大学科文学院2025年录取分数线_掌上高考",
                "Url": "https://m.gaokao.cn/zd/304016",
                "SiteName": "掌上高考",
                "Snippet": "",
                "Content": "2025年在江苏省（本科批）最低录取分数分别为：物理类477分、历史类502分",
                "AuthInfoLevel": "2",
            },
        ],
    },
}


class DoubaoParseTest(unittest.TestCase):
    def test_urlless_ruyi_card_is_skipped(self):
        results = parse_doubao(DOUBAO_PAYLOAD, 5)
        # 无外链的如意卡不进结果，避免给出假引用（宁可少一条）
        self.assertEqual(len(results), 2)
        self.assertTrue(all(r["url"].startswith("http") for r in results))

    def test_longest_text_field_wins(self):
        results = parse_doubao(DOUBAO_PAYLOAD, 5)
        official = results[0]
        self.assertIn("508", official["snippet"])
        # markdown 井号与换行压平，省上下文
        self.assertNotIn("#", official["snippet"])
        self.assertNotIn("\n", official["snippet"])

    def test_content_used_when_snippet_empty(self):
        results = parse_doubao(DOUBAO_PAYLOAD, 5)
        self.assertIn("477", results[1]["snippet"])
        self.assertEqual(results[1]["site"], "掌上高考")

    def test_engine_and_quality_carried(self):
        results = parse_doubao(DOUBAO_PAYLOAD, 5)
        self.assertEqual(results[0]["engine"], "doubao")
        self.assertEqual(results[0]["quality"], 1)
        self.assertEqual(results[1]["quality"], 2)

    def test_limit_respected(self):
        self.assertEqual(len(parse_doubao(DOUBAO_PAYLOAD, 1)), 1)

    def test_error_payload_returns_empty(self):
        self.assertEqual(parse_doubao({"ResponseMetadata": {"Error": {"Code": "10400"}}}, 5), [])
        self.assertEqual(parse_doubao({"Result": {"WebResults": []}}, 5), [])
        self.assertEqual(parse_doubao({}, 5), [])

    def test_official_site_outranks_aggregator(self):
        results = parse_doubao(DOUBAO_PAYLOAD, 5)
        merged = _merge(results, _ngrams("江苏师范大学科文学院录取线"), 5)
        self.assertEqual(merged[0]["site"], "江苏师范大学科文学院")


class MergeRankTest(unittest.TestCase):
    def test_authoritative_and_relevant_result_ranks_first(self):
        pool = [
            {
                "title": "江苏师范大学科文学院相关介绍",
                "url": "https://a.example.com/x",
                "snippet": "无具体分数",
                "site": "a.example.com",
                "engine": "sogou",
            },
            {
                "title": "江苏师范大学科文学院2025录取分数线",
                "url": "https://kwxy.jsnu.edu.cn/y",
                "snippet": "历史类最低 483 分，物理类最低 469 分，数据来源为省考试院。",
                "site": "kwxy.jsnu.edu.cn",
                "engine": "so360",
            },
        ]
        merged = _merge(pool, _ngrams("2025年江苏师范大学科文学院录取线"), 5)
        self.assertEqual(merged[0]["site"], "kwxy.jsnu.edu.cn")

    def test_same_url_deduped_across_engines(self):
        item = {
            "title": "江苏师范大学科文学院2025录取分数线",
            "url": "https://www.gk100.com/read_1.htm",
            "snippet": "最低 311 分。",
            "site": "gk100.com",
        }
        merged = _merge(
            [{**item, "engine": "so360"}, {**item, "engine": "sogou"}],
            _ngrams("江苏师范大学科文学院录取线"),
            5,
        )
        self.assertEqual(len(merged), 1)

    def test_limit_respected(self):
        pool = [
            {
                "title": f"江苏师范大学科文学院 结果{i}",
                "url": f"https://site{i}.com/a",
                "snippet": "最低 470 分。",
                "site": f"site{i}.com",
                "engine": "so360",
            }
            for i in range(6)
        ]
        self.assertEqual(len(_merge(pool, _ngrams("江苏师范大学科文学院"), 3)), 3)


if __name__ == "__main__":
    unittest.main()
