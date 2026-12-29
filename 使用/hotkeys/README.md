# hotkeys/ · AutoHotkey v2 全局热键

| 对应 | FR-05 · ADR-004 · 任务 T-P1-06 · 验证 VER-04 |
| --- | --- |

- 安装 AutoHotkey **v2**（https://www.autohotkey.com/）。运行 `baishou.ahk`。
- 键位集中在脚本顶部 `Keys`，记事本可改；保存后右键托盘图标 → Reload。
- 任何能发键的 HID（USB 脚踏板、Stream Deck）映射到 F1–F7 即可用（T-P4-02）。
- 若杀软误报：加白名单；零安装退路为 PowerShell `RegisterHotKey` 版（ADR-004）。

| 动作 | 默认键 | 服务端动作名 |
| --- | --- | --- |
| 开始唱 / 唱完切下一首 | F1 | `F1` |
| 中场休息 ⇄ 继续 | F2 | `F2` |
| 盲盒现场抽 | F3 | `F3` |
| 撤销上一步 | F4 | `F4` |
| 重唱 / 跳过（待唱态，PROP-02） | F5 | `F5` |
| 排队通过 | F6 | `F6` |
| 排队拒绝 | F7 | `F7` |

> 服务端按**状态机**解释动作名，AHK 不含业务逻辑。
