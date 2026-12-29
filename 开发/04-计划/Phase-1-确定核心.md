# Phase 1 · 确定核心 · 零外部依赖

> 2026-12-29 状态重基线：本文件为 2026-12-27 的规划快照，旧 ⬜/🔄 不代表当前进度。当前状态见 [STATUS.md](../../STATUS.md)；已完成/过时项按工作日志与代码为准。

| 更新 | 2026-12-27 | 状态 | 🔄 进行中（T-P1-01～07 完成，T-P1-08 待 OBS 实机） |
| --- | --- | --- | --- |

**目标**：交付不依赖弹幕的完整核心：事件日志 + reducer + 叠层 + Dock + 热键。主播手打歌名即可跑一场「舟粥电台」。
**进入条件**：Gate-1 通过。
**退出 Gate**：Gate-2（T-P1-08）：不接任何弹幕源，用手动加歌走完「加歌 → F1 开始 → F2 休息/继续 → F1 下一首 → 重置 → 恢复上一场」全流程并录屏；AC-06/07/08/09/11 通过。

## 任务表

| 任务 | 内容 | 关联 FR / ADR / VER | 产出 | 验证方式 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T-P1-01 | server.mjs：http 路由、SSE、静态文件、/action、/health、/ingest 占位 | FR-04/05；ADR-002 | server/server.mjs、server/lib/sse.mjs | `node server/server.mjs` 无依赖启动；四个端点可达 | ✅ 2026-12-27（server.mjs + sse.mjs；/health /state /events /action /library /settings /recap /overlay /dock /shared 全部可达；路径穿越 404） |
| T-P1-02 | eventLog.mjs：JSONL 追加、读取、回放、归档、恢复上一场 | FR-14；ADR-005 | server/lib/eventLog.mjs | 单测：追加 3 条→读回 3 条；归档后出现在 archive/ | ✅ 2026-12-27（eventLog.mjs：追加/回放/启动归档/恢复/重置；重启后出现「上一场」提示） |
| T-P1-03 | reducer.mjs：全部事件折叠、计时推导、撤销、重唱、完成态 | FR-02/08/12/15；ADR-005/008 | server/lib/reducer.mjs | T-P1-07 单测 | ✅ 2026-12-27（reducer.mjs：全部事件折叠、时间戳计时、撤销（含 request_auto 退回待确认）、重唱、跳过、空队列） |
| T-P1-04 | overlay：左上卡（标题/进度/艺术字状态/最近 5 首/累计）+ 中央卡（标题/进度/当前歌/本首计时/盲盒行） | FR-01/06/07；ADR-003 | overlay/index.html、overlay.css、overlay.js | OBS 浏览器源显示正确；AC-07/08 | ✅ 2026-12-27（overlay：两卡 + 艺术字 + 已唱 5 首 + 累计 + 盲盒行 + 休息态 + 微滚动揭晓（截图核对 3 帧）） |
| T-P1-05 | dock：当前状态、手动加歌、队列管理、通过/拒绝按钮、曲库增删改、重置本场（二次确认）、恢复上一场提示、设置 | FR-04/13/14；ADR-003 | dock/index.html、dock.css、dock.js | OBS Dock 可操作；AC-11 | ✅ 2026-12-27（dock：状态灯、恢复提示、按键、待确认/队列/曲库/设置/场次；Playwright 快照核对） |
| T-P1-06 | baishou.ahk：F1–F7 → POST /action；键位集中在顶部 | FR-05；ADR-004 | hotkeys/baishou.ahk | AC-09；OBS 前台仍生效 | ✅ 2026-12-27（baishou.ahk 已写；另加零安装退路 baishou.ps1；两者均待 VER-04 实机） |
| T-P1-07 | tests/reducer.test.mjs：回放、计时、撤销、重唱、恢复 | AC-02/06/09/11/12 | tests/reducer.test.mjs | `node --test` 全绿 | ✅ 2026-12-27（tests/reducer.test.mjs 13 用例 + blindbox 3 用例全绿（node --test 16 pass）） |
| T-P1-08 | Phase 1 验收：在 OBS 中手动跑一场并录屏；核对 AC-01/06/07/08/09/11 | AC-01/06/07/08/09/11 | 05-验收/测试记录/Phase-1.md | 录屏 + 清单打勾 | 🔄 已证：AC-01 叠层在 OBS 内渲染（API 截图）、AC-09 F2 全局热键；待用户：目视透明、F1/F3～F7、录屏 |

## 完成记录

> 每完成一项，在 `00-索引与溯源/04-工作日志.md` 追加 LOG，并在此表把状态改为 ✅。

| 任务 | 完成日期 | LOG | 备注 |
| --- | --- | --- | --- |
| T-P1-01 | 2026-12-27 | LOG-005 | 见任务表 |
| T-P1-02 | 2026-12-27 | LOG-005 | 见任务表 |
| T-P1-03 | 2026-12-27 | LOG-005 | 见任务表 |
| T-P1-04 | 2026-12-27 | LOG-005 | 见任务表 |
| T-P1-05 | 2026-12-27 | LOG-005 | 见任务表 |
| T-P1-06 | 2026-12-27 | LOG-005 | 见任务表 |
| T-P1-07 | 2026-12-27 | LOG-005 | 见任务表 |
| T-P1-08 | | | |
