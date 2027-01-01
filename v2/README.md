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

不带 `--data-dir` 时使用 `%LOCALAPPDATA%\舟粥电台\data`。首次向导已接入（见第 7 轮）；开发测试仍建议带临时目录，避免误操作真实数据根。

截图：[第 6 轮窗口（点击 F1 的提示）](docs/round-06-console.png)

## 第 7 轮：首次向导 + 旧数据迁移入口（已做）

- 新增 `zhouzhou-runtime::first_run`：首次运行判定、旧 v1.0.4 数据探测（`--legacy-data` / `ZHOUZHOU_LEGACY_DATA` / 从 exe 和工作目录向上找 `使用/server/data`）、直播间链接提取 10–16 位房间号。
- 新增 Slint `WizardWindow`：显示检测结果、可修正旧数据路径、重新检测、编辑直播间链接与名称；提供“迁移旧数据并进入”和“从空白开始”两条路。
- 启动顺序改为：**先向导，后创建数据**。空白开始才初始化默认设置/曲库；迁移先备份旧数据并校验，再打开运行时，避免预先建空目录导致迁移被拒绝。
- 完成后写 `setup-v2.json`（mode=fresh/migrated、legacySource）；迁移还写 `migration-v1.json` 和 `backups/pre-migration-<ms>`。
- 原生实测（合成旧数据，不碰真实数据）：迁移路径 → 备份/清单生成 → 自动切主控制台，旧目录所有文件哈希前后一致；空白路径 → 只生成新数据与 fresh 标记，不生成迁移清单。
- v2 目前 **47 个 Rust 测试通过**；`cargo fmt`、`cargo clippy --all-targets -- -D warnings` 通过。
- 运行时房间号来自用户输入/旧设置；后续“设置页修改”与热键仍待做。

### 隔离开发运行首次向导

```
cd v2
cargo run -p zhouzhou-ui -- --data-dir D:\tmp\zhouzhou-v2\data --legacy-data D:\tmp\zhouzhou-old\使用\server\data
```

不带 `--data-dir` 时使用 `%LOCALAPPDATA%\舟粥电台\data` 并自动探测旧数据；确认要迁移真实旧数据时才这样运行。

截图：[首次设置向导](docs/round-07-wizard.png) · [迁移完成后的主控制台](docs/round-07-console-after-migration.png)

## 第 8 轮：登录自启 + Rust 原生全局热键（已做）

- `zhouzhou-ui::autostart`：当前用户 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，值名 `ZhouzhouRadioV2`；命令为带双引号的 exe 路径 + `--autostart`。主窗口新增“登录自启”开关，启动时只读状态，只有用户点击才写/删注册表。
- `zhouzhou-ui::hotkeys`：独立 Win32 线程 `RegisterHotKey` + 消息循环，把 `WM_HOTKEY` 放入线程安全动作队列，UI 80ms 轮询执行 `AppRuntime.action`。
- 热键配置沿用 v1 schema：先 `defaultHotkeys` 后 `hotkeys` 覆盖；设置键映射到运行时 `F1..F7` / `toggleHidden`；支持 F1–F24 与 v1 的 `^`(Ctrl) `!`(Alt) `#`(Win) `+`(Shift) 前缀；重复/非法/注册冲突给出中文提示但不影响应用启动。
- 原生烟测（真实窗口、独立启动项名）：开启后 Run 值正确写入；关闭后删除；发送系统级 F1 后界面从“待唱”变为“唱歌中”并开始计时；关闭窗口进程优雅退出。
- 真实生产启动项 `ZhouzhouRadioV2` 未被创建；测试用孤立值已清理。
- v2 目前 **53 个 Rust 测试通过**；`cargo fmt`、`cargo clippy --all-targets -- -D warnings` 通过。
- 尚未做：热键设置页/运行中重载、托盘与静默最小化自启；当前自启启动会正常显示主窗口。

截图：[F1 原生热键触发后的控制台（登录自启已开启）](docs/round-08-hotkey-autostart.png)

## 第 9 轮：手动点歌、盲盒与曲库输入页（已做）

- 主窗口重构为“控制 / 点歌与曲库”两页，窗口改为紧凑的 590×760；新增我们自己的 InputField、TabButton，统一 Label/start 对齐避免裁切与异常留白。
- 新增“点歌与曲库”页：手动歌名 → `AppRuntime.action("addSong")`；盲盒标签 → `addBlindbox`；曲库歌名+标签 → `AppRuntime.add_library_song`；曲库页显示总数和前 6 首（含标签）。
- `zhouzhou-runtime` 增 `add_library_song` / `add_library_bulk`：沿用 v1 song 字段（id/title/tags/artist/lyricist/composer/cue），生成唯一 id，裁整标签并持久化 library.json；空歌名/空内容返回错误。
- 修了 Slint 输入框两个真实问题：占位文字会挡住后续输入框点击；软件渲染下 TextInput 切换焦点不稳定。占位层移到 TextInput 后面，并加显式 `ti.focus()` 点击层（wizard 同步修）。
- 控制台显示未抽盲盒为“盲盒 · 标签”，不再显示空标题。
- 原生实测：真实文本编辑提交到曲库 `TestSongB/pop` 并写入 library.json；手动 `TestSongA` 与盲盒 `pop` 写入会话 queue_add；重启后队列仍显示 Song + 盲盒；F1 两次切到盲盒、F3 抽到刚加入的 TestSongB。
- v2 目前 **54 个 Rust 测试通过**；fmt、Clippy 通过。
- 尚未做：队列项的改名/上移/下移/移除 UI、曲库编辑/删除/批量导入 UI（bulk 运行时方法已有）、待确认列表逐项通过/全部通过、设置页。

截图：[点歌与曲库页](docs/round-09-song-library.png) · [F3 盲盒抽到界面新加的歌](docs/round-09-after-draw.png)

## UI 重构：像素糖果工作台（第 10 轮直接执行）

- 用户确认 1A / 2C / 3A / 5A / 6A / 7A 与新的“可爱风”方向。完整决策、检索来源与分阶段计划见 [重构决策](docs/redesign-decisions.md)。
- 当前已落地：自有图标（31 个像素 SVG + zhouzhou.ico 生成的多尺寸应用图标）、Fusion Pixel 标题字体、浅色设计令牌、控件库、左侧导航工作台、总览、点歌队列、本地曲库、快捷键只读页和明确占位页面。
- 原生实测：1380×880 工作台、页面切换、真实队列/待审核数据绑定；54 个 Rust 测试、fmt、Clippy 全过。
- **尚未完成 2C 数据层**：下一阶段把 JSON/JSONL 持久化替换为参考式 SQLite / 事件存储，并保留 v1 数据迁移导入。
- 检查更新实现已保存在 git stash，等新 UI / 数据层稳定后重新接入。

截图：[像素糖果工作台总览](docs/round-10-cute-workbench.png)
