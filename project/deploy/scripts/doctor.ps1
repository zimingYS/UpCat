# ============================================================
# 升学猫 UpCat 部署自检（AI 密钥链路）—— Windows PowerShell 版
#
# 用法（任意目录）：
#   powershell -ExecutionPolicy Bypass -File .\project\deploy\scripts\doctor.ps1
#
# 只读脚本：不修改 .env，不重建容器，不打印完整密钥。
# ============================================================
$ErrorActionPreference = 'SilentlyContinue'

$scriptDir  = Split-Path -Parent $MyInvocation.MyCommand.Path
$deployDir  = Split-Path -Parent $scriptDir
$envFile    = Join-Path $deployDir '.env'
$sampleFile = Join-Path $deployDir '.env.example'
$compose    = Join-Path $deployDir 'compose.yaml'

$script:fails   = 0
$script:verdict = ''

# 统一走 Write-Output：Write-Host 在重定向/管道下会丢换行，导致段落粘连
function Say  ($m) { Write-Output $m }
function Head ($m) { Write-Output ""; Write-Output "== $m" }
function Ok   ($m) { Write-Output "  [OK]   $m" }
function Warn ($m) { Write-Output "  [WARN] $m" }
function Bad  ($m) { Write-Output "  [FAIL] $m"; $script:fails++ }

function Mask ($v) {
    if ([string]::IsNullOrWhiteSpace($v)) { return '(空)' }
    if ($v.Length -le 8) { return '****' }
    return $v.Substring(0, 8) + '****(' + $v.Length + '位)'
}

# 从 .env 取值：容忍等号两侧空格、成对引号
function EnvValue ($key, $file) {
    if (-not (Test-Path $file)) { return '' }
    $line = Get-Content $file -Encoding UTF8 | Where-Object { $_ -match "^\s*$key\s*=" } | Select-Object -Last 1
    if (-not $line) { return '' }
    $v = $line -replace "^\s*$key\s*=\s*", ''
    $v = $v.Trim().TrimEnd("`r")
    if ($v -match '^"(.*)"$') { $v = $Matches[1] }
    elseif ($v -match "^'(.*)'$") { $v = $Matches[1] }
    return $v.Trim()
}

# 从 compose config 的渲染结果里取某个环境变量的值
function Rendered ($name, $text) {
    $m = [regex]::Match($text, "(?m)^\s*${name}:\s*(.*)$")
    if ($m.Success) { return $m.Groups[1].Value.Trim().Trim('"') }
    return ''
}

Say "升学猫 UpCat 部署自检 —— AI 密钥链路"
Say "部署目录: $deployDir"

# ---------- 1. .env ----------
Head "1/6 .env 文件"
if (Test-Path $envFile) {
    Ok ".env 存在（$((Get-Item $envFile).Length) 字节）"
} else {
    Bad "缺少 $envFile"
    $script:verdict = '没有 .env 文件。Compose 只读名为 .env 的文件，.env.example 只是模板。'
}
foreach ($f in @((Join-Path $deployDir '.env.txt'), (Join-Path $deployDir 'env.txt'))) {
    if (Test-Path $f) { Warn "发现 $f，可能是记事本存成了 .txt，请改名回 .env" }
}
if (Test-Path $envFile) {
    $bytes = [System.IO.File]::ReadAllBytes($envFile)
    if ($bytes.Length -ge 3 -and $bytes[0] -eq 0xEF -and $bytes[1] -eq 0xBB -and $bytes[2] -eq 0xBF) {
        Bad ".env 带 UTF-8 BOM，第一个变量可能读不到（用 VS Code 另存为 UTF-8 无 BOM）"
    }
    if ((Get-Content $envFile -Raw) -match "`r`n") { Warn ".env 是 CRLF 换行（一般无碍）" }
    if ((Get-Content $envFile | Where-Object { $_ -match '^\s*[A-Za-z_]+\s+=' })) {
        Warn "存在「变量名 空格 =」的写法，请改成 KEY=value"
    }
}

# ---------- 2. 变量 ----------
Head "2/6 .env 中的关键变量"
$llmKey   = EnvValue 'LLM_API_KEY'     $envFile
$aiKey    = EnvValue 'AI_API_KEY'      $envFile
$token    = EnvValue 'INTERNAL_TOKEN'  $envFile
$llmBase  = EnvValue 'LLM_BASE_URL'    $envFile
$llmModel = EnvValue 'LLM_MODEL'       $envFile

if ($llmKey) { Ok "LLM_API_KEY = $(Mask $llmKey)" } else { Bad "LLM_API_KEY 为空（对话生成用，DeepSeek）" }
if ($aiKey)  { Ok "AI_API_KEY  = $(Mask $aiKey)" }  else { Warn "AI_API_KEY 为空（向量检索用，硅基流动；对话可用，检索降级）" }
if ($token)  { Ok "INTERNAL_TOKEN = $(Mask $token)" } else { Warn "INTERNAL_TOKEN 为空（将用 compose 默认值，两侧需一致）" }
if ($llmBase)  { Ok "LLM_BASE_URL = $llmBase" }  else { Ok "LLM_BASE_URL = （默认 https://api.deepseek.com/v1）" }
if ($llmModel) { Ok "LLM_MODEL    = $llmModel" } else { Ok "LLM_MODEL    = （默认 deepseek-chat）" }

if ((Test-Path $envFile) -and -not $llmKey -and (Select-String -Path $envFile -Pattern '^\s*DEEPSEEK_API_KEY\s*=' -Quiet)) {
    Bad "只写了 DEEPSEEK_API_KEY。Compose 只透传 LLM_API_KEY，请改变量名"
}
if ((Test-Path $envFile) -and (Test-Path $sampleFile)) {
    $a = (Get-FileHash $envFile).Hash; $b = (Get-FileHash $sampleFile).Hash
    if ($a -eq $b) { Bad ".env 与 .env.example 完全一致，说明还没填 key" }
}

# ---------- 3. Compose 插值 ----------
Head "3/6 Compose 插值结果（容器最终拿到的值）"
$dockerOk = $false
if (-not (Get-Command docker -ErrorAction SilentlyContinue)) {
    Bad "未找到 docker 命令"
} else {
    docker info *> $null
    if ($LASTEXITCODE -ne 0) { Bad "Docker 守护进程未运行，请先启动 Docker Desktop" } else { $dockerOk = $true }
}
if ($dockerOk) {
    Push-Location $deployDir
    $renderRaw = docker compose -f $compose config 2>$null
    Pop-Location
    $render = ($renderRaw | Out-String)
    if ([string]::IsNullOrWhiteSpace($render)) {
        Bad "docker compose config 渲染失败，请手动执行：cd project/deploy; docker compose config"
    } else {
        $rLlm = Rendered 'LLM_API_KEY' $render
        $rAi  = Rendered 'AI_API_KEY' $render
        $rTok = Rendered 'INTERNAL_TOKEN' $render
        if ($rLlm) { Ok "LLM_API_KEY 已注入: $(Mask $rLlm)" } else {
            Bad "Compose 渲染出的 LLM_API_KEY 为空"
            if ($llmKey) { $script:verdict = '.env 里有 key，但 Compose 没读到——检查 .env 是否在 project/deploy/ 下、是否带 BOM、等号两侧是否有空格。' }
        }
        if ($rAi) { Ok "AI_API_KEY 已注入: $(Mask $rAi)" } else { Warn "Compose 渲染出的 AI_API_KEY 为空" }
        Ok "INTERNAL_TOKEN = $(Mask $rTok)"
    }
}

# ---------- 4. 容器内 ----------
Head "4/6 容器内实际值"
$aiState = (docker inspect -f '{{.State.Status}}' campuslife-ai 2>$null)
$beState = (docker inspect -f '{{.State.Status}}' campuslife-backend 2>$null)
if (-not $aiState) {
    Bad "campuslife-ai 容器不存在（还没 up，或容器名不同）"
} elseif ($aiState -ne 'running') {
    Bad "campuslife-ai 状态为 $aiState，未运行"
} else {
    Ok "campuslife-ai 运行中"
    $cLlm = (docker exec campuslife-ai printenv LLM_API_KEY 2>$null)
    $cTok = (docker exec campuslife-ai printenv INTERNAL_TOKEN 2>$null)
    if ($cLlm) { Ok "容器内 LLM_API_KEY = $(Mask $cLlm)" } else {
        Bad "容器内 LLM_API_KEY 为空"
        if ($llmKey) { $script:verdict = '环境变量在容器创建时注入：改完 .env 必须 docker compose up -d 重建，restart 不生效。' }
    }
    if ($beState -eq 'running' -and $cTok) {
        $bTok = (docker exec campuslife-backend printenv INTERNAL_TOKEN 2>$null)
        if ($bTok -and $bTok -ne $cTok) {
            Bad "backend 与 ai 的 INTERNAL_TOKEN 不一致，对话会报「内网令牌不匹配」"
            $script:verdict = '两侧 INTERNAL_TOKEN 不一致：确保 .env 只有一个 INTERNAL_TOKEN 并 up -d 重建两个容器。'
        } else { Ok "backend 与 ai 的 INTERNAL_TOKEN 一致" }
    }
}

# ---------- 5. 后端健康 ----------
Head "5/6 后端健康"
try {
    $h = Invoke-RestMethod -Uri 'http://localhost:8080/api/v1/health' -TimeoutSec 5
    if ($h) { Ok "http://localhost:8080/api/v1/health 可访问" }
} catch { Warn "后端未响应（未启动或端口非 8080）" }

# ---------- 6. 日志 ----------
Head "6/6 ai 容器最近日志（401/402 相关）"
if ($aiState -eq 'running') {
    $log = (docker logs campuslife-ai --tail 30 2>&1) | Out-String
    $hit = ($log -split "`n") | Where-Object { $_ -match '401|402|429|api_key|Unable to' } | Select-Object -Last 5
    if ($hit) { $hit | ForEach-Object { Say "  $_" } } else { Say "  （近 30 行无鉴权/余额相关报错）" }
}

# ---------- 结论 ----------
Head "结论"
if ($script:verdict) {
    Say "  $($script:verdict)"
    Say ""
    Say "  修复："
    Say "    cd project/deploy; copy .env.example .env    # 已存在则跳过"
    Say "    # 编辑 .env，填 LLM_API_KEY=sk-...（顶格、无空格、无引号）"
    Say "    docker compose up -d                 # 必须 up -d，不能 restart"
    Say "    powershell -ExecutionPolicy Bypass -File .\project\deploy\scripts\doctor.ps1"
} elseif ($script:fails -eq 0) {
    Say "  密钥链路正常（.env -> compose -> 容器）。若对话仍报错，把第 6 步日志或错误码发出来。"
} else {
    Say "  有 $($script:fails) 项失败，按上面 [FAIL] 提示逐条处理。"
}
