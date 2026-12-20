@echo off
rem Start Goddess, Bishop and GameServer, each in its own window. Double-click to run.
rem Close the three "JX ..." windows to stop the servers.
rem   JX_RELEASE=1                 run the --release build
rem   JX_GODDESS_DIR=data/roledb   account and character storage
rem   JX_GODDESS_PORT=5001         Goddess (RoleDB) port
rem   JX_BISHOP_CLIENT_PORT=5622   Bishop port for client login
rem   JX_BISHOP_GS_PORT=5632       Bishop port for the GameServer link
rem   JX_GS_PORT=6666              GameServer port
rem   JX_GS_TIMEOUT=180            seconds to wait for the GameServer to open its port
rem   JX_PUBLIC_HOST=127.0.0.1     address of the GameServer that Bishop gives to clients
rem   JX_ADMIN_CARD_ACCOUNTS=gm    accounts that get the admin card, comma separated
setlocal EnableExtensions
title JX Online - Server Launcher
cd /d "%~dp0"

if not defined JX_GODDESS_DIR set "JX_GODDESS_DIR=data/roledb"
if not defined JX_GODDESS_PORT set "JX_GODDESS_PORT=5001"
if not defined JX_BISHOP_CLIENT_PORT set "JX_BISHOP_CLIENT_PORT=5622"
if not defined JX_BISHOP_GS_PORT set "JX_BISHOP_GS_PORT=5632"
if not defined JX_SERVER_DATA set "JX_SERVER_DATA=data/server"
if not defined JX_GS_PORT set "JX_GS_PORT=6666"
if not defined JX_GS_TIMEOUT set "JX_GS_TIMEOUT=180"
if not defined JX_PUBLIC_HOST set "JX_PUBLIC_HOST=127.0.0.1"

set "PROFILE=debug"
if "%JX_RELEASE%"=="1" set "PROFILE=release"
set "BIN=%~dp0target\%PROFILE%"

call :need_exe goddess || goto fail
call :need_exe bishop || goto fail
call :need_exe gameserver || goto fail

set "BUSY="
for /f "usebackq delims=" %%p in (`powershell -NoProfile -Command "(Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue | Where-Object { $_.LocalPort -in %JX_GODDESS_PORT%,%JX_BISHOP_CLIENT_PORT%,%JX_BISHOP_GS_PORT%,%JX_GS_PORT% } | Select-Object -ExpandProperty LocalPort -Unique) -join ' '"`) do set "BUSY=%%p"
if not defined BUSY goto ports_free
echo [LOI] Cong dang duoc su dung: %BUSY%
echo       Server co the dang chay roi. Hay dong cac cua so "JX Goddess", "JX Bishop",
echo       "JX GameServer" truoc, hoac doi cong bang bien moi truong.
goto fail
:ports_free

rem gameserver loads lua54.dll from its own directory, or from JX_LUA_LIB.
if exist "%BIN%\lua54.dll" goto lua_ok
if defined JX_LUA_LIB goto lua_ok
if not exist "%~dp0.run\lua54.dll" goto lua_missing
set "JX_LUA_LIB=%~dp0.run\lua54.dll"
goto lua_ok
:lua_missing
echo [CANH BAO] Khong tim thay lua54.dll. GameServer se khong chay duoc script Lua.
echo            Xem muc Windows trong README.md.
:lua_ok

rem The three services share one secret for their internal links.
if defined JX_INTERNAL_TOKEN goto token_ok
for /f "usebackq delims=" %%t in (`powershell -NoProfile -Command "$b = New-Object byte[] 16; [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b); -join ($b | ForEach-Object { $_.ToString('x2') })"`) do set "JX_INTERNAL_TOKEN=%%t"
:token_ok

if defined JX_ADMIN_CARD_ACCOUNTS goto admin_ok
if exist ".run\admin-card-accounts" set /p JX_ADMIN_CARD_ACCOUNTS=<".run\admin-card-accounts"
:admin_ok

echo ==^> [1/3] Khoi dong Goddess (RoleDB) tren cong %JX_GODDESS_PORT%...
start "JX Goddess" /min cmd /k ""%BIN%\goddess.exe" "%JX_GODDESS_DIR%" %JX_GODDESS_PORT%"
call :wait_port %JX_GODDESS_PORT% 30 goddess "JX Goddess" || goto fail

echo ==^> [2/3] Khoi dong Bishop (Gateway) tren cong client:%JX_BISHOP_CLIENT_PORT% / gs:%JX_BISHOP_GS_PORT%...
start "JX Bishop" /min cmd /k ""%BIN%\bishop.exe" %JX_BISHOP_CLIENT_PORT% %JX_BISHOP_GS_PORT% 127.0.0.1:%JX_GODDESS_PORT%"
call :wait_port %JX_BISHOP_GS_PORT% 30 bishop "JX Bishop" || goto fail
call :wait_port %JX_BISHOP_CLIENT_PORT% 30 bishop "JX Bishop" || goto fail

echo ==^> [3/3] Khoi dong GameServer tren cong %JX_GS_PORT% (dang nap ban do, khoang 1 phut)...
start "JX GameServer" /min cmd /k ""%BIN%\gameserver.exe" "%JX_SERVER_DATA%" %JX_GS_PORT% 127.0.0.1:%JX_GODDESS_PORT% 127.0.0.1:%JX_BISHOP_GS_PORT%"
call :wait_port %JX_GS_PORT% %JX_GS_TIMEOUT% gameserver "JX GameServer" || goto fail

if not defined JX_ADMIN_CARD_ACCOUNTS set "JX_ADMIN_CARD_ACCOUNTS=chua bat"
echo.
echo ==========================================================
echo   JX Online Rust da san sang!
echo     - Goddess    : 127.0.0.1:%JX_GODDESS_PORT%
echo     - Bishop     : 127.0.0.1:%JX_BISHOP_CLIENT_PORT% (client) / %JX_BISHOP_GS_PORT% (gs)
echo     - GameServer : %JX_PUBLIC_HOST%:%JX_GS_PORT%
echo     - The Admin  : %JX_ADMIN_CARD_ACCOUNTS%
echo ==========================================================
echo   Moi server chay trong mot cua so rieng dang thu nho duoi thanh taskbar.
echo   De dung server: dong 3 cua so "JX GameServer", "JX Bishop", "JX Goddess".
echo   Chay client  : cargo run -p client
echo.
pause
exit /b 0

:need_exe
if exist "%BIN%\%~1.exe" exit /b 0
echo [LOI] Chua co %BIN%\%~1.exe. Hay chay build.cmd truoc.
exit /b 1

rem :wait_port <port> <timeout seconds> <exe name> <window title>
rem Waits until the port is listening. Fails early when the server process is gone.
:wait_port
powershell -NoProfile -Command "$exe = '%BIN%\%~3.exe'; $end = (Get-Date).AddSeconds(%~2); Start-Sleep -Milliseconds 500; while ((Get-Date) -lt $end) { if (Get-NetTCPConnection -LocalPort %~1 -State Listen -ErrorAction SilentlyContinue) { exit 0 }; if (-not (Get-Process '%~3' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe })) { exit 2 }; Start-Sleep -Milliseconds 300 }; exit 1"
if not errorlevel 1 exit /b 0
if errorlevel 2 goto wait_port_exited
echo [LOI] Qua %~2 giay ma %~3 chua mo cong %~1. Xem cua so %4.
echo       Hay dong cac cua so "JX ..." con mo truoc khi chay lai.
exit /b 1
:wait_port_exited
echo [LOI] %~3 da thoat truoc khi mo cong %~1. Xem loi trong cua so %4.
echo       Hay dong cac cua so "JX ..." con mo truoc khi chay lai.
exit /b 1

:fail
echo.
echo [LOI] Khong khoi dong duoc cum server.
pause
exit /b 1
