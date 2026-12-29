# Phase 0 · 验证与地基

| 更新 | 2026-12-27 | 状态 | ⬜ 未开始 |
| --- | --- | --- | --- |

**目标**：把架构里的 4 个技术假设（DyHub 有 fansClub、DOM 可读灯牌、OBS Dock 可交互、AHK 全局热键可用）变成实测事实；装好 OBS 与 AHK。
**进入条件**：Gate-0 已拍板。
**退出 Gate**：Gate-1：VER-01 与 VER-02 **任一**通过；VER-03、VER-04 通过。VER-05 可延后到首次试播。

## 任务表

| 任务 | 内容 | 关联 FR / ADR / VER | 产出 | 验证方式 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T-P0-01 | 路线与 PROP-01～03 拍板；ADR 状态改为「已接受」或按决议修改 | ADR-001～008、PROP-01～03 | 路线图 §Gate-0 填写 | 用户确认 | ✅ 2026-12-27（LOG-004） |
| T-P0-02 | 安装 OBS Studio | ADR-003；VER-03 前置 | OBS 可启动 | 注册表：OBS Studio @ D:\steam\steamapps\common\OBS Studio（Steam 版） | ✅ 2026-12-27 |
| T-P0-03 | VER-01：跑 DyHub 连任意热门直播间，核实 fansClub 字段、延迟、内存 | ADR-006/007；VER-01 | VER-01 记录 + 脱敏样本 | 6 房 60s：1336 条 chat，586 条带 fansClub；level 1～19 齐全；anchorId=主播 uid | ✅ 2026-12-27（LOG-005） |
| T-P0-04 | VER-02：live.douyin.com 弹幕 DOM 结构；临时 MutationObserver 脚本 | ADR-006；VER-02 | VER-02 记录 + DOM 截图 + 临时脚本 | 按 VER-02 通过标准 | ⬜ |
| T-P0-05 | VER-03：OBS 浏览器源透明、自定义 Dock 可交互、最小化节流观察 | ADR-003/008；VER-03 | VER-03 记录 | 叠层源 + Dock 已由自动化配置完成；服务端 clients=3 反证 | ✅ 2026-12-27（LOG-006；透明/成片待用户目视） |
| T-P0-06 | VER-04：安装 AHK v2，F2 → 本机 HTTP，OBS 前台仍生效，改键验证 | ADR-004；VER-04 | VER-04 记录 | 用户按 F2 → 服务端 20:05:16 收到；OBS 前台生效 | ✅ 2026-12-27（LOG-007；改键/F1/F3～F7 随 T-P1-08） |
| T-P0-07 | VER-05（可延后）：自己开播核对 anchorId | ADR-007；VER-05 | VER-05 记录 | 按 VER-05 通过标准 | ⬜ 可延后 |

## 完成记录

> 每完成一项，在 `00-索引与溯源/04-工作日志.md` 追加 LOG，并在此表把状态改为 ✅。

| 任务 | 完成日期 | LOG | 备注 |
| --- | --- | --- | --- |
| T-P0-01 | 2026-12-27 | LOG-004 | |
| T-P0-02 | 2026-12-27 | LOG-004 | Steam 版 |
| T-P0-03 | 2026-12-27 | LOG-005 | DyHub commit 441276b；工具 使用/tools/dyhub-*.mjs |
| T-P0-04 | | | |
| T-P0-05 | 2026-12-27 | LOG-006 | OBS 33.0.3；见 VER-03 |
| T-P0-06 | | | |
| T-P0-07 | | | |
