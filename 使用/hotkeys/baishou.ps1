# 舟粥电台 · 零安装全局热键（PowerShell RegisterHotKey 退路）
# 对应：FR-05 · ADR-004（备选）· 任务 T-P1-06 · 验证 VER-04
# 用法：右键「使用 PowerShell 运行」，或：powershell -ExecutionPolicy Bypass -File baishou.ps1
# 键位集中在 $Keys；服务端按状态机解释动作名，本脚本不含业务逻辑。
# 退出：Ctrl+C 或关闭窗口。若被杀软拦截，请改用 baishou.ahk。
$ServerBase = 'http://127.0.0.1:8787'
$Keys = [ordered]@{
  F1 = 'F1'; F2 = 'F2'; F3 = 'F3'; F4 = 'F4'; F5 = 'F5'; F6 = 'F6'; F7 = 'F7'
}

Add-Type -Namespace Win32 -Name Hotkeys -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool RegisterHotKey(IntPtr hWnd, int id, uint fsModifiers, uint vk);
[DllImport("user32.dll")] public static extern bool UnregisterHotKey(IntPtr hWnd, int id);
[DllImport("user32.dll")] public static extern int GetMessage(out MSG lpMsg, IntPtr hWnd, uint wMsgFilterMin, uint wMsgFilterMax);
[StructLayout(LayoutKind.Sequential)] public struct MSG { public IntPtr hwnd; public uint message; public IntPtr wParam; public IntPtr lParam; }
'@

$WM_HOTKEY = 0x0312
$ids = @{}
# 映射键名 → 虚拟键码
$vkMap = @{ F1 = 0x70; F2 = 0x71; F3 = 0x72; F4 = 0x73; F5 = 0x74; F6 = 0x75; F7 = 0x76; F8 = 0x77; F9 = 0x78; F10 = 0x79 }
$id = 0
foreach ($k in $Keys.Keys) {
  $id++
  $ok = [Win32.Hotkeys]::RegisterHotKey([IntPtr]::Zero, $id, 0, $vkMap[$k])
  if (-not $ok) { Write-Warning ("注册失败（可能被其他程序占用）: " + $k) }
  $ids[$id] = $Keys[$k]
}
Write-Host ("舟粥电台 热键已注册: " + ($Keys.Keys -join ' ') + "  →  " + $ServerBase)

function Send-Action($name) {
  try {
    $body = @{ name = $name } | ConvertTo-Json -Compress
    Invoke-RestMethod -Method Post -Uri ($ServerBase + '/action') -ContentType 'application/json' -Body $body -TimeoutSec 2 | Out-Null
  } catch {
    Write-Warning ("服务未响应: " + $_.Exception.Message)
  }
}

try {
  while ($true) {
    $msg = New-Object Win32.Hotkeys+MSG
    $r = [Win32.Hotkeys]::GetMessage([ref]$msg, [IntPtr]::Zero, $WM_HOTKEY, $WM_HOTKEY)
    if ($r -le 0) { break }
    $keyId = [int]$msg.wParam
    if ($ids.ContainsKey($keyId)) { Send-Action $ids[$keyId] }
  }
} finally {
  foreach ($id in $ids.Keys) { [Win32.Hotkeys]::UnregisterHotKey([IntPtr]::Zero, $id) | Out-Null }
}
