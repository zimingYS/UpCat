#!/usr/bin/env pwsh
#Requires -Version 5.1
<#
.SYNOPSIS
  校智通 CampusLife 一键安装脚本（Windows）：Docker 模式 / 原生开发模式。

.DESCRIPTION
  交互式分模式安装、构建与首次运行：

  Docker 模式（推荐，比赛复现路径）
    检测 Docker（CLI + compose 插件 + daemon 连通）：
      - 已就绪：一键构建并首次运行（复用 sync.ps1 四步：起数据库 -> 构建镜像
        -> 显式迁移 -> 起全栈），完成后自动打开前端 http://localhost；
      - 未就绪：询问「是否安装 Docker / 转入原生开发模式 / 退出」。
        安装后自动重试检测；daemon 起不来时提示手动启动 Docker Desktop。

  原生开发模式（本地调试备选）
    检测工具链（node / npm / cargo / rustc）与数据库可用性
    （本机 PostgreSQL 或 Docker 容器；python 仅契约脚本用，不阻塞）：
      - 有缺失：询问是否安装；否则退出；是则安装并重新检测；
      - 安装完毕：询问是否首次构建——前端构建（npm ci + build）、
        后端构建（cargo build）、数据库构建并同步数据
        （pgvector 容器 + sqlx migrate run）；
      - 构建完毕：询问是否首次运行（起数据库 -> 后端 -> 前端 dev server）。

.PARAMETER Mode
  直接进入指定模式，跳过交互菜单：Docker / Native。

.PARAMETER Install
  兼容旧用法：等同 -Mode Native，且「是否安装」确认自动回答「是」。

.PARAMETER NoPrompt
  所有确认项自动回答「是」（CI / 无人值守）。与 -Mode 连用可全自动复现。

.EXAMPLE
  pwsh readme/install.ps1
  pwsh readme/install.ps1 -Mode Docker -NoPrompt
  pwsh readme/install.ps1 -Mode Native
.EXAMPLE
  pwsh readme/install.ps1 -Install
#>
[CmdletBinding()]
param(
    [ValidateSet('Docker', 'Native')]
    [string]$Mode,
    [switch]$Install,
    [switch]$NoPrompt
)

$ErrorActionPreference = 'Continue'

# 仓库根 = readme/ 的上一级（readme/ 与 project/、ppt/ 等并列位于仓库根）
$RepoRoot = Split-Path -Parent $PSScriptRoot
$BackendDir = Join-Path $RepoRoot 'project\backend'
$FrontendDir = Join-Path $RepoRoot 'project\frontend'
$DeployDir = Join-Path $RepoRoot 'project\deploy'
$SyncScript = Join-Path $RepoRoot 'project\scripts\sync.ps1'
$RunDir = Join-Path $RepoRoot '.run'
$LogDir = Join-Path $RunDir 'logs'

# 数据库宿主端口：与全栈编排 / 数据库沙箱保持一致的 15432（本机 PG 默认 5432 作为回退）
$DbPortPreferred = 15432
$DbPortFallback = 5432

# ---------------------------------------------------------------- 输出辅助

function Write-Step { param([string]$Message) Write-Host ''; Write-Host "==> $Message" -ForegroundColor Cyan }
function Write-Ok   { param([string]$Message) Write-Host "[OK] $Message" -ForegroundColor Green }
function Write-Warn { param([string]$Message) Write-Host "[警告] $Message" -ForegroundColor Yellow }
function Write-Err  { param([string]$Message) Write-Host "[错误] $Message" -ForegroundColor Red }
function Write-Info { param([string]$Message) Write-Host "  $Message" -ForegroundColor Gray }

# ---------------------------------------------------------------- 交互辅助

function Confirm-Action {
    param(
        [string]$Message,
        [switch]$DefaultNo
    )
    if ($NoPrompt) {
        Write-Host "$Message [自动] 是（-NoPrompt）" -ForegroundColor DarkGray
        return $true
    }
    $hint = if ($DefaultNo) { '[y/N]' } else { '[Y/n]' }
    $answer = Read-Host "$Message $hint"
    if ([string]::IsNullOrWhiteSpace($answer)) { return (-not $DefaultNo) }
    return ($answer -match '^[Yy]')
}

function Open-Browser {
    param([string]$Url)
    try {
        Start-Process $Url | Out-Null
        Write-Ok "已尝试打开浏览器：$Url"
    }
    catch {
        Write-Info "请手动打开浏览器访问：$Url"
    }
}

function Test-TcpPort {
    # 用 TcpClient 而非 Test-NetConnection：后者会向宿主输出进度记录，污染脚本消息
    param([int]$Port)
    try {
        $client = New-Object System.Net.Sockets.TcpClient
        $async = $client.BeginConnect('127.0.0.1', $Port, $null, $null)
        $success = $async.AsyncWaitHandle.WaitOne(2000, $false)
        if ($success) {
            $client.EndConnect($async)
            $client.Close()
            return $true
        }
        $client.Close()
        return $false
    }
    catch {
        return $false
    }
}

function Wait-HttpOk {
    param(
        [string]$Url,
        [int]$TimeoutSec = 90
    )
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        $code = & curl.exe -s -o NUL -w '%{http_code}' $Url 2>$null
        if ("$code" -eq '200') { return $true }
        Start-Sleep -Seconds 2
    }
    return $false
}

function Show-Accounts {
    param([string]$FrontendUrl)
    Write-Host ''
    Write-Host '  演示账号（口令均为 abc123456，登录需输入图形验证码）：' -ForegroundColor White
    Write-Host '    student / teacher / admin'
    Write-Host "  前端入口：$FrontendUrl ｜ 后端：http://localhost:8080 ｜ 数据库：localhost:15432"
}

# ================================================================ Docker 模式

function Get-DockerState {
    $state = @{ Cli = $false; Compose = $false; Daemon = $false }
    if ($null -ne (Get-Command 'docker' -ErrorAction SilentlyContinue)) {
        $state.Cli = $true
        $out = & docker compose version 2>&1 | Out-String
        if ($out -match 'Docker Compose version') { $state.Compose = $true }
        $null = & docker version --format '{{.Server.Version}}' 2>&1
        if ($LASTEXITCODE -eq 0) { $state.Daemon = $true }
    }
    return $state
}

function Show-DockerState {
    param($State)
    Write-Info "docker CLI        : $(if ($State.Cli) { '已安装' } else { '缺失' })"
    Write-Info "docker compose    : $(if ($State.Compose) { '已安装' } else { '缺失' })"
    Write-Info "docker daemon 连通: $(if ($State.Daemon) { '是' } else { '否（未启动 Docker Desktop 或服务未运行）' })"
}

function Wait-DockerDaemon {
    param([int]$TimeoutSec = 120)
    Write-Info '等待 Docker daemon 就绪（Docker Desktop 首次启动可能较慢）...'
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        $null = & docker version --format '{{.Server.Version}}' 2>&1
        if ($LASTEXITCODE -eq 0) { return $true }
        Start-Sleep -Seconds 3
    }
    return $false
}

function Install-DockerWindows {
    Write-Step '安装 Docker Desktop（winget）'
    if ($null -eq (Get-Command 'winget' -ErrorAction SilentlyContinue)) {
        Write-Err '未找到 winget（Windows 10 1709+ / Windows 11 自带）。'
        Write-Info '请手动安装 Docker Desktop：https://docs.docker.com/desktop/install/windows/'
        return $false
    }
    Write-Info '执行：winget install -e --id Docker.DockerDesktop --accept-source-agreements --accept-package-agreements'
    & winget install -e --id Docker.DockerDesktop --accept-source-agreements --accept-package-agreements 2>&1 | Out-String | Write-Output
    if ($LASTEXITCODE -ne 0) {
        Write-Warn 'winget 安装返回非 0，可能已部分完成；请按提示检查。'
    }
    Write-Warn 'Docker Desktop 安装后通常需要注销重登（PATH 才会更新），且必须手动启动。'
    Write-Info '本脚本将先尝试刷新 PATH 并等待 daemon；失败请重开终端再运行本脚本。'
    Refresh-PathEnv
    return $true
}

function Refresh-PathEnv {
    # 安装新工具后当前进程 PATH 不会自动更新：从注册表合并 Machine + User 级 PATH
    $machine = [Environment]::GetEnvironmentVariable('Path', 'Machine')
    $user = [Environment]::GetEnvironmentVariable('Path', 'User')
    $env:Path = "$machine;$user"
}

function Start-DockerMode {
    Write-Step 'Docker 模式：检测 Docker 环境'
    $state = Get-DockerState
    Show-DockerState $state

    while (-not ($state.Cli -and $state.Compose -and $state.Daemon)) {
        Write-Warn 'Docker 未就绪（Docker 模式需要 docker CLI + compose 插件 + daemon 连通）。'
        if (-not (Confirm-Action '是否现在安装 Docker Desktop？')) {
            if (Confirm-Action '是否转入原生开发模式检测？') {
                return Start-NativeMode
            }
            Write-Warn '已退出，未做任何修改。'
            exit 0
        }
        $null = Install-DockerWindows
        $state = Get-DockerState
        Show-DockerState $state
        if ($state.Cli -and $state.Compose -and -not $state.Daemon) {
            Write-Warn 'Docker 已安装但 daemon 未连通：请手动启动 Docker Desktop，确认任务栏图标就绪。'
            if (Confirm-Action '已手动启动，是否重试连接？') {
                if (Wait-DockerDaemon -TimeoutSec 60) {
                    $state = Get-DockerState
                    Show-DockerState $state
                }
            }
        }
    }

    Write-Ok 'Docker 已就绪。'
    Write-Step '一键构建并首次运行（先同步数据库 -> 构建镜像 -> 显式迁移 -> 起全栈）'
    Write-Info '复用统一工作流：project/scripts/sync.ps1（首次构建约数分钟，取决于网络与磁盘）'
    & pwsh -NoProfile -File $SyncScript
    if ($LASTEXITCODE -ne 0) {
        Write-Err '构建/启动失败，请查看上方输出；排错见 readme/02-部署运行步骤.md 第 6 节。'
        exit 1
    }
    Write-Ok '全栈已启动（数据库已迁移 -> 镜像已构建 -> 服务已运行）。'
    Show-Accounts -FrontendUrl 'http://localhost'
    Open-Browser 'http://localhost'
}

# ================================================================ 原生开发模式

function Get-NativeState {
    $state = @{
        Components = @{}
        Missing    = New-Object System.Collections.Generic.List[string]
        DbPlan     = 'none'
        DbPort     = 0
    }

    $required = @('node', 'npm', 'cargo', 'rustc')
    foreach ($name in $required) {
        $present = $null -ne (Get-Command $name -ErrorAction SilentlyContinue)
        $state.Components[$name] = $present
        if (-not $present) { $state.Missing.Add($name) }
    }
    # python 仅 project/docs/contract/check_routes.py 需要，不阻塞
    $state.Components['python'] = $null -ne (Get-Command 'python' -ErrorAction SilentlyContinue)

    # 数据库可用性：先探常用宿主端口（容器映射与本机 PG 皆可能），再决定方案
    foreach ($port in @($DbPortPreferred, $DbPortFallback)) {
        if (Test-TcpPort -Port $port) {
            $state.DbPlan = 'local'
            $state.DbPort = $port
            break
        }
    }
    if ($state.DbPlan -eq 'none') {
        $docker = Get-DockerState
        if ($docker.Cli -and $docker.Daemon) {
            $state.DbPlan = 'container'
            $state.DbPort = $DbPortPreferred
        }
    }
    return $state
}

function Show-NativeState {
    param($State)
    foreach ($name in @('node', 'npm', 'cargo', 'rustc', 'python')) {
        $mark = if ($State.Components[$name]) { '已安装' } else { '缺失' }
        $note = ''
        if (-not $State.Components[$name] -and $name -eq 'python') { $note = '（可选：仅契约比对脚本需要）' }
        Write-Info ("{0,-8}: {1}{2}" -f $name, $mark, $note)
    }
    switch ($State.DbPlan) {
        'local'     { Write-Info "数据库  : 本机 PostgreSQL 已在 127.0.0.1:$($State.DbPort) 监听" }
        'container' { Write-Info '数据库  : 将使用 Docker 运行 pgvector/pgvector:pg16 容器' }
        default     { Write-Info '数据库  : 不可用（需要本机 PostgreSQL 16+ 或 Docker）' }
    }
}

function Install-NativeComponents {
    param($State)
    Write-Step '安装缺失组件'
    $hasWinget = $null -ne (Get-Command 'winget' -ErrorAction SilentlyContinue)
    foreach ($name in $State.Missing) {
        switch ($name) {
            'node' {
                if ($hasWinget) {
                    Write-Info '安装 Node.js：winget install -e --id OpenJS.NodeJS'
                    & winget install -e --id OpenJS.NodeJS --accept-source-agreements --accept-package-agreements 2>&1 | Out-String | Write-Output
                }
                else {
                    Write-Info '未找到 winget，请手动安装 Node.js：https://nodejs.org/ （版本 ^22.18 或 >=24.12）'
                }
            }
            { $_ -eq 'cargo' -or $_ -eq 'rustc' } {
                if ($hasWinget) {
                    Write-Info '安装 Rust（rustup）：winget install -e --id Rustlang.Rustup'
                    & winget install -e --id Rustlang.Rustup --accept-source-agreements --accept-package-agreements 2>&1 | Out-String | Write-Output
                }
                else {
                    Install-RustupWindows
                }
            }
        }
    }
    Refresh-PathEnv
    Write-Warn '组件安装后当前会话 PATH 已刷新；若命令仍找不到，请重开终端再次运行本脚本。'
}

function Install-RustupWindows {
    $exe = Join-Path $env:TEMP 'rustup-init.exe'
    Write-Info '下载 rustup 安装器：https://win.rustup.rs/x86_64'
    try {
        Invoke-WebRequest -Uri 'https://win.rustup.rs/x86_64' -OutFile $exe -UseBasicParsing
        & $exe -y --default-toolchain stable 2>&1 | Out-String | Write-Output
    }
    catch {
        Write-Warn "rustup 安装失败：$($_.Exception.Message)"
        Write-Info '请手动安装：https://rustup.rs/ （rust-version 要求 >= 1.94）'
    }
}

function Ensure-Database {
    param($State)
    # 端口可能已被新起的容器/本机服务改变：每次重新解析
    $state = Get-NativeState
    switch ($state.DbPlan) {
        'local' {
            Write-Ok "数据库已就绪（127.0.0.1:$($state.DbPort)）。"
            return $state.DbPort
        }
        'container' {
            $existing = & docker ps -a --filter 'name=campuslife-db' --format '{{.Names}} {{.Status}}' 2>&1 | Out-String
            if ($existing -match 'campuslife-db') {
                $running = & docker ps --filter 'name=campuslife-db' --format '{{.Names}}' 2>&1 | Out-String
                if ($running -notmatch 'campuslife-db') {
                    Write-Info '启动已存在的 campuslife-db 容器...'
                    & docker start campuslife-db 2>&1 | Out-Null
                }
            }
            else {
                Write-Info '创建数据库容器：pgvector/pgvector:pg16 -> 127.0.0.1:15432'
                & docker run -d --name campuslife-db `
                    -e POSTGRES_USER=campuslife `
                    -e POSTGRES_PASSWORD=change_me `
                    -e POSTGRES_DB=campuslife `
                    -p ${DbPortPreferred}:5432 `
                    pgvector/pgvector:pg16 2>&1 | Out-String | Write-Output
                if ($LASTEXITCODE -ne 0) {
                    Write-Err "数据库容器创建失败（端口 $DbPortPreferred 可能被占用）。"
                    Write-Info '可执行 docker rm campuslife-db 后重试，或改用本机 PostgreSQL。'
                    exit 1
                }
            }
            if (-not (Wait-TcpOpen -Port $DbPortPreferred -TimeoutSec 60)) {
                Write-Err '数据库容器已启动但端口未就绪，请检查 docker logs campuslife-db。'
                exit 1
            }
            Write-Ok "数据库容器就绪（127.0.0.1:$DbPortPreferred）。"
            return $DbPortPreferred
        }
        default {
            Write-Err '数据库不可用：原生模式需要本机 PostgreSQL 16+（含 pgvector）或 Docker。'
            Write-Info '二者皆无时，建议改用 Docker 模式（pwsh readme/install.ps1 -Mode Docker）。'
            exit 1
        }
    }
}

function Wait-TcpOpen {
    param([int]$Port, [int]$TimeoutSec = 60)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        if (Test-TcpPort -Port $Port) { return $true }
        Start-Sleep -Seconds 2
    }
    return $false
}

function Ensure-BackendEnv {
    param([int]$DbPort)
    $envFile = Join-Path $BackendDir '.env'
    if (-not (Test-Path $envFile)) {
        Copy-Item (Join-Path $BackendDir '.env.example') $envFile
        Write-Info '已从 .env.example 生成 project/backend/.env'
    }
    $content = Get-Content $envFile -Raw
    $expected = "postgres://campuslife:change_me@127.0.0.1:$DbPort/campuslife"
    if ($content -match '(?m)^DATABASE_URL=(.*)$') {
        $current = $Matches[1].Trim()
        if ($current -ne $expected) {
            Write-Warn "backend/.env 的 DATABASE_URL 与检测到的数据库不一致："
            Write-Info "  当前: $current"
            Write-Info "  期望: $expected"
            if (Confirm-Action '是否将 DATABASE_URL 改写为期望值？') {
                $new = [regex]::Replace($content, '(?m)^DATABASE_URL=.*$', "DATABASE_URL=$expected")
                [System.IO.File]::WriteAllText($envFile, $new, (New-Object System.Text.UTF8Encoding($false)))
                Write-Ok 'DATABASE_URL 已更新。'
            }
        }
    }
    else {
        Write-Warn 'backend/.env 中未找到 DATABASE_URL，请手动补全（参考 .env.example）。'
    }
}

function Sync-DatabaseSchema {
    # sqlx-cli 可用时显式迁移（fail-fast）；否则由后端首次启动自动执行
    $null = & cargo sqlx --version 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Info '执行 sqlx migrate run（显式同步数据库结构）...'
        Push-Location $BackendDir
        try {
            & cargo sqlx migrate run 2>&1 | Out-String | Write-Output
            $code = $LASTEXITCODE
        }
        finally {
            Pop-Location
        }
        if ($code -ne 0) {
            Write-Err '数据库迁移失败；请按 project/deploy/README.md「数据库迁移排障」核对。'
            exit 1
        }
        Write-Ok '数据库结构已同步（迁移全部落地）。'
    }
    else {
        Write-Warn '未检测到 sqlx-cli，跳过显式迁移：后端首次启动时将自动执行（sqlx::migrate! 编译期嵌入）。'
    }
}

function Invoke-Logged {
    param(
        [string]$Description,
        [string]$WorkingDirectory,
        [string[]]$Command
    )
    Write-Info "$Description : $($Command -join ' ')"
    Push-Location $WorkingDirectory
    try {
        # 注意：命令输出必须走 Write-Host 而非 Write-Output——后者会进入函数
        # 返回值流，与 return 的退出码混成数组，调用方 `if ($code -ne 0)` 恒真。
        $output = & $Command[0] $Command[1..($Command.Count - 1)] 2>&1 | Out-String -Width 400
        $code = $LASTEXITCODE
        if (-not [string]::IsNullOrWhiteSpace($output)) {
            Write-Host $output.TrimEnd("`r", "`n")
        }
    }
    finally {
        Pop-Location
    }
    return $code
}

function Build-Native {
    param($State)
    Write-Step '首次构建：数据库 -> 后端 -> 前端'

    # ① 数据库构建并同步数据
    $dbPort = Ensure-Database -State $State
    Ensure-BackendEnv -DbPort $dbPort
    Sync-DatabaseSchema

    # ② 后端构建
    $code = Invoke-Logged -Description '后端构建（cargo build，首次编译耗时较长）' `
        -WorkingDirectory $BackendDir -Command @('cargo', 'build')
    if ($code -ne 0) { Write-Err '后端构建失败。'; exit 1 }
    Write-Ok '后端构建完成。'

    # ③ 前端构建
    $code = Invoke-Logged -Description '前端安装依赖（npm ci）' `
        -WorkingDirectory $FrontendDir -Command @('npm', 'ci')
    if ($code -ne 0) { Write-Err 'npm ci 失败（node_modules 可能已损坏，可删除后重试）。'; exit 1 }
    $code = Invoke-Logged -Description '前端构建（npm run build）' `
        -WorkingDirectory $FrontendDir -Command @('npm', 'run', 'build')
    if ($code -ne 0) { Write-Err '前端构建失败。'; exit 1 }
    Write-Ok '前端构建完成。'
    Write-Ok '首次构建全部完成（数据库已同步、后端、前端）。'
}

function Run-NativeFirst {
    param($State)
    Write-Step '首次运行：起数据库 -> 后端 -> 前端'
    $null = Ensure-Database -State $State

    New-Item -ItemType Directory -Path $LogDir -Force | Out-Null
    $backendOut = Join-Path $LogDir 'backend.out.log'
    $backendErr = Join-Path $LogDir 'backend.err.log'
    $frontendOut = Join-Path $LogDir 'frontend.out.log'
    $frontendErr = Join-Path $LogDir 'frontend.err.log'

    # 后端（cargo run；日志落盘，进程不随脚本退出）
    Write-Info "启动后端：cargo run（日志 $backendOut）"
    $backendProc = Start-Process -FilePath 'cargo' -ArgumentList 'run' `
        -WorkingDirectory $BackendDir `
        -RedirectStandardOutput $backendOut -RedirectStandardError $backendErr -PassThru
    [System.IO.File]::WriteAllText((Join-Path $RunDir 'backend.pid'), "$($backendProc.Id)", (New-Object System.Text.UTF8Encoding($false)))

    if (-not (Wait-HttpOk -Url 'http://127.0.0.1:8080/api/v1/health' -TimeoutSec 180)) {
        Write-Err '后端 180 秒内未就绪，请查看日志：'
        Write-Info "  $backendOut"
        Write-Info "  $backendErr"
        exit 1
    }
    Write-Ok '后端已就绪（http://127.0.0.1:8080/api/v1/health）。'

    # 前端（vite dev；--open=false 关掉 vite 自带浏览器，由本脚本统一打开）
    Write-Info "启动前端：npm run dev -- --open=false（日志 $frontendOut）"
    $frontendProc = Start-Process -FilePath 'cmd.exe' -ArgumentList '/c', 'npm', 'run', 'dev', '--', '--open=false' `
        -WorkingDirectory $FrontendDir `
        -RedirectStandardOutput $frontendOut -RedirectStandardError $frontendErr -PassThru
    [System.IO.File]::WriteAllText((Join-Path $RunDir 'frontend.pid'), "$($frontendProc.Id)", (New-Object System.Text.UTF8Encoding($false)))

    if (-not (Wait-HttpOk -Url 'http://127.0.0.1:5173' -TimeoutSec 120)) {
        Write-Err '前端 120 秒内未就绪，请查看日志：'
        Write-Info "  $frontendOut"
        Write-Info "  $frontendErr"
        exit 1
    }
    Write-Ok '前端已就绪（http://localhost:5173，/api/v1 代理到 8080）。'
    Show-Accounts -FrontendUrl 'http://localhost:5173'
    Open-Browser 'http://localhost:5173'

    Write-Host ''
    Write-Host '  进程管理（本次运行）：' -ForegroundColor White
    Write-Info "后端 PID $($backendProc.Id) ｜ 前端 PID $($frontendProc.Id)（记录于 .run/*.pid）"
    Write-Info '停止：Stop-Process -Id <PID>（或 Get-Content .run\backend.pid | Stop-Process）'
    Write-Info '日志：.run\logs\*.log'
}

function Print-NativeManual {
    Write-Host ''
    Write-Host '  手动命令（原生开发）：' -ForegroundColor White
    Write-Info '数据库容器：docker run -d --name campuslife-db -e POSTGRES_USER=campuslife -e POSTGRES_PASSWORD=change_me -e POSTGRES_DB=campuslife -p 15432:5432 pgvector/pgvector:pg16'
    Write-Info '后端：cd project/backend && cargo run'
    Write-Info '前端：cd project/frontend && npm run dev'
    Write-Info '验收标准见 readme/02-部署运行步骤.md 第 5 节。'
}

function Start-NativeMode {
    Write-Step '原生开发模式：检测工具链与数据库'
    $state = Get-NativeState
    Show-NativeState $state

    if ($state.Missing.Count -gt 0) {
        if (-not (Confirm-Action "检测到缺失组件（$($state.Missing -join ', ')），是否现在安装？")) {
            Write-Warn '已退出安装，未做任何修改。'
            exit 0
        }
        Install-NativeComponents -State $state
        $state = Get-NativeState
        Show-NativeState $state
        if ($state.Missing.Count -gt 0) {
            Write-Err "仍有组件缺失（$($state.Missing -join ', ')）：请重开终端后再次运行本脚本。"
            exit 1
        }
        Write-Ok '组件安装完成。'
    }
    else {
        Write-Ok '工具链齐全。'
    }

    if (Confirm-Action '是否进行首次构建？（前端构建 + 后端构建 + 数据库构建并同步数据）') {
        Build-Native -State $state
    }
    else {
        Write-Warn '已跳过首次构建。'
    }

    if (Confirm-Action '是否首次运行？（起数据库 -> 后端 -> 前端 dev server，并打开浏览器）') {
        Run-NativeFirst -State $state
    }
    else {
        Print-NativeManual
    }
}

# ================================================================ 入口

function Show-Menu {
    Write-Host ''
    Write-Host '==========================================' -ForegroundColor Cyan
    Write-Host '  校智通 CampusLife 一键安装' -ForegroundColor Cyan
    Write-Host '==========================================' -ForegroundColor Cyan
    Write-Host '  1) Docker 模式（推荐）'
    Write-Host '     检测 Docker -> 一键构建 -> 首次运行 -> 打开前端'
    Write-Host '  2) 原生开发模式（本地调试）'
    Write-Host '     检测工具链 -> 安装 -> 首次构建 -> 首次运行'
    Write-Host '  0) 退出'
    Write-Host ''
}

$selectedMode = $Mode
if ([string]::IsNullOrWhiteSpace($selectedMode)) {
    if ($Install) { $selectedMode = 'Native' }
}

if ([string]::IsNullOrWhiteSpace($selectedMode)) {
    if ($NoPrompt) {
        # 无人值守无模式指定时默认 Docker 模式（比赛复现路径）
        $selectedMode = 'Docker'
    }
    else {
        Show-Menu
        do {
            $choice = Read-Host '请选择模式 [1/2/0]'
            switch ($choice) {
                '1' { $selectedMode = 'Docker' }
                '2' { $selectedMode = 'Native' }
                '0' { Write-Warn '已退出，未做任何修改。'; exit 0 }
                default { Write-Warn '无效输入，请输入 1 / 2 / 0。' }
            }
        } while ([string]::IsNullOrWhiteSpace($selectedMode))
    }
}

if ($selectedMode -eq 'Docker') {
    Start-DockerMode
}
else {
    Start-NativeMode
}

exit 0
