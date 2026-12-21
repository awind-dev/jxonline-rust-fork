@echo off
rem Build goddess, bishop, gameserver and client. Double-click to run.
rem Pass package names to build only those, for example: build.cmd client
rem   JX_RELEASE=1      build with --release
rem   JX_BUILD_JOBS=4   number of parallel compiler jobs
setlocal EnableExtensions
title JX Online - Build
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
    echo [LOI] Khong tim thay cargo. Hay cai Rust tu https://rustup.rs roi chay lai.
    goto fail
)

if not defined JX_BUILD_JOBS set "JX_BUILD_JOBS=4"
set "PROFILE=debug"
set "CARGO_FLAGS="
if "%JX_RELEASE%"=="1" set "PROFILE=release"
if "%JX_RELEASE%"=="1" set "CARGO_FLAGS=--release"

set "PKG_LIST=%*"
if not defined PKG_LIST set "PKG_LIST=goddess bishop gameserver client"
set "PKG_ARGS="
for %%p in (%PKG_LIST%) do call set "PKG_ARGS=%%PKG_ARGS%% -p %%p"

echo ==^> Dang build ban %PROFILE% bang %JX_BUILD_JOBS% luong: %PKG_LIST%
echo     Lan dau mat khoang 10 phut. Cac lan sau nhanh hon nhieu.
echo.
cargo build %CARGO_FLAGS% -j %JX_BUILD_JOBS%%PKG_ARGS%
if errorlevel 1 goto fail

rem gameserver and client load lua54.dll from the directory of the executable.
if exist "target\%PROFILE%\lua54.dll" goto done
if not exist ".run\lua54.dll" goto lua_missing
copy /y ".run\lua54.dll" "target\%PROFILE%\lua54.dll" >nul
echo ==^> Da chep lua54.dll vao target\%PROFILE%
goto done

:lua_missing
echo.
echo [CANH BAO] Chua co lua54.dll. GameServer se khong chay duoc script Lua.
echo            Xem muc Windows trong README.md de build lua54.dll,
echo            roi dat no vao .run\lua54.dll va chay lai file nay.

:done
echo.
echo ==========================================================
echo   Build xong: target\%PROFILE%
echo   Chay server : start-server.cmd
echo   Chay client : start-client.cmd
echo ==========================================================
pause
exit /b 0

:fail
echo.
echo [LOI] Build that bai. Xem thong bao phia tren.
pause
exit /b 1
