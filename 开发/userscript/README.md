# userscript/ · 抖音直播间弹幕中继（适配器 A）

| 对应 | FR-03 · ADR-006 · 任务 T-P2-02 · 验证 VER-02 |
| --- | --- |

- 安装 Tampermonkey（Chrome/Edge），导入 `douyin-chat-relay.user.js`。
- 打开**自己的直播间**页面 `https://live.douyin.com/<直播间>`，脚本用 MutationObserver 读取新弹幕 → `POST http://127.0.0.1:8787/ingest/danmaku`。
- 使用 `GM_xmlhttpRequest` 绕过页面的 CORS / Private Network Access 限制（油猴特权）。
- **不读取、不存储、不上传 Cookie**；只读、不发弹幕。
- 选择器依赖抖音网页 DOM（VER-02 建立基线）；改版后表现为「页面上有弹幕但 Dock 没待确认」——**可见故障**，按 `selectors` 注释处更新。

## 输出契约
见 [02-架构/弹幕输入契约.md §1](../02-架构/弹幕输入契约.md)：`{nick, badge:{name,level}|null, text, ts, source:'userscript'}`。
