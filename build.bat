@echo off
setlocal EnableDelayedExpansion

set "NO_PAUSE=0"
set "PS_ARGS="

for %%A in (%*) do (
  if /I "%%~A"=="--no-pause" (
    set "NO_PAUSE=1"
  ) else if /I "%%~A"=="-NoPause" (
    set "NO_PAUSE=1"
  ) else (
    set "PS_ARGS=!PS_ARGS! %%A"
  )
)

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\publish.ps1" !PS_ARGS!
set "EXIT_CODE=%ERRORLEVEL%"

if "%NO_PAUSE%"=="0" (
  echo.
  pause
)

exit /b %EXIT_CODE%
