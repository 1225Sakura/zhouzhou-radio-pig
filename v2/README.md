# 舟粥电台 v2 · Rust 核心（从我们自己的 v1.0.4 语义重写）

这是我们的原生 v2 工程。产品规格来源是 `E:\dy\舟粥电台` v1.0.4 的文档、状态机、规则和测试，不来自参考仓库。

- `crates/zhouzhou-core`：我们自己的领域状态、事件回放、动作校验与计时。第一阶段。
- 后续：Slint 控制台、首次向导、数据迁移到 `%LOCALAPPDATA%\舟粥电台\data`、Rust 原生热键、OBS 接入与安装器。

测试：`cargo test`（在 v2 目录）。

## 当前进度（起步）

- `zhouzhou-core`：状态结构、事件回放、动作生成事件、计时推导、fmt、盲盒匹配/抽取、自动开播规则。
- 测试 18 个：14 个从 v1.0.4 reducer 用例逐条翻译 + 4 个盲盒/自动开播用例。
- `cargo test`、`cargo clippy --all-targets -- -D warnings`、`cargo fmt --check` 通过。
- 尚未开始：Slint 窗口、持久化/迁移、首次向导、原生热键、OBS 接入。
