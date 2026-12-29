@echo off
chcp 65001 >nul
title Zhouzhou - Diagnose
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0diagnose.ps1"
echo.
pause
