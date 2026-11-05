#!/usr/bin/env bash
# 导入数据库快照（pg_restore --clean --if-exists，整库覆盖）。
#
# 用法：
#   import_snapshot.sh <快照文件>
#
# 警告：
#   - 会删除并重建当前数据库的全部对象与数据（幂等重放，不含只属于快照之后的数据）；
#   - 导入前建议先停止后端容器（docker compose stop backend），否则活动连接会导致 DROP 失败；
#   - 快照含口令哈希与令牌指纹，仅限团队内部传递；私有仓库内可提交 test-data/snapshots/*.dump。
#
# 环境变量覆盖：同 export_snapshot.sh（CAMPUSLIFE_DB_CONTAINER / POSTGRES_USER / POSTGRES_DB）。

set -euo pipefail
cd "$(dirname "$0")"

CONTAINER="${CAMPUSLIFE_DB_CONTAINER:-campuslife-db}"
DB_USER="${POSTGRES_USER:-campuslife}"
DB_NAME="${POSTGRES_DB:-campuslife}"
FILE="${1:?用法：import_snapshot.sh <快照文件>}"

[ -f "$FILE" ] || {
  echo "快照文件不存在：$FILE" >&2
  exit 1
}

if docker ps --format '{{.Names}}' | grep -qx "$CONTAINER"; then
  echo "经容器 ${CONTAINER} 导入快照到数据库 ${DB_NAME}（整库覆盖）..."
  docker exec -i "$CONTAINER" pg_restore -U "$DB_USER" --clean --if-exists --no-owner --no-privileges -d "$DB_NAME" <"$FILE"
else
  echo "未找到运行中的容器 ${CONTAINER}，改用本机 pg_restore（需本机可直连数据库）。" >&2
  pg_restore -U "$DB_USER" --clean --if-exists --no-owner --no-privileges -d "$DB_NAME" <"$FILE"
fi

echo "快照已导入：$FILE"
echo "提示：演示账号口令见 test-data/README.md；启动后端即可验证。"
