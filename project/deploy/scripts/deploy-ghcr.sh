#!/usr/bin/env bash
# 升学猫 UpCat —— 生产服务器侧部署脚本
#
# 由 .github/workflows/cd.yml 的 SSH 步骤经 stdin 执行（脚本不在服务器落盘）：
#   cd <服务器上的 project/deploy> && UPCAT_IMAGE_TAG=v1.4.0 GHCR_OWNER=zimingys bash -s < deploy-ghcr.sh
#
# 服务器 .env（不入库）必须提供：
#   GHCR_USER        GHCR 登录用户名
#   GHCR_TOKEN       具备 read:packages 的 PAT
#   INTERNAL_TOKEN   Rust ↔ Python 内网互信令牌（不得使用开发默认值）
#   POSTGRES_USER / POSTGRES_PASSWORD / POSTGRES_DB（与基础层一致）
# 其余 AI 密钥按 readme/部署运行步骤说明.md 配置。
#
# 安全约定：令牌只从服务器本地 .env 读取，不经 SSH 命令行传输；
#           CI 只传镜像标签与 GHCR owner，且标签在 workflow 中已做字符校验。
set -euo pipefail

for f in compose.yaml compose.prod.yaml compose.ghcr.yaml; do
  if [ ! -f "$f" ]; then
    echo "错误：当前目录不是 project/deploy（缺少 $f）" >&2
    exit 1
  fi
done

if [ -f .env ]; then
  set -a
  # shellcheck disable=SC1091
  . ./.env
  set +a
fi

: "${UPCAT_IMAGE_TAG:?需要指定 UPCAT_IMAGE_TAG}"
: "${GHCR_OWNER:?需要指定 GHCR_OWNER}"

# 先校验入参格式，再校验服务器凭据：参数错误应优先暴露，且不依赖 .env 是否存在
# Docker 镜像仓库名必须全小写；GHCR owner 含大写会在 pull 时报 invalid reference format
if [[ ! "$GHCR_OWNER" =~ ^[a-z0-9][a-z0-9._-]*$ ]]; then
  echo "错误：GHCR_OWNER 必须为小写（当前: $GHCR_OWNER）" >&2
  exit 1
fi
if [[ ! "$UPCAT_IMAGE_TAG" =~ ^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$ ]]; then
  echo "错误：UPCAT_IMAGE_TAG 含非法字符（当前: $UPCAT_IMAGE_TAG）" >&2
  exit 1
fi

: "${GHCR_USER:?服务器 .env 需配置 GHCR_USER}"
: "${GHCR_TOKEN:?服务器 .env 需配置 GHCR_TOKEN（read:packages）}"
: "${INTERNAL_TOKEN:?服务器 .env 需配置 INTERNAL_TOKEN（Rust 与 AI 服务互信）}"

echo "部署标签: ${UPCAT_IMAGE_TAG}  镜像前缀: ghcr.io/${GHCR_OWNER}"

compose() {
  docker compose -f compose.yaml -f compose.prod.yaml -f compose.ghcr.yaml "$@"
}

compose config --quiet
echo "$GHCR_TOKEN" | docker login ghcr.io -u "$GHCR_USER" --password-stdin >/dev/null
compose pull
compose up -d --no-build --remove-orphans
compose ps
docker logout ghcr.io >/dev/null 2>&1 || true
echo "部署完成：upcat-{backend,ai,frontend}:${UPCAT_IMAGE_TAG}"
