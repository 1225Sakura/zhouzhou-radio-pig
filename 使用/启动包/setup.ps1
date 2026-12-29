# 舟粥电台 · 首次配置向导：填直播间链接 → 提取房间 ID → DyHub 扫码登录 → 开启 OBS WebSocket 接口
param([string]$RoomId = '', [switch]$SkipLogin, [switch]$Reset, [switch]$NoPause)
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
. (Join-Path $PSScriptRoot '_common.ps1')
Start-Log '首次配置'
$Root = $Use
function Wait-Port($p, $sec) { for ($i = 0; $i -lt $sec * 2; $i++) { if (netstat -ano | Select-String ("127.0.0.1:{0}\s.*LISTENING" -f $p)) { return $true }; Start-Sleep -Milliseconds 500 }; return $false }
Write-Host '=== 舟粥电台 · 首次配置 ===' -ForegroundColor Magenta
if (-not (Test-Path $SettingsPath)) { Copy-Item (Join-Path $Root 'server\data\settings.default.json') $SettingsPath }
$settings = Get-Content -Raw -Encoding UTF8 $SettingsPath | ConvertFrom-Json
if (-not $settings.anchor) { $settings | Add-Member -NotePropertyName anchor -NotePropertyValue ([pscustomobject]@{ name = ''; roomId = ''; uid = ''; note = '' }) }
$oldRoom = [string]$settings.anchor.roomId
if ($Reset) {
  if ($oldRoom) { try { Invoke-RestMethod -Method Post (('http://127.0.0.1:8757/api/rooms/' + $oldRoom + '/disconnect')) -TimeoutSec 3 | Out-Null } catch {} }
  $settings.anchor.roomId = ''
  $settings.anchor.uid = ''
  if ($settings.anchor.PSObject.Properties.Name -contains 'roomIdInternal') { $settings.anchor.roomIdInternal = '' }
  $settings.anchor.name = ''
  [IO.File]::WriteAllText($SettingsPath, ($settings | ConvertTo-Json -Depth 12), (New-Object Text.UTF8Encoding $false))
  try { $sync = @{ anchor = $settings.anchor } | ConvertTo-Json -Depth 8; Invoke-RestMethod -Method Post 'http://127.0.0.1:8787/settings' -ContentType 'application/json' -Body ([Text.Encoding]::UTF8.GetBytes($sync)) -TimeoutSec 3 | Out-Null } catch {}
  Say '重置' '已清除原有直播间 ID 与关联信息；请重新填写直播间链接/ID'
}

# 1) 直播间 ID（可粘贴分享链接或直接填数字）
if (-not $RoomId) {
  Add-Type -AssemblyName System.Windows.Forms
  [System.Windows.Forms.Application]::EnableVisualStyles()
  $f = New-Object System.Windows.Forms.Form; $f.Text = '舟粥电台 · 首次配置'; $f.Size = '560,230'; $f.StartPosition = 'CenterScreen'; $f.FormBorderStyle = 'FixedDialog'; $f.MaximizeBox = $false
  $l = New-Object System.Windows.Forms.Label; $l.Text = '请粘贴你的抖音直播间链接或直播间 ID：' + [char]10 + '（手机抖音 → 你的直播间 → 分享 → 复制链接；或直播伴侣「主播中心」里的链接）'; $l.Location = '15,15'; $l.Size = '520,50'; $f.Controls.Add($l)
  $t = New-Object System.Windows.Forms.TextBox; $t.Location = '15,70'; $t.Size = '520,28'; $f.Controls.Add($t)
  $ok = New-Object System.Windows.Forms.Button; $ok.Text = '确定'; $ok.Location = '380,115'; $ok.Size = '80,30'; $ok.DialogResult = 'OK'; $f.Controls.Add($ok)
  $f.AcceptButton = $ok
  if ($f.ShowDialog() -eq 'OK') { $typed = $t.Text.Trim(); $m = [regex]::Match($typed, '(\d{10,16})'); if ($m.Success) { $RoomId = $m.Groups[1].Value } }
}
if ($RoomId) {
  $settings.anchor.roomId = $RoomId
  if (-not $settings.anchor.name) { $settings.anchor.name = '我的直播间' }
  [IO.File]::WriteAllText($SettingsPath, ($settings | ConvertTo-Json -Depth 12), (New-Object Text.UTF8Encoding $false))
  try { $sync = @{ anchor = $settings.anchor } | ConvertTo-Json -Depth 8; Invoke-RestMethod -Method Post 'http://127.0.0.1:8787/settings' -ContentType 'application/json' -Body ([Text.Encoding]::UTF8.GetBytes($sync)) -TimeoutSec 3 | Out-Null } catch {}
  Say '直播间' ('✓ 已保存直播间 ID：' + $RoomId)
} else { if ($Reset) { Say '直播间' '✗ 未填写新的直播间 ID，原配置已清除；已取消首次开播'; if (-not $NoPause) { Read-Host '按回车关闭' }; exit 1 } else { Say '直播间' '⚠ 未填写，跳过（之后可在控制台「设置」里填）' } }

# 2) DyHub 扫码登录（可选：公开直播间游客态也可采集）
if (-not $SkipLogin) {
  if (-not (Test-Path $Node)) { Say '依赖' '✗ 未找到 Node.js，无法启动弹幕源；请先安装 https://nodejs.org/zh-cn' }
  else {
    if (-not (Wait-Port 8757 1)) {
      $env:DYHUB_HOST = '127.0.0.1'; $env:DYHUB_COLLECTOR = 'lightweight'
      Start-Process -FilePath 'cmd.exe' -ArgumentList ('/c "set DYHUB_HOST=127.0.0.1&& set DYHUB_COLLECTOR=lightweight&& "{0}" dist\index.js > "{1}\dyhub.out.log" 2>&1"' -f $Node, $Tools) -WorkingDirectory "$Tools\dyhub" -WindowStyle Hidden
      [void](Wait-Port 8757 25)
    }
    if (Wait-Port 8757 1) {
      if ($Reset) {
        try {
          $al = Invoke-RestMethod 'http://127.0.0.1:8757/api/accounts' -TimeoutSec 3
          $accounts = @($al); if ($al.accounts) { $accounts = @($al.accounts) }
          foreach ($acc in $accounts) {
            if ($acc.hasLogin -or $acc.hasCookie) {
              try { Invoke-RestMethod -Method Delete ('http://127.0.0.1:8757/api/accounts/' + $acc.id + '/cookie') -TimeoutSec 3 | Out-Null } catch {}
              try { Invoke-RestMethod -Method Delete ('http://127.0.0.1:8757/api/accounts/' + $acc.id + '/login') -TimeoutSec 3 | Out-Null } catch {}
            }
          }
          Say '登录' '已重置原有抖音登录，需重新扫码'
        } catch { Say '登录' ('⚠ 清除旧抖音登录失败：' + $_.Exception.Message) }
      }
      Say '登录' '即将弹出抖音扫码登录窗口，请用「你开播的抖音号」扫码（3 分钟内）…'
      & $Node "$Tools\dyhub-login.mjs" start 2>$null | Out-Null
      $ok = $false
      for ($i = 0; $i -lt 36; $i++) { Start-Sleep -Seconds 5; try { $a = Invoke-RestMethod 'http://127.0.0.1:8757/api/accounts' -TimeoutSec 3; $list = @($a); if ($a.accounts) { $list = @($a.accounts) }; if (@($list | Where-Object { $_.hasLogin -or $_.hasCookie }).Count -gt 0) { $ok = $true; break } } catch {}; if ($i % 6 -eq 5) { Say '登录' '还在等待扫码…（游客态也可先使用）' } }
      if ($ok) { Say '登录' '✓ 已登录（登录信息仅保存在本机 DyHub）' } else { Say '登录' '⚠ 未完成扫码；公开直播间可先用游客态，受限直播间请再运行本向导' }
    } else { Say '登录' '✗ DyHub 未能启动，看 舟粥电台\开发\tools\dyhub.out.log' }
  }
}

# 3) OBS WebSocket 接口：只检测，不改你的 OBS 配置（按用户要求不干扰）
$cfg = Join-Path $env:APPDATA 'obs-studio\plugin_config\obs-websocket\config.json'
$wsOk = $false
if (Test-Path $cfg) { try { $c = Get-Content -Raw -Encoding UTF8 $cfg | ConvertFrom-Json; $wsOk = ($c.server_enabled -eq $true) -and ($c.auth_required -ne $true) } catch {} }
if ($wsOk) { Say 'OBS' '✓ 本机控制接口已开启（免密）' }
elseif (Test-Path $cfg) { Say 'OBS' '本机控制接口未开启（脚本不会替你改）：OBS → 工具 → WebSocket 服务器设置 → 启用、不设密码；之后双击「一键配置OBS.cmd」' }
else { Say 'OBS' '未检测到 OBS 配置：安装后到 工具 → WebSocket 服务器设置 启用（不设密码）' }

Write-Host ''
Write-Host '配置完成。以后双击「② 继续开播.cmd」即可；直播间 ID 可随时在控制台「设置」里修改。' -ForegroundColor Yellow
if (-not $NoPause) { Write-Host ''; Read-Host '按回车关闭' }