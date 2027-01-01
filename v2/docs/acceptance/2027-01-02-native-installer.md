# 2027-01-02 原生线验收 / NSIS 安装器

基线：`Ling-OuO/zhouzhou-native@6e3cc5a`（v0.1.1） + `douyin-live-sdk` 固定 revision。
本轮改动仅为：新增 3 条自动开播单元回归测试；新增 NSIS 安装脚本 `packaging/windows/installer.nsi`；本报告与两张 OBS 截图。未改生产逻辑。

## 门禁

- `cargo test --locked --workspace --all-targets`：**233 passed / 0 failed / 2 ignored**；两个 ignored 是需 Explorer 的 tray round-trip 测试（原状）。
- `cargo fmt --all -- --check` 通过；`cargo clippy --locked --workspace --all-targets -- -D warnings` 通过。
- `cargo build --locked --release -p zhouzhou-native` 成功（MSVC）。

## 旧 bug 回归（独立 headless 8790，临时空白数据目录）

流程：startStream → addSong → F1 → F1 完成 → endStream → addSong → startStream。

- 结束前：session `2027-01-02_003714`，x=1，sung=1，wallMs=175，blocked=1798821449693。
- 结束后 addSong：新 session `2027-01-02_003729`，startedAt=null，endedAt=null，x=0，N=1，sung=0，queue=[验收测试乙]，last 仍为旧场（sung1/total159ms）。
- 再 startStream：x=0，wallMs≈4ms，total=0。旧场恢复提示可 dismiss（`last`→null）。
- 新增 `auto_start.rs` 单测：新 live/active/手动结束/下一场/autoStartOnLive=false/autoStartBlockedAt。

## 真实 OBS / 桌面集成

- 第一次用 Node spawn 时忘了给子进程继承 APPDATA，OBS 与原生都拿不到配置；OBS 33.1.0 的崩溃是该错误的启动环境造成，**不是产品/OBS 故障**。用正常 Windows 用户环境通过 PowerShell 启动后 OBS 33.1.0 正常。
- 原生正常窗口存在（“舟粥电台 · 原生控制台”，Responding），写入默认数据目录 `%LOCALAPPDATA%\ZhouzhouRadio`。
- OBS 正常模式，WebSocket 4455：`/health.obs.reachable=true`、`overlay=true`、scene=场景、overlaySize 1080×1920。
- OBS 当前场景仍为 `背景 / 雪花特效 / 舟粥电台叠层`；叠层源从核心 8787 加载了原生 HTML 叠层。
- 通过 `POST /action addSong` 后 OBS 窗口截图标题从“当前无歌曲排队”变为“安装版验收歌”；reset 后回到空白。截图见同目录 `2027-01-02-obs-normal-song.png`、`2027-01-02-obs-normal-empty.png`。
- 未验证（本环境无房间登录、D3B 选了空白数据）：真实 DyHub 房间连接、原生抖音 SDK 实时弹幕、真实直播。OBS `obs_sync_bounds` 因新版 HTML 叠层用固定 SVG 场景不报 bounds，本次返回 bounds:null；自动裁切 fit 未实测。

## NSIS 安装/卸载验收

- 安装器：`dist/zhouzhou-native-v0.1.1-windows-x64-setup.exe`，47,733,368 字节；sha256 `3feea97bb2162b27fe55931409df41b22976c43a48aa3a78760672a3e43e5f98`。
- 静默装到临时目录：35 files / 130,276,019 B；安装 exe sha256 `b8038923da06b7d60699c617d230faab31f2f48870a087edf786e75809fa58f6`；有 uninstall.exe、legal 6 文件、fonts 8 文件；注册表 DisplayName=舟粥电台，DisplayVersion=0.1.1；桌面/开始菜单快捷方式存在。
- 静默卸载退出 0；安装文件、快捷方式、HKCU Uninstall 键均删除；`%LOCALAPPDATA%\ZhouzhouRadio` 用户数据保留。
- 正式装到 `%LOCALAPPDATA%\Programs\ZhouzhouRadio`，桌面快捷方式指向已安装 exe；从已安装 exe 重启成功，health ok / obs reachable / overlay true / clients=1。
- 安装器已替换原先指向 `② 继续开播.cmd` 的桌面「舟粥电台.lnk」；旧 Node 版文件仍在 `E:\dy\舟粥电台` 未删除。

## 仍需补的验收

- 真实 DyHub + 原生 SDK 房间联调（D3B 空白数据，未设置房间）。
- 托盘点击/菜单、全局热键、关闭到托盘、单实例第二启动、开机自启的手工交互验收（tray_round_trip ignored）。
- OBS 自动裁切的真实 fit；需要让 SVG 叠层报 bounds 或在 UI 中操作。
- 未发布到 GitHub Release；先等用户验收安装版。
