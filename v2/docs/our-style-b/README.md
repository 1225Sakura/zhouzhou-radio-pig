# 舟粥电台 · Style B 静态稿总索引（v0.1.5）

> 更新：2027-01-02。**状态：用户已确认 S1+P1+O1+V1；A2 静态稿已通过；B2 后端补口与 I2 Style B 前端均已完成（当前 447 个测试通过，见 §10 后记与 `docs/our-decisions.md`）；`i2-style-b` 已合并进 `main`（`b10c243`），产品当前运行界面为 Style B。V1 真实 OBS/歌词叠层验收已部分完成，详见 [验收记录](../acceptance/2027-01-02-v1.md)。**
> 参考基线：`Ling-OuO/zhouzhou-native` v0.1.5（`340bfd3`）；我方 `v2` 工作区 `Cargo.toml` 版本为 `0.1.5`。本目录承载静态视觉/布局/状态目标与验收口径；I2 已落地到产品代码，产品当前为 Style B，状态边界见 `docs/our-decisions.md`。

## 1. 状态与边界

- **A2 已确认（S1）**：v0.1.5 新功能落点与空/错/冲突/窄窗状态已补齐；静态稿通过后进入 B2 后端，现已完成。
- **B2 后端与 UI 绑定均已完成（P1 + I2）**：原生诊断检测/安全修复、OBS 安全元数据、弹幕分类与搜索字段、统计错误保留与跨场累计分项已实现；显式保存/撤回与快捷键立即应用已接到设置/规则/快捷键页。§10 表格与 `page-spec.md` §4 保留的是 A2 时点的缺口分析；其中「B2 目标 / 待接入」标签是历史标记，I2 已绑定对应 UI。详见 §10 后记与 `docs/our-decisions.md`。
- **状态板、窄窗、弹窗规范板均为设计稿**：用于定义目标体验与验收口径，不是运行截图；其中的数字、歌名、昵称、场次均为合成示例，**不保证跨页一致**。
- **验收边界**：真实 OBS 中旧版组件画面、请求反馈卡、本地 LRC 歌词叠层高亮已通过 V1 实测；**叠层在 OBS 中应只显示自身组件范围**（旧逻辑为 1080×1920 源渲染后由 OBS crop 到组件 bounds+padding；OBS 场景中的独立「背景」「雪花特效」不属于叠层）。首轮误把整画布/场景其他源当成叠层范围；用户指出后已修复原生的自动 fit、live DOM bounds 上报与队列行高预留（`21948ef`），浏览器 bounds 实测稳定，但修复后真实 OBS crop 复验仍待做。固定前两首滚动逐帧、丝带避让、外网歌词正确匹配、Windows 文件对话框、DyHub/原生 SDK、跨正式版本自更新/回滚、便携包校验仍未验收。见 [V1 记录](../acceptance/2027-01-02-v1.md)。
- **旧 v0.1.1 稿只作历史**：早期风格板（`mockup-overview.html`、`mockup-overview-empty.html`、`mockup-library.html`）与历史截图（`overview-1380x880.png`、`overview-1100x760.png`、`overview-empty-1380x880.png`、`library-1380x880.png`）是 v0.1.1 风格过程稿，不承担 v0.1.5 验收，不要与新稿混用。
- **已撤回**：旧版 Style B「叠层编辑」稿已撤回，本目录不包含该文件；叠层编辑以本目录的 `page-overlay-style` 为准，不要恢复旧页面名。
- 本目录的 HTML/PNG 仍是静态设计稿；I2 产品实现与测试结果以 `v2` 代码、`docs/our-decisions.md` 和最终提交为准。

## 2. 统一约定

- **视觉**：Style B「奶油软糖 Kawaii」；画布 `#FFF6EC` 点阵、蜜桃侧栏 `#FFE3D5`、牛奶纸卡片 `#FFFCF7`、可可棕 `#5B3B4A` 2px 描边、硬偏移阴影；主按钮莓果 `#C34A77`，危险 `#9E355D`；黄油/薄荷/淡紫为辅助色。
- **字体**：标题 `ZCOOL KuaiLe`（随目录附带 [ZCOOLKuaiLe-Regular.ttf](ZCOOLKuaiLe-Regular.ttf)，SIL OFL 1.1），正文 `Microsoft YaHei UI`，数字/快捷键/计时 `Consolas`。
- **图标与图片**：界面图标均来自我方 v1 的 31 个自有像素 SVG（内联并使用当前文字色）；唯一位图是 [app-icon-64.png](app-icon-64.png)；无外链图片、无新图标库、无登录/扫码/官网外链图。
- **版本**：侧栏与关于页统一 `v0.1.5 · 未签名`；应用版本沿用工作区 `0.1.5`；`v2` 是工程代号，不是版本号。更新示例里的 `v0.1.6` 是被检查到的未来版本，不是当前版本。
- **侧栏**：主播台 5 项——总览、点歌队列、弹幕事件、直播管理、点歌统计；配置 6 项——叠层编辑、直播设置、点歌规则、快捷键、本地曲库、关于与更新。侧栏只保留两个示例角标：「点歌队列 4」= 待唱数（参考 `waiting-count`），「本地曲库 8」= 当前曲目数；**待审核数不占侧栏角标**，在总览/队列右列单独显示。真实空库时曲库角标为 0。
- **页面归属**：点歌记录/待审核是点歌队列的二级视图或右列面板，不再是一级页；场次历史归直播管理、统计归点歌统计，不再有独立的「场次统计」一级入口。
- **尺寸**：主稿 1380×880；窄窗 980×610；窗口宽度 `<1200` 时侧栏收成图标轨（见各窄窗稿与状态板）；页面在最小窗口内纵向滚动、不横向溢出，按钮禁用必须有可见原因。
- **合成示例**：所有昵称、歌名、场次、时间、数量为合成示例；不得使用真实用户信息。

## 3. 页面稿（14 张）

| # | 分类 | 页面 | 内容要点 | 截图 | HTML |
| --- | --- | --- | --- | --- | --- |
| 1 | 主播台 | 总览（主态） | 共享队列面板（待唱/已挂起/已唱）、停止点歌/审核开关、当前曲与未知时长、待审核/弹幕/画面预览、结果反馈卡、直播链路 | [PNG](page-overview.png) | [HTML](page-overview.html) |
| 2 | 主播台 | 总览 · 待开播空态 | 未开播/无当前曲、加歌空输入规则、待审核与弹幕空态、叠层隐藏/未连接说明 | [PNG](page-overview-empty.png) | [HTML](page-overview-empty.html) |
| 3 | 主播台 | 点歌队列 | 三 tab + 计数、加歌搜索/盲盒/20 字、挂起/恢复/移除、待审核、点歌记录六态二级视图 | [PNG](page-queue.png) | [HTML](page-queue.html) |
| 4 | 主播台 | 弹幕事件 | 弹幕链路、四阶段追踪（原始事件/识别/规则/最终动作）、仅看点歌与待审核入口 | [PNG](page-danmaku.png) | [HTML](page-danmaku.html) |
| 5 | 主播台 | 直播管理 | 当前场次、历史场次、导出、新建/复制恢复/删除、归档流程 | [PNG](page-live-admin.png) | [HTML](page-live-admin.html) |
| 6 | 主播台 | 点歌统计 | 本场/本周/跨场累计、四项指标、本场复盘、歌曲/观众排行、完成率口径 | [PNG](page-stats.png) | [HTML](page-stats.html) |
| 7 | 配置 | 叠层编辑 · 样式 | 旧版样式面板 + 歌词版预设切线；只读 9:16 预览、保存/撤回/冲突；不含位置/大小/拖拽 | [PNG](page-overlay-style.png) | [HTML](page-overlay-style.html) |
| 8 | 配置 | 直播设置 | 直播与连接、房间/弹幕/DyHub/OBS 状态、开关、歌词摘要入口、数据目录、诊断与保存的 B2 标注 | [PNG](page-live-settings.png) | [HTML](page-live-settings.html) |
| 9 | 配置 | 直播设置 › 歌词与歌曲 | 当前歌曲、来源与查询状态、同名候选与只读预览、本地导入/草稿冻结/改绑、歌词预览、OBS 歌词地址与预设摘要 | [PNG](page-lyrics.png) | [HTML](page-lyrics.html) |
| 10 | 配置 | 点歌规则 | 自动通过/队列与撤销/重复策略、拦截说明、试输入解析预览、20 字规则 | [PNG](page-rules.png) | [HTML](page-rules.html) |
| 11 | 配置 | 快捷键 | 8 个 F 功能键、Ctrl+K 说明、重录/冲突/取消、注册状态、恢复默认与立即应用（B2 标注见规格） | [PNG](page-hotkeys.png) | [HTML](page-hotkeys.html) |
| 12 | 配置 | 本地曲库 | 搜索/标签筛选、8 首合成曲目、20 字上限与旧长标题、候选补全、备注 | [PNG](page-library.png) | [HTML](page-library.html) |
| 13 | 配置 | 本地曲库 · 搜索无结果 | 筛选无结果 ≠ 空库；清除筛选、空标签与计数说明 | [PNG](page-library-empty.png) | [HTML](page-library-empty.html) |
| 14 | 配置 | 关于与更新 | 应用信息、版本更新状态机、手动升级与备份、数据目录、v0.1.5 摘要、许可与第三方声明 | [PNG](page-about.png) | [HTML](page-about.html) |

## 4. 状态板

| 分类 | 状态板 | 覆盖 | 截图 | HTML |
| --- | --- | --- | --- | --- |
| 主播台 | 总览 O1–O12 | 待开播、待唱空两种文案、挂起/已唱空、时长未知、空输入/盲盒、搜索建议上限、20 字超限/旧长标题、结果反馈卡三态、待审核空态、错误与不显示 | [PNG](states-overview.png) | [HTML](states-overview.html) |
| 主播台 | 点歌队列 Q1–Q12 | 三 tab 空/有项、已唱空、行操作边界、加歌、盲盒、搜索无匹配/超限、旧长标题、复制、queue-changed、清空确认、点歌记录六态 | [PNG](states-queue.png) | [HTML](states-queue.html) |
| 主播台 | 弹幕事件 8 格 | 未配置房间、无事件、筛选无匹配、解析失败/SDK 未接入、挂起/恢复、人工处理回填、超长原文、重连与字段缺失 | [PNG](states-danmaku.png) | [HTML](states-danmaku.html) |
| 主播台 | 直播管理 8 格 | 只有当前场次、当前场次保护、直播中新建、操作失败、导出成功/失败、复制恢复、删除 | [PNG](states-live-admin.png) | [HTML](states-live-admin.html) |
| 主播台 | 点歌统计 8 格 | 本周/累计/观众空、零分母、统计读取失败（B2 目标）、挂起/恢复/清空口径、旧完成/跳过、手动加歌/空昵称 | [PNG](states-stats.png) | [HTML](states-stats.html) |
| 配置 | 点歌规则 S1–S11 | 未输入、普通弹幕、新说法、盲盒、挂起、恢复、超 20 字、停止点歌时预览、自动保存成功/失败、窄窗 | [PNG](states-rules.png) | [HTML](states-rules.html) |
| 配置 | 快捷键 8 格 | 空闲、录制中、非法键 Ctrl+K、重复键、取消、注册失败 warning、无全局热键、重置默认与同步 | [PNG](states-hotkeys.png) | [HTML](states-hotkeys.html) |
| 配置 | 本地曲库 L1–L8 | 真·空库、旧长标题编辑、歌名空/超限、批量导入第 N 首、删除失败/成功、窄窗、复制/候选补全/保存失败、筛选与计数 | [PNG](states-library.png) | [HTML](states-library.html) |
| 配置 | 关于与更新状态机 | idle/checking/latest/available/downloading 0–99/100 校验/ready/直播中阻止/设置保存失败/installing/error/回滚 | [PNG](states-about-update.png) | [HTML](states-about-update.html) |
| 配置 | 直播设置 A2/B2 | 连接/归属/同步、DyHub/OBS 缺失、歌词服务、诊断检测中/ok/warn/error/降级（B2）、修复/显式保存/撤回（B2）、歌词摘要、窄窗 | [PNG](states-live-settings.png) | [HTML](states-live-settings.html) |
| 配置 | 歌词与歌曲状态板 | 当前歌曲/查询分类、无当前歌曲/服务不可用/尚未查询/查询中/已找到/未找到/待选/绑定失效/超时限流/需授权；导入/草稿/旧修订；同名候选与四类绑定结果；仅预览/来源授权/窄窗 | [PNG](states-lyrics.png) | [HTML](states-lyrics.html) |
| 配置 | 叠层样式 12 格 | 歌词预设不可用、无当前歌曲、空歌词、已保存/未保存、冲突、保存失败、复制成功/失败、浏览器预览失败、旧版⇄歌词版、地址不可用、输出隐藏/空队列 | [PNG](states-overlay-style.png) | [HTML](states-overlay-style.html) |
| 叠层输出（非 Style B 窗口） | 叠层输出状态板 | 旧版 `/overlay` 适配器：OBS 点歌反馈卡三态、超限滚动队列固定前两首（3–5 行，3600ms/620ms）、隐藏/编辑/减少动效、band 不显示行、反馈卡口径 | [PNG](states-overlay-output.png) | [HTML](states-overlay-output.html) |

## 5. 窄窗稿（980×610）

> 窄窗是设计稿，用于验证图标轨、换行、滚动与最小窗口可用性；不代替真实窗口截图验收。部分窄窗另有独立 HTML。

| 对应页面 | PNG | HTML（如有） |
| --- | --- | --- |
| 总览 | [narrow-overview.png](narrow-overview.png) | — |
| 总览 · 待开播 | [narrow-overview-empty.png](narrow-overview-empty.png) | — |
| 点歌队列 | [narrow-queue.png](narrow-queue.png) | — |
| 弹幕事件 | [narrow-danmaku.png](narrow-danmaku.png) | — |
| 直播管理 | [narrow-live-admin.png](narrow-live-admin.png) | — |
| 点歌统计 | [narrow-stats.png](narrow-stats.png) | — |
| 叠层编辑 · 样式 | [narrow-overlay-style.png](narrow-overlay-style.png) | — |
| 直播设置 | [narrow-live-settings.png](narrow-live-settings.png) | — |
| 歌词与歌曲 | [narrow-lyrics.png](narrow-lyrics.png) | — |
| 点歌规则 | [narrow-rules.png](narrow-rules.png) | [narrow-rules.html](narrow-rules.html) |
| 快捷键 | [narrow-hotkeys.png](narrow-hotkeys.png) | — |
| 本地曲库 | [narrow-library.png](narrow-library.png) | [narrow-library.html](narrow-library.html) |
| 本地曲库 · 搜索无结果 | [narrow-library-empty.png](narrow-library-empty.png) | [narrow-library-empty.html](narrow-library-empty.html) |
| 关于与更新 | [narrow-about.png](narrow-about.png) | — |

## 6. 弹窗规范板（2 张）

| 规范板 | 内容 | 截图 | HTML |
| --- | --- | --- | --- |
| 确认弹窗与反馈 | 结束直播、清空点歌队列（含挂起数量）、新建/恢复/删除场次；Toast 示例与反馈色；更新无确认框说明 | [PNG](dialogs-1380x880.png) | [HTML](dialogs-1380x880.html) |
| 输入与表单弹窗 | 添加/编辑曲目、旧长标题例外、修改歌曲名（N/20 字与超限禁用）、批量导入第 N 首/空内容、删除曲目 | [PNG](dialogs-inputs-1380x880.png) | [HTML](dialogs-inputs-1380x880.html) |

## 7. 规格与清单文档

| 文档 | 用途 |
| --- | --- |
| [README.md](README.md) | 本总索引：最终文件、统一约定、叠层口径、B2 与未验收边界 |
| [page-spec.md](page-spec.md) | v0.1.5 可执行页面规格：目标 IA、14 页字段/控件/操作、空/错/冲突/窄窗验收、弹窗与更新状态、B2 清单、禁止位置/大小/拖拽控件、未验收边界 |
| [reference-v015-feature-map.md](reference-v015-feature-map.md) | 参考 v0.1.5（26 个提交）逐项功能对齐、A2 状态清单、叠层编辑器对照与我方冲突取舍；只读分析证据，不代替本规格 |

## 8. v0.1.5 新功能对齐摘要

- **挂起 / 共享队列**：总览与点歌队列共用同一队列面板，`待唱 / 已挂起 / 已唱` 三 tab 与计数；待唱行可「挂起」，挂起当前曲会结束本首计时并回到待命；已挂起行可「恢复到队尾」「移除」；观众口令「暂离… / 回来…」命中进入事件流；清空同时清待唱与挂起、保留待审核；总览不再有独立的「最近已唱」卡。见 [总览](page-overview.html)、[队列](page-queue.html)、[队列状态板](states-queue.html)。
- **20 字上限 / Ctrl+K / 复制**：新输入按可见字符（grapheme）计数并显示 `N / 20 字`，超限禁用并说明；旧长标题改名例外与入队取前 20 字保留原名；Ctrl+K 仅在总览/点歌队列无弹窗时切到待唱并聚焦搜索，不是全局热键；可操作歌名单击复制完整标题，成功/失败都有 toast。见 [队列](page-queue.html)、[曲库](page-library.html)、[输入弹窗](dialogs-inputs-1380x880.html)、[总览状态板](states-overview.html)。
- **请求反馈 / OBS 滚动**：总览画面预览区底部的原生结果卡（成功排位/等待审核/失败原因，2.8 秒自动收起，仅在预览 tab 或待审核为空且叠层可见时出现）；旧版 `/overlay` 的请求反馈卡（3 秒/最多 3 条待播/12 秒过期）与超限滚动队列（固定前两首，行数 3–5，3600ms 一步/620ms 过场，band 不显示行），以及隐藏/编辑/减少动效规则。见 [总览](page-overview.html)、[叠层输出状态板](states-overlay-output.html)。
- **歌词 / 独立歌词叠层**：歌词与歌曲子页承载当前歌曲、只读本地优先查询、来源/失败分类、同名候选只读预览与显式「绑定并补全」、本地 LRC/文本导入（200 条/8 MiB/256 KiB/4000 行上限）、草稿冻结/改绑、旧修订丢弃；独立 `/lyrics-overlay` 4 套预设（AMLL 聚焦/OBS 透明歌词/KTV 扫光/柔光霓虹）与复制地址；与旧 `/overlay` 并存；无登录/扫码。见 [歌词与歌曲](page-lyrics.html)、[歌词状态板](states-lyrics.html)、[叠层样式](page-overlay-style.html)。
- **桌面自更新**：关于页从「首版不提供升级」改为真实状态机：启动/手动检查 → 最新/发现新版本 → 下载（进度 0–99%）→ 校验并解压（100%）→ 已备好 → 结束直播后「重启并更新」→ 安装；覆盖网络/限流/404/校验/清单/回滚失败；直播中按钮禁用并提示；只替换主程序与字体，不替换叠层/歌词资产/文档/许可/其他 assets。见 [关于与更新](page-about.html)、[更新状态机](states-about-update.png)。
- **诊断**：参考后端已有 `GET /diagnostics` 与 `diagnose.ps1 -Fix`（仅 `POST /fix/reconnect`、`POST /obs/sync-bounds` 两类安全修复，默认脱敏）；静态稿在直播设置画出「检测连接」、诊断状态与修复建议，均标注 **B2 目标 / 待接入**，原生 Slint bridge 尚未接入。见 [直播设置](page-live-settings.html)、[设置状态板](states-live-settings.html)。
- **便携包**：发行 ZIP 内含 `manifest.json` / `SHA256SUMS.txt` / 同名 `.zip.sha256`，无 PDF 也可校验；`verify-package.ps1` 直接校验 ZIP 不解压；不属于主窗口页面，关于页只保留真实版本、手动升级与备份说明，不伪造校验结果。
- **IA 收敛**：点歌记录/待审核不再是一级页；「直播设置」页内提供歌词与歌曲子页，同时点歌规则/快捷键仍是独立配置入口；统计口径与队列挂起/清空/旧事件去重对齐。

## 9. 叠层口径

- **旧版 `/overlay` 保留基础视觉**：仍是我方旧版浅色玻璃随身听叠层适配器（v6 基础 + v0.1.5 适配），**不套 Style B 外观**；`v2/assets/overlay` 已是参考 v0.1.5 的旧版叠层适配器，供 `/overlay` 与叠层输出使用。
- **样式面板，不是位置编辑器**：`page-overlay-style` 只承载叠层**样式**与必要预览/保存操作。**不含**距左 X/距顶 Y、水平居中、面板宽度、内部字号、插画距左/距顶/大小、盲盒揭晓条 X/Y/宽度/字号、画布拖动/缩放、拖拽把手与位置溢出警告；旧版的位置/大小在 OBS 中调整。字体在本稿固定为默认（歌名微软雅黑、计时 Consolas），不提供字体选择、盲盒区与教程区。
- **样式面板包含**：旧版 4 形态（随身听/歌单/横带/竖长）、5 主题（樱花/薰衣草/薄荷/米色/自定义）+ 自定义主色/文字/底色 hex、背景不透明度、队列行数 3–5（超出固定前两首滚动，已唱最多 12 行）、每首时长、显示内容开关、唱片/波形与选图、面板装饰与丝带文字、全屏氛围粒子/数量/速度/帧率、插画添加/移除；**新增歌词版切线**：4 套预设选择与说明、歌词版 9:16 预览、复制带 preset 的 OBS 地址、默认透明与 `?preview=1` 说明、两个输出并存的说明。
- **保存/撤回/冲突**：已保存/未保存、其他编辑器已修改的冲突提示与「覆盖并保存」、保存失败保留草稿、复制地址成功/失败、浏览器预览失败、地址不可用、输出隐藏/空队列等 12 个状态见 [叠层样式状态板](states-overlay-style.html)。I2 已按 `page-overlay-style` 过滤位置字段并补上非法自定义色值的字段级行内提示。
- **旧版输出新能力**：OBS 请求反馈卡、固定前两首滚动队列、丝带避让、隐藏/编辑/减少动效见 [叠层输出状态板](states-overlay-output.html)；真实 OBS 渲染未验收。

## 10. B2 补口与 I2 绑定事项（历史缺口分析；后端与 UI 均已补齐）

| 能力 | 静态稿呈现 | 参考 v0.1.5 现状 | 交付要求 |
| --- | --- | --- | --- |
| 原生诊断检测 | 直播设置「检测连接」、连接状态/诊断结果、ok/warn/error、无诊断/旧服务降级 | `GET /diagnostics`、`/health` 后端与 `diagnose.ps1` 已有；原生 Slint 无 bridge（无 ConsoleCommand） | 新增 bridge 后才能显示真实结果；接入前保留「B2 目标/待接入」标注，不伪造结果 |
| 诊断修复入口与确认 | 修复执行中、修复后重查、失败保留现状 | 仅脚本支持 `POST /fix/reconnect`、`POST /obs/sync-bounds`；原生无入口 | 仅允许这两类修复；确认需说明不改设置/OBS 配置、不重启、不装 OBS；无 bridge 不显示可用按钮 |
| 直播设置显式保存/撤回 | 「保存设置」按钮、未保存/保存失败/撤回说明 | 自动保存 450ms 已实现；`revert-settings-requested` 回调存在但无可见按钮，也无显式保存按钮 | 需新增真实 bridge 与按钮；或由用户确认改回纯自动保存，不得把自动保存写成已包含显式保存 |
| 统计读取失败保留上次有效数据 | 统计页错误态、保留上次数据并标「未更新」、重试 | 当前统计快照无错误通道（`StatisticsSnapshot` 无错误字段）；状态板已标 B2 | 需新增统计错误回传；接入前不显示假错误/假加载 |
| 弹幕完整分类筛选与搜索 | 全部/点歌/规则拦截/自动通过/待人工/已入队/已拒绝/连接异常，及昵称/原文/歌名/请求 ID 搜索 | 当前参考 tab 9 只有「仅看点歌指令」开关、待审核入口与四阶段列表；未见分类筛选/搜索 bridge | 分类筛选、搜索与「完整场次事件日志」入口作为 B2 目标；接入前不以静态稿宣称已有 |
| 设置页扩展状态卡 | 连接状态汇总、DyHub、OBS WebSocket、歌词摘要卡片 | 当前参考原生设置只有房间号、弹幕状态/重连、自动开始、打开数据目录；接收/审核开关在顶栏 | 需接入真实数据/命令或降级为入口；诊断类字段依赖 B2 bridge |
| 快捷键「应用更改」 | 立即保存按钮 | 参考为修改后约 0.5 秒自动保存，无「应用更改」按钮 | 作为 B2 补口，需显式保存 bridge；否则实现时可去掉按钮并在规范板同步 |
| 统计跨场累计复盘分项 | 跨场累计总请求/已完成/未结束/拒绝/失败/跳过/累计完成率 | 参考 `StatisticsSnapshot` 只有累计总请求/已唱、本周数据与两张排行，无跨场终态分项 | 需新增统计字段，或把该卡限定为本场/已有字段；不得用合成数字冒充真实累计 |
| 总览「直播链路」聚合卡 | 直播/弹幕/OBS 三行状态与入口 | 参考无该组件；数据可由现有状态派生 | 作为聚合呈现绑定现有状态或拆回各页入口；OBS 连接状态需真实探测 |
| 非法自定义色值行内提示 | 样式面板非法 hex 提示 | 参考回退默认色，不显示行内错误 | I2 实现时补行内提示，并与保存失败态一致 |

> **2027-01-02 后记（B2 后端已完成，P1）**：后端补口已实现，提交 `0ae2938`、`de7a1fd`、`2c22ec7`，全量 445 个测试通过。具体包括：`overlay_server::ServerContext::{diagnostics_report, diagnostic_fix_obs_sync_bounds, diagnostic_fix_dyhub_reconnect}`；`desktop-ui` 的 `HostFix`/`HostHealthProvider`、`ConsoleBridge::{host_health, run_host_fix}` 与 `ConsoleBackend::with_host_health`；`app::host_health::NativeHealthProvider` 注入；`ObsClient::connection_metadata()` 与诊断白名单的 `port`/`passwordConfigured`；`DanmakuEventData` 的 `is_*` 分类、`final_status_key`、`search_text` 和 `ConsoleSnapshot.danmaku_state`；domain `ReviewStatistics` 与 `Statistics.{review,current_review}`、`StatisticsSnapshot.{review,current_review,has_data,error}` 与 `ConsoleBackend` 上次有效统计回退。B2-3/7 的保存/撤回/立即应用与 B2-9/10 的 UI 均由 I2 完成（见下段）。
>
> **2027-01-02 后记（I2 完成并切换）**：Style B 前端已完成全页签、共享队列、待审核二级页、弹窗、歌词子页、叠层样式/歌词编辑器和窄窗适配；B2 的检测/安全修复、显式保存/撤回、统计错误与跨场复盘、弹幕分类/搜索、总览链路 OBS 状态、非法色值行内提示均已接入 UI。I2 在独立分支开发，全部页面完成后以合并提交 `b10c243` 切换 `main`；主分支验证 445 测试通过、fmt/Clippy 通过，`design_snapshots`（ignored）以运行时状态驱动并通过，生成三档分辨率截图到 `v2/target/tmp/design`。
>
> > 说明：上表是 A2 时点的历史缺口分析；I2 已把 B2 能力接入 UI，包含连接检测/两类安全修复、显式保存/撤回、统计错误与跨场复盘、弹幕分类/搜索、总览链路条 OBS 状态、叠层色值行内提示。后续若发现新的未接能力，应继续按「B2 目标/待接入」标注，不把目标写成已实现。详见 [page-spec.md](page-spec.md) §4 与 `docs/our-decisions.md`。

## 11. 历史文件（v0.1.1，仅过程记录，不参与 v0.1.5 验收）

- 早期风格板：`mockup-overview.html` / `overview-1380x880.png` / `overview-1100x760.png`（总览，1100px 仅可作侧栏收窄参考）、`mockup-overview-empty.html` / `overview-empty-1380x880.png`（总览空态）、`mockup-library.html` / `library-1380x880.png`（早期曲库）。
- 这些文件仍显示 v0.1.1，内容不覆盖 v0.1.5 的共享队列、更新、歌词等新功能；不要与 [page-overview.html](page-overview.html)、[page-overview-empty.html](page-overview-empty.html)、[page-library.html](page-library.html)、[page-library-empty.html](page-library-empty.html) 混用或作为验收依据。

## 12. 素材与许可

- [ZCOOLKuaiLe-Regular.ttf](ZCOOLKuaiLe-Regular.ttf)：站酷快乐体，SIL OFL 1.1；许可原文随 `v2/assets/licenses/zcoolkuaile-OFL.txt` 分发。
- [app-icon-64.png](app-icon-64.png)：由本项目自有应用图标生成。
- 参考项目代码及其第三方声明保留在 `v2/LICENSE` 与 `v2/THIRD_PARTY_NOTICES.md`；Style B 静态稿为新增 UI 设计，不修改参考项目许可。
- 本目录未重新运行 cargo/node/打包测试；实现状态与测试数以实际运行结果为准，不沿用旧 README 的测试数字。

## 13. 维护约定

- 新增/撤回页面、状态板或窄窗时，同步更新本索引的相对链接与实际文件清单；不要保留指向不存在文件的链接。
- 页面、状态板、窄窗的版本口径保持一致（v0.1.5）；B2 能力变化时同步更新本 README §10 与 [page-spec.md](page-spec.md) §4。
- 历史约束：A2 确认前不开始 I2；I2 完成后才按 T3 切换主界面。I2 已于 2027-01-02 完成并切换；本目录静态稿仍不是运行截图，运行界面状态以 `docs/our-decisions.md` 与合并提交为准。
