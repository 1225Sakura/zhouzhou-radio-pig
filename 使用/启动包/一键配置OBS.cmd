@echo off
chcp 65001 >nul
title Zhouzhou - OBS
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0configure-obs.ps1"
echo.
pause
