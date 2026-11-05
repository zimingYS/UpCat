# -*- coding: utf-8 -*-
"""生成「手工验证 15 项」的 Postman Collection v2.1 文件，供 Apifox 导入。
所有请求配置与 2026-11-05 在 Apifox 中实际执行过的完全一致。
"""
import json

TICKET = "0d10829e-9115-4d95-afce-5f7909d75460"
DOC = "1dc032b9-dce7-4365-a277-69e072f69324"
BASE = "http://127.0.0.1:8200"


def hdr(token_var):
    return [
        {"key": "Authorization", "value": "Bearer {{%s}}" % token_var, "type": "text"}
    ]


def req(name, method, path, desc, token=None, body=None, extra_headers=None, query=None):
    headers = list(extra_headers or [])
    if token:
        headers = hdr(token) + headers
    raw_url = BASE + path
    if query:
        raw_url += "?" + "&".join("%s=%s" % (k, v) for k, v in query)
    item = {
        "name": "[sjj] " + name,
        "request": {
            "method": method,
            "header": headers,
            "url": {
                "raw": raw_url,
                "protocol": "http",
                "host": ["127", "0", "0", "1"],
                "port": "8200",
                "path": path.strip("/").split("/"),
            },
            "description": desc,
        },
        "event": [],
    }
    if body is not None:
        item["request"]["header"].append({"key": "Content-Type", "value": "application/json", "type": "text"})
        item["request"]["body"] = {
            "mode": "raw",
            "raw": json.dumps(body, ensure_ascii=False, indent=2),
            "options": {"raw": {"language": "json"}},
        }
    return item


groups = []

# ---------------- 00 认证与知识库 ----------------
groups.append({
    "name": "00 认证与知识库（4 项）",
    "description": "覆盖登录链路、文档列表/详情、切分片段（后者用于复现阻塞 B-01）",
    "item": [
        req("TC-AUTH-01 登录（demostudent）", "POST", "/api/v1/auth/login",
            "预期：200，返回 access_token 与 roles=[student]\n"
            "实测：200，roles=[student]，后置脚本写入环境变量 bearerToken\n"
            "证据：screenshots/TC-AUTH-01_登录成功200.png\n"
            "注意：captchaCode 与 codeKey 必须来自同一次 GET /auth/captcha 响应，验证码一次性有效，5 分钟内使用",
            body={"username": "demostudent", "password": "Demo@2026",
                  "code_key": "{{codeKey}}", "security_code": "{{captchaCode}}"}),
        req("TC-KB-03a 管理员查询文档列表", "GET", "/api/v1/admin/documents",
            "预期：200，data.items 返回文档数组\n"
            "实测：200，items 5 条，total=5\n"
            "关键点：Query 参数必须全部不勾选。全部勾选且留空会触发 400「仅允许按状态筛选」\n"
            "证据：screenshots/TC-KB-03a_文档列表200.png",
            token="bearerToken"),
        req("TC-KB-03 查询文档详情与入库任务", "GET", "/api/v1/admin/documents/{{docId}}",
            "预期：200，返回 document 与 job 两个对象\n"
            "实测：200，10.2KB；job.status=failed、job.error_code=MODEL_NOT_CONFIGURED\n"
            "判定：接口通过；入库环节阻塞（B-01）\n"
            "证据：screenshots/TC-KB-03_文档详情200.png、screenshots/TC-KB-03_job入库失败.png",
            token="bearerToken"),
        req("TC-KB-04 查看文档切分片段", "GET", "/api/v1/admin/documents/{{docId}}/chunks",
            "预期：200，返回带元数据的片段数组\n"
            "实测：片段数 0，因 job 失败无切片产物\n"
            "判定：阻塞（B-01 Embedding 模型未配置）\n"
            "证据：screenshots/TC-KB-04_切分片段为空.png",
            token="bearerToken"),
    ],
})

# ---------------- 01 报修主流程 ----------------
groups.append({
    "name": "01 报修主流程（7 项，五步状态机）",
    "description": "按顺序执行，手工验证工单 REP-20261105-0026 / " + TICKET,
    "item": [
        req("TC-REP-01 查询报修分类", "GET", "/api/v1/repair-categories",
            "预期：200，仅返回本校可用分类\n"
            "实测：200，5 个分类\n"
            "证据：screenshots/TC-REP-01_报修分类200.png",
            token="stuToken"),
        req("TC-REP-02 创建工单", "POST", "/api/v1/repairs",
            "预期：201，状态 submitted，返回 ticket_no 形如 REP-20261105-XXXX\n"
            "实测：201，生成 REP-20261105-0026，id=0d10829e-9115-4d95-afce-5f7909d75460\n"
            "证据：screenshots/TC-REP-02_创建工单201.png",
            token="stuToken",
            body={"category_id": "{{categoryId}}", "title": "宿舍水龙头漏水",
                  "description": "3 号楼 502 卫生间水龙头持续滴水，关不紧",
                  "building": "3 号楼", "room": "502", "location_detail": "卫生间",
                  "priority": "normal", "client_request_id": "{{reqId}}"}),
        req("TC-REP-09 管理员受理工单", "POST", "/api/v1/admin/repairs/{{ticketId}}/accept",
            "预期：200，状态 submitted → accepted\n"
            "实测：200；数据库事件 old=submitted new=accepted，operator=demoserviceadmin\n"
            "证据：screenshots/TC-REP-09_受理accepted.png",
            token="admToken", body={}),
        req("TC-REP-10 开始处理", "POST", "/api/v1/admin/repairs/{{ticketId}}/start",
            "预期：200，状态 accepted → processing\n"
            "实测：200；数据库事件 old=accepted new=processing\n"
            "证据：screenshots/TC-REP-10_开始处理processing.png",
            token="admToken", body={}),
        req("TC-REP-11 请求学生确认", "POST", "/api/v1/admin/repairs/{{ticketId}}/request-confirmation",
            "预期：200，状态 processing → pending_confirmation\n"
            "实测：200；数据库事件 old=processing new=pending_confirmation\n"
            "证据：screenshots/TC-REP-11_请求确认pending.png",
            token="admToken", body={}),
        req("TC-REP-08 查询工单流转历史", "GET", "/api/v1/repairs/{{ticketId}}/events",
            "预期：200，事件数组按时间升序，首条 old_status 为 null\n"
            "实测：200，返回完整事件流（确认完成后为 5 条）\n"
            "核心证据：evidence/TC-REP-08_事件链.json（4 条原始 JSON + 6 项断言核对表）\n"
            "证据：screenshots/TC-REP-08_事件链4步.png",
            token="stuToken"),
        req("TC-REP-12 学生确认完成", "POST", "/api/v1/repairs/{{ticketId}}/confirm-completion",
            "预期：200，状态 pending_confirmation → completed\n"
            "实测：200，data.status=completed；数据库 updated_at 与事件时刻完全一致\n"
            "核心证据：evidence/TC-REP-12_完成确认.json（7 项断言 + 完整五步事件链）\n"
            "证据：screenshots/TC-REP-12_完成确认completed.png",
            token="stuToken", body={}),
    ],
})

# ---------------- 02 负面用例 ----------------
groups.append({
    "name": "02 负面与边界用例（4 项）",
    "description": "状态机终态保护、入参校验、认证与授权分层",
    "item": [
        req("TC-REP-13 终态工单再取消应 409", "POST", "/api/v1/repairs/{{ticketId}}/cancel",
            "预期：409（负面用例，看到 409 即为通过）\n"
            "实测：409，error_code=INVALID_STATE_TRANSITION，"
            "message=「工单已处于终态 completed，不可再变更」，9ms\n"
            "副作用核对：拒绝后数据库 status 仍 completed、事件仍 5 条，未产生脏写\n"
            "注意：请求体必须是合法 JSON。完全留空会先被校验层拦成 400（见下一条）\n"
            "证据：evidence/TC-REP-13_终态取消409.json、screenshots/TC-REP-13_终态取消409.png",
            token="stuToken", body={"reason": "测试：已完成工单尝试取消"}),
        req("TC-REP-13a 空请求体取消应 400", "POST", "/api/v1/repairs/{{ticketId}}/cancel",
            "预期：400，结构化校验错误而非 500\n"
            "实测：400，error_code=VALIDATION_ERROR，"
            "message=「请求体不合法: Failed to parse the request body as JSON: EOF while parsing a value at line 1 column 0」\n"
            "说明：源码中 reason 为 Option<String> 可选，但 body 本身必须存在且为合法 JSON（填 {} 可通过）\n"
            "本请求故意不设置 body 以复现该校验\n"
            "证据：screenshots/TC-REP-13a_空Body400校验.png",
            token="stuToken", body=None),
        req("TC-AUTH-06 无 Token 访问受保护接口应 401", "GET", "/api/v1/repairs",
            "预期：401\n"
            "实测：401，error_code=UNAUTHORIZED，message=「缺少访问令牌」\n"
            "说明：本请求刻意不带 Authorization 头\n"
            "判定：认证层拦截生效",
            token=None),
        req("TC-RBAC-01 学生 Token 访问管理端应 403", "GET", "/api/v1/admin/documents",
            "预期：403\n"
            "实测：403，error_code=FORBIDDEN，message=「需要知识库管理员权限」\n"
            "说明：使用学生 Token {{stuToken}} 而非管理员 Token，验证授权层\n"
            "判定：授权层拦截生效，401/403 分层清晰",
            token="stuToken"),
    ],
})

collection = {
    "info": {
        "name": "CampusLife 手工验证用例（2026-11-05 · 15 项）",
        "description": (
            "本集合对应 2026-11-05 在 Apifox 中手工执行并留存截图的 15 项验证，"
            "全部结论已汇总进《CampusLife-接口测试报告-2026-11-05.md》§4.8。\n\n"
            "每条请求的 description 字段写明了：预期结果、实测结果、证据文件位置。\n\n"
            "请求地址已固定为 http://127.0.0.1:8200，无需 baseUrl 变量。\n执行前需准备的环境变量：stuToken / admToken / bearerToken / "
            "ticketId / docId / categoryId / reqId / codeKey / captchaCode。\n\n"
            "注意：验收口径为「数据库实查」，不只看 HTTP 状态码。"
        ),
        "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json",
    },
    "variable": [
        {"key": "ticketId", "value": TICKET},
        {"key": "docId", "value": DOC},
        {"key": "categoryId", "value": ""},
        {"key": "reqId", "value": ""},
        {"key": "codeKey", "value": ""},
        {"key": "captchaCode", "value": ""},
        {"key": "stuToken", "value": ""},
        {"key": "admToken", "value": ""},
        {"key": "bearerToken", "value": ""},
    ],
    # 全部 15 条收在一个唯一命名的顶层目录里，导入后整块独立，不会与已有接口混在根目录
    "item": [
        {
            "name": "sjj-手工验证-2026-11-05（15 项）",
            "description": (
                "2026-11-05 手工执行的全部验证用例，按 3 个分组排列。\n"
                "所有请求名带 [sjj] 前缀，便于在 Apifox 搜索框输入 sjj 一次性筛出。"
            ),
            "item": groups,
        }
    ],
}

out = "Apifox测试用例-手工验证15项.json"
with open(out, "w", encoding="utf-8") as f:
    json.dump(collection, f, ensure_ascii=False, indent=2)

total = sum(len(g["item"]) for g in groups)
print("已生成 %s，共 %d 个请求 / %d 个分组" % (out, total, len(groups)))
for g in groups:
    print("  [%s] %d 条" % (g["name"], len(g["item"])))
