#!/usr/bin/env pwsh
#Requires -Version 5.1
<#
.SYNOPSIS
  CampusLife 统一同步构建工作流。

.DESCRIPTION
  铁律：先同步数据库（迁移显式落地、失败即中断），再构建镜像，最后起服务。
  所有 docker compose 命令都在 project/deploy/ 目录执行——compose 的 include 与
  build 相对路径按 CWD 解析，在仓库根执行必失败。

.PARAMETER Action
  sync      默认。起数据库 -> 构建全部镜像 -> MIGRATE_ONLY 显式迁移 -> 起全栈
  db-sync   只同步数据库结构（起 db + 构建后端镜像 + 跑迁移），不起业务服务
  build     只构建全部镜像
  up        只起全栈（数据库已同步时使用）
  down      停止并移除容器（保留数据卷）
  logs      跟踪全栈日志
  ps        查看容器状态
  db-dump   导出数据库快照到 project/backend/test-data/snapshots/
  db-restore 用指定快照覆盖数据库（破坏性，需 -File）
  help      显示帮助

.PARAMETER File
  db-restore 使用的 .dump 文件路径。

.EXAMPLE
  .\project\scripts\sync.ps1
.EXAMPLE
  .\project\scripts\sync.ps1 -Action db-sync
.EXAMPLE
  .\project\scripts\sync.ps1 -Action db-restore -File project\backend\test-data\snapshots\campuslife_20261104_234221.dump
#>
[CmdletBinding()]
param(
    [ValidateSet('sync', 'db-sync', 'build', 'up', 'down', 'logs', 'ps', 'db-dump', 'db-restore', 'help')]
    [string]$Action = 'sync',
    [string]$File
)

$ErrorActionPreference = 'Stop'

if (-not (Get-Command docker -ErrorAction SilentlyContinue)) {
    throw "未找到 docker 命令：请先安装并启动 Docker Desktop。"
}

$RepoRoot = Split-Path -Parent $PSScriptRoot
$DeployDir = Join-Path $RepoRoot 'deploy'
$SnapshotDir = Join-Path $RepoRoot 'backend\test-data\snapshots'

# 注意：本函数必须是「简单函数 + $args」形式，不能加 param() 参数块。
# 实测坑：若用 param([Parameter(ValueFromRemainingArguments)][string[]]$ComposeArgs)，
# PowerShell 会把 "-d" 当作命名参数直接吞掉（"up -d db" 只剩 "up db" → compose
# 非 detach 运行、挂住 db 日志永不退出），"-e" 更是直接报参数二义性错误。
# $args 在无参块函数中原样收集全部实参（含 dash 前缀），是 CLI 包装函数唯一可靠形态。
function Invoke-Compose {
    # 铁律：compose 必须在 deploy/ 目录执行
    Push-Location $DeployDir
    # docker compose 的正常进度信息写在 stderr；PS 5.1 会把原生 stderr 转成
    # ErrorRecord，在 $ErrorActionPreference='Stop' 下会误杀整个脚本。
    # 对策：调用期间放宽 EAP，并在函数内部用 Out-String 把合并流（stdout+stderr）
    # 收拢为单个字符串后再向下游发射——既不丢输出，也不让 ErrorRecord 混进管道。
    $prevErrorAction = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $output = & docker compose @args 2>&1 | Out-String -Width 400
        $code = $LASTEXITCODE
        if (-not [string]::IsNullOrWhiteSpace($output)) {
            Write-Output $output.TrimEnd("`r", "`n")
        }
    }
    finally {
        $ErrorActionPreference = $prevErrorAction
        Pop-Location
    }
    if ($code -ne 0) {
        throw "docker compose $($args -join ' ') 失败（exit $code）"
    }
}

function Show-Help {
    Get-Help $PSCommandPath -Detailed
}

switch ($Action) {

    'help' {
        Show-Help
    }

    'sync' {
        # ① 起数据库（先修路：后续迁移与构建都依赖它）
        Invoke-Compose up -d db
        # ② 构建镜像（迁移 SQL 经 sqlx::migrate! 编译期嵌入二进制，必须先构建才有新迁移）
        Invoke-Compose build
        # ③ 显式同步数据库：一次性容器只执行迁移后退出，失败即以非 0 码中断（fail-fast）
        Invoke-Compose run --rm -e MIGRATE_ONLY=1 backend
        # ④ 起全栈（backend 启动时的迁移此时应为 no-op）
        Invoke-Compose up -d
        Write-Host ""
        Write-Host "[OK] 同步完成：数据库已迁移 -> 镜像已构建 -> 全栈已启动" -ForegroundColor Green
        Write-Host "     前端 http://localhost ｜ 后端 http://localhost:8080 ｜ 数据库 localhost:15432"
    }

    'db-sync' {
        Invoke-Compose up -d db
        Invoke-Compose build backend
        Invoke-Compose run --rm -e MIGRATE_ONLY=1 backend
        Write-Host "[OK] 数据库结构已同步（未启动 backend/frontend）" -ForegroundColor Green
    }

    'build' {
        Invoke-Compose build
        Write-Host "[OK] 镜像构建完成" -ForegroundColor Green
    }

    'up' {
        Invoke-Compose up -d
        Write-Host "[OK] 全栈已启动" -ForegroundColor Green
    }

    'down' {
        Invoke-Compose down
        Write-Host "[OK] 已停止（数据卷保留）" -ForegroundColor Green
    }

    'logs' {
        Invoke-Compose logs -f --no-log-prefix
    }

    'ps' {
        Invoke-Compose ps
    }

    'db-dump' {
        New-Item -ItemType Directory -Path $SnapshotDir -Force | Out-Null
        $stamp = Get-Date -Format 'yyyyMMdd_HHmmss'
        $out = Join-Path $SnapshotDir "campuslife_$stamp.dump"
        Invoke-Compose exec -T db pg_dump -U campuslife -Fc -f /tmp/snapshot.dump campuslife
        & docker cp campuslife-db:/tmp/snapshot.dump $out 2>&1
        if ($LASTEXITCODE -ne 0) { throw "docker cp 失败" }
        Write-Host "[OK] 快照已导出：$out" -ForegroundColor Green
        Write-Host "     团队成员可用：.\project\scripts\sync.ps1 -Action db-restore -File $out"
    }

    'db-restore' {
        if (-not $File) {
            throw "必须指定 -File <dump 路径>，例如：-Action db-restore -File project\backend\test-data\snapshots\campuslife_20261104_234221.dump"
        }
        $full = (Resolve-Path $File -ErrorAction Stop).Path
        Write-Warning "即将用快照覆盖 campuslife 数据库：$full"
        Write-Warning "数据库中的现有数据将全部丢失！"
        & docker cp $full campuslife-db:/tmp/restore.dump 2>&1
        if ($LASTEXITCODE -ne 0) { throw "docker cp 失败" }
        # WITH (FORCE) 踢掉 backend 等残留连接；DROP+CREATE 保证 schema 与快照完全一致
        Invoke-Compose exec -T db psql -U campuslife -d postgres -c "DROP DATABASE IF EXISTS campuslife WITH (FORCE);"
        Invoke-Compose exec -T db psql -U campuslife -d postgres -c "CREATE DATABASE campuslife;"
        Invoke-Compose exec -T db pg_restore -U campuslife -d campuslife /tmp/restore.dump
        Write-Host "[OK] 数据库已从快照恢复" -ForegroundColor Green
    }
}
