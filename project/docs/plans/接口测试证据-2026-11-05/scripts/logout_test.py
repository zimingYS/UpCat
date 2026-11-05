#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""TC-AUTH-04 / TC-AUTH-05：登出与会话失效验证
独立执行：验证 logout 返回成功，且注销后的旧 Token 立即失效（401）。
用法：python logout_test.py <学号/账号 Token>
"""
import json
import sys
import urllib.request
import urllib.error

BASE = "http://127.0.0.1:8200/api/v1"


def call(method, path, token=None):
    req = urllib.request.Request(BASE + path, headers={"Authorization": "Bearer " + token} if token else {},
                                 method=method)
    try:
        with urllib.request.urlopen(req, timeout=20) as r:
            return r.status, r.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode("utf-8", "replace")


if len(sys.argv) < 2:
    print("用法: python logout_test.py <token>")
    sys.exit(1)
tok = sys.argv[1].strip()

s0, t0 = call("GET", "/me", tok)
print("登出前 GET /me ->", s0)

s1, t1 = call("POST", "/auth/logout", tok)
print("POST /auth/logout ->", s1, t1[:120])
print("[%s] TC-AUTH-04 登出返回 200" % ("PASS" if s1 == 200 else "FAIL"))

s2, t2 = call("GET", "/me", tok)
print("登出后 GET /me ->", s2, t2[:120])
print("[%s] TC-AUTH-05 旧 Token 立即失效（期望 401）" % ("PASS" if s2 == 401 else "FAIL"))
