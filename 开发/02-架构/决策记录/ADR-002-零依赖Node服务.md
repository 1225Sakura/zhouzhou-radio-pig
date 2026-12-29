# ADR-002 · 零依赖Node服务

| 项 | 内容 |
| --- | --- |
| 状态 | 已接受（2026-12-27；用户询问「哪种稳定」，答复后明确选择零依赖 Node） |
| 日期 | 2026-12-27 |
| 关联 | FR-04/05、NFR-03 |
| 取代 / 被取代 | — |
| 来源 | 本机实测 Node 24.24（来源清单） |

## 背景

需要本机 HTTP 服务承载叠层、Dock、热键与弹幕入口。

## 决策

单个 `server.mjs`，只用 Node 内置模块：`http` 路由、SSE（`text/event-stream`）推送、`fetch` 接收 POST、`fs` 追加 JSONL。不引 `ws`、不引框架、不打包。DyHub → 本服务走 Webhook（入站 POST），因此也不需要 WS 客户端。

## 备选方案（为何不选）

Express/Fastify + ws；Tauri/Electron 内嵌服务；Python（与 BiliPDJ 同栈）。

## 后果

正面：零 `node_modules`、零原生编译、阅读成本一个文件。负面：路由/校验手写（规模小，可接受）。

## 验证方式

T-P1-01：`node server/server.mjs` 启动无依赖安装；`/health`、`/events`、`/overlay`、`/dock` 可达。

## 决议记录

| 日期 | 决议 | 备注 |
| --- | --- | --- |
| 2026-12-27 | ✅ 接受 | Gate-0 逐条确认（LOG-004） |
