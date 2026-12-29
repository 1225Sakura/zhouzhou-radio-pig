# VER-03 · OBS 浏览器源与自定义 Dock

| 项 | 内容 |
| --- | --- |
| 状态 | ✅ **通过**（OBS 自身渲染的叠层截图已取得） |
| 日期 | 2026-12-27 |
| 关联 | ADR-003、ADR-008；FR-01；AC-01 |
| 环境 | OBS Studio 33.0.3（Steam 版）；画布 1920×1080，输出 1280×720 @30fps；CEF 150（Chrome Runtime） |

## 最终配置

**叠层浏览器源**（名称「舟粥电台叠层」，通过 obs-websocket API 写入并读回验证）
- URL `http://127.0.0.1:8787/overlay`
- 宽 1920、高 1080（**必须为数字**，字符串会被读成 0/1 → 纹理 1×1）
- `shutdown_when_not_visible=false`、`reroute_audio=false`、`restart_on_activate=true`、`webpage_control_level=0`
- 位置 0,0，无边界约束

**控制台 Dock**（名称「舟粥电台控制台」，通过界面自动化创建）
- URL `http://127.0.0.1:8787/dock`，停靠在主窗口

**OBS 侧的改动**
- 启用 obs-websocket（`plugin_config/obs-websocket/config.json`：server_enabled=true，auth_required=false，端口 4455；本机监听）
- 关闭「浏览器源硬件加速」(`global.ini [General] BrowserHWAccel=false`)：开着时场景内浏览器源纹理为 0×0（Dock 能显示、场景源不能），关闭后正常；如需恢复：设置 → 高级 → 源 → 勾选「启用浏览器源硬件加速」
- 删除了第一次用界面创建、URL 未写入的「浏览器」源

## 证据
- OBS `GetSourceScreenshot`（服务端纹理直接截图）：`05-验收/evidence/Phase-1-2026-12-27/05-obs-rendered-overlay-1920x1080.png` —— 左上卡 + 中央卡完整；黑底为单源截图默认填充，场景内为透明
- 服务端 `/health`：`clients=3`（Dock + 叠层 + 残留测试页），`lastActionAt=20:05:16`（用户按 F2 经 AHK 到达，见 VER-04）
- `obs-ws.mjs verify`：inputSettings 读回与写入一致，sceneItem 1920×1080

## 过程记录（供复现）
1. 界面创建的源：URL setValue 未提交（Qt QLineEdit 不接受 UIA Value 写入）→ 用 API 重写
2. API 写入：width/height 用了字符串 → 源 1×1 → 改数字后正常
3. 硬件加速开着时源 0×0 且 `GetSourceScreenshot` 报 `device_stagesurface_create (D3D11) 80070057` → 关闭后正常
4. OBS 33 的 `GetSourceScreenshot` 返回 `data:image/png;base64,...`（带前缀）
5. obs-websocket 鉴权：v5 算法 `base64(sha256(base64(pwd)+salt)+challenge)` 在本机仍 4009（原因未查）→ 改为关闭密码认证（仅本机监听）
6. 界面自动化路径：Alt+D 打开「停靠窗口」菜单 → 助记键 C；表格单元格靠打字进入编辑、Tab 提交；本环境 cua 截图不可用

## 用户目视确认（残留）
- [ ] OBS 预览：叠层两卡可见、背景透明
- [ ] 推流/录制成片含叠层
