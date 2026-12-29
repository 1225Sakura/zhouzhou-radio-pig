# 舟粥电台 · 导出诊断包：日志 + 脱敏配置 + 环境信息 → zip（给开发者定位 bug 用）
. (Join-Path $PSScriptRoot '_common.ps1')
Start-Log '诊断'
Write-Host '=== 舟粥电台 · 导出诊断包 ===' -ForegroundColor Magenta
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$stage = Join-Path $env:TEMP ('zz-diag-' + $stamp)
$zip = Join-Path $Use ('诊断包-' + $stamp + '.zip')
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force $stage | Out-Null
# 日志
if (Test-Path $Logs) { Copy-Item $Logs (Join-Path $stage '日志') -Recurse }
# 配置（脱敏）
$cfg = Join-Path $stage '配置'; New-Item -ItemType Directory -Force $cfg | Out-Null
try { $s = Get-Content -Raw -Encoding UTF8 $SettingsPath | ConvertFrom-Json; if ($s.dyhubSecret) { $s.dyhubSecret = '<redacted>' }; [IO.File]::WriteAllText((Join-Path $cfg 'settings.json'), ($s | ConvertTo-Json -Depth 12), (New-Object Text.UTF8Encoding $false)) } catch {}
try { Copy-Item (Join-Path $Use 'server\data\library.json') (Join-Path $cfg 'library.json') } catch {}
# 事件日志（最近一场）
$sess = Join-Path $Use 'server\data\sessions'; if (Test-Path $sess) { Get-ChildItem $sess -File | Sort-Object LastWriteTime -Descending | Select-Object -First 3 | ForEach-Object { Copy-Item $_.FullName (Join-Path $cfg $_.Name) } }
# 环境信息
$info = @()
$info += '时间: ' + (Get-Date -Format 'yyyy-MM-dd HH:mm:ss')
$info += 'OS: ' + ((Get-CimInstance Win32_OperatingSystem).Caption + ' ' + (Get-CimInstance Win32_OperatingSystem).Version)
$info += 'Node: ' + $(if (Test-NodeOk) { (& node -v) } else { 'missing' })
$info += 'AutoHotkey: ' + $(if (Test-AhkOk) { (Get-Item $Ahk).VersionInfo.ProductVersion } else { 'missing' })
$info += 'Edge: ' + $(if (Test-EdgeOk) { (Get-Item $Edge).VersionInfo.ProductVersion } else { 'missing' })
$info += 'OBS: ' + $(if (Get-Process obs64 -ErrorAction SilentlyContinue) { 'running' } else { 'not running' })
$info += 'Ports: 8787=' + (Test-Port 8787) + ' 8757=' + (Test-Port 8757)
try { $info += 'Health: ' + ((Invoke-RestMethod 'http://127.0.0.1:8787/health' -TimeoutSec 5) | ConvertTo-Json -Depth 4 -Compress) } catch { $info += 'Health: unreachable' }
try { $info += 'DyHub rooms: ' + ((Invoke-RestMethod 'http://127.0.0.1:8757/api/rooms' -TimeoutSec 5) | ConvertTo-Json -Depth 4 -Compress) } catch { $info += 'DyHub rooms: unreachable' }
$ws = Join-Path $env:APPDATA 'obs-studio\plugin_config\obs-websocket\config.json'; if (Test-Path $ws) { $info += 'OBS websocket config: ' + (Get-Content -Raw $ws) }
$info += 'Processes: ' + ((Get-Process node, AutoHotkey64, msedge, obs64 -ErrorAction SilentlyContinue | Group-Object Name | ForEach-Object { $_.Name + '=' + $_.Count }) -join ', ')
[IO.File]::WriteAllLines((Join-Path $stage '环境信息.txt'), $info, (New-Object Text.UTF8Encoding $false))
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
Remove-Item $stage -Recurse -Force
Say '诊断包' ('✓ ' + $zip + '  (' + [math]::Round((Get-Item $zip).Length / 1KB) + ' KB，已脱敏；发给开发者即可)')
Start-Process explorer.exe -ArgumentList ('/select,"' + $zip + '"')
