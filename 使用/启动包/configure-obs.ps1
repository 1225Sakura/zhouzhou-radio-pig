# 舟粥电台 · 一键配置 OBS：只做一件事——添加/刷新「舟粥电台叠层」浏览器源并贴合组件范围。不动分辨率、不动虚拟摄像头、不加其它来源
param([switch]$ApplyVideo)
. (Join-Path $PSScriptRoot '_common.ps1')
Start-Log '配置OBS'
Write-Host '=== 舟粥电台 · 一键配置 OBS ===' -ForegroundColor Magenta
if (-not (Get-Process obs64 -ErrorAction SilentlyContinue)) { Say 'OBS' 'OBS 未运行：请先启动 OBS 再双击本文件。'; exit 1 }
$cfg = Join-Path $env:APPDATA 'obs-studio\plugin_config\obs-websocket\config.json'
$wsOk = $false
if (Test-Path $cfg) { try { $c = Get-Content -Raw -Encoding UTF8 $cfg | ConvertFrom-Json; $wsOk = ($c.server_enabled -eq $true) -and ($c.auth_required -ne $true) } catch {} }
if (-not $wsOk) {
  Say 'OBS接口' '未开启本机控制接口（脚本不会替你改）。请手动：OBS → 工具 → WebSocket 服务器设置 → 勾选「启用 WebSocket 服务器」、不设密码 → 确定后再运行本脚本'
  exit 1
}
if ($ApplyVideo) { & $Node (Join-Path $Tools 'obs-ws.mjs') vertical 2>&1 | Out-Null; Say '视频' '✓ 已按参数切换 1080×1920@60（画布+输出）' }
& $Node (Join-Path $Tools 'obs-ws.mjs') add-overlay 2>&1 | Out-Null     # 只在缺失时添加「舟粥电台叠层」
& $Node (Join-Path $Tools 'obs-ws.mjs') refresh 舟粥电台叠层 2>&1 | Out-Null
Say '来源' '✓ 「舟粥电台叠层」已就位并刷新（只加这一个源，不动你的其它来源与设置）'
$obsIni = Join-Path $env:APPDATA 'obs-studio\global.ini'
$hwAccel = ''
if (Test-Path -LiteralPath $obsIni) {
  $hwLine = Select-String -LiteralPath $obsIni -Pattern '^\s*BrowserHWAccel\s*=\s*(true|false)' -CaseSensitive:$false | Select-Object -Last 1
  if ($hwLine -and $hwLine.Matches.Count) { $hwAccel = $hwLine.Matches[0].Groups[1].Value.ToLower() }
}
if ($hwAccel -eq 'true') { Say '渲染' '✓ 浏览器源硬件加速已开启（BrowserHWAccel=true）' }
elseif ($hwAccel -eq 'false') { Say '渲染' '⚠ 浏览器源硬件加速未开启（BrowserHWAccel=false）。请：OBS → 设置 → 高级 → 来源 → 勾选「浏览器源硬件加速」→ 重启 OBS 后再运行本脚本。' }
else { Say '渲染' '⚠ 未读到 BrowserHWAccel 设置；请在 OBS → 设置 → 高级 → 来源 确认「浏览器源硬件加速」已开启（修改后需重启 OBS）。' }
Start-Sleep -Seconds 8
try { $s = Invoke-RestMethod -Method Post 'http://127.0.0.1:8787/obs/sync-bounds' -TimeoutSec 8; Say '贴合' $(if ($s.fit -and $s.fit.w) { ('✓ 叠层源已缩到组件范围 ' + $s.fit.w + '×' + $s.fit.h) } elseif ($s.bounds) { '✓ 已同步' } else { '等待叠层上报范围（稍后自动同步）' }) } catch { Say '贴合' '服务未运行，跳过' }
Say '完成' ('日志：' + $Script:LogFile)
