# 舟粥电台 v2 · 重构主线决策（用户最新选择）

> 2027-01-02。后续工作以此文件为准，覆盖更早的 v2 自研基线与 UI 方案。

## 已确认

| 编号 | 决策 |
| --- | --- |
| L3 | 以 Ling-OuO/zhouzhou-native 的源码为 v2 主线底座，修改其业务/界面，不再以旧自研 v2 四 crate 实现为主线。 |
| P3（不含旧数据入口） | 使用参考项目式 SQLite + 事件存储；不保留“手动选择旧目录导入”的兼容入口。旧 v1 数据既不手动也不自动导入。 |
| V2 | 产品功能语义以参考项目为主，允许偏离 v1.0.4；旧 UI、旧数据格式与旧数据导入不再要求保留。 |
| O1 | 先确认静态稿，再实现 Slint 界面，再核对数据层。 |
| 视觉 | Style B「奶油软糖 Kawaii」；ZCOOL KuaiLe 标题 + Microsoft YaHei UI 正文 + Consolas 数字；自有像素图标。静态目标见 `docs/our-style-b/`。 |
| I2 | 用全新 Style B Slint 前端替换参考 `crates/desktop-ui/src/ui.rs`；保留参考后端（console/model/backend）与 SQLite。 |
| S3 | 先补齐所有页面的 Style B 静态稿，静态稿经用户确认后才写 UI 代码。 |
| T3 | 全部页面都完成 Style B 改造后才切换主界面，过渡期不长期混用旧 Fluent 样式。 |
| D1-B | 默认数据根改为 `%LOCALAPPDATA%\舟粥电台\data`；CLI/文档/打包脚本同步。 |
| D2-A | 彻底移除 `configuration` 中不用的旧迁移模块、测试、迁移脚本与相关文档。 |
| A2 | 先补齐各页面的空态、错误/冲突态和窄窗状态静态稿，再进入 I2 写 UI 代码。 |
| B2 | 静态稿中超出参考现有 UI 的后端能力要补齐，不能只画按钮或伪造可用；首版现有能力与新增能力的对应关系见实现清单。 |
| 参考对齐 | 对齐 Ling-OuO/zhouzhou-native 的最新远程版本 `340bfd3` / v0.1.5 的功能点（歌词、队列挂起、实时反馈、自更新、诊断修复、便携发行包等），并保留本仓库定制。 |
| 叠层（2027-01-02 最终口径） | 叠层输出保留旧版叠层的基础视觉与体验，不按 Style B 重画；按参考 v0.1.5 对齐新功能（旧版 `/overlay` 适配器、独立歌词叠层 `/lyrics-overlay`、请求反馈、滚动队列等）。叠层编辑按参考项目的做法，**不做位置/大小调整**（位置在 OBS 调），重点是**叠层样式面板**；旧编辑器中的其他必要设置不丢失。 |

## 当前进度

- `v2/` 已同步参考项目 v0.1.5（26 个新提交；版本从 0.1.1 → 0.1.5；tracked 文件约 345 个）。
- 合并保留本仓库定制：默认数据根 `%LOCALAPPDATA%\舟粥电台\data`、移除旧数据入口/迁移模块与文档、自更新检查指向本仓库 `1225Sakura/zhouzhou-radio-pig`。
- 叠加的参考功能包括：队列挂起/恢复、歌词查询与本地导入、独立歌词叠层与预设、实时请求反馈、OBS 队列滚动、桌面更新流程、连接器诊断/修复与便携打包校验。
- **I2 完成后验证**：`v2/` 全量 `cargo test --workspace --all-targets` **445 通过**（含 `desktop-ui` 100 个通过、1 个 ignored）；`cargo fmt --all -- --check` 通过；`cargo clippy --workspace --all-targets -- -D warnings` 通过；`design_snapshots`（ignored，运行时状态驱动）通过，生成 980×610 / 1280×720 / 1920×1080 全部页签与弹窗截图到 `v2/target/tmp/design`。
- **B2 后端补口已完成（P1）**：native host health bridge（`diagnostics_report`、两类安全修复、`HostHealthProvider`/`host_health`/`run_host_fix`、App 注入）；OBS `port`/`passwordConfigured` 安全元数据；`DanmakuEventData` 分类/搜索字段与 `danmaku_state`；domain `ReviewStatistics`、`review`/`currentReview`、统计 `has_data`/`error` 和 `ConsoleBackend` 上次有效回退。全量 445 测试通过、Clippy 通过。B2-3/7 的保存/撤回/立即应用已有后端回调；B2-9/10 为纯 UI，I2 统一绑定。实现提交：`0ae2938`、`de7a1fd`（含 `d7a8996`）、`2c22ec7`。
- **A2 静态稿已确认（S1）并已落地**：`docs/our-style-b/` 的 14 张页面稿、13 组状态板、14 张窄窗稿、2 张弹窗规范板已作为 I2 的视觉目标；叠层编辑按 `page-overlay-style` 实现为只做样式面板与歌词预设、无位置/大小/拖拽控件。
- 叠层运行口径：`v2/assets/overlay` 已随 v0.1.5 对齐为参考的旧版叠层适配器（保留浅色玻璃随身听视觉，不套 Style B），并新增独立 `/lyrics-overlay` 与歌词预设；`使用/overlay` 旧文件保留未改。旧版叠层适配器包含请求反馈、滚动队列、丝带避让等新能力。
- **I2 前端已完成并切换主分支**：`ui.rs` 的外壳、全部页签、共享队列、弹窗与编辑器已改为 Style B；`design-tokens.slint`、`widgets.slint`、`editor.slint` 与自有图标/应用资源同步改造。参考 console/model/backend 与 SQLite 主链路保留。全部页面完成后才把 `i2-style-b` 合并进 `main`（合并提交 `b10c243`）；此前主分支保持 Fluent，符合 T3。
- 旧自研 v2 代码保存在本地/远程备份分支 `pre-l3-v2`（74ce356 及之前历史），不再作为主线。

- **V1 实机验收部分完成（2027-01-02）**：详见 [V1 验收记录](acceptance/2027-01-02-v1.md)。真实 OBS Studio 33.1.0（场景「场景」/浏览器源 URL `http://127.0.0.1:8787/overlay`，OBS WebSocket 4455）已联调：`/diagnostics` OBS 项 ok、旧版 `/overlay` 组件画面真实渲染当前歌曲/待唱队列、真实 `/ingest/danmaku` 触发 OBS 请求反馈卡（点歌成功·第 7 位）。**注意：场景中的「背景」「雪花特效」是独立源；首轮误把整画布/这些源当成叠层范围。** 用户指出后复查旧 `使用/overlay` 逻辑，确认旧 JS 会在 `/layout/bounds` 后 1.5s 防抖自动裁切、4px 量化、8px 滞回、启动恢复，并保留队列行高稳定 bounds；当前原生 Rust 曾丢失这些。已修复自动 fit、live DOM bounds 上报与队列行高预留（`21948ef`），浏览器实测 bounds 为组件并集 `{31,210,757,1520}` 且空/有 5 首不变；修复后真实 OBS crop 复验仍待做（未再次改动用户 OBS scene-item transform）。修复后全 workspace 447 测试通过。本地 LRC 导入后 `/lyrics-overlay` 在 OBS 中显示 5 行歌词并高亮当前行；期间发现并修复 `empty-state[hidden]` 被 CSS `display:flex` 覆盖的真实 bug（`61ce7a5`）。外网歌词匹配、文件对话框、DyHub/原生 SDK、滚动队列逐帧、丝带避让、跨版本自更新、便携包仍未验收：外网歌词查询本次返回错误歌手/未收录/超时；发布源最新 v1.0.4 低于当前 v0.1.5；便携脚本要求 PowerShell 7 而本机只有 5.1。测试应用使用临时数据目录与端口，未触碰真实用户数据；OBS 源 URL 已恢复并核验。
- **B2 界面绑定完成**：直播设置页接入原生连接检测（`host_health`）与两类安全修复（重连 DyHub、同步 OBS 边界）；统计错误/保留上次数据与跨场累计复盘可见；弹幕分类筛选/搜索/仅看请求、设置/规则/快捷键显式保存与撤回、统计/队列/快捷键的 B2 字段、总览链路条与 OBS 状态均已接线；叠层自定义色值有字段级行内错误提示。

## 下一阶段

1. V1 剩余验收：外网歌词匹配与超时源的最终策略、Windows 文件对话框、真实 DyHub/SDK 联调、固定前两首滚动队列逐帧、丝带避让、跨版本自更新/回滚、PowerShell 7 下的便携包构建与 `verify-package.ps1 -RequireZipChecksum`。
2. 真实环境未验收的部分不得在文档或发布说明中宣称已验证；V1 记录中的“未实测/未通过”项需要后续补验收。
3. `i2-style-b` 已合并进主分支；可清理已合并工作树/分支。
