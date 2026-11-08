#!/usr/bin/env pwsh
#Requires -Version 5.1
<#
.SYNOPSIS
  校智通 CampusLife 一键环境检查 / 安装脚本（Windows）。

.DESCRIPTION
  检查 Docker 一键路径与原生开发路径所需工具链。-Install 时对缺失组件
  尝试经 winget / rustup 安装；不静默修改系统，每个安装动作均有明确输出。
  Docker 一键路径只需 docker + git 两项；其余组件仅原生开发需要。

.PARAMETER Install
  尝试安装缺失组件（Docker Desktop / Git / Node.js 走 winget，Rust 走 rustup）。

.EXAMPLE
  pwsh readme/install.ps1
.EXAMPLE
  pwsh readme/install.ps1 -Install
#>
[CmdletBinding()]
param(
    [switch]$Install
)

$ErrorActionPreference = 'Continue'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)

function Get-ToolOutput {
    param([string]$Command, [string[]]$Arguments)
    try {
        $raw = & $Command @Arguments 2>&1 | Out-String
        return ($raw -replace "\s+", ' ').Trim()
    }
    catch {
        return ''
    }
}

function Get-VersionNumber {
    param([string]$Text)
    $m = [regex]::Match($Text, '\d+(\.\d+)+')
    if ($m.Success) { return $m.Value }
    return ''
}

# 检查项定义：Docker 一键路径 = docker + git；原生路径 = node/npm/cargo/psql/python
$tools = @(
    @{ Name = 'docker';         Args = @('--version');   Path = 'A'; Winget = 'Docker.DockerDesktop' }
    @{ Name = 'git';            Args = @('--version');   Path = 'A'; Winget = 'Git.Git' }
    @{ Name = 'node';           Args = @('--version');   Path = 'B'; Winget = 'OpenJS.NodeJS' }
    @{ Name = 'npm';            Args = @('--version');   Path = 'B'; Winget = '' }
    @{ Name = 'cargo';          Args = @('--version');   Path = 'B'; Winget = 'Rustlang.Rustup' }
    @{ Name = 'psql';           Args = @('--version');   Path = 'B'; Winget = '' }
    @{ Name = 'python';         Args = @('--version');   Path = 'B'; Winget = '' }
)

$rows = New-Object System.Collections.Generic.List[object]
$criticalMissing = New-Object System.Collections.Generic.List[string]

foreach ($tool in $tools) {
    $present = $null -ne (Get-Command $tool.Name -ErrorAction SilentlyContinue)
    $version = ''
    $status = '缺失'
    if ($present) {
        $out = Get-ToolOutput -Command $tool.Name -Arguments $tool.Args
        $version = Get-VersionNumber -Text $out
        $status = '已安装'
    }
    elseif ($tool.Path -eq 'A') {
        $criticalMissing.Add($tool.Name)
    }

    $rows.Add([pscustomobject]@{
        组件   = $tool.Name
        路径   = $tool.Path
        状态   = $status
        实测版本 = $version
    })
}

# docker compose 插件单独探测（依赖 docker CLI）
$composeState = '缺失'
$composeVersion = ''
if (-not $criticalMissing.Contains('docker')) {
    $out = Get-ToolOutput -Command 'docker' -Arguments @('compose', 'version')
    if ($out -match 'Docker Compose version') {
        $composeState = '已安装'
        $composeVersion = Get-VersionNumber -Text $out
    }
}
$rows.Add([pscustomobject]@{
    组件   = 'docker compose'
    路径   = 'A'
    状态   = $composeState
    实测版本 = $composeVersion
})

Write-Host ''
Write-Host '==== 校智通 CampusLife 环境检查（路径 A = Docker 一键，路径 B = 原生开发）====' -ForegroundColor Cyan
$rows | Format-Table -AutoSize | Out-String | Write-Output

if ($criticalMissing.Count -gt 0 -or $composeState -eq '缺失') {
    Write-Host '[警告] Docker 一键路径关键组件缺失：' -ForegroundColor Yellow
    if ($criticalMissing.Count -gt 0) {
        Write-Host ("  - " + ($criticalMissing -join ', '))
    }
    if ($composeState -eq '缺失' -and -not $criticalMissing.Contains('docker')) {
        Write-Host '  - docker compose 插件（Docker Desktop 默认附带；Linux 需安装 compose-plugin）'
    }
    Write-Host '  安装后必须手动启动 Docker Desktop，并确认 `docker version` 能连通 daemon。' -ForegroundColor Yellow
}
else {
    Write-Host '[OK] Docker 一键路径就绪。' -ForegroundColor Green
}

if ($Install) {
    Write-Host ''
    Write-Host '==== 安装模式 ====' -ForegroundColor Cyan
    $hasWinget = $null -ne (Get-Command 'winget' -ErrorAction SilentlyContinue)
    foreach ($tool in $tools) {
        $present = $null -ne (Get-Command $tool.Name -ErrorAction SilentlyContinue)
        if ($present) { continue }
        if ($tool.Winget -ne '') {
            if ($hasWinget) {
                Write-Host "安装 $($tool.Name) ： winget install -e --id $($tool.Winget) --accept-source-agreements --accept-package-agreements" -ForegroundColor White
                & winget install -e --id $tool.Winget --accept-source-agreements --accept-package-agreements 2>&1 | Out-String | Write-Output
            }
            else {
                Write-Host "未找到 winget，请手动安装 $($tool.Name)（$($tool.Winget)）：https://learn.microsoft.com/windows/package-manager/" -ForegroundColor Yellow
            }
        }
        else {
            Write-Host "$($tool.Name) 无可静默安装渠道：Docker 一键路径不需要它；原生开发请按 01 号文档安装。" -ForegroundColor Yellow
        }
    }
    if ($null -eq (Get-Command 'cargo' -ErrorAction SilentlyContinue)) {
        Write-Host 'Rust 工具链可改用 rustup 管理：https://rustup.rs （rustup default stable）' -ForegroundColor Yellow
    }
    Write-Host ''
    Write-Host '安装完成后请重新打开终端，再次运行本脚本确认。' -ForegroundColor Cyan
}

Write-Host ''
Write-Host '下一步（仓库根执行）：' -ForegroundColor Cyan
Write-Host '  pwsh project/scripts/sync.ps1        # 起数据库 -> 构建镜像 -> 显式迁移 -> 起全栈'
Write-Host '  验收标准见 readme/02-部署运行步骤.md 第 4 节。'

if ($criticalMissing.Count -gt 0 -or $composeState -eq '缺失') {
    exit 1
}
exit 0
