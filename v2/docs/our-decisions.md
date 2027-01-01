# 舟粥电台 v2 · 重构主线决策（用户最新选择）

> 2027-01-02。后续工作以此文件为准，覆盖更早的 v2 自研基线与 UI 方案。

## 已确认

| 编号 | 决策 |
| --- | --- |
| L3 | 以 Ling-OuO/zhouzhou-native 的源码为 v2 主线底座，修改其业务/界面，不再以旧自研 v2 四 crate 实现为主线。 |
| P3（不含旧数据入口） | 使用参考项目式 SQLite + 事件存储；不保留“手动选择旧目录导入”的兼容入口。按用户“可以不保留旧数据一次性导入”，默认旧 v1 数据既不手动也不自动导入。 |
| V2 | 产品功能语义以参考项目为主，允许偏离 v1.0.4；旧 UI、旧数据格式与旧数据导入不再要求保留。 |
| O1 | 先确认静态稿，再实现 Slint 界面，再核对数据层；用户已确认静态稿方向。 |
| 视觉 | Style B「奶油软糖 Kawaii」；ZCOOL KuaiLe 标题 + Microsoft YaHei UI 正文 + Consolas 数字；自有像素图标。静态目标见 `docs/our-style-b/`。 |

## 当前进度

- `v2/` 已用参考项目 tracked 文件替换（309 files，约 88MB；保留其 `LICENSE` MITNC-1.0 与第三方声明）。
- 参考基线 `cargo test --workspace --all-targets`、`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings` 通过。
- 已按 P3 移除 `--migrate-from`、`ZHOUZHOU_MIGRATE_FROM` 启动参数与 bootstrap 旧数据迁移分支。
- 已按 D2-A 彻底移除 `configuration` crate 的 `migration.rs`、`layout.rs`、`sha256.rs` 与 migration 测试，删掉 `packaging/windows/migrate-from-old.ps1` 及用户指南/打包说明/架构文档中的迁移章节；SQLite 保留为新数据的唯一持久化主库。
- 已按 D1-B 把默认数据根改为 `%LOCALAPPDATA%\舟粥电台\data`，更新 CLI 帮助、诊断脚本、安装器数据目录说明与主要文档。
- 视觉仍为参考项目原本的 Fluent 风；Style B 静态稿已完成 4 张，尚未写入 Slint。
- 旧自研 v2 代码保存在本地备份分支 `pre-l3-v2`（74ce356 及之前历史），不再作为主线。

## 下一阶段（Style B 实现）

1. 先移除旧版数据迁移入口（包括首次启动里旧目录选择/自动导入），将首次启动收敛为新数据目录初始化。
2. 按 `docs/our-style-b/` 实现新 UI：先 `desktop-ui` 的 design tokens/widgets，再逐页替换/改造参考项目 UI。
3. 数据层以参考项目 `event-store` (SQLite) 为基座核对；P3 的目标不是再写一套 JSONL 后端。
4. 每页静态稿 → Slint 实现 → 截图验收；未通过不提交为完成。
