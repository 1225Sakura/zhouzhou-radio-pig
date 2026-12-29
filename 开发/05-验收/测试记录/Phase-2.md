# Phase 2 验收 · 2026-12-27

| 项 | 内容 |
| --- | --- |
| 执行 | AI 自测 + 用户实发弹幕 |
| 环境 | 服务 127.0.0.1:8787（管理员，WMI 创建）；DyHub 浏览器内核 + 账号「主播账号」；直播间 100000000000001（仅示例主播可见） |

## 结果

| 项 | 结果 | 证据 |
| --- | --- | --- |
| Webhook 注册（HMAC） | ✅ | DyHub /api/webhooks：roomId 100000000000001 → 127.0.0.1:8787/ingest/danmaku |
| 伪造签名事件：牌 3 | ✅ 待确认 | e2e-danmaku.mjs → decision=pending |
| 伪造签名事件：牌 9 盲盒 | ✅ 自动入队 N=1 | decision=auto |
| 错误签名 | ✅ 拒绝 | bad-signature |
| **真实弹幕「排队 测试歌」** | ✅ 待确认（无灯牌） | /health.danmaku accepted 1 pending 1；/state pending=坂…:测试歌 |
| 房间硬约束 | ✅ | 其它 roomId → room-not-allowed（单测） |
| 去重 | ✅ | 单测：3 秒内同 (nick,text) → duplicate |
| 核心不依赖适配器 | ✅ | ADR-001：适配器全停时 F1–F7/手动加歌照常（Phase 1 已验） |
| 延迟 | 秒级 | DyHub ts → 服务 lastDanmakuAt 差 < 1s |

## 未覆盖
- 粉丝团成员发言的 anchorId 核对（VER-05）：受限房间无粉丝团成员；留到公开测试或正式开播
- 油猴脚本（T-P2-02，可选备选）：VER-02 未做
