#!/usr/bin/env bash
# ============================================================
# 校智通 CampusLife 一键安装脚本（Linux / macOS）
# 用法：
#   bash readme/install.sh              # 交互模式选择
#   bash readme/install.sh --docker     # 直接进入 Docker 模式
#   bash readme/install.sh --native     # 直接进入原生开发模式
#   bash readme/install.sh --no-prompt  # 所有确认自动回答「是」（CI / 无人值守）
#   bash readme/install.sh --install    # 兼容旧用法：等同 --native 且安装确认自动为「是」
#
# Docker 模式（推荐，比赛复现路径）
#   检测 Docker（CLI + compose 插件 + daemon 连通）：
#     - 已就绪：一键构建并首次运行（起数据库 -> 构建镜像 -> 显式迁移 ->
#       起全栈），完成后自动打开前端 http://localhost；
#     - 未就绪：询问「是否安装 Docker / 转入原生开发模式 / 退出」。
#
# 原生开发模式（本地调试备选）
#   检测工具链（node / npm / cargo / rustc）与数据库可用性
#   （本机 PostgreSQL 或 Docker 容器；python 仅契约脚本用，不阻塞）：
#     - 有缺失：询问是否安装；否则退出；是则安装并重新检测；
#     - 安装完毕：询问是否首次构建——前端构建（npm ci + build）、
#       后端构建（cargo build）、数据库构建并同步数据
#       （pgvector 容器 + sqlx migrate run）；
#     - 构建完毕：询问是否首次运行（起数据库 -> 后端 -> 前端 dev server）。
# ============================================================
set -u

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BACKEND_DIR="$REPO_ROOT/project/backend"
FRONTEND_DIR="$REPO_ROOT/project/frontend"
RUN_DIR="$REPO_ROOT/.run"
LOG_DIR="$RUN_DIR/logs"

DB_PORT_PREFERRED=15432   # 与全栈编排 / 沙箱一致
DB_PORT_FALLBACK=5432     # 本机 PostgreSQL 默认端口

# ---- 参数解析 ----
MODE=""
NO_PROMPT=0
INSTALL_COMPAT=0
for arg in "$@"; do
    case "$arg" in
        --docker)    MODE="docker" ;;
        --native)    MODE="native" ;;
        --no-prompt) NO_PROMPT=1 ;;
        --install)   INSTALL_COMPAT=1 ;;
        --help|-h)
            sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "[错误] 未知参数：$arg（--help 查看用法）" >&2
            exit 1
            ;;
    esac
done

# ---- 终端颜色 ----
if [ -t 1 ]; then
    C_OK=$'\033[32m'; C_WARN=$'\033[33m'; C_INFO=$'\033[36m'; C_ERR=$'\033[31m'; C_END=$'\033[0m'
else
    C_OK=''; C_WARN=''; C_INFO=''; C_ERR=''; C_END=''
fi

step() { echo ""; echo "${C_INFO}==> $1${C_END}"; }
ok()   { echo "${C_OK}[OK] $1${C_END}"; }
warn() { echo "${C_WARN}[警告] $1${C_END}"; }
err()  { echo "${C_ERR}[错误] $1${C_END}"; }
info() { echo "  $1"; }

ask_yn() {
    # ask_yn <问题> [--default-no]
    local msg="$1"; shift
    local default_yes=1
    if [ "${1:-}" = "--default-no" ]; then default_yes=0; fi
    if [ "$NO_PROMPT" -eq 1 ]; then
        echo "$msg [自动] 是（--no-prompt）"
        return 0
    fi
    local hint="[Y/n]"
    [ "$default_yes" -eq 0 ] && hint="[y/N]"
    local answer
    read -r -p "$msg $hint " answer
    if [ -z "$answer" ]; then
        # 空输入 = 采纳默认值
        [ "$default_yes" -eq 1 ] && return 0
        return 1
    fi
    case "$answer" in
        [Yy]*) return 0 ;;
        *) return 1 ;;
    esac
}

open_browser() {
    local url="$1"
    if command -v xdg-open >/dev/null 2>&1; then
        xdg-open "$url" >/dev/null 2>&1 && ok "已尝试打开浏览器：$url" || info "请手动打开浏览器访问：$url"
    elif command -v open >/dev/null 2>&1; then
        open "$url" && ok "已尝试打开浏览器：$url" || info "请手动打开浏览器访问：$url"
    else
        info "请手动打开浏览器访问：$url"
    fi
}

wait_http_ok() {
    # wait_http_ok <url> <超时秒>
    local url="$1" timeout="$2"
    local deadline=$(( $(date +%s) + timeout ))
    while [ "$(date +%s)" -lt "$deadline" ]; do
        local code
        code="$(curl -s -o /dev/null -w '%{http_code}' "$url" 2>/dev/null || true)"
        [ "$code" = "200" ] && return 0
        sleep 2
    done
    return 1
}

tcp_open() {
    # 子 shell 内打开即关闭，不污染父 shell 的 fd
    ( exec 3<>"/dev/tcp/127.0.0.1/$1" ) 2>/dev/null
}

show_accounts() {
    local url="$1"
    echo ""
    echo "  演示账号（口令均为 abc123456，登录需输入图形验证码）："
    echo "    student / teacher / admin"
    echo "  前端入口：$url ｜ 后端：http://localhost:8080 ｜ 数据库：localhost:15432"
}

# ================================================================ Docker 模式

get_docker_state() {
    # 输出三行：cli / compose / daemon（1=就绪 0=未就绪）
    D_CLI=0; D_COMPOSE=0; D_DAEMON=0
    if command -v docker >/dev/null 2>&1; then
        D_CLI=1
        docker compose version >/dev/null 2>&1 && D_COMPOSE=1
        docker version --format '{{.Server.Version}}' >/dev/null 2>&1 && D_DAEMON=1
    fi
}

show_docker_state() {
    info "docker CLI        : $( [ "$D_CLI" -eq 1 ] && echo 已安装 || echo 缺失 )"
    info "docker compose    : $( [ "$D_COMPOSE" -eq 1 ] && echo 已安装 || echo 缺失 )"
    if [ "$D_DAEMON" -eq 1 ]; then
        info "docker daemon 连通: 是"
    else
        info "docker daemon 连通: 否（Docker 服务未启动）"
    fi
}

wait_docker_daemon() {
    local timeout="${1:-120}"
    info "等待 Docker daemon 就绪..."
    local deadline=$(( $(date +%s) + timeout ))
    while [ "$(date +%s)" -lt "$deadline" ]; do
        if docker version --format '{{.Server.Version}}' >/dev/null 2>&1; then return 0; fi
        sleep 3
    done
    return 1
}

install_docker() {
    step "安装 Docker"
    if command -v brew >/dev/null 2>&1; then
        # macOS：Homebrew Cask 安装 Docker Desktop
        info "执行：brew install --cask docker"
        brew install --cask docker || true
        warn "请手动启动 Docker Desktop，确认菜单栏图标就绪。"
        return 0
    fi
    if command -v apt-get >/dev/null 2>&1 || command -v dnf >/dev/null 2>&1; then
        # Linux：官方 convenience 脚本（自动处理仓库、引擎与 compose 插件）
        info "将通过官方脚本安装（需 sudo 权限）：curl -fsSL https://get.docker.com | sudo sh"
        if ask_yn "确认执行官方 Docker 安装脚本？"; then
            curl -fsSL https://get.docker.com | sudo sh || true
        else
            info "已跳过。请按 https://docs.docker.com/engine/install/ 手动安装 Docker 引擎与 compose 插件。"
            return 1
        fi
    else
        err "未识别的包管理器。"
        info "请按 https://docs.docker.com/engine/install/ 手动安装 Docker 引擎与 compose 插件。"
        return 1
    fi
    return 0
}

start_docker_mode() {
    step "Docker 模式：检测 Docker 环境"
    get_docker_state
    show_docker_state

    while [ "$D_CLI" -eq 0 ] || [ "$D_COMPOSE" -eq 0 ] || [ "$D_DAEMON" -eq 0 ]; do
        warn "Docker 未就绪（Docker 模式需要 docker CLI + compose 插件 + daemon 连通）。"
        if ! ask_yn "是否现在安装 Docker？"; then
            if ask_yn "是否转入原生开发模式检测？"; then
                start_native_mode
                return $?
            fi
            warn "已退出，未做任何修改。"
            exit 0
        fi
        install_docker || true
        get_docker_state
        show_docker_state
        if [ "$D_CLI" -eq 1 ] && [ "$D_COMPOSE" -eq 1 ] && [ "$D_DAEMON" -eq 0 ]; then
            warn "Docker 已安装但 daemon 未连通：请手动启动 Docker（Desktop 或 systemctl start docker）。"
            if ask_yn "已手动启动，是否重试连接？"; then
                wait_docker_daemon 60 || true
                get_docker_state
                show_docker_state
            fi
        fi
    done

    ok "Docker 已就绪。"
    step "一键构建并首次运行（先同步数据库 -> 构建镜像 -> 显式迁移 -> 起全栈）"
    info "复用统一工作流四步：up -d db -> build -> run --rm -e MIGRATE_ONLY=1 backend -> up -d"
    info "首次构建约数分钟，取决于网络与磁盘。"

    ( cd "$REPO_ROOT/project/deploy" || exit 1
      docker compose up -d db || exit 1
      docker compose build || exit 1
      docker compose run --rm -e MIGRATE_ONLY=1 backend || exit 1
      docker compose up -d || exit 1
    )
    if [ $? -ne 0 ]; then
        err "构建/启动失败，请查看上方输出；排错见 readme/02-部署运行步骤.md 第 6 节。"
        exit 1
    fi
    ok "全栈已启动（数据库已迁移 -> 镜像已构建 -> 服务已运行）。"
    show_accounts "http://localhost"
    open_browser "http://localhost"
}

# ================================================================ 原生开发模式

get_native_state() {
    N_MISSING=""
    for tool in node npm cargo rustc; do
        if ! command -v "$tool" >/dev/null 2>&1; then
            N_MISSING="$N_MISSING $tool"
        fi
    done
    N_PYTHON=0
    command -v python >/dev/null 2>&1 && N_PYTHON=1

    # 数据库：先探常用宿主端口（容器映射与本机 PG 皆可能）
    DB_PLAN="none"
    DB_PORT=0
    for port in "$DB_PORT_PREFERRED" "$DB_PORT_FALLBACK"; do
        if tcp_open "$port"; then
            DB_PLAN="local"
            DB_PORT="$port"
            break
        fi
    done
    if [ "$DB_PLAN" = "none" ]; then
        get_docker_state
        if [ "$D_CLI" -eq 1 ] && [ "$D_DAEMON" -eq 1 ]; then
            DB_PLAN="container"
            DB_PORT="$DB_PORT_PREFERRED"
        fi
    fi
}

show_native_state() {
    for tool in node npm cargo rustc python; do
        if command -v "$tool" >/dev/null 2>&1; then
            local note=""
            [ "$tool" = "python" ] && note="（可选：仅契约比对脚本需要）"
            info "$(printf '%-8s' "$tool"): 已安装 $note"
        else
            local note=""
            [ "$tool" = "python" ] && note="（可选：不阻塞）"
            info "$(printf '%-8s' "$tool"): 缺失 $note"
        fi
    done
    case "$DB_PLAN" in
        local)     info "数据库  : 本机 PostgreSQL 已在 127.0.0.1:$DB_PORT 监听" ;;
        container) info "数据库  : 将使用 Docker 运行 pgvector/pgvector:pg16 容器" ;;
        *)         info "数据库  : 不可用（需要本机 PostgreSQL 16+ 或 Docker）" ;;
    esac
}

install_native_components() {
    step "安装缺失组件"
    local tool
    for tool in $N_MISSING; do
        case "$tool" in
            node|npm)
                if command -v apt-get >/dev/null 2>&1; then
                    info "安装 Node.js：sudo apt-get update && sudo apt-get install -y nodejs npm"
                    sudo apt-get update -qq && sudo apt-get install -y nodejs npm || true
                elif command -v dnf >/dev/null 2>&1; then
                    info "安装 Node.js：sudo dnf install -y nodejs npm"
                    sudo dnf install -y nodejs npm || true
                elif command -v brew >/dev/null 2>&1; then
                    info "安装 Node.js：brew install node"
                    brew install node || true
                else
                    info "未识别的包管理器，请手动安装 Node.js：https://nodejs.org/ （版本 ^22.18 或 >=24.12）"
                fi
                ;;
            cargo|rustc)
                info "安装 Rust（rustup）：curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y"
                curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y || true
                # shellcheck disable=SC1091
                [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
                ;;
        esac
    done
    warn "组件安装后当前 shell 的 PATH 可能未刷新；若命令找不到，请执行："
    info "  source \$HOME/.cargo/env   # Rust"
    info "或重开终端后再次运行本脚本。"
}

ensure_database() {
    # 注意：stdout 只允许输出最终端口值（调用方以 $(...) 捕获）；
    # 所有 info/ok/warn/err 消息一律 >&2，否则会被捕获进端口变量。
    # 内部错误用 return 1（不用 exit）——exit 在 $(...) 子 shell 里只会退出子 shell。
    # 每次重新解析（端口可能因新容器/本机服务改变）
    get_native_state
    case "$DB_PLAN" in
        local)
            ok "数据库已就绪（127.0.0.1:$DB_PORT）。" >&2
            echo "$DB_PORT"
            return 0
            ;;
        container)
            if docker ps -a --format '{{.Names}}' 2>/dev/null | grep -qx campuslife-db; then
                if ! docker ps --format '{{.Names}}' 2>/dev/null | grep -qx campuslife-db; then
                    info "启动已存在的 campuslife-db 容器..." >&2
                    docker start campuslife-db >/dev/null 2>&1 || true
                fi
            else
                info "创建数据库容器：pgvector/pgvector:pg16 -> 127.0.0.1:$DB_PORT_PREFERRED" >&2
                docker run -d --name campuslife-db \
                    -e POSTGRES_USER=campuslife \
                    -e POSTGRES_PASSWORD=change_me \
                    -e POSTGRES_DB=campuslife \
                    -p "$DB_PORT_PREFERRED:5432" \
                    pgvector/pgvector:pg16 >&2 || warn "容器创建返回非 0（端口 $DB_PORT_PREFERRED 可能被占用），继续探测端口..." >&2
            fi
            local deadline=$(( $(date +%s) + 60 ))
            while [ "$(date +%s)" -lt "$deadline" ]; do
                tcp_open "$DB_PORT_PREFERRED" && break
                sleep 2
            done
            if ! tcp_open "$DB_PORT_PREFERRED"; then
                err "数据库容器已启动但端口未就绪，请检查：docker logs campuslife-db" >&2
                return 1
            fi
            ok "数据库容器就绪（127.0.0.1:$DB_PORT_PREFERRED）。" >&2
            echo "$DB_PORT_PREFERRED"
            return 0
            ;;
        *)
            err "数据库不可用：原生模式需要本机 PostgreSQL 16+（含 pgvector）或 Docker。" >&2
            info "二者皆无时，建议改用 Docker 模式（bash readme/install.sh --docker）。" >&2
            return 1
            ;;
    esac
}

ensure_backend_env() {
    local db_port="$1"
    local env_file="$BACKEND_DIR/.env"
    [ -f "$env_file" ] || { cp "$BACKEND_DIR/.env.example" "$env_file"; info "已从 .env.example 生成 project/backend/.env"; }
    local expected="postgres://campuslife:change_me@127.0.0.1:$db_port/campuslife"
    local current
    current="$(grep -m1 '^DATABASE_URL=' "$env_file" | cut -d= -f2- || true)"
    if [ -n "$current" ]; then
        if [ "$current" != "$expected" ]; then
            warn "backend/.env 的 DATABASE_URL 与检测到的数据库不一致："
            info "  当前: $current"
            info "  期望: $expected"
            if ask_yn "是否将 DATABASE_URL 改写为期望值？"; then
                # 不用 sed -i：macOS BSD sed 需要 -i ''，临时文件写法跨平台
                sed "s|^DATABASE_URL=.*$|DATABASE_URL=$expected|" "$env_file" > "$env_file.tmp" && mv "$env_file.tmp" "$env_file"
                ok "DATABASE_URL 已更新。"
            fi
        fi
    else
        warn "backend/.env 中未找到 DATABASE_URL，请手动补全（参考 .env.example）。"
    fi
}

sync_database_schema() {
    if cargo sqlx --version >/dev/null 2>&1; then
        info "执行 sqlx migrate run（显式同步数据库结构）..."
        ( cd "$BACKEND_DIR" && cargo sqlx migrate run )
        if [ $? -ne 0 ]; then
            err "数据库迁移失败；请按 project/deploy/README.md「数据库迁移排障」核对。"
            exit 1
        fi
        ok "数据库结构已同步（迁移全部落地）。"
    else
        warn "未检测到 sqlx-cli，跳过显式迁移：后端首次启动时将自动执行（sqlx::migrate! 编译期嵌入）。"
    fi
}

build_native() {
    step "首次构建：数据库 -> 后端 -> 前端"

    # ① 数据库构建并同步数据
    local db_port
    db_port="$(ensure_database)" || exit 1
    ensure_backend_env "$db_port"
    sync_database_schema

    # ② 后端构建
    info "后端构建：cargo build（首次编译耗时较长）"
    ( cd "$BACKEND_DIR" && cargo build )
    if [ $? -ne 0 ]; then err "后端构建失败。"; exit 1; fi
    ok "后端构建完成。"

    # ③ 前端构建
    info "前端安装依赖：npm ci"
    ( cd "$FRONTEND_DIR" && npm ci )
    if [ $? -ne 0 ]; then err "npm ci 失败（node_modules 可能已损坏，可删除后重试）。"; exit 1; fi
    info "前端构建：npm run build"
    ( cd "$FRONTEND_DIR" && npm run build )
    if [ $? -ne 0 ]; then err "前端构建失败。"; exit 1; fi
    ok "前端构建完成。"
    ok "首次构建全部完成（数据库已同步、后端、前端）。"
}

run_native_first() {
    step "首次运行：起数据库 -> 后端 -> 前端"
    ensure_database >/dev/null || exit 1

    mkdir -p "$LOG_DIR"
    local backend_out="$LOG_DIR/backend.out.log"
    local backend_err="$LOG_DIR/backend.err.log"
    local frontend_out="$LOG_DIR/frontend.out.log"
    local frontend_err="$LOG_DIR/frontend.err.log"

    # 后端（cargo run；日志落盘，进程不随脚本退出）
    info "启动后端：cargo run（日志 $backend_out）"
    ( cd "$BACKEND_DIR" && nohup cargo run >"$backend_out" 2>"$backend_err" & echo $! >"$RUN_DIR/backend.pid" )
    if ! wait_http_ok "http://127.0.0.1:8080/api/v1/health" 180; then
        err "后端 180 秒内未就绪，请查看日志："
        info "  $backend_out"
        info "  $backend_err"
        exit 1
    fi
    ok "后端已就绪（http://127.0.0.1:8080/api/v1/health）。"

    # 前端（vite dev；--open=false 关掉 vite 自带浏览器，由本脚本统一打开）
    info "启动前端：npm run dev -- --open=false（日志 $frontend_out）"
    ( cd "$FRONTEND_DIR" && nohup npm run dev -- --open=false >"$frontend_out" 2>"$frontend_err" & echo $! >"$RUN_DIR/frontend.pid" )
    if ! wait_http_ok "http://127.0.0.1:5173" 120; then
        err "前端 120 秒内未就绪，请查看日志："
        info "  $frontend_out"
        info "  $frontend_err"
        exit 1
    fi
    ok "前端已就绪（http://localhost:5173，/api/v1 代理到 8080）。"
    show_accounts "http://localhost:5173"
    open_browser "http://localhost:5173"

    echo ""
    echo "  进程管理（本次运行）："
    info "后端 PID $(cat "$RUN_DIR/backend.pid" 2>/dev/null || echo '?') ｜ 前端 PID $(cat "$RUN_DIR/frontend.pid" 2>/dev/null || echo '?')（记录于 .run/*.pid）"
    info "停止：kill \$(cat .run/backend.pid) \$(cat .run/frontend.pid)"
    info "日志：.run/logs/*.log"
}

print_native_manual() {
    echo ""
    echo "  手动命令（原生开发）："
    info "数据库容器：docker run -d --name campuslife-db -e POSTGRES_USER=campuslife -e POSTGRES_PASSWORD=change_me -e POSTGRES_DB=campuslife -p 15432:5432 pgvector/pgvector:pg16"
    info "后端：cd project/backend && cargo run"
    info "前端：cd project/frontend && npm run dev"
    info "验收标准见 readme/02-部署运行步骤.md 第 5 节。"
}

start_native_mode() {
    step "原生开发模式：检测工具链与数据库"
    get_native_state
    show_native_state

    if [ -n "$N_MISSING" ]; then
        if ! ask_yn "检测到缺失组件（$N_MISSING），是否现在安装？"; then
            warn "已退出安装，未做任何修改。"
            exit 0
        fi
        install_native_components
        get_native_state
        show_native_state
        if [ -n "$N_MISSING" ]; then
            err "仍有组件缺失（$N_MISSING）：请重开终端后再次运行本脚本。"
            exit 1
        fi
        ok "组件安装完成。"
    else
        ok "工具链齐全。"
    fi

    if ask_yn "是否进行首次构建？（前端构建 + 后端构建 + 数据库构建并同步数据）"; then
        build_native
    else
        warn "已跳过首次构建。"
    fi

    if ask_yn "是否首次运行？（起数据库 -> 后端 -> 前端 dev server，并打开浏览器）"; then
        run_native_first
    else
        print_native_manual
    fi
}

# ================================================================ 入口

show_menu() {
    echo ""
    echo "${C_INFO}==========================================${C_END}"
    echo "${C_INFO}  校智通 CampusLife 一键安装${C_END}"
    echo "${C_INFO}==========================================${C_END}"
    echo "  1) Docker 模式（推荐）"
    echo "     检测 Docker -> 一键构建 -> 首次运行 -> 打开前端"
    echo "  2) 原生开发模式（本地调试）"
    echo "     检测工具链 -> 安装 -> 首次构建 -> 首次运行"
    echo "  0) 退出"
    echo ""
}

selected_mode="$MODE"
if [ -z "$selected_mode" ] && [ "$INSTALL_COMPAT" -eq 1 ]; then selected_mode="native"; fi
if [ -z "$selected_mode" ] && [ "$NO_PROMPT" -eq 1 ]; then selected_mode="docker"; fi

if [ -z "$selected_mode" ]; then
    show_menu
    while :; do
        read -r -p "请选择模式 [1/2/0] " choice
        case "$choice" in
            1) selected_mode="docker"; break ;;
            2) selected_mode="native"; break ;;
            0) warn "已退出，未做任何修改。"; exit 0 ;;
            *) warn "无效输入，请输入 1 / 2 / 0。" ;;
        esac
    done
fi

if [ "$selected_mode" = "docker" ]; then
    start_docker_mode
else
    start_native_mode
fi

exit 0
