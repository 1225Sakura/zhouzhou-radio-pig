# 舟粥电台 v0.1.5 功能对齐清单（Style B 静态稿 · Slint 实现交接）

> 只读分析产出。读取范围：参考仓库 `E:/dy/zhouzhou-native` 的 `origin/main = 340bfd3`（v0.1.5）相对基线 `4837fc7`（v0.1.1）；我方 `E:/dy/舟粥电台/v2` 当前 HEAD `a19a26f`；以及 `E:/dy/zz-style-pages/` 现有 page-*.html、page-spec.md、README.md。未修改参考工作树，未修改 v2，只新增本文件。
>
> 统计：`git log 4837fc7..origin/main` 共 **26 个提交**；`git diff --stat 4837fc7..origin/main` 共 **101 个文件，+36434 / -2091**。参考当前工作区版本 `0.1.5`，我方 v2 版本仍为 `0.1.1`。

> **分析时点说明**：本清单在 v2 同步 v0.1.5 之前写成，当时 v2 HEAD 为 `a19a26f`。后续实际同步见提交 `e1f33ed`；本清单中关于“我方仍保留旧叠层”的建议性判断不代表最终实现（v2 已采用参考 v0.1.5 的旧版叠层适配器，并新增独立 `/lyrics-overlay`）。功能事实以 README、page-spec.md 与当前 v2 代码为准。

## 0. 口径与结论先行

- **状态标签**：`已实现` = 参考源码有真实实现且本轮看到自动化/契约测试；`部分` = 后端/脚本已有、原生 UI 未接入，或仅覆盖单入口，或缺少真实外设/外网验收；`仅界面/仅预览` = 只有虚构数据或演示态；`文档缺口` = 文档互相矛盾或仍描述旧行为。`已实现` 不等于真实 OBS/DyHub/外网/跨版本升级已验收（参考 `docs/KNOWN_ISSUES.md` 明确列为待验证）。
- **v0.1.5 的核心用户变化**：队列可挂起/恢复；共享队列面板与歌名点击复制、Ctrl+K、20 字上限；原生与 OBS 点歌结果反馈 + OBS 固定前两首滚动队列；真实歌曲元数据/歌词查询、本地歌词导入、同名候选只读预览与显式绑定；独立 `/lyrics-overlay` 及 4 套预设；桌面自更新（检查→下载→SHA-256/清单校验→结束直播后重启更新）；`/diagnostics` 与 `diagnose.ps1 -Fix` 安全修复；便携包 manifest/SHA256SUMS 校验（无 PDF 也可验）。
- **对 Style B 影响最大的 5 点**：① 总览/队列页要改成共享的「待唱/已挂起/已唱」结构，原总览独立的「最近已唱」卡已被队列 tab 取代；② 空输入时「+ 盲盒」在 v0.1.5 可进入盲盒模式（只有「加入队列」禁用），现有空态稿写的“两个按钮都禁用”已过时；③ 关于页必须重画更新状态机，现稿“首版不提供自动升级”已过时；④ 歌词与歌曲信息、同名候选绑定、导入草稿冻结是新的重型状态区，建议新增页面；⑤ 叠层**样式面板**要单独立稿，但所有 X/Y/宽度/字号/插画位置大小/拖拽控件按用户口径排除。

---

## 1. 26 个提交按主题归类

| 主题 | 提交（数量） | 用户可见功能点 |
| --- | --- | --- |
| T1 队列挂起、共享队列、复制/搜索/20 字 | `13d016e` 挂起+快照降耗；`86a28e7` 队列精简+复制歌名（2） | 手动挂起/恢复/移除；弹幕「暂离/回来」指令；待唱/已挂起/已唱 tab；总览与队列共用 QueuePanel；Ctrl+K 聚焦搜索、↑↓ 选曲、Enter 入队、Esc 清空；单击歌名复制；歌名 20 字上限与字数显示；逐条通过/拒绝；侧栏计数对齐；更多点歌说法 |
| T2 请求反馈、OBS 滚动队列、桌面自更新 | `a94a4b8`（1） | 停止/恢复点歌文案；原生点歌结果卡；OBS 点歌反馈卡（等待/成功排位/失败原因）；OBS 队列超过行数上限后固定前两首、其余滚动；角落丝带为时钟让位；关于页检查更新/下载/重启更新 |
| T3 歌曲元数据、歌词、独立歌词叠层 | `701731a` 元数据+provider+时长；`778f4b5` 歌词叠层；`095ad90` 预设；`72109ab` 只读查询+重试；`2e16dc1` 绑定加固；`c95a114` 重连退避；`90b99f1` resolve 事务/幂等；`045fde5` 队列条目稳定 songId 绑定；`7b7b39b` 原生控制台接入歌词（v0.1.2）；`aa972d6` 绑定/持久/异步/真实失败态（v0.1.3）；`a8706a6` 混合瞬态失败缓存；`01523cd` 候选绑定持久化+场次/修订隔离；`24de77a` 绑定 ack 竞态（13） | 歌曲信息与真实时长；本地 LRC/文本导入；当前歌曲只读本地/显式查询；来源与授权说明；查询超时/限流/需要授权/未找到/本地未导入/同名待选择/绑定失效；同名候选只读预览、显式「绑定并补全」；稳定 songId 绑定随重载/重启保留；本地歌词按场次+条目隔离、`lyricsRevision` 热刷新；`/lyrics-overlay` 同步歌词、4 预设、重试与空态 |
| T4 播放状态/计时/幂等/回放恢复 | `4a7b183` 播放确认+动作幂等+回放；`0cb9dcd` 队列播放态与时长口径；`d2fdcec` canonical 播放时钟+未知时长；`6824833` P1-A 播放位置与 seek 边界（4） | 重启/重放后保留演唱中、休息、挂起、待审核与计时；重复点击/旧请求不会重复改状态或误完成别的歌；真实时长未知时显示「时长未知」而非 4:00；服务端 canonical 播放时钟（宿主计时、暂停冻结、不能 seek）；歌词叠层只在实际 `singing` 时高亮 |
| T5 连接器诊断与安全修复 | `e2155d0`（1） | `GET /diagnostics` 输出 SDK/DyHub/OBS/服务/入口的连接器能力与 `ok/warn/error` 检查项及修复建议；`diagnose.ps1` 默认脱敏并支持 `-Fix` 安全调用 `POST /fix/reconnect`、`POST /obs/sync-bounds` 后重查；明确 `playback.confirmed=false` |
| T6 便携打包与校验 | `155b500` 打包加固+校验器；`692a5a3` 无 PDF 也能验（2） | 便携 ZIP 内含 `manifest.json` / `SHA256SUMS.txt` / 同名 `.zip.sha256`；逐文件大小+SHA-256；文档、版本、字体、许可检查；无 PDF 不再失败；ZIP 不解压即可校验 |
| T7 发布与文档 | `ca843f9` 歌词说明/忽略本地报告；`d9ac6f3` v0.1.4；`340bfd3` v0.1.5（3） | 用户指南/README/已知问题更新；v0.1.4、v0.1.5 版本号；发行包改名与删除旧安装器/旧验收截图（v0.1.5 删除 `packaging/windows/installer.nsi` 与 `docs/acceptance/*`，见 diff） |

合计：2 + 1 + 13 + 4 + 1 + 2 + 3 = **26**。

---

## 2. 新功能逐项清单（体验 / 状态 / 接口 / Style B 落点）

### 2.1 队列挂起与恢复

| 功能点 | 体验/入口 | 关键状态 | 后端命令/接口 | Style B 落点 | 判定与关键源码 |
| --- | --- | --- | --- | --- | --- |
| 手动挂起 | 待唱行「挂起」；正在演唱的当前曲也能挂起 | 成功 toast「已挂起，等待恢复」；挂起正在唱的曲目会结束本首计时并回到待命；操作前状态已变化（已开始/已移走）→ 错误「队列已变化，请重新选择待唱歌曲」 | `ConsoleCommand::SuspendQueueItem` → `suspendItem`；域事件 `queue_suspend`；HTTP `POST /action`；F4 可撤销 | 总览/队列加「挂起」动作；新增「已挂起」tab 与空态；无需新页面 | 已实现。`queue.slint`、`backend.rs::suspend_queue_item`、`domain/src/reducer.rs`、`application/src/lib.rs` |
| 回到队尾 / 移除挂起项 | 「已挂起」tab 每行「恢复到队尾」「移除」 | 成功 toast「已恢复到队列末尾」/「已从队列移除」；已挂起为空显示「暂无挂起歌曲」+「观众发送「回来」或点击恢复，歌曲会排到队尾」；移除是挂起项唯一删除路径 | `ConsoleCommand::ResumeQueueItem`/`RemoveQueueItem` → `resumeItem`/`removeItem`；事件 `queue_resume` / `queue_remove`；挂起项移除经 `edit_queue_row` 校验 | 队列页/总览「已挂起」tab | 已实现。`queue.slint`、`backend.rs::edit_queue_row`、`reducer.rs` |
| 弹幕挂起/恢复指令 | 观众发「暂离/暂缓/挂起/暂时离开/暂时挂起/暂停排队/暂不排队」或「回来/恢复挂起/取消挂起/恢复排队/取消暂离/恢复暂缓/不挂了/继续排队」；仅整句/礼貌前后缀，普通聊天不匹配；只作用于本人排队歌曲；不以点歌指令进入队列 | 无可挂起歌曲/昵称为空 → 普通弹幕忽略；匹配成功事件状态为已挂起（`suspended`）/已接受（`accepted`）；不受停止点歌与 3 秒重复点歌去重影响；F4 可撤销；当前曲被挂起时 timer 先结算 | 域路由 `parse_hold_command` / `HoldCommand::{Suspend,Resume}`；事件 `queue_suspend`/`queue_resume`；规则页试输入回调 `on_preview_danmaku` 返回「挂起自己的歌曲」/「恢复到队尾」 | 规则页试输入新增两类识别结果；弹幕事件页展示 `suspended`/`resumed` 最终动作；队列页 | 已实现。`domain/src/danmaku.rs`、`application/src/lib.rs`、`console.rs`；`docs/USER_GUIDE.md §4.4` |
| 共享队列面板 | 总览与点歌队列共用 `QueuePanel`：待唱/已挂起/已唱 tab；点歌记录、清空队列、场次统计入口；顶部显示各 tab 数量 | 待唱空：有当前曲时「还没有下一首」，否则「还没有待唱歌曲」+「从曲库选歌」；已唱空：「本场还没有唱完的歌曲」；休息中清空按钮禁用；清空会同时清空待唱与挂起、保留待审核；总览不再有独立「最近已唱」卡 | UI 属性 `section`、`suspended-model`、`sung-model`；事件来源同 2.1/2.2 | 重画总览左列、队列页：去掉/降级独立最近已唱卡，改成共享队列 tab；侧栏计数另见 2.9 | 已实现。`queue.slint`、`ui.rs`（`QueuePanel` 绑定）、`console.rs` |

### 2.2 歌名复制、Ctrl+K、搜索与 20 字上限

| 功能点 | 体验/入口 | 关键状态 | 后端命令/接口 | Style B 落点 | 判定与关键源码 |
| --- | --- | --- | --- | --- | --- |
| 歌名单击复制 | 当前曲、待唱、已挂起、已唱、搜索建议、待审核、曲库、点歌记录、排行中的可操作歌名；悬停显示复制图标；未揭晓盲盒只显示盲盒名，揭晓后显示并可复制实际歌名；按钮/图标/键盘可访问 | 成功 toast「已复制歌名《…》」（按完整标题复制，不按省略显示截断）；失败 toast「歌名复制失败，请重试」；空标题不响应 | 前端全局 `SongNames.copy-title`；`console.rs` 用 Slint 剪贴板写入后读回校验；标题显示 `SongTitle` | 所有列表标题出现复制 hover/图标与成功后 toast；不新增页面 | 已实现（参考自动化测试覆盖 20 字完整复制）。`widgets.slint`、`console.rs`、`main.rs` 测试 |
| Ctrl+K 定位加歌搜索 | 总览/点歌队列在无弹窗时按 Ctrl+K：切到队列「待唱」tab、关闭盲盒模式、全选搜索框；不是全局热键，不出现在快捷键页的 8 个功能键中 | 弹窗打开时不触发；搜索框有焦点时正常输入；窗口不在这些 tab 不触发（native 仅 `in-queue` 范围捕获） | 纯 UI：`queue.focus-entry()`；搜索框 `submitted`/`key-pressed` 处理 | 搜索框旁显示 `Ctrl + K` 提示；空态补“输入为空时加入队列禁用，但 + 盲盒可进入盲盒模式” | 已实现。`ui.rs` capture-key-pressed、`queue.slint` |
| 搜索建议与键盘选曲 | 输入歌名/歌手/别名；显示最多 4 行可滚动建议（歌名、歌手/标签、时长、右侧「加入队列」）；↑↓ 选中具体版本，Enter 加入，Esc 清空并退出盲盒；点击歌名复制、点击右侧加入队列 | 无输入无建议；有曲库匹配：默认提示「↑ ↓ 选曲 Enter 按原文加入 点击歌名复制」；选中行：「Enter 加入《…》 Esc 取消」；无匹配：「曲库无匹配，按 Enter 直接加入新歌」；选中的旧长标题：「按 Enter 取前 20 字入队，曲库保留原名」且隐藏字数计数；输入 >20：「歌名最多 20 字，请缩短或从曲库选歌」且加入禁用（选中旧长曲目例外）；盲盒模式：placeholder「输入盲盒标签」，有标签显示点标签，无标签提示「在曲库中为歌曲设置盲盒标签」；加歌成功 toast「《…》已加入队尾」或「已取歌名前 20 字加入队尾」 | 前端过滤 `filter-library`；`enqueue(songId,title)` → `addSong {value, songId}`；`ConsoleCommand::QueueLibrarySong`；`addBlindbox` | 总览/队列加歌区改版，补全上述状态；**修正旧规格“空输入两按钮都禁用”**：v0.1.5 空输入仍可点「+ 盲盒」进入模式，进入后「加入盲盒」在无输入时禁用 | 已实现。`queue.slint`、`ui.rs::filter-library`、`backend.rs::queue_library_song`、`domain/src/reducer.rs` |
| 20 字可见字符上限 | 新提交/改名/曲库新增编辑/批量导入/弹幕点歌均按可见字符（grapheme，含 emoji/组合序列）；现有输入显示 `N / 20 字`，超限红色；曲库旧长标题仍可复制、展示和入队（入队取前 20 字并保留所选歌手版本） | 手动加入 >20 被禁；改名 >20 保存禁用并提示；曲库「新增/修改歌名」>20 保存禁用；编辑旧长标题时若歌名不变允许保存其他字段，一旦改歌名就必须 ≤20；批量导入超限保留弹窗并报「第 N 首的歌名最多 20 字，请缩短后再试」；弹幕点歌只取前 20 字；盲盒标签仍限 40 字 | `domain/src/song_title.rs::{LIMIT,length,validate,clip}`；`application/src/lib.rs` library_op 的 add/update/bulk 校验、reducer 的 addSong/renameItem/queue_add/queue_rename；前端 `SongNames.length/valid`、`TitleCount`；共享 JS `assets/shared/song-title.mjs` | 队列页改名弹窗、曲库新增/编辑/批量导入弹窗、规则预览加字数/超限态；队列空态稿、各输入提示同步 | 已实现。`domain/src/song_title.rs`（测试）、`console.rs`、`queue.slint`、`widgets.slint`、`assets/shared/song-title.mjs`、`assets/dock/dock.js`；`docs/USER_GUIDE.md §1.2` |
| 弹幕点歌说法扩展 | 支持「点歌/排队/排歌/点首/排首/点播/…」及「点一首/排一首/来一首/求一首/我想听/帮我点一首/再排一首」等；书名号/引号、前后语气词帮助裁剪；普通聊天不误判；旧记录按旧语义保留 | 空点歌/疑问句/聊天不识别；盲盒结束词识别；解析后标题取前 20 字 | 域解析 `domain/src/danmaku.rs`；兼容 JS `assets/shared/danmaku.mjs`；规则页试输入 `parse_command` | 规则页「支持说法」示例与试输入状态更新；弹幕事件识别结果随之变化 | 已实现（Rust/JS 同步测试）。`domain/src/danmaku.rs`、`assets/shared/danmaku.mjs`、`console.rs` |

### 2.3 请求反馈、OBS 滚动队列与停止点歌

| 功能点 | 体验/入口 | 关键状态 | 后端命令/接口 | Style B 落点 | 判定与关键源码 |
| --- | --- | --- | --- | --- | --- |
| 原生点歌结果卡 | 总览 tab 0 且叠层未隐藏时，在右列预览区底部滑出 66px 结果卡；仅当正在预览 tab 或待审核为空时显示；2.8 秒自动收起；审核通过/拒绝、新弹幕入队/待审/失败均会触发 | 成功：「点歌成功    第 N 位」（N 为待唱排位，当前演唱/暂停中的曲不计）；待审：原因如「等待主播审核」「队列已满，等待审核」；失败：如「主播已停止点歌」「请勿重复点歌」「已达个人点歌上限」「这首歌已有人点过」「点歌未通过审核」；标题含昵称/歌名，过长省略；叠层隐藏时不弹 | `CoreRuntime::request_notices()` watch → `console.rs` 100ms 轮询 → `ui.invoke_request_result`；不新增 ConsoleCommand；HTTP 源 `emit(request-feedback)` | 总览新增结果卡状态（成功/待审核/失败）；空态、叠层隐藏、待审核 tab 条件 | 已实现。`application/src/request_feedback.rs`、`console.rs`、`ui.rs`（result-card/result-timer） |
| 停止/恢复点歌 | 顶栏按钮显示「停止点歌」/「恢复点歌」（替代含义模糊的“接收点歌”开关）；停止后新观众点歌被拒；已有队列、待审核与手动加歌不受影响 | 停止中：新请求失败原因「主播已停止点歌」；恢复后重新接收；与直播设置「自动接收点歌」同一状态 | `switches-requested` → UpdateSettings(Switches)；后端 receipt「点歌与审核开关已更新」 | 总览顶栏、直播设置文案改成按钮/开关对应关系；请求结果卡写真实原因 | 已实现。`ui.rs`、`application/src/request_feedback.rs::emit_danmaku_feedback` |
| OBS 点歌反馈卡 | `/overlay` 内新增 `#request-feedback` 卡片，跟随当前叠层布局（形态/主题/自定义色/位置），不是独立页面 | 文案：点歌成功/等待确认/点歌失败；成功显示「第 N 位」；失败/待审显示原因；同一 requestId 的最终结果原位替换等待消息；每条展示 3 秒，待播队列最多 3 条，超过 12 秒过期丢弃；新场次清空；叠层隐藏、编辑模式、页面不可见时不显示；抽盲盒揭晓期间暂停 | 消费 SSE `request-feedback`（`request_feedback.rs`），不经过 RPC；`assets/overlay/feedback.js`；`overlay.js` 调 `bindRequestFeedback(events)` | 叠层反馈状态板（非 Style B 主窗口页面）；按我方旧叠层适配 | 已实现（参考 JS/契约测试）；真实 OBS 渲染未验。`assets/overlay/feedback.js`、`feedback.css`、`index.html`；`docs/KNOWN_ISSUES.md` |
| OBS 队列固定前两首滚动 | 点歌叠层队列条数超过显示上限时：当前+下一首固定，其余在窗口内逐行往返滚动；上限为设置 `listCount` 的 3–5 行（默认 5）；`band` 横带形态不显示行；隐藏/编辑/暂停窗口时不跑动画；减少动效偏好下不做位移动画 | 未超限：全部固定；超限：出现滚动窗口；行数 3/4/5；超过当前上限即进入滚动（默认上限 5，则第 6 首起）；过场 620ms、每步 3600ms；新增/移除队列行后窗口重建；`showList=false` 不显示 | `assets/overlay/overlay.js::renderRows`、`ROW_STEP/ROW_MOVE/rowLimit`；CSS `.queue-window`；服务端仍只给 state，不需要新接口 | 叠层状态板：超限滚动、固定行、3/4/5 行、减少动效；不作为主窗口页面 | 已实现（参考 JS 测试覆盖）。`assets/overlay/overlay.js`、`overlay.css`、`overlay-server/tests/http_contract.rs` |
| 角落丝带避让时钟 | 开启「角落丝带」时，状态栏/标题/元信息按丝带尺寸留白，避免时钟与状态文字被丝带压住 | 丝带文字为空回退 `LIVE`（本轮 editor.js 修正 `trim`）；`form-walkman/list/tall/band` 各自 padding；OBS 输出仍用同一布局 | 仅前端 `overlay.css`/`overlay.js`/`editor.js` 与布局字段 `deco.ribbon`、`ribbonText`；无新后端 | 叠层样式状态板（如保留丝带开关） | 已实现。`assets/overlay/overlay.css`、`editor.js` diff |

### 2.4 歌曲元数据、歌词查询/导入/候选绑定

| 功能点 | 体验/入口 | 关键状态 | 后端命令/接口 | Style B 落点 | 判定与关键源码 |
| --- | --- | --- | --- | --- | --- |
| 歌曲元数据与真实时长 | 查询歌曲信息与真实时长；库表/当前歌曲显示真实时长；点歌队列/总览当前曲查不到时显示「时长未知」而非 4:00 | `durationMs` 优先，兼容旧 `durationSec`；未知/缺失 → `durationStatus=unknown`，不使用默认 4:00；旧 `durationFallback` 清理；读取不写回；音频不下载 | provider `crates/lyrics-provider`（网易云搜索/详情、AMLL TTML DB）；应用侧 `metadata.rs`；`GET /lyrics?title&artist&durationMs&ncmId`；`durationSource` | 曲库/总览当前曲/队列/歌词页新增「时长未知」态；不把进度条画成可拖动 seek | 已实现（provider 单测/契约用假 provider；真实外网未验）。`lyrics-provider/src/lib.rs`、`provider.rs`、`application/src/metadata.rs`、`domain/src/state.rs`（playback_clock） |
| 原生歌词面板（设置 tab 4） | 「歌词与歌曲信息」卡：当前歌曲（歌名可复制、歌手/时长）、来源/状态、可粘贴 LRC/文本、选择文件、填入原创测试 LRC、导入到当前歌曲、刷新歌词状态、复制歌词 OBS 地址、预设/授权说明；查看歌词预览需在叠层编辑「歌词版」或请求面板 | 打开只读本地导入（`localOnly=1`，绝不自动请求第三方）；「尚未查询当前歌曲歌词」；查询中「正在后台查询…」且界面可操作；找到显示「已找到歌词」；失败/空态按下方分类；无当前歌曲不能查询/导入/绑定；「本地歌词服务已连接」仅代表本机服务可用，不代表第三方健康；不提供登录/扫码按钮 | 前端 `LyricsSettingsCard`（`editor.slint`，`ui.rs` tab 4）；bridge `lyrics_catalog`、`lyrics_panel(LocalOnly)`、`lyrics_url`、`import_lyrics`、`pick_lyrics_file`；HTTP `GET /lyrics/current?localOnly=1`、`GET /lyrics/sources`、`POST /lyrics/import` | **建议新增页/子页「歌词与歌曲信息」**；若塞进直播设置，至少要独立卡片入口和全部状态 | 已实现（原生 Slint + HTTP 桥）；真实 Windows 文件选择未验。`editor.slint`、`ui.rs`、`console/lyrics.rs`、`backend.rs`、`lyrics.rs` |
| 查询来源、超时、缓存、重试 | 点击「刷新歌词状态/查询当前歌曲歌词」才显式查询；先本地导入，再 AMLL TTML（逐词）→网易云 LRC（逐行）；返回来源、缓存命中、尝试列表 | 来源状态：found/not_found/timeout/rate_limited/unauthorized/unavailable/invalid；聚合来源：local-miss/ambiguous/binding-invalid 等；超时 4 秒/总预算 9 秒；来源限速 250ms（网易云）、200ms（AMLL）；缓存命中 6 小时、确认未找到/无效负缓存 30 分钟、暂时失败短缓存默认 5 秒；同 key 并发合并、最多 256 条；瞬时失败（超时/限流/网络/5xx）最多 3 次、200ms 起指数退避上限 2s、受总预算约束；401/403 不重试；混合 `invalid`+可恢复失败不会被降级为 30 分钟负缓存 | `crates/lyrics-provider/src/provider.rs`、`cache.rs`；`GET /lyrics/current` 响应 `lookup.attempts`；原生 `lyrics_panel` 的 `attemptSummary/attemptDetail`；无登录/扫码实现 | 歌词页显示查询尝试摘要/详情；错误分类不要合并成一个“失败” | 已实现（假 provider/契约；真实在线未验）。`docs/USER_GUIDE.md §3.1`、`docs/KNOWN_ISSUES.md §2.6`、`provider.rs`、`console/lyrics.rs` |
| 本地歌词导入 | 粘贴 LRC/文本或选择 `.lrc`/文本文件；本地保存 `local-lyrics.json`；成功/替换立即发 `lyrics` SSE，已打开叠层按 `itemId`+`lyricsRevision` 自动刷新 | 无当前歌曲：「当前没有歌曲，无法导入歌词」；空文本：「请先粘贴 LRC/文本歌词，或选择文件」；超限：200 条 / 8 MiB 文件 / 256 KiB 文本 / 4000 行 → 拒绝且保留原文件；导入成功提示行数/文件名；读取文件失败保留草稿；明文、仅本机、不上传、不加密 | bridge `import_lyrics`、`pick_lyrics_file`、`read_lyrics_file`；HTTP `POST /lyrics/import`（sessionId、itemId、songId、title、artist、text、filename）；`local-lyrics.json`（原子替换+备份）；SSE `lyrics` 带 itemId/revision | 歌词页导入区：空、加载、成功、超限、读文件失败、隐私说明 | 已实现（参考契约测试；真实文件对话框未验）。`overlay-server/src/lyrics.rs`、`docs/USER_GUIDE.md §3.1`、`console/lyrics.rs` |
| 导入草稿冻结/改绑 | 输入、选文件或填入测试 LRC 时草稿绑定当时歌曲；切歌后草稿保留并冻结，默认不写入新歌；可切回原歌曲继续，或点「改绑到当前歌曲」 | 冻结提示「已保留其他歌曲的导入草稿，不会写入当前歌曲：<owner>」；改绑成功「已将导入草稿改绑到当前歌曲…（尚未导入，点击「导入到当前歌曲」后生效）」；无当前歌曲不可改绑；改绑后仍未写入，需再点导入 | 纯 UI/会话状态（`lyrics-draft-frozen`、`lyrics-draft-owner`、`rebind-lyrics-draft`）；真正入库仍 `POST /lyrics/import` | 歌词页必须有「草稿属于旧歌曲/改绑」状态板 | 已实现（参考测试）。`console/lyrics.rs`、`editor.slint`、`draft.slint` |
| 同名多候选与「绑定并补全」 | 同名多候选不自动选取；显示候选（歌名、歌手、时长、选中态），可「只读预览」；确认后显式「绑定并补全」 | 预览只更新预览面板，不写库/不绑定；绑定请求捕获点选时 `sessionId/itemId/songId/title/artist/expectedRevision/idempotencyKey`；切歌/换场/修订变化后过期请求在查询前和写入前均被拒绝；已有明确 songId 的队列项不会被同名候选覆盖；成功分别返回 `bindingSaved`/`metadataSaved`，四种组合对应文案：已绑定+已补全 / 已绑定但元数据未写回（给出原因）/ 未新增绑定但补全 / 未新增绑定且未写回 / 无需写回；候选已不在当前列表 → 错误「所选候选不在当前同名候选中」；ack 结果与请求目标不一致 → 丢弃并报「候选绑定结果与请求目标不一致，已丢弃」；绑定持久化到队列条目（域事件 `queue_bind_song`，重载/重启保留）；只补缺失的歌手/时长等元数据，不覆盖已有值、不改队列原始 songId；绑定前未绑定本地歌词迁移到所选稳定 songId，不匹配其他候选/条目/场次 | provider 候选查询 → 原生 `resolve_lyrics_candidate`；HTTP `POST /lyrics/current/resolve`（必须带 `expectedRevision` 与 idempotency key；可带 `candidateSongId`）；响应 `bindingSaved`、`metadataSaved`、`writebackBlock/reason`、`songId`；库更新走 library_tx；队列绑定 `queue_bind_song` | 歌词页候选区：无候选、待选择、只读预览中、绑定中、四类成功/失败组合、过期竞态、已有 songId 禁止选择 | 已实现（参考应用层/服务端/原生测试；真实外网未验）。`overlay-server/src/lyrics.rs`、`application/src/metadata.rs`、`queue_binding.rs`、`console/lyrics.rs`、`domain/src/reducer.rs` |
| 新场次/修订隔离与旧数据 | 本地歌词按 `(sessionId,itemId)` 复合身份持久化（schema v3）；新场次复用 `q_N` 不串旧歌词；旧版无 sessionId 的本地条目保留但不自动归属新场次；根级 `lyricsRevision` 贯穿 `/state`、状态 SSE、`/lyrics/current` 与 `lyrics` SSE；叠层拒绝旧修订响应/事件；后端对迟到响应按请求代次丢弃 | 当前曲目切换时：查询/导入的旧结果丢弃；提示「当前曲目已切换，旧歌词已丢弃，请刷新」；导入结果未显示到新歌「…但当前曲目已切换，旧歌词已丢弃」；旧修订不会覆盖新歌词；重连后修订更新会重新查询 | `slint` 根级 `lyricsRevision`；`console/lyrics.rs` 请求代次/身份校验；`overlay-server/src/lyrics.rs` 写前校验；存储 schema v3 | 歌词页/叠层状态板补「切歌后旧结果丢弃/重连刷新」；不暴露内部修订号给普通用户（可只在调试/说明中） | 已实现（参考单测/契约测试）。`docs/USER_GUIDE.md §3.1`、`console/lyrics.rs`、`overlay-server/src/lyrics.rs`、`assets/lyrics-overlay/lyrics.js` |
| 失败分类的用户文案 | 当前曲名/来源/时长/状态/尝试明细都要真实显示；不能把来源未收录说成“服务未连接”，也不能把本地未导入说成“未找到” | 已见文案：`已找到歌词`、`未找到歌词`、`本地未导入（未请求第三方来源）`、`同名歌曲待选择（未查询来源）`、`歌曲绑定失效（未查询来源）`、`查询超时（暂时失败，可重试）`、`来源限流（暂时失败，可重试）`、`来源需要授权（当前不支持登录/扫码）`、`歌词来源不可用`、`歌词格式无效`；`尚未查询`/`未查询（不会自动请求第三方来源）`；空态文案区分“尚未查询”“当前歌曲没有可显示歌词”“无法加载歌词预览”；`authNote` 明确无登录/扫码；来源列表 `loginSupported=false, qrSupported=false` | `crates/desktop-ui/src/lyrics.rs` 标签映射；`overlay-server/src/lyrics.rs` 状态码；`GET /lyrics/sources`；`GET /lyrics/preview?mode=fixture\|empty`（仅预览虚构数据） | 歌词页/预览区分“仅预览（虚构/空态）”与“当前歌曲”；不把 fixture 画成真实数据 | 已实现（fixture/空态是仅预览，不是真实查询结果）。`lyrics.rs`、`console/lyrics.rs`、`overlay-server/src/lyrics.rs::lyrics_sources` |

**接口速查（歌词）**

| 接口/命令 | 作用/要点 |
| --- | --- |
| `GET /lyrics/current` | 当前曲歌词/元数据；`?localOnly=1` 只读本地导入；`?candidateSongId=…` 只读预览候选；GET 不写库、不触发 SSE |
| `POST /lyrics/current/resolve` | 显式绑定/补全；需捕获身份 + `expectedRevision` + 幂等键；写前校验过期；返回 `bindingSaved`/`metadataSaved`；只写缺失元数据 |
| `GET /lyrics?title&artist&durationMs&ncmId` | 只读歌词/元数据查询入口（兼容旧查询）；不下载音频 |
| `GET /lyrics/config` | 返回 `assets/lyrics-overlay/presets.json` 同一配置（`defaultPreset` + 4 个预设的 label/description/variables）；失败时前端回退 `./presets.json`，再回退内置 amll_like |
| `GET /lyrics/sources` | 来源与授权说明：`loginSupported:false`、`qrSupported:false`、`authNote`、sources 列表 |
| `POST /lyrics/import` | 导入/替换本地 LRC/文本；字段 sessionId/itemId/songId/title/artist/text（或 lrc/content）/filename；超限拒绝保留原文件；成功发 `lyrics` SSE |
| `GET /lyrics/preview?mode=fixture\|empty` | **仅预览**的虚构歌词/空歌词；不代表真实歌曲 |
| bridge `lyrics_catalog` / `lyrics_panel` / `lyrics_panel_for_candidate` / `resolve_lyrics_candidate` / `import_lyrics` / `pick_lyrics_file` / `read_lyrics_file` / `lyrics_url` | 原生 Slint 不经过 `ConsoleCommand`，而是这些可注入的 `ConsoleBridge` 方法；`console/lyrics.rs` 在后台任务返回后按 `sessionId/itemId/请求代次` 丢弃过期结果 |
| 事件 `lyrics` / 根级 `lyricsRevision` | 导入或替换成功后推给打开的叠层；`/state`、SSE state、`/lyrics/current` 根级修订一致；`assets/lyrics-overlay/lyrics.js` 拒绝旧修订 |

### 2.5 独立歌词叠层 `/lyrics-overlay` 与预设

| 功能点 | 体验/入口 | 关键状态 | 后端命令/接口 | Style B 落点 | 判定与关键源码 |
| --- | --- | --- | --- | --- | --- |
| 独立路由与旧版保留 | OBS 另加浏览器源 `http://127.0.0.1:<port>/lyrics-overlay`；旧 `/overlay` 路由与视觉保持不变，可同时使用；普通浏览器 `?preview=1` 预览深色背景 | `/lyrics-overlay` 与 `/lyrics-overlay/*` 静态资产；`/overlay` 不被歌词路由替换；OBS 中默认透明 | 服务端路由 `overlay-server/src/lib.rs`（`/lyrics-overlay`、`/lyrics-overlay/{*path}`）；资产从 `assets/lyrics-overlay/` 内嵌；`assets.rs` 指向该目录 | 建议新增歌词样式/预览板，但**不要改旧 `/overlay` 静态页**；是否把它纳入 Style B 由用户口径确认 | 已实现（路由/静态资产/契约测试）；真实 OBS 渲染未验。`lib.rs`、`assets.rs`、`lyrics_overlay_contract.rs` |
| 同步与高亮规则 | 监听 `/events` 与 `/state`，优先 canonical `playback`（currentTimeMs/observedAtMs/paused/durationMs/positionSource），缺字段才回退旧 startedAt/pausedAcc/pauseStart；仅 `status=singing` 且已有 `startedAt` 才高亮当前行；暂停冻结；已入队显示「等待开唱」；`positionSource=host-clock` 是宿主计时不是音频时钟，`seekSupported=false` | 未开唱：等待开唱，不高亮；暂停：冻结进度；结束：不写进度；未知时长：「时长未知」；无真实歌曲时长不用 4:00；无播放器 seek 集成，不伪造可拖动；长句先按 `--ly-line-scale` 缩放（0.58–1）再换行；封面只用渐变占位（状态有合法 cover URL 时显示） | 前端 `assets/lyrics-overlay/lyrics.js`；服务端 `application/src/playback.rs`、`domain/src/playback.rs`、`state.rs` 的 `playback`；`seekSupported:false`；`GET /lyrics/current` | 歌词预览/状态板标出等待、演唱、暂停、结束、未知时长、帧刷新；不画 seek 拖动条为可用 | 已实现（JS 时钟单测 + HTTP 契约）；真实 OBS/音频时钟未验。`assets/lyrics-overlay/lyrics.js`、`tests/lyrics-overlay/playback-clock.test.mjs`、`docs/KNOWN_ISSUES.md §2.6` |
| 空态、失败与重试 | 拿不到歌词仍显示当前歌曲 + 明确空态 +「重新查找歌词」按钮；源失败显示来源和状态；SSE 断线自动退避重连；瞬态失败自动重试 | 不自动重试：`unauthorized`、`not_found`、`local-miss`、`ambiguous`、`binding-invalid`；瞬态失败（timeout/rate-limited/unavailable/5xx）自动 1s、2s 最多 2 次；SSE 断线 1s 起指数退避上限 10s；手动点击立即重试；空态、暂停、隐藏、加载中不残留旧高亮 | `lyrics.js` 的 EventSource/重试计时；`/events` SSE；`GET /lyrics/current`；`lyrics` SSE；无新后端命令 | 歌词页/叠层状态板列空态、瞬时失败、不重试分类、SSE 断开/重连 | 已实现（JS 契约测试）；真实网络/OBS 未验。`assets/lyrics-overlay/README.md`（部分行为过时，见 §7）、`lyrics.js`、`tests/lyrics-overlay/*` |
| 4 套预设与切换 | URL `?preset=`：默认 `amll_like`、`clean_transparent`、`ktv_glow`（可 `&accent=%23ff4fa3`）、`soft_neon`；未知预设回退配置 defaultPreset；别名：`amll`/`amll-like`、`clean`/`clean-transparent`/`transparent`/`obs`、`ktv`/`ktv-glow`、`neon`/`soft-neon`；`?preview=1` 深色预览 | 预设配置来自 `GET /lyrics/config`；前端加载失败回退 `./presets.json`，再失败用 CSS 内置默认值；预设按钮无数据时提示「未加载到歌词预设（请检查本地歌词服务）」；复制 URL 含当前 preset；复制成功/失败状态见 2.4；`accent` 非法忽略 | `assets/lyrics-overlay/presets.json`（version/defaultPreset/每项 id,label,description,variables）；`overlay-presets.js` 的 `applyPreset()`；CSS 变量 `--ly-*` 与 `data-amll-role` 钩子；`GET /lyrics/config` | 叠层样式面板的「歌词版」切线：预设按钮 + 说明 + 复制 OBS 地址 + 9:16 预览；不要求还原全部 CSS 变量编辑 | 已实现（预设/变量单测）。`presets.json`、`overlay-presets.js`、`assets/lyrics-overlay/README.md`、`console/lyrics.rs` |
| 预设一览 | ① `amll_like` AMLL 聚焦：当前行居中聚焦、逐词高亮、翻译/音译、封面渐变背景；② `clean_transparent` OBS 透明歌词：顶部透明、底部轻黑渐变、安全边距、长句缩放/换行；③ `ktv_glow` KTV 扫光：当前行按进度扫光、描边/柔光、可用 accent 换主色；④ `soft_neon` 柔光霓虹：圆角玻璃卡片+双色光晕、信息克制 | 每套的 label/description：AMLL 聚焦 / OBS 透明歌词 / KTV 扫光 / 柔光霓虹 | 同上 | 作为歌词版预设选择器四项；默认选中 `amll_like` | 已实现。`presets.json`、`assets/lyrics-overlay/README.md` |
| 文档缺口 | `assets/lyrics-overlay/README.md` 仍写“GET /lyrics/current 查询 AMLL 后回退网易云；同名多候选拒绝写回”，没有说明本地优先、候选显式绑定、复合身份/修订与文案细节；以 `docs/USER_GUIDE.md §3.1` 为准 | README 旧、实现新；不要按旧 README 画“多候选只能拒绝” | 文档修订待办 | 文档缺口（需同步更新 lyrics-overlay README，不能当成实现缺失） | `assets/lyrics-overlay/README.md` vs `docs/USER_GUIDE.md §3.1`、`README.md` 歌词段 |

### 2.6 桌面自更新

| 功能点 | 体验/入口 | 关键状态 | 后端命令/接口 | Style B 落点 | 判定与关键源码 |
| --- | --- | --- | --- | --- | --- |
| 检查稳定版 | 启动时自动检查；关于页「检查更新」/错误后「重新检查」；「发行说明」打开 GitHub Releases 最新页（不受更新阶段限制） | 阶段：`idle`→`checking`（按钮“正在检查…”）→`latest`（“暂无更高版本”）/`available`（“发现新版本”，按钮“下载 vX”）/`error`（“重新检查”，错误文案）；只接受高于当前版本的正式稳定版（拒绝 draft/prerelease/非官方 release 标签/非官方下载域）；网络错误/超时/403 限流/404 无资产都有具体错误；当前版本从 Cargo 注入 | UI 回调 `check-update`、`open-release`；`crates/app/src/update.rs::bind`；GitHub API `crates/app/src/update/github.rs::check/select` | 关于与更新页新增「版本更新」卡：检查/最新/发现新版本/错误；不自动下载 | 已实现（单测/组件测试）；真实 GitHub 网络未在本轮验证。`update.rs`、`update/github.rs`、`ui.rs` tab 8 |
| 下载与校验 | 点「下载 vX」：下载进度 0–100%，完成后“正在校验并解压更新…”；校验失败→error，可重新检查；不能下载非最新正式版 | `downloading`：按钮“下载中 N%”，进度条；`available` 中可下载；`ready` 后按钮变「重启并更新」；下载 URL 仅允许 GitHub 官方 release CDN 重定向；大小上限、ZIP 条目/路径安全、manifest schema/product/version/platform/packageRoot/entryPoint/hashAlgorithm/重复文件校验；ZIP 外层与 `.sha256` 侧车、GitHub digest 与侧车必须一致；归档/校验失败给出具体原因（“SHA-256 校验失败，请重新检查更新”等） | `github::download/prepare`；`update/install.rs::prepare/unpack`；目标名 `zhouzhou-native-v{version}-windows-x64.zip`；源资产必须唯一、未就绪/来源无效拒绝 | 关于页 `downloading` 进度条、`error` 重新检查；不要用假进度 | 已实现（github/install 单测）；跨正式版本实测待发布后验证。`update/github.rs`、`update/install.rs`、`update.rs` |
| 重启并更新/备份回滚 | `ready` 后点「重启并更新」：仍在直播则拒绝并提示；先保存设置，失败则「设置保存失败，请修正后再重启更新」；随后“正在安装并启动新版本…”，退出旧进程由新进程等待 PID 后启动；仅允许从原程序名 `zhouzhou-radio.exe` 更新；安装目录备份旧 `.exe`、`assets/fonts/manifest.json` 与清单声明的字体；替换/启动失败自动回滚；备份目录 `.zhouzhou-backup-*` 保留 | `ready` 阶段按钮禁用条件：live（提示「更新已备好，请在结束直播后重启安装。」）；`installing` 禁用；失败文案区分“回滚成功，已恢复原版本”与“回滚异常，备份位于 …”；成功启动新进程无成功 toast；不替代用户正在直播的结束确认；仅在正常非 `--editor-preview` 构建绑定；不更新数据目录 | `update.rs` 绑定 `install-update`；`install.rs::Prepared::install/wait_for_parent/restart_args`；环境变量父 PID；锁 `.zhouzhou-update.lock`；备份旧文件 | 关于页 ready/live 阻塞、installing、安装失败回滚、备份路径提示；明确“只替换 exe 与字体” | 已实现（install 单测）；真实跨版本升级/回滚未验。`update/install.rs`、`update.rs`、`docs/USER_GUIDE.md §1.2`、`docs/KNOWN_ISSUES.md §1` |
| 更新覆盖范围提醒 | 本轮实现只替换：`zhouzhou-radio.exe`、`assets/fonts/manifest.json`、manifest 列出的字体；**不替换** `assets/overlay`、`assets/lyrics-overlay`、许可/文档/脚本/其他 assets | 手册升级需先退出托盘并备份数据目录，再从 ZIP/新目录手动替换；自动更新不能把新的叠层/歌词资产带过去（除非未来扩展清单）；我方保留旧 overlay 时尤其要手动维护；升级前保留旧版与旧 ZIP 以回退 | `install.rs` 文件白名单 `extract(EXE)`、`extract(FONTS)` 及 font 文件；`docs/USER_GUIDE.md`/`packaging/README` 手动升级步骤 | 关于页保留手动升级/备份说明；不要宣称自动更新会更新叠层/歌词资源 | 部分/文档缺口：自动更新覆盖范围与“升级后获得全部新资源”的直觉不一致；参考本轮未扩展。`update/install.rs`、`packaging/windows/README.md` |

### 2.7 连接器诊断与安全修复

| 功能点 | 体验/入口 | 关键状态 | 后端命令/接口 | Style B 落点 | 判定与关键源码 |
| --- | --- | --- | --- | --- | --- |
| `/diagnostics` 诊断 JSON | 无原生页面入口；由 `packaging/windows/diagnose.ps1` 或 HTTP 调用；返回服务、SDK、DyHub、OBS、queue、playback、ingress、connectors、checks、summary | `summary` 有 ok/warn/error 计数；`checks[]` 每项含 id/status/title/detail/fix；`ok=false` 当有 error；明确区分“已连接/已入队/状态机计时”与“真实播放已确认”：`playback.confirmed` 始终 false（当前无音频/推流回执）；不返回房间 ID 原文、弹幕内容、原始错误文本、签名、`dyhubSecret`、OBS 密码；`configuration` 只给非敏感布尔 | `GET /diagnostics`（`overlay-server/src/diagnostics.rs::build`，路由 `lib.rs`）；旧版回退 `GET /health`；`GET /health` 仍保留 | 直播设置/关于若加“检测连接”，需新增原生 bridge 命令读取 `/diagnostics`（当前无 ConsoleCommand）；状态板：检测中、ok/warn/error、修复建议、无诊断/旧服务降级；**不要画成已接入** | 部分：后端已实现，原生 Slint 未接入；PowerShell 脚本可用。`overlay-server/src/diagnostics.rs`、`packaging/windows/diagnose.ps1`、`docs/USER_GUIDE.md §7` |
| `diagnose.ps1` 与 `-Fix` | `packaging/windows/diagnose.ps1 -Port 8787 [ -DataDir … -Executable … -OutputDirectory …] [-IncludeRawLogs] [-Fix]`；控制台打印检查项、修复建议；生成 `diagnostics-summary.json`、`checks.json`、`repairs.json`；加 `-Fix` 后生成 `diagnostics-after-summary.json` | 默认仅收集白名单元数据；`-IncludeRawLogs` 才多收三个诊断日志且提示人工检查；`-Fix` 只在条件明确匹配时：DyHub 已配置可达但异常 → `POST /fix/reconnect`（仅重连/注册 Webhook）；OBS 已连接但叠层检查未过 → `POST /obs/sync-bounds`（仅同步 OBS 源边界）；修复后自动重查一次；不改 settings.json、不改 OBS 配置、不重启进程、不自动安装 OBS；不误把“本地服务无效”判为“OBS/采集成功” | 脚本调用 `/health`、`/diagnostics`、`/fix/reconnect`、`/obs/sync-bounds`；服务端路由 `lib.rs`；`diagnose.ps1` 输出文件与 `-Fix` 逻辑 | 直播设置已有“检测连接”静态按钮。若保留，必须映射到该脚本/HTTP 能力或移除；原生 UI 修复入口暂缺 | 部分（脚本已实现，原生 UI 未接）；默认脱敏已实现。`packaging/windows/diagnose.ps1`、`overlay-server/src/lib.rs`、`docs/USER_GUIDE.md §7`、`packaging/windows/README.md` |

### 2.8 便携打包校验

| 功能点 | 体验/入口 | 关键状态 | 命令/接口/文件 | Style B 落点 | 判定与关键源码 |
| --- | --- | --- | --- | --- | --- |
| 便携包清单与校验和 | 发行 ZIP 保留顶层目录 `zhouzhou-native-v<version>-windows-x64/`；包内 `manifest.json`（schemaVersion/version/buildTimeUtc/sourceRevision/platform/packageRoot/entryPoint/hashAlgorithm/documents/files）与 `SHA256SUMS.txt`（标准 sha256sum 文本，按路径 ordinal 排序，覆盖全部载荷与 manifest，不含自身）；ZIP 同名 `.zip.sha256` 侧车 | 缺少必需文档/版本不匹配/字体清单/许可文本/重复或遗漏文件/额外未列文件/不安全路径或 ZIP 顶层/校验和侧车与 ZIP 名不一致/哈希不符 → 失败；`documents.pdf` 可为空数组（无 PDF 不失败）；`VERSION.txt` 的版本/sourceRevision 与清单一致；ZIP 只写文件条目；拒绝覆盖既有 dist 产物；失败清理临时 staging 与坏 ZIP | `packaging/windows/package-portable.ps1`；`packaging/windows/build-release.ps1`；`dist/zhouzhou-native-v<version>-windows-x64{/,.zip,.zip.sha256}`；`manifest.json`、`SHA256SUMS.txt`、`VERSION.txt` | 不属于主窗口页面；若在关于页展示版本/校验信息，只展示真实 release 链接或本地文件，不伪造校验结果 | 已实现（脚本语法/CI；真实发行包未在本轮构建验证）。`packaging/windows/package-portable.ps1`、`README.md` |
| 校验工具与无 PDF 修复 | 开发者/发布者运行 `verify-package.ps1 -PackagePath <zip或目录> [-SidecarPath …] [-RequireZipChecksum]`；直接读 ZIP 不解压；目录模式不要求目录名等于 packageRoot | 默认发现同名侧车就校验，`-RequireZipChecksum` 强制侧车存在；逐条目重算 SHA-256；核对 manifest、SHA256SUMS、所有载荷大小/哈希、无遗漏/无额外、VERSION、文档（快速上手/用户指南/实际 PDF 列表）、字体清单、必需许可/法律文件、顶层目录/路径安全/ordinal 排序；`692a5a3` 修正无 PDF 时失败；校验通过不等于运行验收 | `packaging/windows/verify-package.ps1`；`packaging/windows/README.md` 的命令示例；CI 步骤 | 工具不在 Style B 页面；若关于页提供“校验安装包”入口需另行设计，默认不新增 | 已实现（脚本/CI）；未在本轮执行真实包校验。`verify-package.ps1`、`packaging/windows/README.md` |
| 构建与 CI | `build-release.ps1` 生成开发构建目录（明确 NOT FOR PUBLIC DISTRIBUTION，排除用户数据）；`package-portable.ps1` 在干净已提交工作区生成 ZIP；CI 新增 `node tests/lyrics-overlay/presets.test.mjs`，并跑 PowerShell 语法检查、fmt、clippy、全 workspace 测试、Release build | Node 缺失会导致 CI 的预设测试失败；工作区不干净或非 Windows x64 拒绝打包；旧 `installer.nsi` 在本轮被删；CI 失败不能 continue-on-error | `.github/workflows/ci.yml`、`packaging/windows/build-release.ps1`、`package-portable.ps1` | 不影响静态页面；实现同步时 CI 需一起更新 | 已实现（配置）；本轮未运行。`.github/workflows/ci.yml`、`packaging/windows/README.md` |

### 2.9 其他新功能/行为变化（非独立 UI 控件，但影响状态与实现）

| 功能点 | 用户可见点 | 接口/来源 | Style B 影响 | 判定 |
| --- | --- | --- | --- | --- |
| 播放确认与动作幂等/回放恢复 | 重启或重放后保留演唱中/休息/挂起/待审核与计时；重复点击 F1/F5/移动等不会重复生效或让旧 `song_finish`/`song_skip` 消耗错歌；总览/队列不会因旧请求闪回 | `application/src/lib.rs`（幂等/回放）、`domain/src/state.rs`、`stats.rs`；`4a7b183`、`0cb9dcd`、`d2fdcec`、`6824833` | 只增强现有加载/恢复/冲突态，不新增页面；队列/统计的错误计数更可信 | 已实现（域/应用单测） |
| canonical 播放时钟与 seek 边界 | 当前曲计时/进度按服务端 canonical `playback` 推导；暂停冻结；总时长未知显示未知；当前 `seekSupported=false`（无音频播放器集成）；歌词叠层优先消费它 | `domain/src/playback.rs`、`application/src/playback.rs`、`domain/src/state.rs`；`/state` 的 `playback` | 总览进度条只展示，不画可拖动 seek；未知时长用「时长未知」而非 4:00；空态/暂停/结束状态的进度说明同步 | 已实现（单测/契约；音频/真实播放未验） |
| 队列状态与统计口径 | 队列条目区分待唱/挂起/已唱；`queue_suspend`/`queue_resume` 写入统计 fold；`queue_clear` 同时清挂起；旧/错 `song_finish`/`song_skip` 不计入当前曲 | `domain/src/stats.rs`（+93 行）、`reducer.rs`；`0cb9dcd`、`13d016e`、`a94a4b8` | 统计页无需改版；队列“已挂起”计数、失败/跳过“—”不写 0 的口径继续保留；清空确认文案含挂起数量 | 已实现（测试）；不改变页面结构 |
| 侧栏计数对齐 | 原生侧栏：点歌队列显示 `waiting-count`（待唱数）、待审核显示 `pending-count`、弹幕事件显示事件数、本地曲库显示曲目数；队列 tab 与侧栏数字来源分开 | `ui.rs` NavButton 绑定；`86a28e7` | 现有 README 只画「点歌队列 4 / 本地曲库 8」两个示例角标；需明确新的计数语义（至少把待审核/待唱拆开或在稿加 badge 说明），不能把 4 写成待审核数 | 已实现（参考）；我方静态稿需定义 |
| 性能/稳定性（非 UI） | 降低 runtime snapshot 开销；重连退避；歌词查询后台化；不因歌词/OBS 阻塞主操作 | `application/src/lib.rs`、`console/lyrics.rs`、`overlay-server/src/lyrics.rs`；`13d016e`、`c95a114` | 静态稿不新增控件；加载态保持“界面可操作” | 已实现/部分（性能目标未验收） |
| 发行/文档清理 | v0.1.5 删除旧安装器 `installer.nsi`、旧验收截图/文档；README/快速上手/用户指南/已知问题更新；版本号 0.1.5 | `340bfd3`、`d9ac6f3`；`git diff --stat` | 静态稿/规范/README 版本号需与同步后的 Cargo 版本一致，不能继续写 v0.1.1；关于页“首版不提供自动升级”必须改 | 已实现（参考仓库文件变更）；我方文档待更新 |

---

## 3. 对现有静态稿、README、page-spec 的逐页改版清单

### 3.1 现有文件逐项修改

| 现有文件 | v0.1.5 需要的新增/修改 | 需新增的状态板（建议文件名） | 依据 |
| --- | --- | --- | --- |
| `page-overview.html` | **改版**：去掉/合并独立「最近已唱」卡，改用共享队列面板（待唱/已挂起/已唱三 tab + 计数）；加入「挂起」动作；加歌区采用 v0.1.5 搜索/盲盒模式并显示 `Ctrl + K`、字数计数、复制歌名提示；顶栏把「接收点歌」改为明确的「停止点歌/恢复点歌」与「点歌审核」；当前曲未知时长显示「时长未知」，进度条标明仅展示不可 seek；右列待审核保留逐条通过/拒绝，F6/F7 只给首行；新增结果反馈卡（成功/待审/失败） | `states-overview-queue.html`：queue-empty/held-empty/sung-empty、盲盒模式、超限、队列已变化、结果卡三态 | `ui.rs`（QueuePanel、result-card）、`queue.slint`、`request_feedback.rs`、`docs/USER_GUIDE.md §1.2` |
| `page-overview-empty.html` | **改版**：空队列 tab 各自的空态（待唱/已挂起/已唱）；修正输入为空时 `+ 盲盒` 可进入模式（参考 v0.1.5）；未配置房间/未开始直播/叠层隐藏/结果卡不出现；未知时长文案；顶栏开关新文案 | 可与 overview 状态板合并；至少补「盲盒模式无标签」「已挂起 0」「已唱 0」「结果卡不显示」 | `queue.slint`、`request_feedback.rs`、`ui.rs` |
| `page-queue.html` | **较大改版**：接入共享 QueuePanel 三 tab（待唱/已挂起/已唱）；加「挂起」「恢复到队尾」「移除」；六状态记录改为「点歌记录」子视图/二级入口，不与三 tab 混为同一层；加歌区搜索建议、盲盒模式、20 字计数/超限、长曲目选择提示、复制 toast；逐条审核保留；错误冲突（队列已变化、候选操作已过期等）状态；清空确认含挂起数；已唱不再混入失败/跳过 | `states-queue-queue.html`：待唱/已挂起/已唱/记录空态、队列已变化、超限/旧长曲目、挂起中曲目、盲盒未揭晓、清空/恢复等 | `queue.slint`、`ui.rs`、`backend.rs`、`widgets.slint`、`docs/USER_GUIDE.md §1.2` |
| `page-danmaku.html` | **小改**：弹幕命令新增挂起/恢复结果的最终动作与原因（已挂起/已恢复/忽略）；“仅点歌指令”与现有筛选仍按参考现状（完整筛选是旧缺口，勿画成已实现）；失败/跳过/拒绝原因与 20 字截断同步；标题复制提示 | `states-danmaku.html`：未配置房间、连接失败/重连、仅点歌筛选为空、未记录字段、超长原文、挂起/恢复事件、待审核人工处理后最终动作更新 | `domain/src/danmaku.rs`、`application/src/lib.rs`、`ui.rs`（tab 9） |
| `page-live-admin.html` | **小改**：版本号；核对 v0.1.5 未改变场次 UI 结构（删除旧验收文件不影响页面）；保留记录条数/恢复来源/导出路径等既有内容；复制链去重、当前场次不可恢复/删除说明继续 | `states-live-admin.html`：无历史、只有当前场次、导出失败/路径过长、新建/恢复/删除成功与失败、当前场次禁用原因 | `ui.rs`（tab 11）、`docs/USER_GUIDE.md §1.3` |
| `page-stats.html` | **小改**：无 v0.1.5 新控件；版本号；确认统计口径在挂起/清空/旧完成事件下仍是“挂起不计待唱、清空同时清挂起、旧完成/跳过不计入”；排行歌名可复制；跳过/失败无数据用「—」不用 0 | `states-stats.html`：周/累计/观众空、完成率分母 0、读统计失败保留上次、长排行滚动、窄窗 | `domain/src/stats.rs`、`ui.rs`、`page-spec.md §1.5` |
| `page-live-settings.html` | **改版**：现有「检测连接/保存设置」需映射到真实能力或移除；保存设置自动保存（可保留显式保存/撤回补口说明）；检测连接应走 `GET /diagnostics`（原生 bridge 当前未接入，不能写成已可用）；新增「歌词与歌曲信息」入口或摘要卡（无当前歌曲/未连接本地服务/已连接本机但非来源健康/无登录扫码）；停止点歌/自动接收点歌双处一致；连接状态区分未配置/连接中/已连接/失败/重连；数据根 `%LOCALAPPDATA%\舟粥电台\data` | `states-live-settings.html`：房间未配置、SDK 未接入/连接失败/重连、DyHub 不可达、OBS 配置缺失、保存失败、数据目录缺失、检测中/ok/warn/error、歌词服务不可用 | `ui.rs`（tab 4）、`console.rs`、`diagnostics.rs`、`diagnose.ps1`、`docs/USER_GUIDE.md §7` |
| `page-rules.html` | **改版（小）**：试输入支持新说法与挂起/恢复结果（「挂起自己的歌曲」「恢复到队尾」）；20 字截断/超限提示；空输入/普通弹幕/盲盒/未知状态；自动保存失败保留输入与提示；不要新增规则字段（v0.1.5 未增队列/审核规则） | `states-rules.html`：未输入、普通弹幕、点歌/盲盒、挂起/恢复、超限截断、保存失败、窄窗 | `console.rs::on_preview_danmaku`、`domain/src/danmaku.rs`、`ui.rs`（tab 5） |
| `page-hotkeys.html` | **小改**：8 个功能键无新增；明确 `Ctrl+K` 是窗口内搜索快捷键、不属于全局功能键列表；录制/冲突/注册失败/无热键迁移态继续；版本号 | `states-hotkeys.html`：录制中、非法键、重复键、注册失败 warning、无全局热键、重置默认、窄窗 | `ui.rs`（tab 6）、`console.rs`、`docs/USER_GUIDE.md §2` |
| `page-library.html` | **改版**：曲库新增/编辑弹窗加 20 字计数与超限禁用；旧长标题编辑时“歌名不变可保存其他字段”的特殊态；批量导入超限显示第 N 首错误；歌名点击复制；歌手/时长可被候选绑定补全后显示；保留现有标签/盲盒池筛选 | `states-library.html`：曲库空、旧长标题编辑、歌名超限、批量导入第 N 首超限/空内容、删除失败、过滤无结果（已有 page-library-empty）、窄窗表格 | `application/src/lib.rs::library_op`、`song_title.rs`、`ui.rs`（tab 3/10）、`console.rs` |
| `page-library-empty.html` | **小改**：搜索无结果逻辑不变；版本号；若加歌名 20 字/复制提示需同步；不要把它当作“曲库空”，需另有真·空库状态板 | 可与 library 状态板合并，至少补真·空曲库 `曲库为空…` 与添加/批量入口 | `ui.rs`、`page-spec.md §1.10` |
| `page-about.html` | **重画更新段**：删除“首版不提供自动升级/应用不会下载或静默安装”等已过时文案；加「版本更新」卡（检查/下载/校验/重启更新）与「发行说明」链接；列 idle/checking/latest/available/downloading/ready/live-block/installing/error/rollback 状态；保留 MITNC/旧版 MIT/Slint/第三方声明与数据目录/备份提示；版本号改 0.1.5；不要画登录/扫码；手动升级说明保留（更新只覆盖 exe+字体） | `states-about-update.html`：全部阶段 + 网络/校验/磁盘/安装失败 + live 阻止 + 回滚；`states-about-diagnostics.html` 若加检测 | `ui.rs`（tab 8 更新卡）、`update.rs`、`github.rs`、`install.rs`、`page-spec.md §1.11` |
| `dialogs-1380x880.html` | **小改**：版本号；既有确认弹窗保留；清空队列确认文案加入挂起数量；未新增模态确认（诊断 `-Fix` 是脚本，不是原生弹窗；自动更新无确认框，仅 live 禁用/提示）；结束时/恢复/删除等文案保持 | 更新规范板的版本号和清空确认文案；若新增原生诊断修复，另开确认/结果板（需先有 bridge 能力） | `ui.rs` confirm 文案、`update.rs`、`diagnose.ps1` |
| `dialogs-inputs-1380x880.html` | **改版**：修改歌名弹窗加 `N / 20 字`、超限禁用、旧长标题保留/复制态；曲库编辑加字数/超限与旧长标题可保存其他字段；批量导入错误（第 N 首超限）与空内容；保持原有输入字段 | 可并入 dialogs-inputs 或新增 `states-inputs-limits.html` | `ui.rs`（rename 弹窗、library 弹窗）、`song_title.rs`、`application/src/lib.rs` |
| `README.md` | **改版**：版本口径 0.1.5（同步后）；状态从“除叠层外完成”改成“新增叠层样式面板/歌词页范围待确认”；目录页清单加新页；侧栏计数规则；列出 v0.1.5 新功能；更新测试数/参考基线（223 已过时）；节点新增“v0.1.5 同步后需按本清单改状态板”；保留 MITNC/第三方声明 | — | v0.1.5 diff、`docs/KNOWN_ISSUES.md`、现有 README |
| `page-spec.md` | **改版**：§1.6 叠层编辑按新口径改为“仅样式面板、不做位置调整”并更新分区/控件；§1.7 设置加诊断/歌词入口；§1.8 规则加挂起/恢复与新说法；§1.11 改写为已有自更新；§1.2/1.10 加 20 字、Ctrl+K、复制、共享队列 tab；§2 IA 把新页/歌词页纳入；§3 状态清单/弹窗更新；§5 验收项把“不得出现检查更新/自动更新”改为真实阶段验收；§6 缺口更新（过时的更新/登录自启等项核对）；删除已由 v0.1.5 解决的缺口并新增 lyrics/provider/updater 待验项 | — | 本文件 §2/§4、v0.1.5 参考源码 |
| 早期风格板 `mockup-*.html` | 不承担验收，无需为 v0.1.5 改版；README 中说明继续保持“过程记录” | — | 现有 README |

### 3.2 建议新增的 Style B 文件

| 新文件（建议） | 范围 | 是否必需 | 说明 |
| --- | --- | --- | --- |
| `page-overlay-style.html` | 叠层**样式面板**（旧版样式 + 歌词版预设切线）；9:16 预览可选；保存/撤回/冲突/URL 复制；**排除所有位置/大小/拖拽控件** | 建议必需（在用户“重点叠层样式面板”口径下） | 旧的 Style B 叠层编辑稿已撤回；本页只承载样式，不重开完整位置编辑器 |
| `page-lyrics.html`（或 `page-live-settings.html` 的独立子页） | 歌词与歌曲信息：当前歌曲、来源/授权、刷新/查询、本地导入（粘贴/选文件/测试 LRC）、预览（当前/测试/空）、候选只读预览与绑定、复制 OBS 歌词地址、预设摘要 | 建议必需（若对齐歌词新功能） | 参考在 Settings tab 4 内嵌 `LyricsSettingsCard` 且在叠层编辑有完整 `LyricsEditor`；内容多、状态多，独立页更好验收。若用户确定不纳入独立歌词版，则此项可降级为设置卡说明 |
| `states-obs-overlay.html` | OBS `/overlay` 旧底层上的新能力状态板：请求反馈三态、超限滚动队列（固定前两首）、丝带避让、空队列/隐藏/编辑模式、减少动效 | 建议（若回移反馈/滚动到自有 overlay） | 不是主窗口页面；若不把反馈/滚动回移到自有叠层，则明确记录为“保留旧行为的有意偏差”，不要假称已拥有 |
| 各页 `states-*.html`（命名可自定） | 见 §4 逐页 A2 清单；也可把同页多状态做成一张状态板 | 必需（A2） | 现有交付只有 overview-empty、library-empty 两个空态稿，其他空/错/冲突/窄窗尚未成稿 |

---

## 4. A2 所需的全部空 / 错 / 冲突 / 窄窗状态（按页面可执行清单）

> 通用验收（每页都做）：`- [ ]` 1380×880 主稿、980×610 最小窗口、1100×760 窄窗；`<1200` 侧栏收成图标轨且所有入口仍可达；长文本换行/省略、滚动区有边界、无裁切；正确侧栏高亮；按钮禁用必有可见原因；toast 成功/失败可读；版本号与同步后的 Cargo 一致；不引入外链图片/新图标库；不使用真实用户信息。
> 通用状态：`- [ ]` 空态给原因+下一步；`- [ ]` 加载态不锁死主操作（有后台任务时）；`- [ ]` 错误态给后端文案/重试；`- [ ]` 冲突态保留用户输入或给出撤回/覆盖选择；`- [ ]` 成功态有明确反馈且不夸大外部系统（OBS/DyHub/真实播放）。

### 4.1 总览（overview）

**空态**
- [ ] 未开播/无当前曲：当前卡「队列还是空的」+「开始直播」；F1 等按钮不可用的原因；有可恢复上一场时显示「恢复上一场/忽略」，否则不显示。
- [ ] 直播中当前曲已结束/休息中/未开始演唱各自状态与按钮（F1/F2/F3/F5/F4 禁用原因随真实状态）。
- [ ] 队列待唱为 0 且无当前曲：「还没有待唱歌曲」+「从曲库选歌」；待唱为 0 但正在演唱：「还没有下一首」。
- [ ] 已挂起为 0：「暂无挂起歌曲」+恢复引导；已唱为 0：「本场还没有唱完的歌曲」。
- [ ] 加歌输入为空：「加入队列」禁用；`+ 盲盒` 可进入盲盒模式；盲盒模式下无输入「加入盲盒」禁用；无盲盒标签时提示「在曲库中为歌曲设置盲盒标签」；标签列表为空/有标签两态。
- [ ] 输入非空但曲库无匹配：「曲库无匹配，按 Enter 直接加入新歌」；`加入队列` 可用；有匹配时显示建议行（最多 4 行、可滚动）。
- [ ] 待审核为空：按「接收点歌关闭 / 审核开启暂无 / 审核关闭直接入队」三种原因显示，F6/F7 禁用并说明；不等于弹幕未连接。
- [ ] 最近弹幕为空：区分未配置房间、弹幕未启动/连接中/失败、仅点歌筛选为空、确实暂无事件；字段未记录显示「未记录」。
- [ ] 画面预览：叠层隐藏显示「叠层已隐藏」；OBS 未连接/未配置显示原因；不把无 OBS 当页面空白。
- [ ] 未知时长：当前曲总时长「时长未知」；进度条只读/不可拖动；结果卡不显示时不占位。

**加载 / 后台**
- [ ] 本页无独立加载态：不要虚构“载入中”页面；叠层预览在直播状态变化时保持最后有效画面；若后续接入诊断/更新，按其真实阶段显示。

**错误**
- [ ] 队列操作失败（挂起/恢复/移除/置顶/移动/改名/清空）toast 使用后端文案并保留当前选择；`queue-changed` 显示「队列已变化，请重新选择待唱歌曲」。
- [ ] 加歌/盲盒错误：空输入、超限（歌名最多 20 字…）、盲盒标签为空/无匹配、重复提交；旧长曲目选中提示「Enter 取前 20 字入队，曲库保留原名」。
- [ ] 复制歌名失败「歌名复制失败，请重试」；复制成功 toast。
- [ ] 通过/拒绝失败（请求已处理/刷新）；F6/F7 只处理第一条；操作后待审核计数减少。
- [ ] 开始直播/结束直播/恢复/忽略失败原因；结束仅直播中可点且需确认；操作失败不改变本地状态。
- [ ] 结果卡失败态显示具体失败原因（停止点歌/重复点歌/个人上限/已有人点过/未通过审核）；待审态显示「等待主播审核」或「队列已满，等待审核」；成功显示真实排位（不包含正在演唱/暂停的当前曲）。
- [ ] 连接异常：房间号未配置、SDK 未接入、连接中、失败、重连中分别显示原因/下一步（现有参考链路多数只透传 label/detail，属于旧缺口；若静态稿画完整，标注为 A2 补口）。

**冲突 / 竞态**
- [ ] 点击行操作时该行已变为当前曲/已被移走：不误操作，错误并可重试；挂起正在演唱曲时计时结束并回待命（需在状态板说明此结果）。
- [ ] 清空队列：待唱或挂起 >0 可用，休息中禁用；确认框说明会停止当前、清空待唱与挂起、保留待审核；取消不改状态。
- [ ] 待审核操作与其他入口并发：按钮不重复提交；已处理的请求从列表消失并更新计数；不把结果卡套到别的请求上。
- [ ] 旧结果卡与后续操作并发：2.8 秒后自动收起；新结果覆盖旧结果卡，不叠加；叠层隐藏时不弹。

**窄窗**
- [ ] 980×610 / 1100×760：右列不挤压主列；队列三 tab + 计数 + 点歌记录/清空不换行溢出；搜索框/按钮/提示可读；结果卡不遮挡关键操作。
- [ ] 队列宽度 <600（compact）：placeholder 缩短为「搜曲库或输入歌名」；<780 隐藏展开详情；标题省略但 hover/复制可取全名；三 tab 仍可切换。

### 4.2 点歌队列（queue）

**空态**
- [ ] 待唱空：「还没有下一首」（有当前曲）/「还没有待唱歌曲」+「从曲库选歌」；已挂起空：文案+引导；已唱空：「本场还没有唱完的歌曲」。
- [ ] 点歌记录（六态）空态分别正确：待处理/已接受/播放中/已完成/失败；跳过无数据显示「—」而非 0；失败不得伪装成技术错误（拒绝/移除/清空要标原因）。
- [ ] 加歌区空/无匹配/盲盒模式/有曲库建议/选中长标题/超出 20 字（同 4.1 全部输入态）。
- [ ] 队列行不可编辑类型（未揭晓盲盒）不出现「改名」；非当前未揭晓盲盒不出现「揭晓」；首项不存在「上移/置顶」；最后一项「下移」禁用并说明。

**加载**
- [ ] 本页无网络加载；操作使用即时反馈/禁用防重复点击；等待后台歌词/绑定结果时不锁死队列其他操作（若显示摘要）。

**错误**
- [ ] 挂起/恢复/移除/移动/改名/揭晓失败 toast；`not-idle`、`not-blindbox`、`draw-first`、`already-drawn`、`nothing-to-undo`、`no-match`、`exhausted`、`no-pending` 等禁用/错误文案与真实状态一致。
- [ ] 改名空/超 20：「保存」禁用并说明；输入非空合法才可保存；保存失败保留弹窗与输入。
- [ ] 清空失败保持队列并显示原因；导出/统计入口不可用时说明（不是空白）。
- [ ] 歌名复制成功/失败 toast；曲名过长省略不丢完整复制文本。

**冲突 / 竞态**
- [ ] 点击后行已变化 → 「队列已变化，请重新选择待唱歌曲」；拖拽排序目标越界/当前项变动 → 不误排；拖拽仅待唱可移动（不能把当前曲移出首位）。
- [ ] 正在演唱曲挂起：计时结束/回待命，队列与已挂起计数同时变化；错误结果不半更新。
- [ ] 清空与其他操作并发：确认框打开时状态变化 → 取消/重新确认；清空只清待唱+挂起，不拒绝/删除待审核。
- [ ] 已处理待审核的最后一条从列表移除；重复点 F6/F7 不重复执行；第一条专属键帽只显示在第一条。

**窄窗**
- [ ] 980×610：三 tab、右侧「点歌记录/清空/场次统计」、搜索框+「加入队列」+「盲盒」不溢出；建议列表最多 4 行；长英文/中文歌名省略且可复制。
- [ ] 宽度 <600：短 placeholder、行内操作仍可点击（必要时折叠/更多）；展开详情消失；不同时显示拥挤的列。

### 4.3 弹幕事件（danmaku）

**空态**
- [ ] 无房间/未配置：不是「暂无弹幕」，应提示去直播设置；SDK 未接入/连接中/已连接/失败/重连；有房间但无事件；开启「仅看点歌指令」且在无点歌事件时「暂无点歌指令」。
- [ ] 四阶段字段缺失显示「未记录」；没有请求 ID/来源不猜测关联；点歌按钮「待审核 0」仍可达。

**加载/错误**
- [ ] 连接断开/重连状态可见、带原因与下一步；未连接时事件区不显示过时的“已连接”顶部标签；读取不到房间信息不伪造。

**冲突/追溯**
- [ ] 人工通过/拒绝后，最终动作从待审核更新为已接受/已拒绝并带时间/动作来源；F6/F7 首条关联正确。
- [ ] 挂起/恢复指令进入事件流，最终动作为已挂起/已恢复，且不被当成点歌请求；普通弹幕/未知口令不误判。
- [ ] 同一 requestId 四阶段一致；事件列表标注“最近 100 条”范围与完整日志入口（若保留上限）。
- [ ] 超长原文/昵称/歌名完整展示或可展开；不因截断而丢失 requestId。

**窄窗**
- [ ] 980×610：四列表头与行不重叠；长文本换行，列宽按 4:3:3:3 权重；顶部筛选/待审核按钮不挤掉连接状态；可滚动到全部事件。

### 4.4 直播管理（live-admin）

**空/加载**
- [ ] 无历史场次：仅当前场次或「暂无历史场次」，不能显示成无当前场次；当前场次始终可定位。
- [ ] 本地读取，无虚构加载态；选中行高亮、详情同步。

**错误**
- [ ] 导出失败：未配置导出目录/创建目录/序列化/写入失败，显示原因；成功显示完整路径与 Markdown 复盘文件名。
- [ ] 新建/复制恢复/删除失败：保留列表，显示后端原因；不误报成功。
- [ ] 当前场次恢复/删除禁用且有原因；当前场次结束后仍不可删除，只能新建/归档后再操作历史。

**冲突**
- [ ] 当前直播中新建：先归档当前场次、保留它并创建空白当前；确认文案说明；并发双击不创建两场。
- [ ] 删除/恢复需二次确认，说明事件与快照永久删除/不覆盖原场次；取消不改数据；复制链去重（统计不重复计数）在说明中体现。

**窄窗**
- [ ] 980×610：场次列表行（ID/状态/已唱/直播/纯唱/记录/时间/操作）不溢出；可改为卡片堆叠；导出路径长文本可换行。

### 4.5 点歌统计（stats）

**空/零口径**
- [ ] 本周无点歌：「本周暂无点歌记录」；累计歌曲无：「暂无点歌记录」；观众榜无：「暂无观众点歌记录」；不要都写「暂无记录」。
- [ ] 本场无终态：终态完成率「—」；分母为 0 不显示 0%；跳过无数据「—」不写 0；只有真实数据才显示 0。
- [ ] 本周窗口/累计/本场范围标签不混用；周范围只跟周指标/周排行，不放在本场复盘头上。

**加载/错误**
- [ ] 统计读取失败（若发生）显示错误并保留上次有效数据/明确未更新，不清零成静态 0；手动加歌不计点歌次数但计已唱等口径说明不丢。

**冲突**
- [ ] 挂起/恢复/清空/旧完成事件后的计数与队列一致；失败包含拒绝/移除/清空时文案要区分，不一律称技术失败；已拒绝仍算点过、空昵称不计观众榜但计全局请求数。

**窄窗**
- [ ] 980×610：四指标卡、范围切换、长复盘说明、排行条/说明换行；排行列表可滚动；不要整页横向溢出。

### 4.6 直播设置（live-settings）

**空/加载**
- [ ] 房间号为空 → 弹幕状态「未配置房间」类原因；配置后显示连接中/已连接/连接失败/重连中/SDK 未接入；不能把“已配置”当“已在线”。
- [ ] 本地歌词服务未连接/可用（配置可用非来源健康）；无当前歌曲；OBS 配置不存在；DyHub 未安装/不可达/已连接（清楚区分可选外部组件）。
- [ ] 若做诊断：检测中、结果 ok/warn/error、无诊断/旧服务降级、修复执行中、修复后重查；无诊断能力时不显示假结果。

**错误**
- [ ] 重新连接失败（未配置重连/后端错误）保留状态；成功「已请求重新连接弹幕」。
- [ ] 打开数据目录失败（不存在/不可访问/无权限）提示；设置保存失败保留输入并显示原因；成功「直播设置已保存」。
- [ ] 显式保存/撤回：参考自动保存 450ms；`revert-settings-requested` 有回调但 UI 无可见按钮（旧缺口）。若我方案保留“保存设置/撤回”，须标明为补口或新增真实 bridge 调用，不得画成自动保存已包含。
- [ ] 歌词摘要：本地服务不可用、尚未查询、查询超时/限流/未找到/待选择、草稿属于旧歌、导入失败；不提供登录/扫码入口。

**冲突**
- [ ] 顶栏「停止点歌/恢复点歌」与本页「自动接收点歌」同步；设置更改在短暂防抖后保存，不因切页丢失/重复提交；外部设置变化（如编辑叠层/其他入口）时本页值与实际一致。
- [ ] 诊断 `-Fix` 只做允许的两类修复，不改设置/OBS 配置文件；若在 UI 增加修复按钮，需先有对应 bridge 和确认/结果态（当前参考仅脚本）。

**窄窗**
- [ ] 980×610：两列连接卡堆叠；房间输入/按钮不溢出；长 URL/路径/错误文案换行；数据目录路径可复制/打开。

### 4.7 点歌规则（rules）

**空/加载**
- [ ] 试输入为空显示等待输入提示，不把上一条结果留着；没有预览结果时不显示“命中/通过”伪造数据。

**错误**
- [ ] 自动保存失败保留输入、显示具体校验错误（如队列上限范围、每观众上限、重复策略）；成功「点歌规则已保存」；不发明不存在的校验。

**冲突/状态**
- [ ] 试输入支持：新点歌说法、盲盒、空/普通弹幕、超 20 字截断、挂起自己的歌曲、恢复到队尾；先看接收开关/队列锁定/房间匹配，再每人上限→重复→自动通过；队列满仍进待处理（带旗标）；重复策略三态与事件文案一致。
- [ ] 停止点歌时试输入仍只“预览解析”，不假装真实入队；页面注明预览≠入队。

**窄窗**
- [ ] 980×610：开关/数字输入/预览卡纵向堆叠，长规则说明换行，无截断关键按钮。

### 4.8 快捷键（hotkeys）

**空/加载/状态**
- [ ] 8 个动作全部显示当前实际键位（F1/F2/F3/F4/F5/F6/F7/F9 默认值取自设置，不硬编码）；录制中/空闲/无全局热键（预览）/热键警告。

**错误**
- [ ] 非 F1–F24/带修饰键 →「请单独按下 F1 至 F24 中的一个键」；重复键 →「F6 已用于「通过当前待审」，请换一个键」且不覆盖；按 Esc 取消并恢复原键；同键取消录制。
- [ ] 被系统占用注册失败 → 显示原因/侧栏 warning/写 `hotkey-errors.log`，其余功能可用；不静默回退 AHK。

**冲突**
- [ ] 与总览 F1/F2/F3/F4/F5/F6/F7/F9 键帽同步（录完立即更新）；Ctrl+K 不在本页 8 个全局键里，避免用户误当可重录动作。

**窄窗**
- [ ] 980×610：动作行/重录按钮/键帽/警告不溢出；录制提示与当前键位仍可见。

### 4.9 本地曲库（library）

**空/加载**
- [ ] 真·曲库为空：「曲库为空，添加曲目或批量导入歌曲」；有曲但搜索/标签过滤无结果：「没有匹配的曲目」（已有 page-library-empty，但需另区分空库）。
- [ ] 搜索/标签同步过滤，无虚假加载；空标签不显示“全部/盲盒池”保留项；已唱次数来自真实统计，不用示例数字冒充。

**错误/输入**
- [ ] 歌名空：保存禁用并有原因；歌名 >20：`N / 20 字` 红字、保存禁用（旧长曲目歌名不变时例外）；超限批量导入「第 N 首的歌名最多 20 字，请缩短后再试」，保留弹窗与输入；批量导入空内容提示；时长格式非法提示；保存失败保留输入。
- [ ] 删除失败（如不存在/写入失败）保留提示；成功 toast/关闭；成功提示数量正确。
- [ ] 歌名点击复制成功/失败；旧长曲名显示省略但复制完整原名；搜索别名/歌手/标签/昵称不含混。

**冲突/状态**
- [ ] 编辑旧长标题（>20）时：歌名保持不变只改其他字段可以保存；一旦改歌名要 ≤20。
- [ ] 候选绑定补全后，歌手的缺失值/真实时长更新；已有值不被覆盖；列表与详情刷新（与歌词页动作一致）。
- [ ] 批量导入整批先校验，任一首超限则整批不导入，并指出第几首；重复提交不产生两份。

**窄窗**
- [ ] 980×610：表格列（歌名含别名/歌手/标签/时长/已唱/操作）不挤压操作；可改卡片或隐藏次要列；弹窗可滚动；长别名换行。

### 4.10 关于与更新（about）

**空/初始**
- [ ] 启动自动检查：首次进入见 idle/checking；无更新 `latest`（“暂无更高版本”）；有更新 `available` 显示版本；`disabled` 仅预览构建，不画给普通用户。

**加载/成功**
- [ ] `downloading` 进度条 0–100%，到 100 显示“正在校验并解压更新…”；`ready` 显示“vX 已通过校验，等待安装”+「重启并更新」；`installing` 禁止重复点击并显示“正在安装并启动新版本…”。
- [ ] 没有额外更新确认框；结束直播后按钮才可用（不是自动重启）；点击「发行说明」打开 GitHub Releases 最新页，失败有错误 feedback。

**错误**
- [ ] 网络超时/无法连接/GitHub 限流/404 资产缺失/版本号无效/非官方下载地址/大小不符/下载不完整/SHA-256 失败/清单不匹配/路径不安全/缺字体/主程序名不对等均落到 `error` 状态，按钮变「重新检查」，文案可换行不截断。
- [ ] 校验/解压失败保留旧版本与数据；安装失败区分回滚成功（已恢复原版本）与回滚异常（给出 `.zhouzhou-backup-*` 路径）；只替换 exe+字体，其他资产/文档/许可未更新需在手动升级说明中提示。
- [ ] 直播中 ready：按钮禁用并显示“更新已备好，请在结束直播后重启安装。”；保存设置失败阻止重启并给出具体原因。

**冲突**
- [ ] 检查/下载/安装阶段不可重入；关闭应用或切页不丢当前阶段；外部修改版本（例如手动替换）后重新检查得到真实结果；不把旧检查结果当“已安装”。

**窄窗**
- [ ] 980×610：更新卡标题/版本/发行说明/主按钮换行；进度条和错误文案不溢出；许可声明/数据目录/备份说明仍可读。

### 4.11 叠层样式（新页，仅样式）

**旧版样式切线**
- [ ] 样式预设：随身听/歌单/横带/竖长四态，当前选中可见；四形态各有空内容/无队列/有队列预览（不要求调位置）。
- [ ] 主题配色：樱花/薰衣草/薄荷/米色/自定义，自定义显示主色/文字/底色 hex；非法值回退默认颜色而不是显示保存成功；背景不透明度 0–100。
- [ ] 内容/装饰/氛围（若纳入）：显示内容开关、字体、列表行数（OBS 实际 3–5 行，原生编辑器当前文本写 0–12 与提示不一致，按真实限制标注）、每首时长、丝带文字、环境粒子开关/类型/数量/速度/FPS；无装饰空态；开启丝带后时钟避让说明。
- [ ] **不出现**：距左 X/距顶 Y/面板宽度/内部字号、插画距左/距顶/大小/旋转、揭晓条 X/Y/宽度/字号、水平居中、拖拽把手、画布拖动/缩放提示、位置溢出警告。

**歌词版切线（若纳入）**
- [ ] 歌词预设：4 个按钮（AMLL 聚焦/OBS 透明歌词/KTV 扫光/柔光霓虹），当前选中；预设列表为空时「未加载到歌词预设（请检查本地歌词服务）」；未知预设回退默认。
- [ ] 含 preset 的 OBS 地址只读显示，复制成功/失败；`?preview=1` 深色预览/透明输出说明；空/加载/无当前歌曲状态；不在样式页塞入完整导入/候选控件（放到歌词页）。

**保存/冲突**
- [ ] 已保存/有未保存的更改；其他编辑器已修改 → 冲突提示、主按钮「覆盖并保存」、显示「撤回更改」；保存失败保留草稿并显示后端错误；撤回到上次保存；无需要保存时也可复制 URL/预览。
- [ ] 叠层地址暂不可用/复制失败（重试）/复制成功；不把“打开浏览器预览”显示为“OBS 已连接”。

**窄窗**
- [ ] 980×610：预设块/色板/开关/URL 行换行或滚动；9:16 预览不压扁；错误/冲突说明不遮挡保存按钮。

### 4.12 歌词与歌曲信息（新页或设置子页）

**空/加载**
- [ ] 无当前歌曲：当前歌名「当前没有歌曲」，查询/导入/改绑/绑定按钮禁用并说明；本地歌词服务不可用：错误「未连接本地歌词服务…」；打开只读本地时不自动请求第三方。
- [ ] 尚未查询 →「尚未查询当前歌曲歌词」+不请求第三方说明；查询中「正在后台查询…」、预览/导入/其他操作仍可用；无歌词行显示明确空态；仅预览（原创测试歌词/无歌词空态）标“仅预览（虚构/空态）”，不冒充当前歌曲；长时间无响应有超时/失败态。

**查询/错误分类**
- [ ] 显示来源（本地导入/网易云/AMLL）、状态标签、真实时长/「时长未知」、查询尝试摘要/详情；至少覆盖：已找到、未找到、本地未导入、同名待选择、绑定失效、超时、限流、需要授权、来源不可用、格式无效；瞬时失败可重试；混合错误不被显示成永久未找到。
- [ ] 当前曲已有明确 songId 时不提供同名候选选择；绑定失效可重试；不提供登录/扫码按钮；“本地歌词服务已连接”旁注明不代表第三方健康/已收录。

**导入/草稿冲突**
- [ ] 粘贴/选文件/填入原创测试 LRC 三入口；空文本/无当前歌曲/文件读取失败/超限（200 条、8MiB、256KiB、4000 行）/导入失败保留原内容并报原因；成功显示行数/文件名并刷新预览、发 SSE。
- [ ] 切歌后草稿冻结：「已保留其他歌曲的导入草稿，不会写入当前歌曲：<原歌名>」；提供「改绑到当前歌曲」；改绑后未导入状态、再导入才生效；无当前歌曲不可改绑/导入。
- [ ] 旧请求晚到/切歌：提示「当前曲目已切换，旧歌词已丢弃，请刷新」或「导入结果未显示到新歌」；不把旧歌词显示到新曲。

**候选/绑定冲突**
- [ ] 多个同名候选：列表展示歌名/歌手/时长，选中仅只读预览（“未绑定、未写回”）；无候选/候选消失（「所选候选不在当前同名候选中」）；绑定中、四类 `bindingSaved`/`metadataSaved` 成功组合、元数据未写回原因、绑定失败保留选择；ack 目标不一致丢弃并提示重试。
- [ ] 已有 songId 不显示/禁用候选；绑定后曲库补全结果可见；再次绑定/重复提交幂等；过期修订在写前被拒后 UI 刷新真实状态，不用旧结果覆盖。

**窄窗**
- [ ] 980×610：当前歌曲/授权说明/导入/预览/候选纵向或两列折叠，长歌词滚动，长候选名省略但全名可见/可复制；按钮不溢出。

### 4.13 对话框规范板（dialogs）补充

- [ ] `dialogs-1380x880`：清空队列确认加入挂起数；其他现有确认（结束直播、恢复上一场、新建/恢复/删除场次、忽略恢复）保持语义；不新增不存在的“更新确认”模态（更新只在 ready 且非直播时按钮可用）。
- [ ] `dialogs-inputs`：改名 `N / 20 字` 与超限禁用；旧长标题非改名场景说明；批量导入超限「第 N 首…」；保存失败保留表单；`保存曲目` 在歌名空/超限时禁用，旧长标题歌名不变时可按规则启用。
- [ ] 新增弹层若做：原生诊断修复确认只允许 `POST /fix/reconnect` / `POST /obs/sync-bounds`，先说明范围与不会修改设置/OBS 配置；调用失败保留现状并给原因（当前参考只有脚本，UI 属补口）。

---

## 5. 参考最新叠层编辑器（旧版 / 歌词版）与建议静态稿范围

### 5.1 最新编辑器结构（`crates/desktop-ui/src/editor.slint`、`console/editor.rs`、`assets/overlay`、`assets/lyrics-overlay`）

| 区域 | 控件/内容 | 类别（样式/内容/位置/大小/拖拽/行为） | 用户最新口径下的处理 |
| --- | --- | --- | --- |
| 顶部叠层版本 | 「旧版叠层」/「歌词版」二选一；提示旧版 /overlay 不变，歌词版为独立 /lyrics-overlay（含 preset） | 版本切线 | 可保留为样式页顶部切线（若纳入歌词版）；不在此页放导入/候选重型控件 |
| 旧版顶栏 | 「水平居中」「复制 OBS 地址」「浏览器预览」；`有未保存的更改/已保存`；`撤回更改`；`保存叠层`/冲突时`覆盖并保存` | 水平居中=位置；复制/预览/保存/撤回=操作 | 保留复制/预览/保存/撤回/冲突态；**删除「水平居中」**；预览按钮只写“打开浏览器预览”，不承诺 OBS 已连接 |
| 左侧预览 | 实时 9:16 画布；提示「拖动面板移位，拖右下角调宽」「点选插画，拖动调整位置」「拖动揭晓条调整位置」；`叠层已隐藏` / `OBS 9:16`；点击/拖拽 | 位置/大小/拖拽 | 可保留只读 9:16 预览与隐藏/空态提示；**去掉拖动/缩放操作与提示** |
| 样式分区 | 样式预设：随身听/歌单/横带/竖长；主题：樱花/薰衣草/薄荷/米色/自定义 + 自定义主色/文字/底色 hex；位置与尺寸：距左 X、距顶 Y、面板宽度、内部字号、背景不透明度；溢出警告 | 样式：预设/主题/颜色/不透明度；位置/大小：X/Y/宽度/字号 | **保留** 4 形态、5 主题+自定义色、背景不透明度；**去掉 X/Y/宽度/字号与右侧溢出警告**（宽度/字号固定或仅展示默认值） |
| 内容分区 | 标题小字、品牌文字、歌名字体、计时字体；列表行数（当前 UI 0–12，但实际 OBS rowLimit 为 3–5，提示文案内部还不一致，按真实限制标注）；每首歌时长（30–900s）；显示内容开关：唱片/波形、歌手/点歌人、接下来、待唱队列、已唱历史、品牌小字、OBS 悬停显示控制条；启用唱片时：唱片/波形/选择图片/移除图片 + 图片文件名 + 随身听宽度/字号联动提示 | 内容/字体/行为；选择图片为资产选择；宽度/字号联动=大小 | 保留内容/字体/开关/图片选择/行数与每首时长；**去掉/改写“随身听宽度/字号联动”和大小设置**；列表行数与 OBS 实际 3–5 对齐文案；图片选择需真实 `pick_artwork` 能力 |
| 装饰分区 | 插画 `爱心/星星/音符/皇冠` 添加；当前选中 `‹/›`、`移除`；选中项 `距左 X`、`距顶 Y`、`插画大小`、`旋转角度`、`不透明度`；面板装饰 `角落丝带/闪烁星星/票券切口/流光环`；丝带文字 | 插画添加/删除=装饰；X/Y/大小/旋转/拖拽=位置/大小；不透明度=样式；面板装饰/丝带文字=样式 | 保留插画添加/移除、面板装饰开关、丝带文字；**去掉插画 X/Y/大小/旋转**；不透明度可保留为样式参数 |
| 盲盒分区 | 说明「左侧画布拖动盲盒揭晓条；只有抽中才短暂显示，编辑时不触发真实抽歌」；距左 X、距顶 Y、揭晓条宽度、歌名字号、歌名字体 | 位置/大小 + 字体 | 若保留该区：只留字体（及说明“位置在 OBS 调/本编辑器不调”）；**去掉 X/Y/宽度/字号与拖动提示**；或整区暂不做（不在“样式重点”最小范围） |
| 氛围分区 | 开启粒子动画；雪花/樱花/爱心/星星；粒子数量 5–200；下落速度 0.2–4×；叠层帧率 15–60 FPS；30/60 FPS 快捷；全屏画布/共享模型/卡顿说明 | 样式/动效参数（非位置） | 可保留（动效风格内容）；不加任何画布坐标；如范围只做“样式”可降级 |
| 教程分区 | 三步：原生画布实时编辑、调整画面（拖动面板定位/拖右下角调宽）、保存并检查；OBS 地址复制、开始调整样式、打开兼容网页编辑器；OBS 宽 1080 高 1920 | 操作教学 | 不纳入首版静态验收；若保留，删掉“拖动/调宽/拖动定位”等位置教学，改成“位置在 OBS 调整，本应用只调样式” |
| 歌词版顶部 | 歌词预设按钮（来自 `/lyrics/config` 的真实 4 个预设：AMLL 聚焦/OBS 透明歌词/KTV 扫光/柔光霓虹）+ 说明 +「复制 OBS 歌词地址」；预设为空提示检查本地歌词服务 | 样式/操作 | 纳入样式页的「歌词版」切线；4 个预设+说明+复制 URL；空/错误态 |
| 歌词版左侧预览 | 深色歌词预览：当前歌曲/`仅预览（虚构/空态）`、歌名可复制、歌手、来源/时长、状态、查询尝试、歌词行滚动、当前行高亮、翻译 | 预览/只读 | 样式页放 9:16 或紧凑预览即可；完整预览/候选放歌词页 |
| 歌词版右侧 | 预览模式（当前歌曲/原创测试歌词/无歌词空态）、「查询当前歌曲歌词」；当前歌曲信息；导入卡（粘贴、选择文件、填入原创测试 LRC、导入到当前歌曲、草稿冻结/改绑）；同名候选（只读预览/绑定并补全）；来源与授权说明（无登录/扫码） | 内容/行为/状态 | 不建议塞进“样式面板”；移到 `page-lyrics` 或设置子页（见 §3.2） |

### 5.2 位置/大小/拖拽类控件清单（静态稿必须排除或明确不适用）

| 类别 | 参考控件/交互 |
| --- | --- |
| 位置 | 旧版：`距左 X`、`距顶 Y`、`水平居中`；拖面板移位；插画 `距左 X/距顶 Y`、点选插画拖动；盲盒 `距左 X/距顶 Y`、拖动揭晓条 |
| 大小 | 旧版：`面板宽度`、`内部字号`、插画大小；盲盒`揭晓条宽度`、`歌名字号`；左侧预览拖右下角调宽；内容区启用唱片时自动改面板宽度/字号；OBS 贴合尺寸说明 |
| 拖拽/手势 | 画布拖拽、揭晓条拖动、插画点选拖动、右下角缩放；`DraftRange`/`RangeRow` 滑块用于上述 X/Y/大小/旋转（这些滑块不是“样式”控件）；拖拽提示与位置溢出警告 |
| 可保留的非位置样式参数 | 背景不透明度、颜色、形态、字体名、内容显示开关、列表行数（显示条数）、每首时长、插画旋转与不透明度（若严格排除“大小/位置”，可去掉 X/Y 与 size、保留旋转/不透明度）、面板装饰、丝带文字、氛围粒子/帧率 |

### 5.3 建议的静态稿范围（按用户最新口径）

1. **P0 `page-overlay-style.html`**：只做「样式」面板及必要预览/保存操作。旧版：4 形态、5 主题+自定义色、背景不透明度、字体、内容显示开关、显示行数(3–5)/每首时长、面板装饰与丝带、氛围参数、插画添加/移除（可选）；顶部「歌词版」切线：4 预设选择+说明+复制 OBS 歌词地址+预览。**不画任何 X/Y/宽度/字号/拖拽/水平居中/位置溢出警告**。保留冲突/未保存/保存成功失败/URL 复制状态。
2. **P1 `page-lyrics.html`（或设置子页）**：承载歌词与歌曲信息完整状态：当前歌曲、查询、导入、草稿冻结/改绑、候选预览/绑定、来源授权、复制 OBS 歌词地址、预览三模式；不要放进样式页挤占主任务。
3. **P1 `states-obs-overlay.html`**：确认是否把参考的请求反馈卡、固定前两首滚动队列、丝带避让回移到我们自己的旧 `/overlay`。若回移，先以状态板验收；若不回移，在 README/验收中明确“保留我方旧叠层，不包含参考的 OBS 反馈/滚动增强”，不要写已实现。
4. **不纳入**：完整位置编辑器、拖拽调整、`?edit=1` 网页编辑器样式迁移、教程中的位置步骤、`GUIDE` 的拖动教学；这些由 OBS 场景/旧网页编辑器承担。旧 `使用/overlay` 的 `?edit=1` 仍保留，但不在 Style B 新页面范围。
5. **待确认**：用户“叠层用旧版/保留我们自己的基础”是否包含 `/lyrics-overlay` 歌词叠层。若“旧版”只指 `/overlay`，则按上面方案纳入歌词版预设/歌词页；若连歌词叠层也不引入，则样式页不做歌词切线、歌词页可移除，但需在后端移除相关路由/资产或至少不暴露入口，并同步处理 `assets/lyrics-overlay` 的编译依赖与测试（见 §6）。

---

## 6. 我方已有定制与同步 v0.1.5 的冲突/取舍

| 我方定制（现状证据） | v0.1.5 带来的冲突/风险 | 同步实现提醒（只读分析建议，未改代码） |
| --- | --- | --- |
| **D1-B 默认数据根** `%LOCALAPPDATA%\舟粥电台\data`：`v2/crates/app/src/main.rs` 的 `default_data_dir()` 与 CLI 帮助已改；诊断脚本、安装器注释、README/用户指南/快速上手/打包说明也已改 | v0.1.5 新改的 `docs/USER_GUIDE.md`（§1.1、§3/§4）、`快速上手.md`（§4 Win+R 路径）、`packaging/windows/README.md`（回退/备份示例）、`packaging/windows/diagnose.ps1`（默认 `Join-Path $env:LOCALAPPDATA ZhouzhouRadio`）等仍写参考默认 `ZhouzhouRadio`；这些文件本轮改动大，直接合并会把我方路径改回旧值。`packaging/windows/installer.nsi` 本轮被参考删除，我方之前的安装器数据目录说明没有对应上游文件了 | 合并上游后全文检索 `ZhouzhouRadio` / `舟粥电台` 路径：保留/重放 `main.rs` 的 `舟粥电台\data`，把新文档/脚本/回退示例全部改成我方路径；`diagnose.ps1` 的默认 DataDir 改为 `LOCALAPPDATA\舟粥电台\data`；如继续维护 `installer.nsi` 需自行保留并修安装器数据目录注释，若跟上游删除则从文档移除安装器引用 |
| **D2-A 移除旧迁移**：v2 已删 `configuration` 的 `migration.rs/layout.rs/sha256.rs`、migration 测试、`--migrate-from`/`ZHOUZHOU_MIGRATE_FROM` 启动入口、`packaging/windows/migrate-from-old.ps1` 及文档迁移章节（c82e2ee、f8ae4aa） | 上游 v0.1.5 仍保留迁移脚本和文档：`README.md` 数据与隐私“只读迁移入口”、`docs/USER_GUIDE.md §5 从原版迁移数据`、`docs/KNOWN_ISSUES.md §2.5 数据迁移…`、`packaging/windows/README.md “原版数据迁移”`、`packaging/windows/migrate-from-old.ps1` 仍在 `origin/main`；新 `crates/app/src/update/install.rs::restart_args` 还显式过滤 `--migrate-from`（死分支但引用旧概念）；本轮上游没有给 configuration crate 加回迁移代码，所以删除本身不冲突编译 | 采用上游后**再次删除**迁移脚本/文档章节/旧参数引用；保留我方精简的 configuration crate；检查 `update/install.rs::restart_args` 的 `--migrate-from` 过滤可删或保留（如保留不影响编译但文档/测试需一致）；`USER_GUIDE` 新 §5 整节删除；`KNOWN_ISSUES` 新 §2.5 迁移验证项删除或标注不适用；不要因为上游 README 出现迁移入口就把 `--migrate-from` 加回来 |
| **叠层沿用 `使用/overlay` 旧版（v6）**：`v2/assets/overlay` 的 index.html/overlay.css/overlay.js 与 `使用/overlay` 同哈希；editor.js 与 4837fc7 同哈希；但 index/css/js 与我方基线 4837fc7 的参考 overlay 也不同（own v6），且**没有** `walkman-svg`、`feedback.*`；`v2/assets/overlay` 不参与 Style B 重设计（README、our-decisions） | 上游 v0.1.5 在 `assets/overlay` 新增 `feedback.css`/`feedback.js`，index.html 加反馈卡与 `<img id=walkman-svg>`，overlay.js 加 canonical SVG/反馈/队列滚动/丝带避让，overlay.css 加滚动窗口与丝带避让，editor.js 修 ribbon 空值；直接同步/覆盖会把我方旧叠层替换成参考叠层，违背“保留我们的基础”。另外参考测试 `tests/lyrics-overlay/presets.test.mjs:126` 与 `crates/overlay-server/tests/lyrics_overlay_contract.rs` 断言旧 overlay HTML 含 `walkman-svg`，我方的旧 index.html 目前**不含**该元素，同步测试后会失败；若完全用我方 overlay 而不回移，`request-feedback` 事件、OBS 固定前两首滚动、丝带避让在新叠层中不生效 | 把 `assets/overlay/**` 当**我方保留文件**：同步上游其他部分时拒绝覆盖我方 index.html/overlay.css/overlay.js/editor.js（尤其不要用参考 `assets/overlay` 整体替换）。需要决定并记录：① 是否选择性回移 `request-feedback` 消费、队列滚动、丝带避让、`walkman-svg` 兼容标记到自有 overlay；② 若回移，基于我方 overlay 手写适配并同步参考测试/契约；③ 若不回移，调整/跳过依赖参考新 overlay 的测试（`presets.test.mjs` 的旧 overlay 断言、`lyrics-overlay-contract`），并在 README/验收写明“保留旧叠层，不含 OBS 反馈/滚动增强”。共享 JS 必须一起同步：`assets/shared/reducer.mjs` 新 import `./song-title.mjs`，若只更新 reducer 不补 `song-title.mjs`，我方 overlay 加载会 404/失败；旧 `editor.js` 只需可选回移 ribbon `trim` 修正 |
| **v2 没有 `assets/lyrics-overlay`**：`v2/assets` 只有 bg/deco/dock/fonts/licenses/overlay/shared；`assets/shared` 也缺 `song-title.mjs` | v0.1.5 新增 `crates/lyrics-provider`、`assets/lyrics-overlay/{index.html,lyrics.css,lyrics.js,overlay-presets.js,presets.json,README.md}`、`assets/shared/song-title.mjs`、`tests/lyrics-overlay/*`；`crates/overlay-server/src/assets.rs` 的 `#[folder = ../../assets/lyrics-overlay/]` 与 `lyrics.rs` 的 `include_str!(../../../assets/lyrics-overlay/presets.json)` 在编译期依赖这些文件；缺了会直接编译失败/路由缺资产；`overlay-server` 新测试/CI 也会失败；`docs/USER_GUIDE §3.1` 与 `assets/lyrics-overlay/README.md` 说明 `/lyrics-overlay` | 同步时**必须带上**完整的 `assets/lyrics-overlay/**`、`assets/shared/song-title.mjs`、`crates/lyrics-provider`（并加入 workspace）、`tests/lyrics-overlay/**`，否则不能编译/测试；即使最终决定不暴露歌词 UI，也要移除/改掉编译期依赖才能不引入资产（成本高，不推荐）；样式页/歌词页是否用是产品取舍，不是资产取舍 |
| **参考 MITNC 许可 + 第三方声明**：`v2/LICENSE` MITNC-1.0；`THIRD_PARTY_NOTICES.md`、`assets/licenses/*`（UPSTREAM-LICENSE、UPSTREAM-THIRD-PARTY-NOTICES、字体 OFL、Pixelarticons、FluentEmoji、ASSET-SOURCES 等）保留；旧 `docs/our-decisions.md` 记明 | 本轮 `LICENSE`、`THIRD_PARTY_NOTICES.md` 在 diff 中**未改**（仍是原 MITNC/第三方声明）；但 `Cargo.toml/Cargo.lock` 新增 `reqwest/semver/sha2/tempfile/zip/roxmltree/async-trait` 等依赖与 `lyrics-provider` 新 crate、`crates/app` 新更新依赖；`THIRD_PARTY_NOTICES.md` 声明 `legal/Rust-notices.txt` 在打包时生成（依赖 cargo metadata），并非静态列出所有 crate；旧 overlay/新 assets 的许可与字体需保留 | 不要用上游文件覆盖/删除我方 `LICENSE`、`THIRD_PARTY_NOTICES.md`、`assets/licenses/**`、`packaging/windows/licenses/**`；同步后必须跑一次 `package-portable.ps1`/`verify-package.ps1` 让 `legal/Rust-notices.txt` 覆盖新增 crate；若新增依赖缺许可文本导致打包失败，要补 `packaging/windows/licenses` 或 fallback，而不是删许可检查；保留旧版 MIT 和 Slint Royalty-free/第三方声明，不因新功能删字体/图标许可 |
| **版本口径 `v0.1.1 · 未签名`**：现有 12 张页面、README、page-spec、docs/our-decisions 都写 v0.1.1；当前 Cargo 版本 0.1.1 | 参考 `Cargo.toml` 已升 0.1.5、`Cargo.lock` 变、`docs/KNOWN_ISSUES`/README 等口径改 0.1.5；若只同步代码不同步静态稿版本，会与程序真实版本不一致；反之不同步代码先把稿写成 0.1.5 会提前宣称 | 版本号在所有层（Cargo、静态稿、README、spec、关于页、打包 VERSION.txt）**同步后统一改 0.1.5**；v2 是工程代号不属于版本；`0.1.4` 发布提交不单独用于静态稿，直接对 0.1.5 |
| **Style B 文件与 README 在 `v2/docs/our-style-b/` 和 `E:/dy/zz-style-pages/`（不是参考上游文件）**，自定义页面/规范；`README` 写“除叠层外静态稿全部完成、参考 v0.1.1、223 测试通过、叠层不参与重设计” | 上游不会改这些文件，但同步 v0.1.5 后它们全部过时：内容缺新功能；README 的“无自动更新/叠层不参与/223 测试/旧版本”与新事实冲突；page-spec §1.11 明说“不提供在线自动更新/不得出现检查更新”与 v0.1.5 更新能力冲突；`docs/our-decisions.md` 的叠层决定与用户最新“重点样式面板”冲突；`v2/README.md` 数据隐私 wording 与迁移章节仍可能回潮 | 将本清单作为改版输入：批量更新 README/page-spec/各状态板；把 `our-decisions.md` 的叠层决定改成“保留自有 `/overlay`，不做位置调整；新增样式面板；歌词页/预设是否纳入待确认”；记录“参考基线更新为 340bfd3（v0.1.5）”，测试通过数用实际重跑结果不要沿用 223；旧 mockup 保留过程记录但标注不验收 |
| **打包/构建脚本与 CI**：v2 的 `packaging/windows` 含已从上游删除的 `installer.nsi` 与我方数据根修改；`.github/workflows/ci.yml` 是旧版（未含 `node tests/lyrics-overlay/presets.test.mjs`）；`docs/acceptance` 可能沿用旧文件；我方 README 的 223 测试来源于旧基线 | v0.1.5 删除 `packaging/windows/installer.nsi`、`docs/acceptance/2027-01-02-native-installer.md` 与两张 PNG；新增 `verify-package.ps1`、CI Node 测试、打包 legal 生成/校验、无 PDF 修复；若直接覆盖目录会把我方 `diagnose.ps1` 数据根改动冲掉、把 installer.nsi 删除造成文档/脚本引用断裂；新测试需要 Node；`installer.nsi` 若删除，README/USER_GUIDE/KNOWN_ISSUES 里安装器表述要清理 | 用上游更新 CI/verify/package 脚本，再重新应用我方 `diagnose.ps1` 数据根和文档改动；决定 `installer.nsi` 去留（上游已删除，若保留作为自有扩展需自测并注明不是上游发行范围）；删除 `docs/acceptance` 旧文件或标注历史；CI 安装 Node 以跑歌词预设测试；跑 `cargo fmt --check`、`clippy -D warnings`、`cargo test --workspace --all-targets`、release build、打包校验，并按实际结果更新 README |
| **旧迁移入口/模块/测试/文档移除的边界**：v2 已删 `configuration/migration.rs` 等；但上游仍保留 `migrate-from-old.ps1`，且最新 `update/install.rs` 仍识别 `--migrate-from`（只用于重启时丢弃旧参数） | 若实现者“整仓覆盖”上游 v0.1.5，会把 `crates/configuration` 的迁移模块/测试/脚本/文档全部带回，违背我方 D2-A；`crates/app/src/update/install.rs` 新增 `restart_args` 里的 `--migrate-from` 过滤不会编译失败，但暗示旧参数仍存在；`docs/KNOWN_ISSUES` 新 §2.5 与 `USER_GUIDE §5` 会重新出现 | 合并策略：以“上游 340bfd3 变更 + 我方定制补丁重放”的方式，而不是整目录覆盖；把迁移脚本/文档章节/`--migrate-from` CLI 入口/configuration 迁移模块保持删除；检查新 `install.rs` 测试若引用迁移参数，改成我方语义或删除该死代码分支；`README` 的数据与隐私段删除“使用只读迁移入口”表述 |

---

## 7. 不确定项、文档缺口与不要夸大的实现状态

| 项目 | 当前证据/不确定性 | 对静态稿/实现的约束 |
| --- | --- | --- |
| 真实外网歌词/元数据 | `docs/KNOWN_ISSUES.md §2.6` 明确：只用假 provider/合成夹具验证，未验证真实外网 provider、网易云/AMLL 在线可用性；用户反馈的「晴天/失眠」未被证实根因 | 静态稿/验收不得写“在线歌词已验证/一定找到”；标注来源可失败、可重试、无登录/扫码 |
| 真实 OBS 渲染 | 已知问题：OBS 浏览器源未在本轮实际启动；歌词叠层通过 Node 单测/HTTP/SSE 契约验证；真实 OBS 渲染、真实音频时钟/seek、Windows 文件对话框未验证；OBS/DyHub 无真机联调记录 | OBS 反馈/滚动/歌词叠层状态只能是参考实现/契约层；关于页/设置页不能写“OBS 已连接/已验证”；叠层样式稿标明为设计目标 |
| 自更新跨版本 | 已知问题：v0.1.5 是首个带更新版本，需等新版发布后实测跨正式版本；本轮只验证准备/校验/安装单元测试与 UI 组件测试；自动更新只替换 exe+字体，不换资产/许可/文档 | 静态稿写阶段而非“已在旧版验证秒升”；手动升级说明要保留；提醒用户升级前备份数据目录、退出托盘 |
| 旧 README 文档矛盾 | `assets/lyrics-overlay/README.md` 仍写“GET 查询 AMLL→网易云、同名多候选拒绝写回”，未覆盖本地优先、候选显式绑定、复合身份/修订；`docs/USER_GUIDE.md` 更新更多；`README.md` 的数据与隐私仍写迁移入口（被我方 D2-A 删除）；`docs/KNOWN_ISSUES.md` 仍列出迁移验证项；`crates/desktop-ui/src/ui.rs` 内容区提示“列表行数 12/队列 3–5 行”，OBS 实际 rowLimit 3–5，需以真实行为为准 | 设计/规格以 `docs/USER_GUIDE.md`、源码和本清单为准；同步时顺手修正 lyrics-overlay README；不要画“多候选只能拒绝”或“队列显示 12 行（OBS）” |
| 我方 v2 定制与参考的分叉 | v2 是独立仓库历史（a2ba16c 采用参考后，自定义提交 c82e2ee/f8ae4aa/dbbbad1/a19a26f），不是参考 repo 的直接分支；不能假设 `git merge origin/main` 可自动应用；我方 overlay 自身 index/css/js 也与 4837fc7 不同 | 同步必须人工三方合并/重放定制，重点按 §6 文件清单核对；不要覆盖用户 data 根、迁移删除、overlay 与许可 |
| 运行/测试 | 本清单只读分析，**未运行** cargo/node/PS 测试、未实际启动 OBS/更新/歌词；文中“已实现”均指参考源码/测试证据，不代表我方 v2 已接入 | 实施后必须以实际测试/验收结果更新 README 的测试数/通过项；当前 v2 产品 Slint UI 仍是参考 Fluent 原 UI（README 自述），Style B 尚未写入 Slint |

---

## 8. 建议执行顺序（只列依赖，不改代码）

1. **先同步底座与资产**：参考 340bfd3 代码/工作区新增 `crates/lyrics-provider`、`assets/lyrics-overlay`、`assets/shared/song-title.mjs`、测试/CI/打包脚本；`v2/assets/overlay` 保持我方版本并做差异决策（回移哪些 OBS 新能力）；重放数据根、迁移删除、许可保留。
2. **再更新静态稿/规范**：README、page-spec；按 §3 改 overview/overview-empty/queue/library/library-empty/live-settings/rules/hotkeys/about/inputs 对话框；新增 `page-overlay-style`、`page-lyrics`、`states-obs-overlay` 与 §4 各状态板；全部走 980/1100/1380 窄窗验收。
3. **最后才实现 Slint**：按 Style B 替换 `ui.rs`（保留 backend/SQLite），依次绑定共享 QueuePanel/挂起/复制/Ctrl+K/20 字、歌词 bridge、更新 UI、诊断（若做需新增 bridge）、发布校验；跑实际 workspace/Node/打包测试。

---

*本文件为只读分析；参考工作树、v2 工作树均未改动。*




