# 舟粥电台 · 打包发行：把「使用」文件夹打成 zip（排除运行日志、个人配置、DyHub 浏览器缓存与登录 Cookie）
param([string]$OutDir = '')
. (Join-Path $PSScriptRoot '_common.ps1')
Start-Log '打包'
Write-Host '=== 舟粥电台 · 打包发行 ===' -ForegroundColor Magenta
if (-not $OutDir) { $OutDir = Join-Path (Split-Path $Use -Parent) 'dist' }
New-Item -ItemType Directory -Force $OutDir | Out-Null
$Stamp = Get-Date -Format 'yyyyMMdd-HHmm'
$Stage = Join-Path $OutDir ('舟粥电台-发行包-' + $Stamp)
$Zip = $Stage + '.zip'
if (Test-Path $Stage) { Remove-Item $Stage -Recurse -Force }
$null = robocopy $Use $Stage /E /XD 日志 .git sessions archive (Join-Path $Tools 'dyhub\data') (Join-Path $Use '诊断包') /XF settings.json *.log *.jsonl /NFL /NDL /NJH /NJS /NP
Copy-Item (Join-Path $Use 'server\data\settings.default.json') (Join-Path $Stage 'server\data\settings.json')
Copy-Item (Join-Path $PSScriptRoot 'README-安装说明.md') $Stage
if (Test-Path $Zip) { Remove-Item $Zip -Force }
Compress-Archive -Path (Join-Path $Stage '*') -DestinationPath $Zip -CompressionLevel Optimal
$bad = @()
Add-Type -AssemblyName System.IO.Compression.FileSystem
$z = [System.IO.Compression.ZipFile]::OpenRead($Zip)
foreach ($e in $z.Entries) {
  $name = $e.FullName
  if ($name -match 'accounts/' -or $name -match 'edge-profile' -or $name -match 'sessions/' -or $name -match '/data/') { if ($name -notmatch 'server/data/') { $bad += $name; continue } }
  if ($name -match 'server/data/settings\.json$') {
    $sr = New-Object System.IO.StreamReader($e.Open()); $txt = $sr.ReadToEnd(); $sr.Close()
    if ($txt -match '"roomId"\s*:\s*"\d+' -or $txt -match '"dyhubSecret"\s*:\s*"bs-') { $bad += ($name + ' (personal config!)') }
  }
}
$n = $z.Entries.Count; $z.Dispose()
$mb = [math]::Round((Get-Item $Zip).Length / 1MB, 1)
Say '打包' ('已复制「使用」（排除 日志/、settings.json、*.log、DyHub data/）')
$badMsg = 'OK'
if ($bad.Count -gt 0) { $badMsg = ('FOUND: ' + ($bad -join '; ')) }
Say '校验' ('条目 {0}  个人数据残留 {1}  {2}' -f $n, $bad.Count, $badMsg)
Say '输出' ('{0}  ({1} MB)' -f $Zip, $mb)
