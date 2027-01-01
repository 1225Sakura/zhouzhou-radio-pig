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

## 第 2 轮：数据层（已做）

- `zhouzhou-store`：`%LOCALAPPDATA%\舟粥电台\data` 路径。
- `migrate_legacy(source, local_appdata)`：从旧 v1.0.4 `server/data` 只读复制；先完整备份到 `backups/pre-migration-<ms>`，写暂存目录并校验 SHA-256，再换入 `data`；拒绝覆盖已有数据，生成 `migration-v1.json` 清单。
- 3 个迁移测试通过（临时目录）：内容一致、源目录未改、备份/清单、拒绝覆盖/缺失源。
- 尚未自动迁移本机真实数据；首次向导接入时再做。

## 第 3 轮：会话日志（已做）

- `zhouzhou-store::sessions`：读 JSONL、续接最近未结束且 2 小时内活跃的场次、归档、上一场/忽略、reset、restore、summary、foldTotalMs。
- 6 个临时目录测试覆盖：空 init、2h 内续接、过期归档并可恢复、seq/summary、reset keep_last+忽略持久、restore 追加 session_restore。
- 目前 v2 Rust 测试 27 个通过。
- 尚未读取 settings/library、尚未接 UI 或真实数据。

## 第 4 轮：设置/曲库读取（已做）

- `zhouzhou-store::config`：`settings.json` / `library.json` 读取，沿用 v1.0.4 schema；v2 自带我们 v1 的 `settings.default.json`。
- 新数据目录首次读取写默认设置；缺 hotkeys 时按 defaultHotkeys/{}；空 dyhubSecret 自动生成并持久；已有自定义字段保留。
- `load_or_init_library`：缺则创建 `{songs:[]}`，已有保留，非法结构报错。
- 4 个 config 测试；v2 合计 31 个 Rust 测试通过。

## 第 5 轮：AppRuntime 串联（已做）

- 新 `zhouzhou-runtime`：`AppRuntime::open` 读取设置/曲库、恢复或开新场次，折出 State。
- `action()` 处理 reset/restore/dismissRestore、结束后新一场重置、事件追加、settings_update 持久化、endStream 的 autoStartBlockedAt。
- `auto_start()`：v1 自动开播规则；同场 live 不重起，新 live 才可。
- `snapshot(now)` 提供 state/timers/last；盲盒 F3 使用我们自己的 library+blindbox 规则。
- 5 个 runner 集成测试；v2 合计 37 个 Rust 测试。
- 发现并修了同一秒 reset 会话 ID 撞文件名会覆盖上一场存档的问题（v2 以 `_2` 后缀避让）。

## 第 6 轮：第一个 Slint 控制台窗口（已做）

- 新增 `zhouzhou-ui` 二进制 `zhouzhou-v2`：我们自己的 Slint 窗口，显示状态、当前歌、计时、队列、待确认和错误提示。
- 11 个动作按钮调用 `AppRuntime.action`（F1–F7、盲盒、隐藏、开播/结束/重置）；250ms 定时刷新 State/timers。
- Slint 1.19.1 + winit + 软件渲染；bundle 主题按钮在渲染中不可读，因此改用我们自己的 `ActionButton`（Rectangle + TouchArea）。
- 已用临时数据目录真实启动：窗口进程存活、标题正确、事件循环稳定；真实鼠标点击 F1 后界面出现“队列为空”，证明 callback → runtime → UI 回写工作。
- 40 个 Rust 测试通过；`cargo fmt`、`cargo clippy --all-targets -- -D warnings` 通过。

### 开发运行

```
cd v2
cargo run -p zhouzhou-ui -- --data-dir D:\tmp\zhouzhou-v2-data
```

不带 `--data-dir` 时使用 `%LOCALAPPDATA%\舟粥电台\data`。首次向导/旧数据迁移入口尚未接入，因此开发测试请始终带临时目录，避免在真实数据根提前生成空数据。

截图：[第 6 轮窗口（点击 F1 的提示）](docs/round-06-console.png)
