# VER-04 · AHK 全局热键 → 本机 HTTP

| 项 | 内容 |
| --- | --- |
| 状态 | ✅ **通过** |
| 日期 | 2026-12-27 |
| 关联 | ADR-004；FR-05；AC-09 |
| 环境 | AutoHotkey v2（`C:\Program Files\AutoHotkey\v2\AutoHotkey64.exe`，用户安装）；脚本 `hotkeys/baishou.ahk` |

## 步骤与结果
1. 用户安装 AutoHotkey v2 → `Start-Process baishou.ahk` → AutoHotkey64 pid 49864 运行中
2. 用户在 OBS 前台按 **F2** → 服务端 `/health.lastActionAt` 更新为 20:05:16，状态由「休息」回到「唱歌中」（叠层计时 10:58 续走）
3. Windows 安全中心未拦截（脚本启动正常，无告警记录）

## 结论
- 全局热键在 OBS 前台仍生效（ADR-004 成立）
- 改键：编辑脚本顶部 `Keys` 后 Reload（未单独实测，AHK v2 原生行为）
- 备用：`hotkeys/baishou.ps1`（零安装 RegisterHotKey 版，未实测）

## 残留
- [ ] F1/F3～F7 逐键实机（随 T-P1-08 验收一起做）
- [ ] 改键后 Reload 验证
