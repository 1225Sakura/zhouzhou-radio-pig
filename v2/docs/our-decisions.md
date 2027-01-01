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
| 叠层（2027-01-02 追加） | 叠层（OBS 浏览器源）及其叠层编辑沿用本项目既有的 `使用/overlay` 与自带 `editor.js`，不重设计、不新增 Style B 叠层编辑页面；`v2/assets/overlay` 已恢复为该版本的同哈希文件。 |

## 当前进度

- `v2/` 已用参考项目 tracked 文件替换（309 files；保留 `LICENSE` MITNC-1.0 与第三方声明）。
- 参考基线 `cargo test --workspace --all-targets`、`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings` 通过。
- 已按 P3 移除 `--migrate-from`、`ZHOUZHOU_MIGRATE_FROM` 启动参数与 bootstrap 旧数据迁移分支。
- 已按 D2-A 移除 `configuration` 的 `migration.rs`、`layout.rs`、`sha256.rs`、migration 测试、`packaging/windows/migrate-from-old.ps1` 以及文档迁移章节。
- 已按 D1-B 将默认数据根改为 `%LOCALAPPDATA%\舟粥电台\data`，并更新 CLI 帮助、诊断脚本、安装器说明与主要文档。
- **Style B 静态稿已完成并归档到 `docs/our-style-b/`**：除叠层外的 10 个页面主态 + 总览/曲库 2 个空态（共 12 张页面稿），另有 2 张确认/输入弹窗规范板与 `page-spec.md` 规格验收文档；均为 1380×880，版本口径 `v0.1.1`。
- **叠层不重设计**：按用户 2027-01-02 追加决定，`v2/assets/overlay/` 已恢复为 `使用/overlay/` 的同哈希副本；原先新画的 Style B「叠层编辑」静态稿已从交付集撤回。全量测试 223 通过、Clippy 通过。
- 产品 Slint UI **尚未改造**：当前运行界面仍是参考项目原本的 Fluent 风格；这符合 S3（静态稿确认后再写 UI 代码）。
- 旧自研 v2 代码保存在本地/远程备份分支 `pre-l3-v2`（74ce356 及之前历史），不再作为主线。

## 下一阶段（等待静态稿确认后）

1. 用户确认 `docs/our-style-b/` 中的 Style B 静态稿，或指出逐页修改项。
2. 按 I2 新建 Style B 前端：先 `desktop-ui` 的设计令牌/通用控件，再逐页替换 `ui.rs`；保持 `console.rs`、`model.rs`、`backend.rs` 与 SQLite 主链路。叠层与叠层编辑除外：沿用 `使用/overlay` 旧实现，侧栏入口只负责打开/连接旧编辑器。
3. 静态稿中新增于参考 UI 的控件（如检测连接、保存设置、检查更新等）需映射到真实后端命令；未实现的后端能力不得伪装为可用。
4. 按 T3，全部页面完成 Style B 并逐页视觉验收后才切换主界面；未切换前不把参考 Fluent 页面当成最终样式。
5. 数据层继续以参考 `event-store` (SQLite) 为基座核对与验收。
