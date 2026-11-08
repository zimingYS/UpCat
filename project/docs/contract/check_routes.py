# -*- coding: utf-8 -*-
"""Balanced-paren route extraction vs openapi paths (one-off audit)."""
import io
import re

router = io.open("../../backend/src/api/router.rs", encoding="utf-8").read()

ops = set()
for m in re.finditer(r"\.route\(", router):
    i = m.end()
    depth = 1
    buf = []
    while i < len(router) and depth > 0:
        ch = router[i]
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
            if depth == 0:
                break
        buf.append(ch)
        i += 1
    body = "".join(buf)
    pm = re.match(r'\s*"([^"]+)"\s*,', body)
    if not pm:
        continue
    path = pm.group(1)
    rest = body[pm.end():]
    for meth in re.findall(r"\b(get|post|put|delete|patch)\(", rest):
        ops.add((meth.upper(), path))

spec = io.open("openapi.yaml", encoding="utf-8").read()
sops = set()
cur = None
for line in spec.split("\n"):
    mm = re.match(r"^  (/[^\s:]*[^:]):\s*$", line)
    if mm:
        cur = mm.group(1)
        continue
    m2 = re.match(r"^    (get|post|put|delete|patch):\s*$", line)
    if m2 and cur:
        sops.add((m2.group(1).upper(), cur))

ignored = {
    ("PATCH", "/me"),
    ("POST", "/me/dashboard"),
    ("PATCH", "/me/dashboard"),
}
missing = sorted(ops - sops - ignored)
extra = sorted(sops - ops)
print("router ops:", len(ops - ignored), "spec ops:", len(sops))
print("in code, missing in spec:", missing)
print("in spec, not in code:", extra)
