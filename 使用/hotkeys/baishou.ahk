; 舟粥电台 · AutoHotkey v2 全局热键（F1–F7）
; 对应：FR-05 · ADR-004 · 任务 T-P1-06 · 验证 VER-04
; 契约：02-架构/状态机.md §2；POST /action {name}
; 日志：..\日志\hotkeys.log（每次按键 + 服务响应，便于回溯）
#Requires AutoHotkey v2.0
#SingleInstance Force
A_IconHidden := true   ; 托盘只留 tray.ahk 的「舟粥电台」图标，避免多出的 baishou.ahk 图标点了没反应
#Include keys.ahk
ServerBase := "http://127.0.0.1:8787"
LogFile := A_ScriptDir "\..\日志\hotkeys.log"

for key, action in Keys {
  Hotkey(key, PostAction.Bind(action), "On")
}

PostAction(name, *) {
  global ServerBase, LogFile
  status := "ok"
  try {
    http := ComObject("WinHttp.WinHttpRequest.5.1")
    http.Open("POST", ServerBase "/action", true)
    http.SetRequestHeader("Content-Type", "application/json")
    http.Send('{"name":"' name '"}')
    http.WaitForResponse(1)   ; 异步，最多等 1 秒；服务未起也不卡热键
    status := "HTTP " http.Status
  } catch as err {
    status := "ERR " err.Message
    ToolTip("舟粥电台：服务未响应 (" err.Message ")")
    SetTimer(() => ToolTip(), -1500)
  }
  try FileAppend(Format("{1}  {2,-3} {3}`n", A_Now, name, status), LogFile, "UTF-8")
}