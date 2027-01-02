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
- 验证：实际 `v2/` 全量 `cargo test --workspace --all-targets` **426 通过**（1 ignored），`cargo fmt --all -- --check` 通过，`cargo clippy --workspace --all-targets -- -D warnings` 通过。
- **B2 后端补口已完成（P1）**：native host health bridge（`diagnostics_report`、两类安全修复、`HostHealthProvider`/`host_health`/`run_host_fix`、App 注入）；OBS `port`/`passwordConfigured` 安全元数据；`DanmakuEventData` 分类/搜索字段与 `danmaku_state`；domain `ReviewStatistics`、`review`/`currentReview`、统计 `has_data`/`error` 和 `ConsoleBackend` 上次有效回退。全量 445 测试通过、Clippy 通过。B2-3/7 的保存/撤回/立即应用已有后端回调；B2-9/10 为纯 UI，I2 统一绑定。实现提交：`0ae2938`、`de7a1fd`（含 `d7a8996`）、`2c22ec7`。
- **A2 静态稿已确认（S1）**：`docs/our-style-b/` 已按 v0.1.5 更新并补齐：14 张页面稿、13 组状态板、14 张窄窗稿（980×610，含总览与曲库空态）、2 张弹窗规范板；叠层编辑已按新口径重做为 `page-overlay-style`（只做样式面板与歌词版预设，不含任何位置/大小/拖拽控件）。产品 UI 仍为参考 Fluent，I2 尚未开始。
- 叠层运行口径：`v2/assets/overlay` 已随 v0.1.5 对齐为参考的旧版叠层适配器（保留浅色玻璃随身听视觉，不套 Style B），并新增独立 `/lyrics-overlay` 与歌词预设；`使用/overlay` 旧文件保留未改。旧版叠层适配器包含请求反馈、滚动队列、丝带避让等新能力。
- 产品 Slint UI **尚未改造**：当前运行界面仍是参考项目 v0.1.5 的 Fluent 风格；这符合 S3/A2/T3。
- 旧自研 v2 代码保存在本地/远程备份分支 `pre-l3-v2`（74ce356 及之前历史），不再作为主线。

## 下一阶段

1. 按 I2 编写新的 Style B Slint 前端：先设计令牌/通用控件，再逐页替换 `ui.rs`，保持 `console.rs`、`model.rs`、`backend.rs` 与 SQLite 主链路。
2. I2 逐页绑定已完成的 B2 后端：原生诊断检测/安全修复、显式保存/撤回、快捷键立即应用、统计错误保留与跨场复盘、弹幕搜索/分类筛选/完整日志入口、设置状态卡、总览链路卡、非法色值行内提示；叠层样式页过滤位置字段并按样式面板范围落地。
3. 按 T3，全部页面完成 Style B 并逐页视觉验收后才切换主界面。
4. 按 V1，在 B2/I2 完成后做 OBS、外网歌词、Windows 文件对话框、DyHub/OBS WebSocket、跨版本自更新与便携包的实机验收，并把实际结果写回文档。
