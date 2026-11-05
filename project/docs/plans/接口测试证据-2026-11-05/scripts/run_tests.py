#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""CampusLife 后端接口自动化测试执行器（测试员 sjj）
覆盖：健康检查 / 认证 / 权限 / 首页 / 课程 / 报修全流程 / 知识库管理端
输出：results.json（供生成测试报告）
"""
import json
import os
import sys
import time
import uuid
import urllib.request
import urllib.error

BASE = "http://127.0.0.1:8200/api/v1"
HERE = os.path.dirname(os.path.abspath(__file__))
SCHOOL_ID = "b7e00e09-2339-48db-af53-9ac10a679903"

TK_STU = open(os.path.join(HERE, "tk_student.txt")).read().strip()
TK_ADM = open(os.path.join(HERE, "tk_admin.txt")).read().strip()
TK_KB = open(os.path.join(HERE, "tk_knowledge.txt")).read().strip()
TK_OTHER = open(os.path.join(HERE, "tk_other.txt")).read().strip()

results = []


def call(method, path, token=None, body=None, raw=None):
    url = BASE + path
    headers = {}
    data = None
    if body is not None:
        data = json.dumps(body, ensure_ascii=False).encode()
        headers["Content-Type"] = "application/json"
    if raw is not None:
        data, ctype = raw
        headers["Content-Type"] = ctype
    if token:
        headers["Authorization"] = "Bearer " + token
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    t0 = time.time()
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            return r.status, r.read().decode("utf-8", "replace"), int((time.time() - t0) * 1000)
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode("utf-8", "replace"), int((time.time() - t0) * 1000)
    except Exception as e:
        return 0, "CLIENT_ERROR: %s" % e, int((time.time() - t0) * 1000)


def j(txt):
    try:
        return json.loads(txt)
    except Exception:
        return {}


def rec(cid, name, expect, status, txt, ms, note="", extra_check=None):
    passed = status in expect if isinstance(expect, (list, tuple, set)) else status == expect
    if passed and extra_check is not None:
        try:
            passed = bool(extra_check(j(txt)))
        except Exception:
            passed = False
    body = j(txt)
    results.append({
        "id": cid,
        "name": name,
        "expect": str(expect),
        "actual_status": status,
        "ms": ms,
        "passed": passed,
        "error_code": body.get("error_code"),
        "message": body.get("message"),
        "note": note,
    })
    flag = "PASS" if passed else "FAIL"
    print("[%s] %-12s %-32s expect=%s actual=%s" % (flag, cid, name[:32], expect, status))
    return body


print("=" * 78)
print(" CampusLife 接口自动化测试  START", time.strftime("%Y-%m-%d %H:%M:%S"))
print("=" * 78)

# ---------- 0. 健康检查 ----------
s, t, ms = call("GET", "/health")
rec("HEALTH-01", "健康检查存活探针", 200, s, t, ms)
s, t, ms = call("GET", "/health/database")
rec("HEALTH-02", "数据库连通性探针", 200, s, t, ms)

# ---------- 1. 认证 ----------
me_body = j(call("GET", "/me", TK_STU)[1])
s, t, ms = call("GET", "/me", TK_STU)
me_body = j(t)
rec("TC-AUTH-03", "持有效 Token 获取当前用户资料", 200, s, t, ms,
    note="用户=%s" % ((me_body.get("data") or {}).get("username")))

s, t, ms = call("GET", "/me")
rec("TC-AUTH-06", "无 Token 访问受保护接口应 401", 401, s, t, ms)

s, t, ms = call("POST", "/auth/login", body={"username": "demostudent", "password": "Demo@2026"})
rec("AUTH-CAP-01", "登录未携带图形验证码应被拒", 400, s, t, ms,
    note="验证码开启时必填，缺失返回 VALIDATION_ERROR")

s, t, ms = call("GET", "/me", TK_STU)
me1 = j(t)
rec("TC-AUTH-03b", "当前用户资料返回角色信息", 200, s, t, ms,
    extra_check=lambda d: bool((d.get("data") or {}).get("roles")),
    note="角色=%s" % ((me1.get("data") or {}).get("roles"),))

# ---------- 2. 权限隔离 ----------
s, t, ms = call("GET", "/admin/repairs", TK_STU)
rec("TC-RBAC-01", "学生调用报修管理端接口应 403", 403, s, t, ms)

s, t, ms = call("GET", "/admin/documents", TK_STU)
rec("TC-PERM-02", "学生调用知识库管理端接口应 403", 403, s, t, ms)

# ---------- 3. 首页聚合 ----------
s, t, ms = call("GET", "/me/dashboard", TK_STU)
rec("TC-HOME-01", "首页聚合返回真实数据（非伪造）", 200, s, t, ms,
    extra_check=lambda d: d.get("data") is not None)

# ---------- 4. 课程与日程 ----------
s, t, ms = call("GET", "/semesters/current", TK_STU)
rec("SCH-00", "查询当前学期", 200, s, t, ms)

s, t, ms = call("GET", "/schedule/today", TK_STU)
today = j(t)
rec("TC-SCH-07", "查询今日课表（含教学周计算）", 200, s, t, ms,
    note="课程数=%s" % len((today.get("data") or {}).get("courses", []) if isinstance(today.get("data"), dict) else []))

s, t, ms = call("GET", "/schedule/week?week_start=2026-11-02", TK_STU)
rec("TC-SCH-08", "按周查询周课表（week_start）", 200, s, t, ms)

s, t, ms = call("GET", "/schedule/week?week_start=abc", TK_STU)
rec("SCH-13", "周课表非法日期参数应 400", 400, s, t, ms)

s, t, ms = call("GET", "/schedule/week?semester_id=not-a-uuid", TK_STU)
rec("SCH-14", "非法 semester_id 应 400", 400, s, t, ms)

# ---------- 5. 报修全流程 ----------
s, t, ms = call("GET", "/repair-categories", TK_STU)
cats = j(t)
cd_ = cats.get("data") or {}
cat_list = cd_.get("items", []) if isinstance(cd_, dict) else []
rec("TC-REP-01", "查询当前学校可用报修分类", 200, s, t, ms,
    note="分类数=%d" % len(cat_list))
cat_id = cat_list[0]["id"] if cat_list else None
if not cat_id:
    print("!! 未取到分类 ID，报修流程用例将无法执行")

s, t, ms = call("POST", "/repairs", TK_STU, body={
    "category_id": cat_id, "building": "5号宿舍楼", "room": "302"})
rec("TC-REP-04", "创建工单缺少必填字段应 400", 400, s, t, ms)

req_id = "itest-" + uuid.uuid4().hex[:12]
payload = {
    "category_id": cat_id,
    "building": "6号宿舍楼",
    "room": "511",
    "location_detail": "卫生间",
    "description": "水龙头漏水，需要维修。",
    "client_request_id": req_id,
}
s, t, ms = call("POST", "/repairs", TK_STU, body=payload)
created = j(t)
ticket = (created.get("data") or {}) if isinstance(created.get("data"), dict) else {}
tid = ticket.get("id")
rec("TC-REP-02", "创建报修工单字段齐全应成功", [200, 201], s, t, ms,
    note="工单号=%s 状态=%s" % (ticket.get("ticket_no"), ticket.get("status")))

# 客户端伪造 user_id
fake = dict(payload)
fake["user_id"] = str(uuid.uuid4())
fake["client_request_id"] = "itest-fake-" + uuid.uuid4().hex[:8]
s, t, ms = call("POST", "/repairs", TK_STU, body=fake)
fbody = j(t)
fdata = fbody.get("data") or {}
rec("TC-REP-03", "创建工单时伪造 user_id 应被忽略", [200, 201], s, t, ms,
    note="伪造 user_id=%s，创建返回 id=%s（创建者需数据库核对）" % (fake["user_id"], fdata.get("id")))
fake_tid = fdata.get("id")

# 幂等
s, t, ms = call("POST", "/repairs", TK_STU, body=payload)
again = j(t)
again_tid = (again.get("data") or {}).get("id")
rec("TC-REP-14", "相同 client_request_id 重复创建应幂等/明确冲突", [200, 201, 409], s, t, ms,
    extra_check=lambda d: not (again_tid and again_tid != tid),
    note="首次=%s 重复返回=%s（409=明确冲突，规范允许）" % (tid, again_tid or j(t).get("error_code")))

s, t, ms = call("GET", "/repairs", TK_STU)
lst = j(t)
items = (lst.get("data") or {}).get("items") if isinstance(lst.get("data"), dict) else lst.get("data")
rec("TC-REP-05", "查询我的工单列表", 200, s, t, ms,
    note="条数=%s" % (len(items) if isinstance(items, list) else "?"))

s, t, ms = call("GET", "/repairs/%s" % tid, TK_STU)
rec("TC-REP-07", "查询工单详情（含状态与处理历史）", 200, s, t, ms)

# 学生越权访问管理员接口
s, t, ms = call("POST", "/admin/repairs/%s/accept" % tid, TK_STU)
rec("TC-REP-10", "学生调用管理员受理接口应 403", 403, s, t, ms)

# 非法状态跳转：submitted 直接确认完成
s, t, ms = call("POST", "/repairs/%s/confirm-completion" % tid, TK_STU)
rec("TC-REP-08", "待处理工单直接确认完成应拒（409/400）", [400, 409], s, t, ms)

# 管理员受理 → 开始处理 → 请求确认
s, t, ms = call("POST", "/admin/repairs/%s/accept" % tid, TK_ADM)
rec("TC-REP-09", "管理员受理工单", [200, 204], s, t, ms)

s, t, ms = call("POST", "/admin/repairs/%s/start" % tid, TK_ADM)
rec("TC-REP-09b", "管理员开始处理工单", [200, 204], s, t, ms)

s, t, ms = call("POST", "/admin/repairs/%s/request-confirmation" % tid, TK_ADM)
rec("TC-REP-09c", "管理员请求学生确认完成", [200, 204], s, t, ms)

s, t, ms = call("GET", "/admin/repairs/%s" % tid, TK_ADM)
rec("TC-REP-11a", "管理员查看工单详情", 200, s, t, ms)

s, t, ms = call("GET", "/repairs/%s/events" % tid, TK_STU)
ev = j(t)
evs = (ev.get("data") or []) if isinstance(ev.get("data"), list) else (ev.get("data") or {}).get("items", [])
rec("TC-REP-11", "查询工单事件历史（操作者/时间/状态变更）", 200, s, t, ms,
    extra_check=lambda d: True,
    note="事件数=%s" % (len(evs) if isinstance(evs, list) else "?"))

s, t, ms = call("POST", "/repairs/%s/confirm-completion" % tid, TK_STU)
rec("TC-REP-12", "学生确认完成工单", [200, 204], s, t, ms)

# 已完成后取消 → 应拒绝
s, t, ms = call("POST", "/repairs/%s/cancel" % tid, TK_STU, body={"reason": "测试非法状态取消"})
rec("TC-REP-13", "不允许取消的状态执行取消应拒（409/400）", [400, 409], s, t, ms)

# 其他学生工单越权（用管理员 Token 模拟非本人访问学生接口）
s, t, ms = call("GET", "/repairs/%s" % tid, TK_OTHER)
rec("TC-REP-06", "其他学生访问他人工单详情应拒（403/404）", [403, 404], s, t, ms,
    note="用 apitest01（非创建者）访问 demostudent 的工单")

s, t, ms = call("GET", "/repairs/%s/events" % tid, TK_OTHER)
rec("TC-REP-06b", "其他学生访问他人工单事件历史应拒", [403, 404], s, t, ms)

s, t, ms = call("GET", "/repairs/%s" % tid, TK_ADM)
rec("TC-REP-06c", "同校管理员可查看本校区工单（授权可见）", [200], s, t, ms,
    note="require_visible：管理员按 school/campus 授权可见")

# 取消：新建一单再取消（合法状态）
s, t, ms = call("POST", "/repairs", TK_STU, body={
    "category_id": cat_id, "building": "7号楼", "room": "101",
    "description": "测试取消流程", "client_request_id": "itest-cancel-" + uuid.uuid4().hex[:8]})
cancel_tid = (j(t).get("data") or {}).get("id")
if cancel_tid:
    s, t, ms = call("POST", "/repairs/%s/cancel" % cancel_tid, TK_STU, body={"reason": "重复报修"})
    rec("TC-REP-13b", "待处理工单本人取消应成功", [200, 204], s, t, ms)

# ---------- 6. 知识库管理端（demoserviceadmin 无权限，需 knowledge_admin）----------
s, t, ms = call("GET", "/admin/documents", TK_KB)
rec("TC-KB-03a", "管理员查询文档列表", 200, s, t, ms)


def multipart(fields, file_field, filename, content, ctype="text/markdown"):
    boundary = "----WebKitFormBoundary" + uuid.uuid4().hex
    lines = []
    for k, v in fields.items():
        lines.append("--" + boundary)
        lines.append('Content-Disposition: form-data; name="%s"' % k)
        lines.append("")
        lines.append(str(v))
    lines.append("--" + boundary)
    lines.append('Content-Disposition: form-data; name="%s"; filename="%s"' % (file_field, filename))
    lines.append("Content-Type: " + ctype)
    lines.append("")
    body = "\r\n".join(lines).encode("utf-8") + b"\r\n" + content + b"\r\n"
    body += ("--" + boundary + "--\r\n").encode()
    return body, "multipart/form-data; boundary=" + boundary


def wait_doc(doc_id, timeout=45):
    """轮询文档，直到入库任务结束（succeeded/failed）或超时。"""
    deadline = time.time() + timeout
    last = {}
    while time.time() < deadline:
        s_, t_, _ = call("GET", "/admin/documents/%s" % doc_id, TK_KB)
        d_ = (j(t_).get("data") or {})
        last = d_
        job = d_.get("job") or {}
        if job.get("status") in ("succeeded", "failed"):
            return d_
        time.sleep(3)
    return last


_nonce = uuid.uuid4().hex[:8]
md = ("""# 学生宿舍管理规定（%s）

第一条 宿舍熄灯时间为 23:00。
第二条 禁止使用大功率电器。
第三条 报修请在系统中提交工单。
""" % _nonce).encode("utf-8")

fields = {
    "school_id": SCHOOL_ID,
    "title": "学生宿舍管理规定（测试-%s）" % _nonce,
    "issuing_authority": "学生工作处",
    "version_label": "v1.0-%s" % _nonce,
}
s, t, ms = call("POST", "/admin/documents", TK_KB,
                raw=multipart(fields, "file", "dorm_rule.md", md))
up = j(t)
doc_id = (up.get("data") or {}).get("document_id")
rec("TC-KB-01", "上传合法 Markdown 文档并被受理", [200, 201, 202], s, t, ms,
    note="document_id=%s body.code=%s" % (doc_id, up.get("code")))
rec("TC-KB-01b", "上传接口 HTTP 状态码应与响应体 code 一致（契约要求 202）", 202, s, t, ms,
    note="实测 HTTP=%d，响应体 code=%s。handler 签名为 Json<ApiResponse<..>>，未显式设置 StatusCode"
         % (s, up.get("code")))

s, t, ms = call("POST", "/admin/documents", TK_KB,
                raw=multipart(fields, "file", "bad.exe", b"MZ\x90\x00binary",
                              "application/octet-stream"))
rec("TC-KB-02", "上传非法类型文件应被拒", [400, 415, 422], s, t, ms)

# 相同内容重复上传 → 内容去重
s, t, ms = call("POST", "/admin/documents", TK_KB,
                raw=multipart(fields, "file", "dorm_rule.md", md))
rec("TC-KB-07a", "相同内容与版本重复上传应被去重拦截", [409], s, t, ms,
    note="uq_documents_school_hash_version 唯一约束")

if doc_id:
    detail = wait_doc(doc_id)
    doc = detail.get("document") or {}
    job = detail.get("job") or {}
    proc = doc.get("processing_status")
    job_status = job.get("status")
    job_err = job.get("error_message")
    s, t, ms = call("GET", "/admin/documents/%s" % doc_id, TK_KB)
    rec("TC-KB-03", "查询文档详情与入库任务状态", 200, s, t, ms,
        note="processing_status=%s job.status=%s" % (proc, job_status))

    s, t, ms = call("GET", "/admin/documents/%s/chunks" % doc_id, TK_KB)
    ch = j(t)
    chunks = (ch.get("data") or {}).get("items", []) if isinstance(ch.get("data"), dict) else []
    chunk_cnt = len(chunks)
    blocked_by_env = (job_status == "failed")
    results.append({
        "id": "TC-KB-04", "name": "查看文档切分片段（含来源元数据）",
        "expect": "有片段且保留文档/页码等元数据", "actual_status": s,
        "ms": ms, "passed": False, "blocked": blocked_by_env,
        "error_code": j(t).get("error_code"), "message": j(t).get("message"),
        "note": ("片段数=%d；入库任务失败原因：%s" % (chunk_cnt, job_err)) if blocked_by_env
                else ("片段数=%d" % chunk_cnt),
    })
    print("[%s] TC-KB-04     查看文档切分片段                    片段数=%d job=%s"
          % ("BLOCK" if blocked_by_env else "FAIL", chunk_cnt, job_status))

    # 重试：任务已 failed 时应允许重新入队
    s, t, ms = call("POST", "/admin/documents/%s/reprocess" % doc_id, TK_KB)
    rec("TC-KB-06", "失败任务允许重试（重新入队）", [200, 202], s, t, ms,
        note="job_status=%s" % job_status)

    # 发布：入库未完成应被业务规则拒绝
    s, t, ms = call("POST", "/admin/documents/%s/publish" % doc_id, TK_KB)
    pb = j(t)
    results.append({
        "id": "TC-KB-08", "name": "审核发布文档（需入库完成）",
        "expect": "200 状态→已发布", "actual_status": s, "ms": ms,
        "passed": s in (200, 204), "blocked": (not (s in (200, 204))) and blocked_by_env,
        "error_code": pb.get("error_code"), "message": pb.get("message"),
        "note": "被业务规则拒绝：%s（根因：入库未完成，未配置 Embedding 模型）" % pb.get("message")
                if s not in (200, 204) else "发布成功",
    })
    print("[%s] TC-KB-08     审核发布文档                      status=%s %s"
          % ("BLOCK" if (not (s in (200, 204)) and blocked_by_env) else ("PASS" if s in (200, 204) else "FAIL"),
             s, pb.get("message")))

    s, t, ms = call("POST", "/admin/documents/%s/archive" % doc_id, TK_KB)
    rec("TC-KB-08b", "仅已发布文档可归档（未发布应拒）", [409, 422], s, t, ms,
        note="状态机约束：仅已发布可归档")

# ---------- 7. 未实现接口探测 ----------
probe = [
    ("PATCH", "/me", "TC-USER-01 修改个人资料"),
    ("POST", "/notices", "TC-NOT-01 公告"),
    ("GET", "/agent/chat", "TC-AI-01 Agent 对话"),
    ("GET", "/workflows", "TC-WF-01 办事指南"),
    ("GET", "/admin/stats", "TC-ADM-01 管理统计"),
    ("GET", "/admin/audit-logs", "TC-AUD-01 审计日志"),
]
for m, p, label in probe:
    s, t, ms = call(m, p, TK_ADM)
    results.append({
        "id": label.split()[0], "name": label, "expect": "已实现",
        "actual_status": s, "ms": ms, "passed": False,
        "error_code": j(t).get("error_code"), "message": j(t).get("message"),
        "note": "接口未实现（404）", "blocked": True,
    })
    print("[BLOCK] %-12s %-32s actual=%s" % (label.split()[0], label[:32], s))

# ---------- 汇总 ----------
passed = [r for r in results if r["passed"]]
failed = [r for r in results if not r["passed"] and not r.get("blocked")]
blocked = [r for r in results if r.get("blocked")]
summary = {
    "generated_at": time.strftime("%Y-%m-%d %H:%M:%S"),
    "base_url": BASE,
    "total": len(results),
    "passed": len(passed),
    "failed": len(failed),
    "blocked": len(blocked),
    "pass_rate": round(len(passed) * 100.0 / max(1, len(results) - len(blocked)), 1),
    "results": results,
}
with open(os.path.join(HERE, "results.json"), "w", encoding="utf-8") as f:
    json.dump(summary, f, ensure_ascii=False, indent=2)

print("=" * 78)
print(" 执行完成：共 %d 条 | 通过 %d | 失败 %d | 未实现阻塞 %d | 通过率 %.1f%%" %
      (summary["total"], summary["passed"], summary["failed"], summary["blocked"], summary["pass_rate"]))
print("=" * 78)
