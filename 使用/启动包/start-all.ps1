# 舟粥电台 · 继续开播（服务 + 热键 + 托盘 + 弹幕源 + 控制台；OBS/直播伴侣自行启动）
. (Join-Path $PSScriptRoot '_common.ps1')
Start-Log '继续开播'
Write-Host '=== 舟粥电台 · 继续开播 ===' -ForegroundColor Magenta
if (-not (Test-NodeOk)) { Say '依赖' '未找到 Node.js，开始自动安装…'; & (Join-Path $PSScriptRoot 'install-deps.ps1') -NoPause }
if (-not (Test-NodeOk)) { Say '依赖' ('✗ Node.js 仍不可用，请手动安装 https://nodejs.org/zh-cn（详见 ' + $Script:LogFile + '）'); exit 1 }
if (-not (Test-Path (Join-Path $Tools 'dyhub\dist\index.js'))) { Say '依赖' '✗ 未找到 弹幕源 DyHub（使用\tools\dyhub），请确认文件夹完整'; exit 1 }
if (-not (Test-Path $SettingsPath)) { Copy-Item (Join-Path $Use 'server\data\settings.default.json') $SettingsPath }
if (-not (Get-Room)) { Say '首次' '还没配置直播间，先打开「第一次开播」向导…'; & (Join-Path $PSScriptRoot 'setup.ps1') -NoPause }
$Room = Get-Room

# 1) 服务
if (-not (Test-Port 8787)) {
  Start-ProcessLogged $Node @('server\server.mjs') $Use 'server'
  if (Wait-Port 8787 15) { Say '服务' '✓ 已启动  http://127.0.0.1:8787' } else { Say '服务' ('✗ 启动失败，看 ' + (Join-Path $Logs ('server-' + (Get-Date -Format 'yyyyMMdd') + '.log'))) }
} else { Say '服务' '✓ 已在运行' }

# 2) 热键 + 托盘（需管理员；关掉控制台窗口后可从右下角托盘重开）
if (-not (Test-AhkOk)) { Say '依赖' '未找到 AutoHotkey v2，开始自动安装…'; & (Join-Path $PSScriptRoot 'install-deps.ps1') -NoPause }
if (Test-AhkOk) {
  $ahkProcs = @(Get-CimInstance Win32_Process -Filter "Name='AutoHotkey64.exe'" -ErrorAction SilentlyContinue)
  if (-not ($ahkProcs | Where-Object { $_.CommandLine -match 'baishou' })) { Start-Process -FilePath $Ahk -ArgumentList ('"{0}"' -f (Join-Path $Use 'hotkeys\baishou.ahk')) -WorkingDirectory $Use }
  if (-not ($ahkProcs | Where-Object { $_.CommandLine -match 'tray.ahk' })) { Start-Process -FilePath $Ahk -ArgumentList ('"{0}"' -f (Join-Path $Use 'hotkeys\tray.ahk')) -WorkingDirectory $Use }
  Start-Sleep -Seconds 1
  $ahkProcs = @(Get-CimInstance Win32_Process -Filter "Name='AutoHotkey64.exe'" -ErrorAction SilentlyContinue)
  $keysOn = [bool]($ahkProcs | Where-Object { $_.CommandLine -match 'baishou' })
  $trayOn = [bool]($ahkProcs | Where-Object { $_.CommandLine -match 'tray.ahk' })
  if ($keysOn -and $trayOn) { Say '热键' '✓ F1–F7 已就绪（全局）；托盘图标已常驻（关掉控制台后右下角右键可重开）' }
  elseif ($keysOn) { Say '热键' '⚠ 热键已就绪，但托盘未启动（重新运行本脚本可恢复）' }
  elseif ($trayOn) { Say '热键' '⚠ 托盘已启动，但热键未启动（重新运行本脚本可恢复）' }
  else { Say '热键' '✗ 未能启动 AutoHotkey' }
} else { Say '热键' '✗ AutoHotkey v2 不可用（热键与托盘都需要它）' }

# 3) 弹幕源 DyHub → 连房间 → 注册 Webhook
if (-not (Test-Port 8757)) {
  $env:DYHUB_HOST = '127.0.0.1'; $env:DYHUB_COLLECTOR = 'lightweight'   # 纯代码直连 wss：连接快；浏览器内核在本机被风控（2026-12-28 实测 30s 建链超时）
  Start-ProcessLogged $Node @('dist\index.js') (Join-Path $Tools 'dyhub') 'dyhub'
  if (Wait-Port 8757 25) { Say '弹幕源' '✓ DyHub 已启动 :8757' } else { Say '弹幕源' ('✗ DyHub 启动失败，看 ' + (Join-Path $Logs ('dyhub-' + (Get-Date -Format 'yyyyMMdd') + '.log'))) }
} else { Say '弹幕源' '✓ DyHub 已在运行' }
if ((Test-Port 8757) -and $Room) {
  try {
    & $Node (Join-Path $Tools 'dyhub-connect.mjs') $Room 2>$null | Out-Null
    & $Node (Join-Path $Tools 'e2e-danmaku.mjs') register 2>$null | Out-Null
    $accts = Invoke-RestMethod 'http://127.0.0.1:8757/api/accounts' -TimeoutSec 5; $list = @($accts); if ($accts.accounts) { $list = @($accts.accounts) }
    $loggedIn = @($list | Where-Object { $_.hasLogin -or $_.hasCookie }).Count -gt 0
    if ($loggedIn) { Say '弹幕源' ('✓ 已连接房间 ' + $Room + '（已登录账号），Webhook 已注册；开播后约 30–60 秒进入 live') }
    else { Say '弹幕源' ('✓ 已连接房间 ' + $Room + '（游客态），Webhook 已注册；受限直播间需扫码：运行「① 第一次开播」') }
  } catch { Say '弹幕源' ('⚠ 连接/注册失败：' + $_.Exception.Message) }
} elseif (-not $Room) { Say '弹幕源' '⚠ 未配置直播间 ID，跳过连接' }

# 4) 控制台（Edge 应用窗口；关了可从托盘重开）
$bx=10; $by=480; $bw=570; $bh=900   # 默认小窗；优先使用上次关闭时窗口记下的尺寸（window.txt）
try {
  $wt = Get-Content -Raw -Encoding UTF8 (Join-Path $Use 'hotkeys\window.txt') -ErrorAction SilentlyContinue
  if ($wt) {
    $wp = $wt.Trim().Split(',')
    if ($wp.Count -ge 4) {
      $tx=[int]$wp[0]; $ty=[int]$wp[1]; $tw=[int]$wp[2]; $th=[int]$wp[3]
      if ($tw -ge 400 -and $tw -le 1000 -and $th -ge 400 -and $th -le 1100 -and $tx -gt -5000 -and $tx -lt 8000 -and $ty -gt -5000 -and $ty -lt 3000) { $bx=$tx; $by=$ty; $bw=$tw; $bh=$th }
    }
  }
} catch {}
if (Test-EdgeOk) {
  Start-Process -FilePath $Edge -ArgumentList ('--app=http://127.0.0.1:8787/dock/index.html?v=' + [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()), ('--window-size=' + $bw + ',' + $bh), ('--window-position=' + $bx + ',' + $by)
  Start-Sleep -Milliseconds 1200
  $fitted = 0; try { $fitted = Resize-ConsoleWindow } catch {}
  if ($fitted -gt 0) { Say '控制台' ('✓ 已打开（舟粥电台 · 控制台） ' + $bw + '×' + $bh + ' @' + $bx + ',' + $by) } else { Say '控制台' '✓ 已打开（舟粥电台 · 控制台；窗口大小请用右下角托盘重开）' }
} else { Say '控制台' '✗ 未找到 Edge，请打开 http://127.0.0.1:8787/dock' }

# 5) OBS（可选）
if (Get-Process obs64 -ErrorAction SilentlyContinue) {
  $cfg = Join-Path $env:APPDATA 'obs-studio\plugin_config\obs-websocket\config.json'; $wsOk = $false
  if (Test-Path $cfg) { try { $c = Get-Content -Raw -Encoding UTF8 $cfg | ConvertFrom-Json; $wsOk = ($c.server_enabled -eq $true) -and ($c.auth_required -ne $true); if ($c.server_port) { $env:OBS_WS_PORT = "$($c.server_port)" } } catch {} }
  if ($wsOk) {
    & $Node (Join-Path $Tools 'obs-ws.mjs') add-overlay 2>$null | Out-Null
    & $Node (Join-Path $Tools 'obs-ws.mjs') refresh 舟粥电台叠层 2>$null | Out-Null
    $vc = (& $Node (Join-Path $Tools 'obs-ws.mjs') vcam 2>&1) -join ''
    if ($vc -notmatch '"outputActive":\s*true') { & $Node (Join-Path $Tools 'obs-ws.mjs') vcam start 2>$null | Out-Null }
    Say 'OBS' '✓ 「舟粥电台叠层」源已就位（只加这一个源，不动你的其它来源与设置），虚拟摄像头已启动'
  } else { Say 'OBS' 'OBS 在运行但未开本机控制接口：工具 → WebSocket 服务器设置 → 启用、不设密码；之后双击「一键配置OBS.cmd」' }
} else { Say 'OBS' '未运行（跳过）。启动 OBS 后双击「一键配置OBS.cmd」' }

# 6) 汇总
Start-Sleep -Seconds 3
try { $h = Invoke-RestMethod 'http://127.0.0.1:8787/health' -TimeoutSec 5; $sum = ('服务 {0} · DyHub {1} · 房间状态 {2} · 叠层/控制台连接数 {3}' -f $(if ($h.ok) {'✓'} else {'✗'}), $(if ($h.dyhub.reachable) {'✓'} else {'✗'}), $h.dyhub.status, $h.clients); Say '汇总' $sum } catch { Say '汇总' '服务健康检查失败' }
Write-Host ''
Write-Host '开播流程：① 启动直播伴侣  ② 启动 OBS → 双击「一键配置OBS.cmd」  ③ 直播伴侣：删旧「窗口」素材 → 摄像头选 OBS Virtual Camera → 切竖屏 → 画质 1080×1920 / 10000 / 60 / 硬编  ④ 开播（重设直播间可见范围）' -ForegroundColor Yellow
Write-Host ('日志：' + $Script:LogFile) -ForegroundColor DarkGray