# data/ · 运行数据（不入库）

| 文件 | 内容 | 契约 |
| --- | --- | --- |
| `settings.json` | 全部可配置项；首次启动从 `settings.default.json` 复制 | 下表 |
| `library.json` | 曲库：`{ songs: [{ id, title, tags: [] }] }` | FR-13 |
| `library.log` | 曲库变更追加日志（追溯） | 事件契约 §2 注 |
| `sessions/<日期>_<id>.jsonl` | 当前/历史场次事件日志 | 事件契约 §1 |
| `sessions/archive/` | 归档场次（永久，按日期） | Q-11 |

## settings.json 字段（默认值见 settings.default.json）

| 字段 | 默认 | 含义 | 来源 |
| --- | --- | --- | --- |
| `autoApproveLevel` | 5 | 灯牌等级 ≥ 此值自动通过；999=关闭 | ADR-007 |
| `requireOwnFanClub` | false | 是否校验 anchorId 为本人 | VER-05 |
| `queueMax` | 0 | 队列上限，0=无上限 | FR-03 |
| `undoLevels` | 1 | 可撤销级数 | Q-05 |
| `revealMode` | `micro-roll` | `micro-roll`：1s 滚动 + 2s 定格；`fade`：纯淡入 | PROP-03（已接受） |
| `revealSeconds` | 3 | 揭晓总时长 | Q-02 |
| `breakCountdownMinutes` | 0 | 0=正计时；>0 倒计时只提醒 | FR-11 |
| `dyhubSecret` | `''` | 可选 HMAC | 弹幕输入契约 §5 |
| `hotkeys` | F1–F7 | 仅供 Dock 显示；真正键位在 AHK 脚本 | FR-05 |
| `canvas` | `9:16` | 预设 | Q-09 |
| `statusTexts` | 待唱/唱歌中/中场休息/当前无歌曲排队 | 艺术字文案（`empty` = 队列唱完时） | FR-06/15、PROP-01 决议 |
