# 舟粥电台 · 启动包公共函数（被各 ps1 dot-source）
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$Use   = Split-Path -Parent $PSScriptRoot          # 使用\
$Tools = Join-Path $Use 'tools'
$Logs  = Join-Path $Use '日志'
$Node  = $(if (Get-Command node -ErrorAction SilentlyContinue) { (Get-Command node).Source } else { 'C:\Program Files\nodejs\node.exe' })
$Ahk   = $(if (Get-Command AutoHotkey64 -ErrorAction SilentlyContinue) { (Get-Command AutoHotkey64).Source } else { 'C:\Program Files\AutoHotkey\v2\AutoHotkey64.exe' })
$Edge  = 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'
if (-not (Test-Path $Edge)) { $Edge = 'C:\Program Files\Microsoft\Edge\Application\msedge.exe' }
$SettingsPath = Join-Path $Use 'server\data\settings.json'
$Script:LogFile = $null
function Say($tag, $msg) { $line = ('[{0}] {1}' -f $tag.PadRight(6), $msg); Write-Host $line; if ($Script:LogFile) { Add-Content -Path $Script:LogFile -Value $line -Encoding UTF8 } }
function Start-Log($name) { New-Item -ItemType Directory -Force $Logs | Out-Null; $Script:LogFile = Join-Path $Logs ('{0}-{1}.log' -f $name, (Get-Date -Format 'yyyyMMdd-HHmmss')); Add-Content -Path $Script:LogFile -Value ('=== {0} {1} ===' -f $name, (Get-Date -Format 'yyyy-MM-dd HH:mm:ss')) -Encoding UTF8 }
function Test-Port($p) { return [bool](netstat -ano | Select-String ("127.0.0.1:{0}\s.*LISTENING" -f $p)) }
function Wait-Port($p, $sec) { for ($i = 0; $i -lt $sec * 2; $i++) { if (Test-Port $p) { return $true }; Start-Sleep -Milliseconds 500 }; return $false }
function Get-Settings { try { return (Get-Content -Raw -Encoding UTF8 $SettingsPath | ConvertFrom-Json) } catch { return $null } }
function Get-Room { $s = Get-Settings; if ($s -and $s.anchor -and $s.anchor.roomId) { return [string]$s.anchor.roomId } else { return '' } }
function Test-NodeOk { return (Test-Path $Node) -or [bool](Get-Command node -ErrorAction SilentlyContinue) }
function Test-AhkOk { return (Test-Path $Ahk) -or [bool](Get-Command AutoHotkey64 -ErrorAction SilentlyContinue) }
function Test-EdgeOk { return (Test-Path $Edge) }
function Start-ProcessLogged($exe, $argList, $workDir, $logName) {
  # 用 cmd 包一层做追加式日志（按天）
  $day = Get-Date -Format 'yyyyMMdd'
  $log = Join-Path $Logs ('{0}-{1}.log' -f $logName, $day)
  $quoted = ($argList | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }) -join ' '
  Start-Process -FilePath 'cmd.exe' -ArgumentList ('/c ""{0}" {1} >> "{2}" 2>&1"' -f $exe, $quoted, $log) -WorkingDirectory $workDir -WindowStyle Hidden
}
function Close-ConsoleWindows {
  Add-Type @'
using System; using System.Runtime.InteropServices; using System.Text;
public class ZZClose { public delegate bool P(IntPtr h, IntPtr l); [DllImport("user32.dll")] public static extern bool EnumWindows(P p, IntPtr l); [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n); [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
public static int Close() { int n = 0; EnumWindows((h, l) => { var sb = new StringBuilder(256); GetWindowText(h, sb, 256); var t = sb.ToString(); if (t.StartsWith("舟粥电台")) { PostMessage(h, 0x0010, IntPtr.Zero, IntPtr.Zero); n++; } return true; }, IntPtr.Zero); return n; } }
'@
  return [ZZClose]::Close()
}
function Resize-ConsoleWindow {
  Add-Type @'
using System; using System.Runtime.InteropServices; using System.Text;
public class ZZFit { public delegate bool P(IntPtr h, IntPtr l); [DllImport("user32.dll")] public static extern bool EnumWindows(P p, IntPtr l); [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n); [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h); [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int cy, bool repaint);
public static int Fit(int x, int y, int w, int h) { int n = 0; EnumWindows((hd, l) => { var sb = new StringBuilder(256); GetWindowText(hd, sb, 256); if (IsWindowVisible(hd) && sb.ToString().StartsWith("舟粥电台 · 控制台")) { MoveWindow(hd, x, y, w, h, true); n++; } return true; }, IntPtr.Zero); return n; } }
'@
  $x = 10; $y = 480; $w = 570; $h = 900
  try { $t = (Get-Content -Raw (Join-Path $Use 'hotkeys\window.txt') -ErrorAction SilentlyContinue); if ($t) { $p = $t.Trim().Split(','); if ($p.Count -ge 4) { $x = [int]$p[0]; $y = [int]$p[1]; $w = [int]$p[2]; $h = [int]$p[3] } } } catch {}
  return [ZZFit]::Fit($x, $y, $w, $h)
}