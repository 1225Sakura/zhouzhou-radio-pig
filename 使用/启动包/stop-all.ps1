# 舟粥电台 · 一键停止：服务优雅退出 → 热键/托盘 → DyHub → 控制台窗口
. (Join-Path $PSScriptRoot '_common.ps1')
Start-Log '停止'
Write-Host '=== 舟粥电台 · 一键停止 ===' -ForegroundColor Magenta
try { Invoke-RestMethod -Method Post 'http://127.0.0.1:8787/shutdown' -TimeoutSec 3 | Out-Null; Say '服务' '✓ 已优雅退出（本场已保存）' } catch { Say '服务' '未在运行' }
Start-Sleep -Milliseconds 800
Get-Process AutoHotkey64 -ErrorAction SilentlyContinue | ForEach-Object { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue }
Start-Sleep -Seconds 1
Say '热键' $(if (Get-Process AutoHotkey64 -ErrorAction SilentlyContinue) { '✗ 未能停止' } else { '✓ 热键与托盘已停止' })
$lines = netstat -ano | Select-String '127.0.0.1:8757\s.*LISTENING'
$pids = @($lines | ForEach-Object { [int](($_.Line -split '\s+') | Where-Object { $_ } | Select-Object -Last 1) } | Select-Object -Unique)
foreach ($id in $pids) { $proc = Get-CimInstance Win32_Process -Filter "ProcessId=$id" -ErrorAction SilentlyContinue; if ($proc -and $proc.CommandLine -match 'node') { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue; Say '弹幕源' ('✓ 已停止 (pid ' + $id + ')') } }
if (-not $pids.Count) { Say '弹幕源' '未在运行' }
Say '控制台' ('✓ 已关闭 ' + (Close-ConsoleWindows) + ' 个窗口')
Write-Host ''
Write-Host '已全部停止。日志在 使用\日志\ 。下次双击「② 继续开播.cmd」。' -ForegroundColor Yellow
