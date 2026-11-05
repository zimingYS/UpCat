#!/usr/bin/env bash
# 导出数据库快照（pg_dump 自定义格式），用于成员间同步数据库内容。
#
# 用法：
#   export_snapshot.sh [输出文件]
#   默认输出：snapshots/campuslife_YYYYMMDD_HHMMSS.dump（相对本脚本所在目录）
#
# 环境变量覆盖：
#   CAMPUSLIFE_DB_CONTAINER  数据库容器名（默认 campuslife-db）
#   POSTGRES_USER / POSTGRES_DB  与 database/.env 对应（默认 campuslife / campuslife）
#
# 纪律：快照含口令哈希与令牌指纹，仅限团队内部传递；本仓库为私有仓库，
#       test-data/snapshots/*.dump 允许提交（其它位置的 .dump 仍被 .gitignore 忽略）。

set -euo pipefail
cd "$(dirname "$0")"

CONTAINER="${CAMPUSLIFE_DB_CONTAINER:-campuslife-db}"
DB_USER="${POSTGRES_USER:-campuslife}"
DB_NAME="${POSTGRES_DB:-campuslife}"
OUT="${1:-snapshots/campuslife_$(date +%Y%m%d_%H%M%S).dump}"

mkdir -p "$(dirname "$OUT")"

if docker ps --format '{{.Names}}' | grep -qx "$CONTAINER"; then
  echo "经容器 ${CONTAINER} 导出数据库 ${DB_NAME} ..."
  docker exec "$CONTAINER" pg_dump -U "$DB_USER" -Fc "$DB_NAME" >"$OUT"
else
  echo "未找到运行中的容器 ${CONTAINER}，改用本机 pg_dump（需本机可直连数据库）。" >&2
  pg_dump -U "$DB_USER" -Fc "$DB_NAME" >"$OUT"
fi

SIZE=$(du -h "$OUT" | cut -f1)
echo "快照已导出：$OUT（$SIZE）"
echo "提示：导入用 ./import_snapshot.sh \"$OUT\"（会整库覆盖，导入前先停止后端）。"
