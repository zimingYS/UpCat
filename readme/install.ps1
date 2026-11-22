#Requires -Version 5.1
# ============================================================
# 升学猫 UpCat 一键安装脚本（Windows PowerShell 5.1+ / pwsh）
# 用法：
#   powershell -ExecutionPolicy Bypass -File readme\install.ps1              # 交互模式选择
#   powershell -ExecutionPolicy Bypass -File readme\install.ps1 --docker     # 直接进入 Docker 模式
#   powershell -ExecutionPolicy Bypass -File readme\install.ps1 --native     # 直接进入原生开发模式
#   powershell -ExecutionPolicy Bypass -File readme\install.ps1 --no-prompt  # 所有确认自动回答「是」（CI / 无人值守）
#   powershell -ExecutionPolicy Bypass -File readme\install.ps1 --install    # 兼容旧用法：等同 --native 且安装确认自动为「是」
#   powershell -ExecutionPolicy Bypass -File readme\install.ps1 --help       # 用法说明
# 亦支持 PowerShell 风格开关（-Docker / -Native / -NoPrompt / -Install / -Help）。
# Docker 模式（推荐）：检测 Docker 三要素（CLI / compose 插件 / daemon）；就绪则
#   一键构建并首次运行（起库 -> 构建镜像 -> 起全栈，迁移与演示数据随后端启动自动
#   执行），完成后打开前端 http://localhost；未就绪则询问「安装 / 转原生 / 退出」。
# 原生开发模式：检测 node/npm/cargo/rustc（必选）与 python（可选：运行
#   project/ai-service，不阻塞）及数据库；缺失询问安装（否即干净退出）；
#   就绪后询问首次构建（数据库并同步数据 -> 后端 -> 前端）与首次运行。
# 与 readme/install.sh 功能对等；差异仅在 Windows 组件安装走 winget。
# ============================================================

# ===== 节1：参数解析与常量 =====
$script:RepoRoot = Split-Path -Parent $PSScriptRoot
$script:BackendDir = Join-Path $script:RepoRoot 'project\backend'
$script:FrontendDir = Join-Path $script:RepoRoot 'project\frontend'
$script:RunDir = Join-Path $script:RepoRoot '.run'
$script:LogDir = Join-Path $script:RunDir 'logs'
$script:DbPortPreferred = 15432   # 与全栈编排 / 沙箱一致
$script:DbPortFallback = 5432     # 本机 PostgreSQL 默认端口
# 超时常量（秒）：DB=库容器 healthy / BE=后端就绪 / FE=前端就绪 / DAEMON=daemon 重连
$script:DbTimeout = 60
$script:BeTimeout = 180
$script:FeTimeout = 120
$script:DaemonTimeout = 60
$script:FeUrl = 'http://localhost'
$script:BeUrl = 'http://localhost:8080'

$script:Mode = ''
$script:NoPrompt = $false
$script:InstallCompat = $false
foreach ($arg in $args) {
    $key = ($arg -replace '^--?', '').ToLowerInvariant()
    switch ($key) {
        'docker'    { $script:Mode = 'docker' }
        'native'    { $script:Mode = 'native' }
        'no-prompt' { $script:NoPrompt = $true }
        'install'   { $script:InstallCompat = $true }
        'help' {
            Get-Content -LiteralPath $PSCommandPath |
                Select-Object -Skip 1 -First 16 |
                ForEach-Object { $_ -replace '^# ?', '' }
            exit 0
        }
        default {
            Write-Host "[错误] 未知参数：$arg（--help 查看用法）" -ForegroundColor Red
            exit 1
        }
    }
}

# ===== 节2：公共函数库（跨模式复用）=====
function Write-Step([string]$Msg) { Write-Host ''; Write-Host "==> $Msg" -ForegroundColor Cyan }
function Write-Ok([string]$Msg)   { Write-Host "[OK] $Msg" -ForegroundColor Green }
function Write-Warn([string]$Msg) { Write-Host "[警告] $Msg" -ForegroundColor Yellow }
function Write-Err([string]$Msg)  { Write-Host "[错误] $Msg" -ForegroundColor Red }
function Write-Info([string]$Msg) { Write-Host "  $Msg" }

# Ask-YesNo <问题> [-DefaultNo]；NoPrompt 自动「是」，空输入采纳默认值
function Ask-YesNo {
    param([string]$Message, [switch]$DefaultNo)
    $defaultYes = -not $DefaultNo
    if ($script:NoPrompt) {
        Write-Host "$Message [自动] 是（--no-prompt）"
        return $true
    }
    $hint = '[Y/n]'
    if (-not $defaultYes) { $hint = '[y/N]' }
    $answer = Read-Host "$Message $hint"
    if ([string]::IsNullOrWhiteSpace($answer)) { return $defaultYes }
    return ($answer -match '^[Yy]')
}

# Open-Browser <url>：失败时打印手动 URL，永不因缺命令中断
function Open-Browser([string]$Url) {
    try {
        Start-Process $Url | Out-Null
        Write-Ok "已尝试打开浏览器：$Url"
    } catch {
        Write-Info "请手动打开浏览器访问：$Url"
    }
}

# Test-TcpOpen <port>：TcpClient 异步连接（1 秒上限）
function Test-TcpOpen([int]$Port) {
    $client = New-Object System.Net.Sockets.TcpClient
    try {
        $async = $client.BeginConnect('127.0.0.1', $Port, $null, $null)
        $signaled = $async.AsyncWaitHandle.WaitOne(1000)
        if ($signaled -and $client.Connected) {
            $client.EndConnect($async)
            return $true
        }
        return $false
    } catch {
        return $false
    } finally {
        $client.Close()
    }
}

# Wait-HttpOk <url> <超时秒>：HTTP 200 判就绪，间隔 2 秒，有界
function Wait-HttpOk {
    param([string]$Url, [int]$TimeoutSec)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        try {
            $resp = Invoke-WebRequest -Uri $Url -UseBasicParsing -TimeoutSec 3 -ErrorAction Stop
            if ($resp.StatusCode -eq 200) { return $true }
        } catch { }
        Start-Sleep -Seconds 2
    }
    return $false
}

# Wait-ContainerHealthy <容器名> <超时秒> [轮询间隔秒]：有界等待 healthcheck 达 healthy
function Wait-ContainerHealthy {
    param([string]$Name, [int]$TimeoutSec, [int]$IntervalSec = 3)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        $health = ''
        try { $health = ("$(docker inspect --format '{{.State.Health.Status}}' $Name 2>$null)").Trim() } catch { }
        if ($health -eq 'healthy') { return $true }
        Start-Sleep -Seconds $IntervalSec
    }
    return $false
}

# Install-WingetPackage <包ID> <名称>：检测到 winget 时经确认安装
function Install-WingetPackage {
    param([string]$Id, [string]$Name)
    if (Get-Command winget -ErrorAction SilentlyContinue) {
        if (Ask-YesNo "检测到 winget，是否经 winget 安装 $Name？") {
            & winget install -e --id $Id
        }
    }
}

function Show-Accounts {
    param([string]$Url)
    Write-Host ''
    Write-Host '  演示账号（口令均为 abc123456，登录需输入图形验证码）：'
    Write-Host '    student / teacher / admin'
    Write-Host "  前端入口：$Url ｜ 后端：$($script:BeUrl) ｜ 数据库：localhost:15432"
}

# ===== 节3：Docker 模式 =====
# Get-DockerState：设置 DockerCli / DockerCompose / DockerDaemon（$true=就绪）
function Get-DockerState {
    $script:DockerCli = $false
    $script:DockerCompose = $false
    $script:DockerDaemon = $false
    if (Get-Command docker -ErrorAction SilentlyContinue) {
        $script:DockerCli = $true
        & docker compose version 2>$null | Out-Null
        if ($LASTEXITCODE -eq 0) { $script:DockerCompose = $true }
        & docker version --format '{{.Server.Version}}' 2>$null | Out-Null
        if ($LASTEXITCODE -eq 0) { $script:DockerDaemon = $true }
    }
}

function Show-DockerState {
    $cli = '缺失'; if ($script:DockerCli) { $cli = '已安装' }
    $compose = '缺失'; if ($script:DockerCompose) { $compose = '已安装' }
    Write-Info "docker CLI        : $cli"
    Write-Info "docker compose    : $compose"
    if ($script:DockerDaemon) {
        Write-Info 'docker daemon 连通: 是'
    } else {
        Write-Info 'docker daemon 连通: 否（Docker 服务未启动）'
    }
}

function Wait-DockerDaemon([int]$TimeoutSec = 60) {
    Write-Info "等待 Docker daemon 就绪（上限 $TimeoutSec 秒）..."
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        & docker version --format '{{.Server.Version}}' 2>$null | Out-Null
        if ($LASTEXITCODE -eq 0) { return $true }
        Start-Sleep -Seconds 3
    }
    return $false
}

function Install-Docker {
    Write-Step '安装 Docker'
    Write-Info 'Windows 下请安装 Docker Desktop for Windows：https://www.docker.com/products/docker-desktop/'
    Write-Info '  安装并启动 Docker Desktop 后，回到本脚本重试连接。'
    if ($script:NoPrompt) {
        Write-Err '无人值守模式下无法自动完成 Docker Desktop 安装，请手动安装后重试。'
        return $false
    }
    Install-WingetPackage 'Docker.DockerDesktop' 'Docker Desktop'
    Write-Warn '安装完成后请启动 Docker Desktop，再重新运行本脚本。'
    return $true
}

# Invoke-ComposeStep <描述> <compose 子命令数组>：统一执行 + 日志落盘 + 失败特征识别
function Invoke-ComposeStep {
    param([string]$Desc, [string[]]$ComposeArgs)
    Write-Info $Desc
    New-Item -ItemType Directory -Force -Path $script:LogDir | Out-Null
    $logFile = Join-Path $script:LogDir 'compose.log'
    $code = 0
    Push-Location $script:ComposeDir
    try {
        $all = @()
        if ($script:ComposePrefix) { $all += $script:ComposePrefix }
        $all += $ComposeArgs
        & docker compose @all 2>&1 | ForEach-Object {
            $line = "$_"
            Write-Host $line
            Add-Content -LiteralPath $logFile -Value $line
        }
        $code = $LASTEXITCODE
    } finally {
        Pop-Location
    }
    if ($code -ne 0) {
        Write-Err "$Desc 失败（退出码 $code），已保留现场。"
        if (Select-String -Path $logFile -Pattern 'port is already allocated|Bind for 0\.0\.0\.0' -Quiet -ErrorAction SilentlyContinue) {
            Write-Warn '检测到端口冲突：可在 project/deploy/.env 设置 FRONTEND_PORT / BACKEND_PORT 覆盖默认端口，或释放被占用端口。'
        }
        Write-Info '排障指引：readme/部署运行步骤说明.md §4 ｜ 密钥链路自检：bash project/deploy/scripts/doctor.sh'
        return $false
    }
    return $true
}

# Compose-UpAll：三步纯 compose（up -d db -> build -> up -d）；迁移与演示数据随后端启动自动执行
function Compose-UpAll {
    Write-Step '一键构建并首次运行（起数据库 -> 构建镜像 -> 起全栈）'
    Write-Info '迁移与演示数据随后端启动自动执行；首次构建约数分钟，取决于网络与磁盘。'
    $envFile = Join-Path $script:RepoRoot 'project\deploy\.env'
    $envExample = Join-Path $script:RepoRoot 'project\deploy\.env.example'
    if (-not (Test-Path -LiteralPath $envFile)) {
        Copy-Item -LiteralPath $envExample -Destination $envFile
        Write-Ok '已生成 project/deploy/.env（AI 密钥可稍后填写；未配置时 AI 对话降级为提示，不影响其他功能）'
    } else {
        Write-Info 'project/deploy/.env 已存在，跳过生成（不覆盖）。'
    }
    # include 能力探测与退化切换（compose 配置解析失败时改多文件叠加）
    $script:ComposeDir = Join-Path $script:RepoRoot 'project\deploy'
    $script:ComposePrefix = @()
    Push-Location $script:ComposeDir
    & docker compose config --quiet *> $null
    $cfgOk = ($LASTEXITCODE -eq 0)
    Pop-Location
    if ($cfgOk) {
        Write-Info 'Compose 配置校验通过（include 方式）。'
    } else {
        Write-Warn 'Compose 不支持 include 或配置解析失败，已切换兼容方式执行（多文件叠加）。'
        $script:ComposeDir = $script:RepoRoot
        $script:ComposePrefix = @('-f', 'project/backend/database/compose.yaml', '-f', 'project/deploy/compose.yaml')
    }
    if (-not (Invoke-ComposeStep '① 启动数据库：docker compose up -d db' @('up', '-d', 'db'))) { return $false }
    Write-Info "等待数据库容器 healthy（上限 $($script:DbTimeout) 秒）..."
    if (-not (Wait-ContainerHealthy 'upcat-db' $script:DbTimeout 3)) {
        Write-Err "数据库容器 $($script:DbTimeout) 秒内未达 healthy；请查看：docker logs upcat-db"
        return $false
    }
    Write-Ok '数据库已就绪（127.0.0.1:15432）。'
    if (-not (Invoke-ComposeStep '② 构建全部镜像：docker compose build' @('build'))) { return $false }
    if (-not (Invoke-ComposeStep '③ 启动全栈：docker compose up -d' @('up', '-d'))) { return $false }
    Write-Ok '全栈已启动（迁移与演示数据随后端启动自动执行）。'
    return $true
}

# Wait-StackHealthy：backend 容器 healthy + 前端 HTTP 可达 + 迁移日志抽查
function Wait-StackHealthy {
    Write-Step '等待全栈健康'
    Write-Info "等待 backend 容器 healthy（上限 $($script:BeTimeout) 秒，healthcheck 含 start_period 30 秒）..."
    if (-not (Wait-ContainerHealthy 'upcat-backend' $script:BeTimeout 5)) {
        Write-Err "backend 容器 $($script:BeTimeout) 秒内未达 healthy。"
        $migFail = $false
        try { $migFail = [bool](& docker logs upcat-backend 2>&1 | Select-String -Pattern '数据库迁移失败' -Quiet) } catch { }
        if ($migFail) {
            Write-Err '检测到迁移失败日志：排障见 readme/部署运行步骤说明.md §4.4 与 project/deploy/README.md「数据库迁移排障」。'
        }
        Write-Info '查看日志：docker logs upcat-backend ｜ docker compose logs'
        return $false
    }
    Write-Ok 'backend 容器已 healthy。'
    $envFile = Join-Path $script:RepoRoot 'project\deploy\.env'
    $fePort = ''
    $bePort = ''
    if (Test-Path -LiteralPath $envFile) {
        $feLine = Select-String -Path $envFile -Pattern '^FRONTEND_PORT=' | Select-Object -First 1
        if ($feLine) { $fePort = ($feLine.Line -split '=', 2)[1].Trim() }
        $beLine = Select-String -Path $envFile -Pattern '^BACKEND_PORT=' | Select-Object -First 1
        if ($beLine) { $bePort = ($beLine.Line -split '=', 2)[1].Trim() }
    }
    $script:FeUrl = 'http://localhost'
    if ($fePort -and $fePort -ne '80') { $script:FeUrl = "http://localhost:$fePort" }
    if (-not $bePort) { $bePort = '8080' }
    $script:BeUrl = "http://localhost:$bePort"
    Write-Info "等待前端入口可达（上限 $($script:FeTimeout) 秒）：$($script:FeUrl)"
    if (-not (Wait-HttpOk $script:FeUrl $script:FeTimeout)) {
        Write-Err "前端 $($script:FeTimeout) 秒内未就绪；请查看：docker logs upcat-frontend"
        return $false
    }
    Write-Ok '前端已就绪。'
    return $true
}

function Start-DockerMode {
    Write-Step 'Docker 模式：检测 Docker 环境'
    Get-DockerState
    Show-DockerState
    while (-not ($script:DockerCli -and $script:DockerCompose -and $script:DockerDaemon)) {
        Write-Warn 'Docker 未就绪（Docker 模式需要 docker CLI + compose 插件 + daemon 连通）。'
        if (-not (Ask-YesNo '是否现在安装 Docker？')) {
            if (Ask-YesNo '是否转入原生开发模式检测？') {
                Start-NativeMode
                return
            }
            Write-Warn '已退出，未做任何修改。'
            exit 0
        }
        Install-Docker | Out-Null
        Get-DockerState
        Show-DockerState
        if ($script:DockerCli -and $script:DockerCompose -and (-not $script:DockerDaemon)) {
            Write-Warn 'Docker 已安装但 daemon 未连通：请手动启动 Docker Desktop。'
            if (Ask-YesNo '已手动启动，是否重试连接？') {
                Wait-DockerDaemon $script:DaemonTimeout | Out-Null
                Get-DockerState
                Show-DockerState
            }
        }
    }
    Write-Ok 'Docker 已就绪。'
    if (-not (Compose-UpAll)) { exit 1 }
    if (-not (Wait-StackHealthy)) { exit 1 }
    Show-Accounts $script:FeUrl
    Open-Browser $script:FeUrl
}

# ===== 节4：原生开发模式 =====
# Get-NativeState：NMissing=缺失必选工具；NPython=python 可选；DbPlan=local/container/none
function Get-NativeState {
    $script:NMissing = @()
    foreach ($tool in @('node', 'npm', 'cargo', 'rustc')) {
        if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { $script:NMissing += $tool }
    }
    $script:NPython = [bool](Get-Command python -ErrorAction SilentlyContinue)
    $script:DbPlan = 'none'
    $script:DbPort = 0
    foreach ($port in @($script:DbPortPreferred, $script:DbPortFallback)) {
        if (Test-TcpOpen $port) {
            $script:DbPlan = 'local'
            $script:DbPort = $port
            break
        }
    }
    if ($script:DbPlan -eq 'none') {
        Get-DockerState
        if ($script:DockerCli -and $script:DockerDaemon) {
            $script:DbPlan = 'container'
            $script:DbPort = $script:DbPortPreferred
        }
    }
}

function Show-NativeState {
    foreach ($tool in @('node', 'npm', 'cargo', 'rustc', 'python')) {
        $state = '缺失'
        if (Get-Command $tool -ErrorAction SilentlyContinue) { $state = '已安装' }
        $note = ''
        if ($tool -eq 'python') { $note = '（可选：运行 project/ai-service（AI 对话服务），不阻塞）' }
        Write-Info ("{0,-8}: {1} {2}" -f $tool, $state, $note)
    }
    switch ($script:DbPlan) {
        'local'     { Write-Info "数据库  : 本机 PostgreSQL 已在 127.0.0.1:$($script:DbPort) 监听" }
        'container' { Write-Info '数据库  : 将使用 Docker 运行 pgvector/pgvector:pg16 容器' }
        default     { Write-Info '数据库  : 不可用（需要本机 PostgreSQL 16+ 或 Docker）' }
    }
}

function Install-NativeComponents {
    Write-Step '安装缺失组件'
    foreach ($tool in $script:NMissing) {
        switch ($tool) {
            { $_ -in @('node', 'npm') } {
                Write-Info 'Windows 下请安装 Node.js（版本 ^22.18.0 || >=24.12.0）：https://nodejs.org/'
                Install-WingetPackage 'OpenJS.NodeJS' 'Node.js'
            }
            { $_ -in @('cargo', 'rustc') } {
                Write-Info 'Windows 下请经 rustup 安装 Rust 工具链：https://rustup.rs/'
                Install-WingetPackage 'Rustlang.Rustup' 'Rustup'
            }
        }
    }
    Write-Warn '组件安装后 PATH 可能未刷新：请重开终端后再次运行本脚本。'
}

# Ensure-Database：按计划就绪数据库；成功时 DbPort 为可用端口
function Ensure-Database {
    Get-NativeState
    switch ($script:DbPlan) {
        'local' {
            Write-Ok "数据库已就绪（127.0.0.1:$($script:DbPort)）。"
            return $true
        }
        'container' {
            $existing = @(& docker ps -a --format '{{.Names}}' 2>$null)
            if ($existing -contains 'upcat-db') {
                $running = @(& docker ps --format '{{.Names}}' 2>$null)
                if ($running -notcontains 'upcat-db') {
                    Write-Info '启动已存在的 upcat-db 容器...'
                    & docker start upcat-db 2>$null | Out-Null
                }
            } else {
                Write-Info "创建数据库容器：pgvector/pgvector:pg16 -> 127.0.0.1:$($script:DbPortPreferred)"
                & docker run -d --name upcat-db `
                    -e POSTGRES_USER=campuslife `
                    -e POSTGRES_PASSWORD=change_me `
                    -e POSTGRES_DB=campuslife `
                    -p "$($script:DbPortPreferred):5432" `
                    pgvector/pgvector:pg16
                if ($LASTEXITCODE -ne 0) {
                    Write-Warn "容器创建返回非 0（端口 $($script:DbPortPreferred) 可能被占用），继续探测端口..."
                }
            }
            $deadline = (Get-Date).AddSeconds($script:DbTimeout)
            $ready = $false
            while ((Get-Date) -lt $deadline) {
                if (Test-TcpOpen $script:DbPortPreferred) { $ready = $true; break }
                Start-Sleep -Seconds 2
            }
            if (-not $ready) {
                Write-Err '数据库容器已启动但端口未就绪，请检查：docker logs upcat-db'
                return $false
            }
            Write-Ok "数据库容器就绪（127.0.0.1:$($script:DbPortPreferred)）。"
            return $true
        }
        default {
            Write-Err '数据库不可用：原生模式需要本机 PostgreSQL 16+（含 pgvector）或 Docker。'
            Write-Info '二者皆无时，建议改用 Docker 模式（install.ps1 --docker）。'
            return $false
        }
    }
}

function Ensure-BackendEnv {
    param([int]$DbPort)
    $envFile = Join-Path $script:BackendDir '.env'
    if (-not (Test-Path -LiteralPath $envFile)) {
        Copy-Item -LiteralPath (Join-Path $script:BackendDir '.env.example') -Destination $envFile
        Write-Info '已从 .env.example 生成 project/backend/.env'
    }
    $expected = "postgres://campuslife:change_me@127.0.0.1:$DbPort/campuslife"
    $current = ''
    $line = Select-String -Path $envFile -Pattern '^DATABASE_URL=' | Select-Object -First 1
    if ($line) { $current = ($line.Line -split '=', 2)[1].Trim() }
    if ($current) {
        if ($current -ne $expected) {
            Write-Warn 'backend/.env 的 DATABASE_URL 与检测到的数据库不一致：'
            Write-Info "  当前: $current"
            Write-Info "  期望: $expected"
            if (Ask-YesNo '是否将 DATABASE_URL 改写为期望值？') {
                $content = Get-Content -LiteralPath $envFile
                $content = $content -replace '^DATABASE_URL=.*$', "DATABASE_URL=$expected"
                Set-Content -LiteralPath $envFile -Value $content
                Write-Ok 'DATABASE_URL 已更新。'
            } else {
                Write-Warn '已保持原值；若端口不符，后端启动可能连接失败。'
            }
        }
    } else {
        Write-Warn 'backend/.env 中未找到 DATABASE_URL，请手动补全（参考 .env.example）。'
    }
}

function Sync-DatabaseSchema {
    & cargo sqlx --version 2>$null | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Info '执行 sqlx migrate run（显式同步数据库结构）...'
        Push-Location $script:BackendDir
        & cargo sqlx migrate run
        $code = $LASTEXITCODE
        Pop-Location
        if ($code -ne 0) {
            Write-Err '数据库迁移失败；请按 readme/部署运行步骤说明.md §4.4 与 project/deploy/README.md「数据库迁移排障」核对。'
            exit 1
        }
        Write-Ok '数据库结构已同步（迁移全部落地）。'
    } else {
        Write-Warn '未检测到 sqlx-cli，跳过显式迁移：后端首次启动时将自动执行（sqlx::migrate! 编译期嵌入）。'
    }
}

function Build-Native {
    Write-Step '首次构建：数据库 -> 后端 -> 前端'
    if (-not (Ensure-Database)) { exit 1 }
    Ensure-BackendEnv $script:DbPort
    Sync-DatabaseSchema
    Write-Info '后端构建：cargo build（首次编译耗时较长）'
    Push-Location $script:BackendDir
    & cargo build
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { Write-Err '后端构建失败。'; exit 1 }
    Write-Ok '后端构建完成。'
    Write-Info '前端安装依赖：npm ci'
    Push-Location $script:FrontendDir
    & npm ci
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { Write-Err 'npm ci 失败（node_modules 可能已损坏，可删除后重试）。'; exit 1 }
    Write-Info '前端构建：npm run build'
    Push-Location $script:FrontendDir
    & npm run build
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { Write-Err '前端构建失败。'; exit 1 }
    Write-Ok '前端构建完成。首次构建全部完成（数据库已同步、后端、前端）。'
}

function Invoke-NativeFirstRun {
    Write-Step '首次运行：起数据库 -> 后端 -> 前端'
    if (-not (Ensure-Database)) { exit 1 }
    New-Item -ItemType Directory -Force -Path $script:LogDir | Out-Null
    $beOut = Join-Path $script:LogDir 'backend.out.log'
    $beErr = Join-Path $script:LogDir 'backend.err.log'
    $feOut = Join-Path $script:LogDir 'frontend.out.log'
    $feErr = Join-Path $script:LogDir 'frontend.err.log'
    # 后端（cargo run；日志落盘，进程不随脚本退出）
    Write-Info "启动后端：cargo run（日志 $beOut）"
    $cargo = (Get-Command cargo).Source
    $be = Start-Process -FilePath $cargo -ArgumentList 'run' -WorkingDirectory $script:BackendDir `
        -RedirectStandardOutput $beOut -RedirectStandardError $beErr -PassThru -WindowStyle Hidden
    Set-Content -LiteralPath (Join-Path $script:RunDir 'backend.pid') -Value $be.Id
    if (-not (Wait-HttpOk 'http://127.0.0.1:8080/api/v1/health' $script:BeTimeout)) {
        Write-Err "后端 $($script:BeTimeout) 秒内未就绪，请查看日志：$beOut / $beErr"
        exit 1
    }
    Write-Ok '后端已就绪（http://127.0.0.1:8080/api/v1/health）。'
    # 前端（vite dev；--open=false 关掉 vite 自带浏览器，由本脚本统一打开）
    Write-Info "启动前端：npm run dev -- --open=false（日志 $feOut）"
    $npm = (Get-Command npm).Source
    $fe = Start-Process -FilePath $npm -ArgumentList 'run', 'dev', '--', '--open=false' -WorkingDirectory $script:FrontendDir `
        -RedirectStandardOutput $feOut -RedirectStandardError $feErr -PassThru -WindowStyle Hidden
    Set-Content -LiteralPath (Join-Path $script:RunDir 'frontend.pid') -Value $fe.Id
    if (-not (Wait-HttpOk 'http://127.0.0.1:5173' $script:FeTimeout)) {
        Write-Err "前端 $($script:FeTimeout) 秒内未就绪，请查看日志：$feOut / $feErr"
        exit 1
    }
    Write-Ok '前端已就绪（http://localhost:5173，/api/v1 代理到 8080）。'
    Show-Accounts 'http://localhost:5173'
    Open-Browser 'http://localhost:5173'
    Write-Host ''
    Write-Warn '未启动 ai-service：AI 对话将返回「引擎未配置」类提示，其余功能不受影响。'
    Write-Host '  进程管理（本次运行）：'
    $bePid = Get-Content (Join-Path $script:RunDir 'backend.pid') -ErrorAction SilentlyContinue
    $fePid = Get-Content (Join-Path $script:RunDir 'frontend.pid') -ErrorAction SilentlyContinue
    Write-Info "后端 PID $bePid ｜ 前端 PID $fePid（记录于 .run/*.pid）"
    Write-Info '停止（Windows）：taskkill /PID <pid> /T /F（终止进程树；PID 见 .run/*.pid）'
    Write-Info '日志：.run/logs/*.log'
}

function Show-NativeManual {
    Write-Host ''
    Write-Host '  手动命令（原生开发）：'
    Write-Info '数据库容器：docker run -d --name upcat-db -e POSTGRES_USER=campuslife -e POSTGRES_PASSWORD=change_me -e POSTGRES_DB=campuslife -p 15432:5432 pgvector/pgvector:pg16'
    Write-Info '后端：cd project\backend && cargo run'
    Write-Info '前端：cd project\frontend && npm run dev'
    Write-Info '部署与验收说明见 readme/部署运行步骤说明.md。'
}

function Start-NativeMode {
    Write-Step '原生开发模式：检测工具链与数据库'
    Get-NativeState
    Show-NativeState
    if ($script:NMissing.Count -gt 0) {
        $missing = ($script:NMissing -join ' ')
        if ($script:InstallCompat) {
            Write-Info "检测到缺失组件（$missing），--install 自动确认安装。"
        } elseif (-not (Ask-YesNo "检测到缺失组件（$missing），是否现在安装？")) {
            Write-Warn '已退出安装，未做任何修改。'
            exit 0
        }
        Install-NativeComponents
        Get-NativeState
        Show-NativeState
        if ($script:NMissing.Count -gt 0) {
            Write-Err "仍有组件缺失（$($script:NMissing -join ' ')）：请重开终端后再次运行本脚本。"
            exit 1
        }
        Write-Ok '组件安装完成。'
    } else {
        Write-Ok '工具链齐全。'
    }
    if (Ask-YesNo '是否进行首次构建？（前端构建 + 后端构建 + 数据库构建并同步数据）') {
        Build-Native
    } else {
        Write-Warn '已跳过首次构建。'
    }
    if (Ask-YesNo '是否首次运行？（起数据库 -> 后端 -> 前端 dev server，并打开浏览器）') {
        Invoke-NativeFirstRun
    } else {
        Show-NativeManual
    }
}

# ===== 节5：入口菜单与模式分发 =====
function Show-Menu {
    Write-Host ''
    Write-Host '==========================================' -ForegroundColor Cyan
    Write-Host '  升学猫 UpCat 一键安装' -ForegroundColor Cyan
    Write-Host '==========================================' -ForegroundColor Cyan
    Write-Host '  1) Docker 模式（推荐）'
    Write-Host '     检测 Docker -> 一键构建 -> 首次运行 -> 打开前端'
    Write-Host '  2) 原生开发模式（本地调试）'
    Write-Host '     检测工具链 -> 安装 -> 首次构建 -> 首次运行'
    Write-Host '  0) 退出'
    Write-Host ''
}

$selected = $script:Mode
if (-not $selected -and $script:InstallCompat) { $selected = 'native' }
if (-not $selected -and $script:NoPrompt) { $selected = 'docker' }
if (-not $selected) {
    Show-Menu
    while (-not $selected) {
        $choice = Read-Host '请选择模式 [1/2/0]'
        switch ($choice) {
            '1' { $selected = 'docker' }
            '2' { $selected = 'native' }
            '0' { Write-Warn '已退出，未做任何修改。'; exit 0 }
            default { Write-Warn '无效输入，请输入 1 / 2 / 0。' }
        }
    }
}
if ($selected -eq 'docker') {
    Start-DockerMode
} else {
    Start-NativeMode
}
exit 0
