@echo off
setlocal
rem Finds the Selah installer beside this file and starts it without the
rem warning Windows shows for downloaded programs. Anything typed after the
rem name of this file is passed on to the installer.
echo Selah - Windows installer helper
echo ================================
echo.

pushd "%~dp0"
set "INSTALLER="
rem Newest first, in case an older version is still in the folder.
for /f "delims=" %%F in ('dir /b /a-d /o-d "Selah_*setup*.exe" 2^>nul') do (
    if not defined INSTALLER set "INSTALLER=%%F"
)

if not defined INSTALLER (
    echo Could not find the Selah installer in this folder.
    echo Its name starts with Selah_ and ends with setup.exe.
    echo Put it in the same folder as this file and try again.
    if "%~1"=="" pause
    exit /b 1
)

echo Found: %INSTALLER%
echo Removing the "downloaded from the internet" mark...
powershell -NoProfile -Command "Unblock-File -LiteralPath $env:INSTALLER"

echo Starting the installer...
"%CD%\%INSTALLER%" %*
if errorlevel 1 (
    echo The installer did not finish.
    if "%~1"=="" pause
    exit /b 1
)

echo.
echo Done. Selah is in your Start menu.
if "%~1"=="" pause
exit /b 0
