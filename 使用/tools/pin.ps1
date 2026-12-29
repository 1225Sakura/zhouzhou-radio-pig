# 舟粥电台 · 控制台窗口置顶/取消置顶（由服务端 /window/top 调用）
param([int]$On = 1, [int]$W = 0, [int]$H = 0)
Add-Type @'
using System; using System.Runtime.InteropServices; using System.Text;
public class ZZTop {
  public delegate bool P(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(P p, IntPtr l);
  [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, int after, int x, int y, int cx, int cy, uint f);
  [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
  public static int found = 0; public static int topped = 0;
  public static int Run(int on) {
    EnumWindows((h, l) => { var sb = new StringBuilder(256); GetWindowText(h, sb, 256); if (IsWindowVisible(h) && sb.ToString().StartsWith("舟粥电台 · 控制台")) { found++; SetWindowPos(h, on != 0 ? -1 : -2, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0040); if ((GetWindowLong(h, -20) & 8) != 0) topped++; } return true; }, IntPtr.Zero);
    return found * 100 + topped;
  }
}
'@
$r = [ZZTop]::Run($On)
Write-Output $r
