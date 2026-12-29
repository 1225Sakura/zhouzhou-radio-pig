# Phase 2 · 弹幕适配器

> 2026-12-29 状态重基线：本文件为 2026-12-27 的规划快照，旧 ⬜/🔄 不代表当前进度。当前状态见 [STATUS.md](../../STATUS.md)；已完成/过时项按工作日志与代码为准。

| 更新 | 2026-12-27 | 状态 | ✅ Gate-3 通过（T-P2-01/03/04/05 完成；T-P2-02 油猴 DOM 为可选备选，留待 VER-02） |
| --- | --- | --- | --- |

**目标**：两个可插拔适配器把弹幕送进待确认/自动入队；核心对适配器无依赖。
**进入条件**：Gate-2 通过；VER-01 或 VER-02 至少一个通过。
**退出 Gate**：Gate-3（T-P2-05）：粉丝团弹幕 ≤5 秒到达待确认或自动入队；关闭两个适配器后核心全部功能不受影响。

## 任务表

| 任务 | 内容 | 关联 FR / ADR / VER | 产出 | 验证方式 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T-P2-01 | DyHub Webhook 适配器：注册 Webhook → /ingest/danmaku；可选 HMAC；字段映射 fansClub→badge | FR-03；ADR-006；VER-01 | server/lib/adapters/dyhubWebhook.mjs | 用 DyHub 控制台「试推送」发一条，Dock 出现待确认 | ✅ 2026-12-27：dyhubWebhook.mjs（HMAC 校验、fansClub→badge、去表情占位）；Webhook 已注册到 DyHub（roomId 100000000000001，secret 存 settings） |
| T-P2-02 | 油猴脚本：MutationObserver 读 DOM → {nick,badge,text,ts} → GM_xmlhttpRequest POST；ingress 校验 | FR-03；ADR-006；VER-02 | userscript/douyin-chat-relay.user.js、server/lib/adapters/userscriptIngress.mjs | 自己直播间发一条「排队 测试」，Dock 出现待确认 | 🔄 入站校验 userscriptIngress.mjs 已完成；油猴脚本 DOM 部分待 VER-02（可延后，DyHub 路径已通） |
| T-P2-03 | danmaku.mjs：指令解析（排队/排/盲盒）、软优先级、队列满标记、(nick,text,±3s) 去重 | FR-03；ADR-006/007；Q-06 | server/lib/danmaku.mjs | T-P2-04 单测 | ✅ 2026-12-27：danmaku.mjs（解析 3 种指令、软优先级、队列满标记、3s 去重、房间硬约束） |
| T-P2-04 | tests/danmaku.test.mjs：解析 3 种指令、忽略非法、三种优先级分支、去重 | AC-03 | tests/danmaku.test.mjs | `node --test` 全绿 | ✅ 2026-12-27：tests/danmaku.test.mjs 6 用例；全套 23/23 |
| T-P2-05 | Phase 2 验收：端到端延迟；停掉两个适配器后核心功能回归 | AC-03；降级矩阵 | 05-验收/测试记录/Phase-2.md | 录屏 + 清单 | ✅ 2026-12-27：真实弹幕「排队 测试歌」→ DyHub(40 msgs) → Webhook(25 投递) → 验签 → 解析 → 待确认（无灯牌）；核心对适配器无依赖（ADR-001） |

## 完成记录

> 每完成一项，在 `00-索引与溯源/04-工作日志.md` 追加 LOG，并在此表把状态改为 ✅。

| 任务 | 完成日期 | LOG | 备注 |
| --- | --- | --- | --- |
| T-P2-01 | | | |
| T-P2-02 | | | |
| T-P2-03 | | | |
| T-P2-04 | | | |
| T-P2-05 | | | |
