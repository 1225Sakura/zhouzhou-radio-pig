# ADR-004 · AutoHotkey做全局热键

| 项 | 内容 |
| --- | --- |
| 状态 | 已接受（2026-12-27） |
| 日期 | 2026-12-27 |
| 关联 | FR-05、NFR-02、键位可改 |
| 取代 / 被取代 | — |
| 来源 | SRC-045、SRC-035（备选，未采用） |

## 背景

PRD 要求 8 个系统级全局热键，OBS 不在前台也生效，键位可改。

## 决策

`hotkeys/baishou.ahk`（AutoHotkey v2）：F1–F7 → `POST /action`。键位写在脚本顶部，记事本可改。任何能发出按键的 HID（如 USB 脚踏板）天然可用。`node-global-key-listener`（SRC-045）与 Streamer.bot（SRC-035）为备选。

## 备选方案（为何不选）

npm 原生模块（编译/预编译偶发失败）；Electron globalShortcut（随 ADR-003 一并排除）；PowerShell `RegisterHotKey`（零安装但受执行策略阻碍）。

## 后果

正面：零 npm 依赖、成熟稳定、改键无需重构建。负面：需安装 AHK（约 5MB），可能需加入杀软白名单。

## 验证方式

VER-04：安装 AHK v2，运行脚本，OBS 在前台时按 F2，Dock 收到 `break_start`。

## 决议记录

| 日期 | 决议 | 备注 |
| --- | --- | --- |
| 2026-12-27 | ✅ 接受 | Gate-0 逐条确认（LOG-004） |
