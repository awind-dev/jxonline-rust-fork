@echo off
rem Start the game client. Double-click to run. Start the servers first (start-server.cmd).
rem   JX_RELEASE=1                 run the --release build
rem   JX_CLIENT_DATA=data/client   client data directory
rem   JX_BISHOP_CLIENT_PORT=5622   Bishop port on this machine
rem   JX_SERVER_ADDR=host:port     Bishop address, when the servers run on another machine
setlocal EnableExtensions
title JX Online - Client
cd /d "%~dp0"

if not defined JX_CLIENT_DATA set "JX_CLIENT_DATA=data/client"
if not defined JX_BISHOP_CLIENT_PORT set "JX_BISHOP_CLIENT_PORT=5622"

set "PROFILE=debug"
if "%JX_RELEASE%"=="1" set "PROFILE=release"
set "BIN=%~dp0target\%PROFILE%"

if exist "%BIN%\client.exe" goto have_exe
echo [LOI] Chua co %BIN%\client.exe. Hay chay build-client.cmd truoc.
goto fail
:have_exe

rem The client loads lua54.dll from its own directory, or from JX_LUA_LIB.
if exist "%BIN%\lua54.dll" goto lua_ok
if defined JX_LUA_LIB goto lua_ok
if not exist "%~dp0.run\lua54.dll" goto lua_ok
set "JX_LUA_LIB=%~dp0.run\lua54.dll"
:lua_ok

if defined JX_SERVER_ADDR goto run
set "JX_SERVER_ADDR=127.0.0.1:%JX_BISHOP_CLIENT_PORT%"
powershell -NoProfile -Command "if (Get-NetTCPConnection -LocalPort %JX_BISHOP_CLIENT_PORT% -State Listen -ErrorAction SilentlyContinue) { exit 0 } else { exit 1 }"
if not errorlevel 1 goto run
echo [CANH BAO] Chua thay server tren cong %JX_BISHOP_CLIENT_PORT%. Hay chay start-server.cmd truoc,
echo            neu khong client se khong dang nhap duoc.
echo.

:run
echo ==^> Dang mo client toi %JX_SERVER_ADDR%...
"%BIN%\client.exe" "%JX_CLIENT_DATA%" %JX_SERVER_ADDR%
if not errorlevel 1 exit /b 0
echo.
echo [LOI] Client da thoat voi loi. Xem thong bao phia tren.

:fail
pause
exit /b 1
