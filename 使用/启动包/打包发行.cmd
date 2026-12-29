@echo off
chcp 65001 >nul
title Zhouzhou - Pack
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0pack.ps1"
echo.
pause
