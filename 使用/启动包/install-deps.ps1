# 舟粥电台 · 自动安装缺失依赖（Node.js / AutoHotkey v2 / Edge 检测 / OBS 可选）
param([switch]$NoPause)
. (Join-Path $PSScriptRoot '_common.ps1')
Start-Log '依赖安装'
Write-Host '=== 舟粥电台 · 检查并安装依赖 ===' -ForegroundColor Magenta
$winget = Get-Command winget -ErrorAction SilentlyContinue
function Install-Node {
  Say '安装' 'Node.js：下载 LTS 安装包（约 30MB）…'
  $msi = Join-Path $env:TEMP 'node-lts-x64.msi'
  try {
    $idx = (Invoke-WebRequest 'https://nodejs.org/dist/index.json' -UseBasicParsing -TimeoutSec 30).Content | ConvertFrom-Json
    $v = ($idx | Where-Object { $_.lts -and $_.version -like 'v20.*' } | Select-Object -First 1)
    if (-not $v) { $v = ($idx | Where-Object { $_.lts } | Select-Object -First 1) }
    $url = 'https://nodejs.org/dist/' + $v.version + '/node-' + $v.version + '-x64.msi'
    Invoke-WebRequest $url -OutFile $msi -UseBasicParsing -TimeoutSec 600
    Start-Process msiexec.exe -ArgumentList ('/i "{0}" /qn /norestart' -f $msi) -Wait
    $env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User')
    Say '安装' ('✓ Node.js ' + $v.version + ' 已安装')
  } catch { Say '安装' ('✗ 自动安装失败：' + $_.Exception.Message + ' —— 请手动安装 https://nodejs.org/zh-cn') }
}
function Install-Ahk {
  Say '安装' 'AutoHotkey v2：下载安装包…'
  $exe = Join-Path $env:TEMP 'ahk-v2-setup.exe'
  try {
    Invoke-WebRequest 'https://www.autohotkey.com/download/ahk-v2.exe' -OutFile $exe -UseBasicParsing -TimeoutSec 300
    Start-Process -FilePath $exe -ArgumentList '/S' -Wait
    Say '安装' '✓ AutoHotkey v2 已安装（静默）'
  } catch { Say '安装' ('✗ 自动安装失败：' + $_.Exception.Message + ' —— 请手动安装 https://www.autohotkey.com/（选 v2）') }
}
if (-not (Test-NodeOk)) { if ($winget) { Say '安装' 'winget 安装 Node.js…'; winget install OpenJS.NodeJS.LTS --silent --accept-package-agreements --accept-source-agreements | Out-Null }; if (-not (Test-NodeOk)) { Install-Node } } else { Say '依赖' ('✓ Node.js ' + (& node -v)) }
if (-not (Test-AhkOk)) { if ($winget) { Say '安装' 'winget 安装 AutoHotkey…'; winget install AutoHotkey.AutoHotkey --silent --accept-package-agreements --accept-source-agreements | Out-Null }; if (-not (Test-AhkOk)) { Install-Ahk } } else { Say '依赖' '✓ AutoHotkey v2' }
if (Test-EdgeOk) { Say '依赖' '✓ Microsoft Edge' } else { Say '依赖' '✗ 未找到 Microsoft Edge（Windows 10/11 自带；否则请安装）' }
if (-not (Get-Process obs64 -ErrorAction SilentlyContinue) -and -not (Test-Path (Join-Path $env:APPDATA 'obs-studio'))) { Say 'OBS' '未检测到 OBS：直播伴侣需要它提供虚拟摄像头，请安装 https://obsproject.com/' }
Say '完成' ('日志：' + $Script:LogFile)
if (-not $NoPause) { Write-Host ''; Read-Host '按回车关闭' }
