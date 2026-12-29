# Phase 3b · UI v2（竖屏 / 可爱风 / 可拖拽布局 / 字体包 / 虚拟摄像头）

> 2026-12-29 状态重基线：本文件为 2026-12-27 的规划快照，旧 ⬜/🔄 不代表当前进度。当前状态见 [STATUS.md](../../STATUS.md)；已完成/过时项按工作日志与代码为准。

| 更新 | 2026-12-27 | 状态 | 🔄 T-P3b-01～06 完成，待用户在直播伴侣侧完成切换与目视验收 |
| --- | --- | --- |

**目标**：按 PROP-05 把叠层与控制台重做成竖屏 VTuber 可爱风、组件可拖拽、艺术字可选；OBS 切竖屏并用虚拟摄像头喂直播伴侣。
**退出 Gate**：OBS 竖屏截图核对 ✓ + 用户在直播伴侣切竖屏/选虚拟摄像头/画质设置后目视通过。

| 任务 | 内容 | 关联 | 产出 | 验证方式 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T-P3b-01 | 字体：已下载 7 款（站酷快乐体/小薇体/庆科黄油体、得意黑、霞鹜文楷、思源宋体、思源黑体）；/fonts 路由 + /fonts/manifest；站酷高端黑/酷黑、优设标题黑、阿里普惠体待手动补（放进 server/fonts 并登记 manifest） | PROP-05 | server/fonts/*.ttf + manifest.json | /fonts/manifest 7 项 | ✅ 2026-12-27 |
| T-P3b-02 | 叠层 v2：竖屏组件化、settings.layout → CSS 变量、可爱风主题、漂浮动画背景 | FR-06/07/16 | overlay/index.html, overlay.css, overlay.js, server/bg/index.html | OBS 截图（竖屏） | ✅ 2026-12-27 |
| T-P3b-03 | 编辑布局模式（/overlay?edit=1）：拖动 + 属性面板（7 字体/大小/颜色/发光/显示）+ 保存 | FR-16 | overlay/editor.js | 拖动 (6,15)→(12,17) 保存后 OBS 截图同步 ✓ | ✅ 2026-12-27 |
| T-P3b-04 | 计时改版：总时长（墙钟，含休息）+ 本首用时双大计时；纯唱累计小字 | FR-08 | reducer.deriveTimers.wallMs, fmt.clock | 单测 25/25 + 截图 | ✅ 2026-12-27 |
| T-P3b-05 | 控制台 v2：马卡龙主题、6 分页、大按钮、布局页（实时预览 + 编辑入口 + 恢复默认） | FR-04 | dock/* | Playwright 截图 | ✅ 2026-12-27 |
| T-P3b-06 | OBS 切竖屏 1080×1920 @60；背景/叠层源同步；虚拟摄像头已启动（outputActive=true） | FR-01 | obs-ws.mjs vertical/vcam | GetVideoSettings + vcam | ✅ 2026-12-27 |
| T-P3b-07 | 用户侧：直播伴侣切竖屏、摄像头选 OBS Virtual Camera、画质 1080×1920/10M/60/硬编；移除旧「窗口」素材；目视验收 | AC-* | 测试记录 | 用户 | 🔄 待用户 |
| T-P3b-08 | 面板式叠层 v3 + 编辑器 v3（面板/装饰/揭晓）+ 系统字体 + 装饰接口（PROP-06） | FR-06/07/16 | overlay/*, server.mjs, server/deco | OBS 截图 + /fonts/system | ✅ |
| T-P3b-09 | Notion 风控制台 | FR-04 | dock/dock.css | Playwright 截图 | ✅ |
| T-P3b-10 | 背景页 10 秒自动检测换图 | FR-01 | server/bg/index.html | 替换 bg.jpg 后 ≤10 秒生效 | ✅ |
| T-P3b-11 | 一键启动包（启动/停止/配置 OBS）+ 桌面快捷方式 | FR-04 运维 | 启动包/* | 全停→启动→停止→启动 实测 | ✅ 2026-12-28 |
| T-P3b-12 | /health 非阻塞化（DyHub 重连/Webhook 后台执行） | ADR-002 | server/server.mjs | /health 18ms | ✅ 2026-12-28 |

## 完成记录
| 任务 | 完成日期 | LOG | 备注 |
| --- | --- | --- | --- |
| T-P3b-01～06 | 2026-12-27 | LOG-023 | 证据：05-验收/evidence/Phase-1-2026-12-27/06-ui-v2-vertical-after-drag.png |
