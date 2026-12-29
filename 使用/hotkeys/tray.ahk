; 舟粥电台 · 托盘常驻（关掉控制台窗口后，右下角托盘右键可重开 / 停全部）
; 对应：PROP-08 · 任务 T-P4-05
#Requires AutoHotkey v2.0
#SingleInstance Force
Use := A_ScriptDir "\.."
Console := "http://127.0.0.1:8787/dock/index.html"
Editor := "http://127.0.0.1:8787/overlay/index.html?edit=1"
Edge := "C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
if !FileExist(Edge)
  Edge := "C:\Program Files\Microsoft\Edge\Application\msedge.exe"

OpenConsole(*) {
  global Edge, Console
  Run('"' Edge '" --app=' Console ' --window-size=570,900 --window-position=-4000,-4000')   ; 先在屏幕外打开，避免闪一下大窗口
  SetTimer(FitConsole, -200)
}
FitConsole(*) {
  try {
    Loop 40 {   ; 每 100ms 探测，一出现立刻挪到屏幕内并定尺寸
      if WinExist("舟粥电台 · 控制台 ahk_exe msedge.exe") {
        bx := 10
        by := 480
        bw := 570
        bh := 900
        try {  ; 记忆的上次窗口大小（控制台关闭时写入 window.txt）
          if FileExist(A_ScriptDir "\\window.txt") {
            txt := Trim(FileRead(A_ScriptDir "\\window.txt"))
            if (txt != "") {
              p := StrSplit(txt, ",")
              if (p.Length >= 4 and Integer(p[3]) >= 400 and Integer(p[3]) <= 1000 and Integer(p[4]) >= 400 and Integer(p[4]) <= 1100) {
                bx := Integer(p[1])
                by := Integer(p[2])
                bw := Integer(p[3])
                bh := Integer(p[4])
              }
            }
          }
        }
        Loop 16 {   ; Edge 启动后会恢复旧窗/重建 HWND，连续 4s 反复贴合，别只移第一下
          WinMove(bx, by, bw, bh, "舟粥电台 · 控制台 ahk_exe msedge.exe")
          Sleep 250
        }
        break
      }
      Sleep 100
    }
  }
}
OpenEditor(*) {
  global Edge, Editor
  Run('"' Edge '" --new-window "' Editor '" --window-size=1000,1000')
}
RunCmd(f, *) {
  global Use
  Run('"' Use '\启动包\' f '"')
}
ToggleTop(*) {
  try WinSetAlwaysOnTop("Toggle", "舟粥电台 · 控制台 ahk_exe msedge.exe")
}
StopAll(*) {
  global Use
  Run('"' Use '\启动包\一键停止.cmd"')
  ExitApp
}

A_TrayMenu.Delete()
A_TrayMenu.Add("打开控制台", OpenConsole)
A_TrayMenu.Add("控制台置顶（切换）", ToggleTop)
A_TrayMenu.Add("叠层编辑模式", OpenEditor)
A_TrayMenu.Add("一键配置 OBS", RunCmd.Bind("一键配置OBS.cmd"))
A_TrayMenu.Add("导出诊断包", RunCmd.Bind("导出诊断包.cmd"))
A_TrayMenu.Add()
A_TrayMenu.Add("停止全部并退出", StopAll)
A_TrayMenu.Default := "打开控制台"
IconFile := A_ScriptDir "\zhouzhou.ico"
if FileExist(IconFile) {
  TraySetIcon(IconFile)
}
Persistent                       ; 显式常驻（部分 2.0.x 版本下仅 OnMessage 不足以保持脚本运行）
A_IconTip := "舟粥电台 · 左键打开控制台，右键更多"   ; 兼容写法（TraySetTip 在部分 2.0.x 版本不可用）
OnMessage(0x404, OnTrayMsg)   ; 托盘消息：左键单击 = 打开控制台（兼容写法替代 TraySetClick）
OnTrayMsg(wParam, lParam, *) {
  if (lParam = 0x202) {      ; WM_LBUTTONUP
    OpenConsole()
    return 0
  }
}