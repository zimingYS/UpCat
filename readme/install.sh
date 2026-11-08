#!/usr/bin/env bash
# ============================================================
# 校智通 CampusLife 一键环境检查 / 安装脚本（Linux / macOS）
# 用法：
#   bash readme/install.sh            # 检查模式
#   bash readme/install.sh --install  # 安装模式（apt / dnf / brew / rustup）
# Docker 一键路径只需 docker + git；其余组件仅原生开发需要。
# ============================================================
set -u

INSTALL=0
if [ "${1:-}" = "--install" ]; then INSTALL=1; fi

if [ -t 1 ]; then
    C_OK=$'\033[32m'; C_WARN=$'\033[33m'; C_INFO=$'\033[36m'; C_END=$'\033[0m'
else
    C_OK=''; C_WARN=''; C_INFO=''; C_END=''
fi

has() { command -v "$1" >/dev/null 2>&1; }

version_of() {
    # 从命令输出中抓取第一段 x.y.z 版本号
    "$@" 2>&1 | tr '\n' ' ' | grep -oE '[0-9]+(\.[0-9]+)+' | head -n 1
}

MISSING_CRITICAL=0

check_tool() {
    local name="$1"; shift
    local path="$1"; shift
    local cmd="$1"; shift
    if has "$cmd"; then
        local ver
        ver="$(version_of "$cmd" "$@" 2>/dev/null || true)"
        printf '  %-14s 路径%s  已安装   %s\n' "$name" "$path" "${ver:-版本未知}"
    else
        if [ "$path" = "A" ]; then
            printf '  %-14s 路径%s  缺失\n' "$name" "$path"
            MISSING_CRITICAL=1
        else
            printf '  %-14s 路径%s  缺失（Docker 一键路径不需要）\n' "$name" "$path"
        fi
    fi
}

echo ""
echo "${C_INFO}==== 校智通 CampusLife 环境检查（路径 A = Docker 一键，路径 B = 原生开发）====${C_END}"
check_tool "docker" A docker --version
check_tool "git"    A git --version
check_tool "node"   B node --version
check_tool "npm"    B npm --version
check_tool "cargo"  B cargo --version
check_tool "psql"   B psql --version
check_tool "python" B python --version

# docker compose 插件单独探测
if has docker && docker compose version >/dev/null 2>&1; then
    cver="$(docker compose version 2>&1 | grep -oE '[0-9]+(\.[0-9]+)+' | head -n 1)"
    printf '  %-14s 路径A  已安装   %s\n' "docker compose" "${cver:-版本未知}"
else
    printf '  %-14s 路径A  缺失（Linux 需安装 docker-compose-plugin）\n' "docker compose"
    MISSING_CRITICAL=1
fi

if [ "$MISSING_CRITICAL" -eq 1 ]; then
    echo ""
    echo "${C_WARN}[警告] Docker 一键路径关键组件缺失，请先安装并确认 daemon 可连接（docker version）。${C_END}"
else
    echo ""
    echo "${C_OK}[OK] Docker 一键路径就绪。${C_END}"
fi

install_with_manager() {
    local pkg="$1"
    if has apt-get; then
        echo "  sudo apt-get update && sudo apt-get install -y $pkg"
        sudo apt-get update -qq && sudo apt-get install -y "$pkg"
    elif has dnf; then
        echo "  sudo dnf install -y $pkg"
        sudo dnf install -y "$pkg"
    elif has brew; then
        echo "  brew install $pkg"
        brew install "$pkg"
    else
        echo "  未识别的包管理器，请手动安装：$pkg"
    fi
}

if [ "$INSTALL" -eq 1 ]; then
    echo ""
    echo "${C_INFO}==== 安装模式 ====${C_END}"
    has docker || { echo "安装 docker："; if has brew; then brew install --cask docker; else echo "  请按 https://docs.docker.com/engine/install/ 安装 Docker 引擎与 compose 插件"; fi; }
    has git    || install_with_manager git
    has node   || install_with_manager nodejs npm
    has cargo  || { echo "安装 Rust（rustup）："; curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y; }
    echo ""
    echo "${C_INFO}安装完成后请重新打开终端，再次运行本脚本确认。${C_END}"
fi

echo ""
echo "${C_INFO}下一步（仓库根执行）：${C_END}"
echo "  pwsh project/scripts/sync.ps1        # 起数据库 -> 构建镜像 -> 显式迁移 -> 起全栈"
echo "  （无 pwsh 时按 readme/02-部署运行步骤.md 手动分步执行 docker compose）"
echo "  验收标准见 readme/02-部署运行步骤.md 第 4 节。"

if [ "$MISSING_CRITICAL" -eq 1 ]; then exit 1; fi
exit 0
