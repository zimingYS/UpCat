#!/usr/bin/env bash
# ============================================================
# 升学猫 UpCat 部署自检（AI 密钥链路）
#
# 用途：一条命令定位「AI 引擎尚未配置模型密钥（LLM_API_KEY）」。
# 用法（任意目录）：
#   bash project/deploy/scripts/doctor.sh
#
# 只读脚本：不修改 .env，不重建容器，不打印完整密钥。
# ============================================================
set -u

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEPLOY_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
ENV_FILE="$DEPLOY_DIR/.env"
SAMPLE_FILE="$DEPLOY_DIR/.env.example"
COMPOSE_FILE="$DEPLOY_DIR/compose.yaml"

FAILS=0
VERDICT=""

say() { printf '%s\n' "$*"; }
head_line() { printf '\n== %s\n' "$*"; }
ok() { printf '  [OK]   %s\n' "$*"; }
warn() { printf '  [WARN] %s\n' "$*"; }
bad() { printf '  [FAIL] %s\n' "$*"; FAILS=$((FAILS + 1)); }

# 只显示前 8 位，避免把密钥贴到群里
mask() {
    local v="$1"
    if [ -z "$v" ]; then printf '(空)'; return; fi
    if [ "${#v}" -le 8 ]; then printf '****'; else printf '%s****(%d位)' "${v:0:8}" "${#v}"; fi
}

# 从 .env 取变量值：容忍等号两侧空格、成对引号、CRLF
env_value() {
    local key="$1"
    [ -f "$ENV_FILE" ] || { printf ''; return; }
    sed -n "s/^[[:space:]]*${key}[[:space:]]*=[[:space:]]*//p" "$ENV_FILE" \
        | tail -1 | tr -d '\r' \
        | sed -e 's/^"\(.*\)"$/\1/' -e "s/^'\(.*\)'\$/\1/" \
        | sed -e 's/[[:space:]]*$//'
}

say "升学猫 UpCat 部署自检 —— AI 密钥链路"
say "部署目录: $DEPLOY_DIR"

# ---------- 1. .env 文件本身 ----------
head_line "1/6 .env 文件"
if [ -f "$ENV_FILE" ]; then
    ok ".env 存在（$(( $(wc -c < "$ENV_FILE") )) 字节）"
else
    bad "缺少 $ENV_FILE"
    VERDICT="没有 .env 文件。Compose 只读名为 .env 的文件，.env.example 只是模板。"
fi

# 常见误存：.env.txt / .env.example 被当成配置文件改
for f in "$DEPLOY_DIR/.env.txt" "$DEPLOY_DIR/.env.env"; do
    [ -f "$f" ] && warn "发现 $(basename "$f")，Windows 记事本可能把 .env 存成了它，请改名回 .env"
done

if [ -f "$ENV_FILE" ]; then
    if [ "$(head -c 3 "$ENV_FILE" | od -An -tx1 | tr -d ' \n')" = "efbbbf" ]; then
        bad ".env 带 UTF-8 BOM，第一个变量可能读不到（用 VS Code 另存为 UTF-8 无 BOM）"
    fi
    if grep -q $'\r' "$ENV_FILE" 2>/dev/null; then
        warn ".env 是 CRLF 换行（一般无碍，若异常可另存为 LF）"
    fi
    if grep -nE '^[[:space:]]*[A-Za-z_]+[[:space:]]+=' "$ENV_FILE" >/dev/null 2>&1; then
        warn "存在「变量名 空格 =」的写法，Compose 可能识别不到，请改成 KEY=value"
    fi
fi

# ---------- 2. 三个关键变量 ----------
head_line "2/6 .env 中的关键变量"
LLM_KEY="$(env_value LLM_API_KEY)"
AI_KEY="$(env_value AI_API_KEY)"
TOKEN="$(env_value INTERNAL_TOKEN)"
LLM_BASE="$(env_value LLM_BASE_URL)"
LLM_MODEL="$(env_value LLM_MODEL)"

if [ -n "$LLM_KEY" ]; then ok "LLM_API_KEY = $(mask "$LLM_KEY")"; else bad "LLM_API_KEY 为空（对话生成用，DeepSeek）"; fi
if [ -n "$AI_KEY" ]; then ok "AI_API_KEY  = $(mask "$AI_KEY")"; else warn "AI_API_KEY 为空（向量检索用，硅基流动；不影响对话，但检索会降级为关键词）"; fi
if [ -n "$TOKEN" ]; then ok "INTERNAL_TOKEN = $(mask "$TOKEN")"; else warn "INTERNAL_TOKEN 为空（将使用 compose 默认值，后端与 ai 必须一致）"; fi
ok "LLM_BASE_URL = ${LLM_BASE:-（默认 https://api.deepseek.com/v1）}"
ok "LLM_MODEL    = ${LLM_MODEL:-（默认 deepseek-chat）}"

if [ -f "$ENV_FILE" ] && [ -z "$LLM_KEY" ] && grep -qE '^[[:space:]]*DEEPSEEK_API_KEY[[:space:]]*=' "$ENV_FILE"; then
    bad "只写了 DEEPSEEK_API_KEY。Compose 只透传 LLM_API_KEY，请把变量名改成 LLM_API_KEY"
fi

if [ -f "$SAMPLE_FILE" ] && [ -f "$ENV_FILE" ] && cmp -s "$SAMPLE_FILE" "$ENV_FILE"; then
    bad ".env 与 .env.example 内容完全一致，说明还没填 key"
fi

# ---------- 3. Compose 插值 ----------
head_line "3/6 Compose 插值结果（容器最终会拿到的值）"
if ! command -v docker >/dev/null 2>&1; then
    bad "未找到 docker 命令"
elif ! docker info >/dev/null 2>&1; then
    bad "Docker 守护进程未运行，请先启动 Docker Desktop"
else
    RENDER="$(cd "$DEPLOY_DIR" && docker compose -f "$COMPOSE_FILE" config 2>/dev/null)"
    if [ -z "$RENDER" ]; then
        bad "docker compose config 渲染失败，请手动执行查看报错：cd project/deploy && docker compose config"
    else
        R_LLM="$(printf '%s\n' "$RENDER" | sed -n 's/^[[:space:]]*LLM_API_KEY:[[:space:]]*//p' | head -1 | tr -d '"' | tr -d '\r')"
        R_AI="$(printf '%s\n' "$RENDER"  | sed -n 's/^[[:space:]]*AI_API_KEY:[[:space:]]*//p'  | head -1 | tr -d '"' | tr -d '\r')"
        R_TOK="$(printf '%s\n' "$RENDER" | sed -n 's/^[[:space:]]*INTERNAL_TOKEN:[[:space:]]*//p' | head -1 | tr -d '"' | tr -d '\r')"
        if [ -n "$R_LLM" ]; then ok "LLM_API_KEY 已注入: $(mask "$R_LLM")"; else
            bad "Compose 渲染出的 LLM_API_KEY 为空"
            [ -n "$LLM_KEY" ] && VERDICT=".env 里有 key，但 Compose 没读到——检查 .env 是否在 project/deploy/ 下、是否带 BOM、等号两侧是否有空格。"
        fi
        [ -n "$R_AI" ] && ok "AI_API_KEY 已注入: $(mask "$R_AI")" || warn "Compose 渲染出的 AI_API_KEY 为空"
        ok "INTERNAL_TOKEN = $(mask "$R_TOK")"
    fi
fi

# ---------- 4. 容器内的实际环境变量 ----------
head_line "4/6 容器内实际值"
AI_STATE="$(docker inspect -f '{{.State.Status}}' campuslife-ai 2>/dev/null || echo missing)"
BE_STATE="$(docker inspect -f '{{.State.Status}}' campuslife-backend 2>/dev/null || echo missing)"
if [ "$AI_STATE" = "missing" ]; then
    bad "campuslife-ai 容器不存在（还没 up，或容器名不同）"
elif [ "$AI_STATE" != "running" ]; then
    bad "campuslife-ai 状态为 $AI_STATE，未运行"
else
    ok "campuslife-ai 运行中"
    C_LLM="$(docker exec campuslife-ai printenv LLM_API_KEY 2>/dev/null | tr -d '\r')"
    C_TOK="$(docker exec campuslife-ai printenv INTERNAL_TOKEN 2>/dev/null | tr -d '\r')"
    if [ -n "$C_LLM" ]; then
        ok "容器内 LLM_API_KEY = $(mask "$C_LLM")"
    else
        bad "容器内 LLM_API_KEY 为空"
        [ -n "$LLM_KEY" ] && VERDICT="环境变量在容器创建时注入：改完 .env 必须 docker compose up -d 重建，restart 不生效。"
    fi
    if [ "$BE_STATE" = "running" ] && [ -n "$C_TOK" ]; then
        B_TOK="$(docker exec campuslife-backend printenv INTERNAL_TOKEN 2>/dev/null | tr -d '\r')"
        if [ -n "$B_TOK" ] && [ "$B_TOK" != "$C_TOK" ]; then
            bad "backend 与 ai 的 INTERNAL_TOKEN 不一致，对话会报「内网令牌不匹配」"
            VERDICT="两侧 INTERNAL_TOKEN 不一致：确保 .env 只有一个 INTERNAL_TOKEN 并 up -d 重建两个容器。"
        else
            ok "backend 与 ai 的 INTERNAL_TOKEN 一致"
        fi
    fi
fi

# ---------- 5. 后端健康 ----------
head_line "5/6 后端健康"
HEALTH="$(curl -s --max-time 5 http://localhost:8080/api/v1/health 2>/dev/null)"
if [ -n "$HEALTH" ]; then ok "http://localhost:8080/api/v1/health 可访问"; else warn "后端未响应（未启动或端口非 8080）"; fi

# ---------- 6. ai 服务日志尾部 ----------
head_line "6/6 ai 容器最近日志（是否有 401/402）"
if [ "$AI_STATE" = "running" ]; then
    LOG="$(docker logs campuslife-ai --tail 30 2>&1)"
    HIT="$(printf '%s\n' "$LOG" | grep -E "401|402|429|Unable to|api_key|NOT_CONFIGURED" | tail -5)"
    if [ -n "$HIT" ]; then
        printf '%s\n' "$HIT"
    else
        say "  （近 30 行无鉴权/余额相关报错）"
    fi
fi

# ---------- 结论 ----------
head_line "结论"
if [ -n "$VERDICT" ]; then
    say "  $VERDICT"
    say ""
    say "  修复："
    say "    cd project/deploy && cp .env.example .env   # 已存在则跳过"
    say "    # 编辑 .env，填 LLM_API_KEY=sk-...（顶格、无空格、无引号）"
    say "    docker compose up -d                # 必须 up -d，不能 restart"
    say "    bash project/deploy/scripts/doctor.sh       # 复跑确认全 OK"
elif [ "$FAILS" -eq 0 ]; then
    say "  密钥链路正常（.env → compose → 容器）。若对话仍报错，把第 6 步日志或浏览器网络面板里的错误码发出来。"
else
    say "  有 $FAILS 项失败，按上面 [FAIL] 提示逐条处理。"
fi
exit 0
