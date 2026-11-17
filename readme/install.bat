@echo off
REM 编码：ANSI/GBK（中文 Windows 批处理解析兼容；请勿保存为 UTF-8）
setlocal EnableExtensions EnableDelayedExpansion
REM ============================================================
REM 升学猫 UpCat 一键安装脚本（Windows 批处理入口）
REM 用法：
REM   install.bat              Docker 模式一键安装（双击即此模式）
REM   install.bat --native     原生开发模式（转交 install.ps1 执行）
REM   install.bat --install    兼容旧用法（转交 install.ps1 --install）
REM   install.bat --no-prompt  无人值守：所有确认自动「是」
REM   install.bat --help       用法说明
REM 说明：Docker 模式（推荐）自包含——检测 Docker -> 起库 -> 构建镜像 ->
REM   起全栈 -> 等待健康 -> 打开前端 http://localhost；原生开发模式功能
REM   复杂，统一转交 readme\install.ps1（与 readme/install.sh 对等）。
REM ============================================================

for %%I in ("%~dp0..") do set "REPO_ROOT=%%~fI"
set "DEPLOY_DIR=%REPO_ROOT%\project\deploy"
set "LOG_DIR=%REPO_ROOT%\.run\logs"
set "DB_TIMEOUT=60"
set "BE_TIMEOUT=180"
set "FE_TIMEOUT=120"
set "DAEMON_TIMEOUT=60"
set "NO_PROMPT=0"
set "FE_URL=http://localhost"

:parse_args
if "%~1"=="" goto args_done
if /i "%~1"=="--docker" goto arg_docker
if /i "%~1"=="--native" goto delegate
if /i "%~1"=="--install" goto delegate
if /i "%~1"=="--no-prompt" goto arg_noprompt
if /i "%~1"=="--help" goto usage
if /i "%~1"=="-h" goto usage
echo [错误] 未知参数：%~1（--help 查看用法）
exit /b 1

:arg_docker
shift
goto parse_args

:arg_noprompt
set "NO_PROMPT=1"
shift
goto parse_args

:args_done
echo.
echo ==========================================
echo   升学猫 UpCat 一键安装（Docker 模式）
echo ==========================================
echo   ① 启动数据库 -^> ② 构建镜像 -^> ③ 起全栈
echo   迁移与演示数据随后端启动自动执行；首次构建约数分钟。
echo.

REM ===== 检测 Docker 三要素（CLI / compose / daemon）=====
set "D_CLI=0"
set "D_COMPOSE=0"
set "D_DAEMON=0"
where docker >nul 2>nul
if errorlevel 1 goto docker_missing
set "D_CLI=1"
docker compose version >nul 2>nul
if errorlevel 1 goto compose_missing
set "D_COMPOSE=1"
docker version --format "{{.Server.Version}}" >nul 2>nul
if not errorlevel 1 set "D_DAEMON=1"
if "!D_DAEMON!"=="1" goto docker_ready

echo [警告] Docker daemon 未连通：请启动 Docker Desktop。
if "!NO_PROMPT!"=="1" (
    echo [错误] 无人值守模式下无法启动 Docker Desktop，请手动启动后重试。
    exit /b 1
)
echo   等待 Docker daemon 就绪（上限 %DAEMON_TIMEOUT% 秒）...
set /a _w=0
:wait_daemon
docker version --format "{{.Server.Version}}" >nul 2>nul
if not errorlevel 1 set "D_DAEMON=1"
if "!D_DAEMON!"=="1" goto docker_ready
set /a _w+=3
if !_w! geq %DAEMON_TIMEOUT% goto daemon_timeout
ping -n 4 127.0.0.1 >nul
goto wait_daemon

:docker_missing
echo [错误] 未检测到 docker CLI。
echo   请安装 Docker Desktop for Windows：https://www.docker.com/products/docker-desktop/
where winget >nul 2>nul
if not errorlevel 1 echo   亦可执行：winget install -e --id Docker.DockerDesktop
echo   安装并启动 Docker Desktop 后重新运行本脚本；或改用原生模式：install.bat --native
exit /b 1

:compose_missing
echo [错误] docker compose 插件缺失（Docker 模式需要 CLI + compose 插件 + daemon）。
echo   请更新/修复 Docker Desktop（含 compose 插件）后重试：https://www.docker.com/products/docker-desktop/
echo   或改用原生模式：install.bat --native
exit /b 1

:daemon_timeout
echo [错误] Docker daemon %DAEMON_TIMEOUT% 秒内未就绪，请启动 Docker Desktop 后重试。
exit /b 1

:docker_ready
echo [OK] Docker 已就绪（CLI + compose + daemon）。

REM ===== 生成 .env（已存在不覆盖）=====
if exist "%DEPLOY_DIR%\.env" (
    echo   project\deploy\.env 已存在，跳过生成（不覆盖）。
) else (
    copy /y "%DEPLOY_DIR%\.env.example" "%DEPLOY_DIR%\.env" >nul
    echo [OK] 已生成 project\deploy\.env（AI 密钥可稍后填写；未配置时 AI 对话降级为提示，不影响其他功能）
)

REM ===== compose 能力探测（include 失败则多文件叠加）=====
set "COMPOSE_DIR=%DEPLOY_DIR%"
set "COMPOSE_PREFIX="
pushd "%DEPLOY_DIR%"
docker compose config --quiet >nul 2>nul
if errorlevel 1 (
    set "COMPOSE_DIR=%REPO_ROOT%"
    set "COMPOSE_PREFIX=-f project/backend/database/compose.yaml -f project/deploy/compose.yaml"
    echo [警告] Compose 不支持 include 或配置解析失败，已切换兼容方式执行（多文件叠加）。
) else (
    echo   Compose 配置校验通过（include 方式）。
)
popd

REM ===== ① 起数据库 =====
echo   ① 启动数据库：docker compose up -d db
pushd "!COMPOSE_DIR!"
docker compose !COMPOSE_PREFIX! up -d db
set "RC=!ERRORLEVEL!"
popd
if not "!RC!"=="0" goto compose_fail
echo   等待数据库容器 healthy（上限 %DB_TIMEOUT% 秒）...
set /a _w=0
:wait_db
set "_h="
for /f "delims=" %%H in ('docker inspect --format "{{.State.Health.Status}}" upcat-db 2^>nul') do set "_h=%%H"
if "!_h!"=="healthy" goto db_ready
set /a _w+=3
if !_w! geq %DB_TIMEOUT% goto db_timeout
ping -n 4 127.0.0.1 >nul
goto wait_db

:db_timeout
echo [错误] 数据库容器 %DB_TIMEOUT% 秒内未达 healthy；请查看：docker logs upcat-db
exit /b 1

:db_ready
echo [OK] 数据库已就绪（127.0.0.1:15432）。

REM ===== ② 构建镜像 =====
echo   ② 构建全部镜像：docker compose build
pushd "!COMPOSE_DIR!"
docker compose !COMPOSE_PREFIX! build
set "RC=!ERRORLEVEL!"
popd
if not "!RC!"=="0" goto compose_fail

REM ===== ③ 起全栈 =====
echo   ③ 启动全栈：docker compose up -d
pushd "!COMPOSE_DIR!"
docker compose !COMPOSE_PREFIX! up -d
set "RC=!ERRORLEVEL!"
popd
if not "!RC!"=="0" goto compose_fail
echo [OK] 全栈已启动（迁移与演示数据随后端启动自动执行）。

REM ===== 等待全栈健康 =====
echo   等待 backend 容器 healthy（上限 %BE_TIMEOUT% 秒，healthcheck 含 start_period 30 秒）...
set /a _w=0
:wait_be
set "_h="
for /f "delims=" %%H in ('docker inspect --format "{{.State.Health.Status}}" upcat-backend 2^>nul') do set "_h=%%H"
if "!_h!"=="healthy" goto be_ready
set /a _w+=5
if !_w! geq %BE_TIMEOUT% goto be_timeout
ping -n 6 127.0.0.1 >nul
goto wait_be

:be_timeout
echo [错误] backend 容器 %BE_TIMEOUT% 秒内未达 healthy。
docker logs upcat-backend 2>&1 | findstr /c:"数据库迁移失败" >nul
if not errorlevel 1 echo [错误] 检测到迁移失败日志：排障见 readme\部署运行步骤说明.md §4.4 与 project\deploy\README.md「数据库迁移排障」。
echo   查看日志：docker logs upcat-backend ｜ docker compose logs
exit /b 1

:be_ready
echo [OK] backend 容器已 healthy。

REM ===== 前端 URL（.env 可覆盖端口）=====
set "FE_PORT="
for /f "tokens=1,* delims==" %%A in ('findstr /b "FRONTEND_PORT=" "%DEPLOY_DIR%\.env" 2^>nul') do set "FE_PORT=%%B"
if defined FE_PORT if not "!FE_PORT!"=="80" set "FE_URL=http://localhost:!FE_PORT!"
echo   等待前端入口可达（上限 %FE_TIMEOUT% 秒）：!FE_URL!
set /a _w=0
:wait_fe
set "CODE="
where curl >nul 2>nul
if errorlevel 1 goto fe_probe_ps
for /f %%C in ('curl -s -o nul -w "%%{http_code}" "!FE_URL!" 2^>nul') do set "CODE=%%C"
goto fe_probe_done
:fe_probe_ps
for /f %%C in ('powershell -NoProfile -Command "try { (Invoke-WebRequest -Uri '!FE_URL!' -UseBasicParsing -TimeoutSec 3).StatusCode } catch { 0 }" 2^>nul') do set "CODE=%%C"
:fe_probe_done
if "!CODE!"=="200" goto fe_ready
set /a _w+=3
if !_w! geq %FE_TIMEOUT% goto fe_timeout
ping -n 4 127.0.0.1 >nul
goto wait_fe

:fe_timeout
echo [错误] 前端 %FE_TIMEOUT% 秒内未就绪；请查看：docker logs upcat-frontend
exit /b 1

:fe_ready
echo [OK] 前端已就绪。
echo.
echo   演示账号（口令均为 abc123456，登录需输入图形验证码）：
echo     student / teacher / admin
echo   前端入口：!FE_URL! ｜ 后端：http://localhost:8080 ｜ 数据库：localhost:15432
echo.
start "" "!FE_URL!"
echo [OK] 已尝试打开浏览器：!FE_URL!（若未弹出请手动访问）
exit /b 0

:compose_fail
echo [错误] compose 执行失败（退出码 !RC!），已保留现场。
echo   排障指引：readme\部署运行步骤说明.md §4 ｜ 密钥链路自检：bash project/deploy/scripts/doctor.sh
exit /b 1

:delegate
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" %*
exit /b %ERRORLEVEL%

:usage
echo 升学猫 UpCat 一键安装脚本（Windows 批处理入口）
echo.
echo 用法：
echo   install.bat              Docker 模式一键安装（双击即此模式）
echo   install.bat --native     原生开发模式（转交 install.ps1 执行）
echo   install.bat --install    兼容旧用法（转交 install.ps1 --install）
echo   install.bat --no-prompt  无人值守：所有确认自动「是」
echo   install.bat --help       用法说明
echo.
echo 说明：
echo   Docker 模式（推荐）：检测 Docker -^> 起库 -^> 构建镜像 -^> 起全栈 -^> 等健康 -^> 打开前端。
echo   原生开发模式：转交 readme\install.ps1（与 readme\install.sh 功能对等）。
echo   完整文档：readme\部署运行步骤说明.md
exit /b 0
