# VER-01 · DyHub fansClub 字段验证

| 项 | 内容 |
| --- | --- |
| 状态 | ✅ **通过** |
| 日期 | 2026-12-27 |
| 关联 | ADR-006、ADR-007；Q-01 |
| 前置 | Node 24.24、Chrome（已有）；未使用本人开播 |
| 证据目录 | `evidence/VER-01/`（本文件内联脱敏样本） |

## 环境
- DyHub：ymstar/dyhub commit `441276b`（2026-12-24），`dist/index.js`，`DYHUB_HOST=127.0.0.1`，浏览器 CDP 内核（默认），**游客态账号（无 Cookie）**
- 安装注意：lockfile 指向 npmmirror，npm 12 需 `--registry=https://registry.npmmirror.com`；build 脚本含 `rm/cp`，Windows 需手动复制 `src/ui → dist/ui`
- 工具：`使用/tools/dyhub-connect.mjs`（创建游客账号 + 连接房间）、`dyhub-listen.mjs`（SSE 监听 + 脱敏统计）

## 采样 1（带货房 东方甄选 708764876300，60 s）
- chat 23，withFansClub **0**；进场 180。弹幕几乎全是刷屏促销文案 → 该类型房间粉丝团发言比例极低，样本无说服力。

## 采样 2（6 房并行，60 s）—— 决定性样本
| 房间 | 类型 | chat | withFansClub | 命中率 |
| --- | --- | --- | --- | --- |
| 705186240335 小邵闯地球 | 户外娱乐 | 748 | 234 | 31% |
| 405518163654 唐艺 | 唱歌 | 560 | 351 | 63% |
| 54414271645 兰蔻 | 带货 | 5 | 1 | — |
| 708764876300 东方甄选 | 带货 | 11 | 0 | 0% |
| 884584565170 LA MER | 带货 | 10 | 0 | 0% |
| 936113211880 广汽丰田 | 带货 | 2 | 0 | 0% |
| **合计** | | **1336** | **586** | **44%** |

- `fansClub.level` 分布：1(150) 2(69) 3(22) 4(9) 5(17) 6(13) 7(18) 8(15) 9(11) 10(39) 11(26) 12(29) 13(37) 14(28) 15(55) 16(37) 17(4) 18(4) 19(3) → **等级字段完整可用**，≥5 级自动通过（ADR-007，阈值 5）在真实分布下约占粉丝团发言的 55%。
- `fansClub.anchorId`：同一房间所有粉丝团成员相同（如 小邵房 `501850159712203`、唐艺房 `67498588481`）→ **可用于「只认本直播间粉丝团」校验**（VER-05 在自己直播间核对）。
- `fansClub.status`：观察到 1 与 2 两种值（含义待核，可能为「灯牌已点亮/未点亮」）；实现时不作为过滤条件。
- 延迟：SSE 事件 `ts` 与本地接收时间差在秒级内；60 s 内无断流，6 房并行稳定。
- 内存：见下方实测记录。

## 脱敏样本（已去掉 id/secUid/avatar）
```json
{"nick":"肖哥……","payLevel":16,"fansClub":{"name":"","level":1,"status":1,"anchorId":"501850159712203"},"badges":["荣誉等级16级勋章","粉丝团等级1级勋章"],"content":"点关加领红包[666]"}
{"nick":"🌈彩虹🍀2113","payLevel":39,"fansClub":{"name":"","level":15,"status":1,"anchorId":"67498588481"},"badges":["荣誉等级39级勋章","粉丝团等级15级勋章"],"content":"快乐，幸福[比心]"}
{"nick":"燕子","payLevel":0,"fansClub":null,"content":"爱"}
```

## 代码链路（代码级证据）
- `dist/proto/douyin.proto.js:153` → `FansClub fansClub = 24;`
- `dist/pipeline/normalizer.js:21` → `fansClub: toFansClub(u.fansClub?.data)`（所有带用户的事件统一映射）

## 结论
1. 游客态（无 Cookie）即可收到 `user.fansClub`，**不需要登录**。
2. 字段在娱乐/唱歌类直播间充分出现（30%～60%），带货房极少 → 与本项目场景（歌回）匹配。
3. `name` 为空串：**适配器映射 badge 时不要依赖 name**，用 `level` + `anchorId`；`badges` 中的「粉丝团等级N级勋章」可作二级校验。
4. ADR-007 软优先级成立；`autoApproveLevel=5` 默认值有数据支撑。

## 对决策的影响
- 适配器 B（DyHub Webhook）纳入 Phase 2，优先级可高于油猴（已验证）。
- VER-05（anchorId = 本人）留到首次试播。
