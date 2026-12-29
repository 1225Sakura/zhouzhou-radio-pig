# 舟粥电台 · 第一次开播：装依赖 → 填直播间/扫码 → 开启 OBS 接口 → 启动
param([switch]$NoPause)
. (Join-Path $PSScriptRoot '_common.ps1')
Write-Host '=== 舟粥电台 · 第一次开播 ===' -ForegroundColor Magenta
& (Join-Path $PSScriptRoot 'install-deps.ps1') -NoPause
# 第一次开播：每次都必须重置原直播间 ID 与抖音登录，再重新填链接 + 扫码
& (Join-Path $PSScriptRoot 'setup.ps1') -Reset -NoPause
& (Join-Path $PSScriptRoot 'start-all.ps1')
if (-not $NoPause) { Write-Host ''; Read-Host '按回车关闭' }
