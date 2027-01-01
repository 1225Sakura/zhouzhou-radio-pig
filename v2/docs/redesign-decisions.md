# 舟粥电台 v2 · UI / 数据层重构决策

> 记录日期：2027-01-02。用户最新选择：1A、2C、3A、5A、6A、7A；视觉方向补充为“新可爱风，不保留 v1 外观”。

## 已确认决策

| 编号 | 决策 |
| --- | --- |
| 1A | 借鉴参考项目 zhouzhou-native 的信息架构、设计令牌与 Slint 工程组织；UI 代码自写，不直接搬运参考源码/图标/字体。 |
| 2C | 持久层改为参考式 SQLite + 事件存储；保留 v1.0.4 旧数据只读迁移入口作为导入来源，不再维护旧的 UI 结构。 |
| 3A | 采用参考式 1380×880 工作台：五项主导航、配置分组、三栏内容；未实现页面明确显示“下一阶段接入”。 |
| 4 | 新的“像素糖果工作台”可爱风：浅色、紫粉糖果色、自有像素图标、Fusion Pixel 标题、现代可读正文；不是 Fluent 冷淡风，也不是 v1 粉紫大卡片风。 |
| 5A | 全部使用我们自己的图标，currentColor 着色；应用图标沿用 zhouzhou.ico 的像素心。 |
| 6A | 先浅色主题。 |
| 7A | 先完成设计系统、侧栏、总览、点歌队列、曲库、设置/热键；再接 OBS / DyHub / 叠层 / 统计。 |

## 参考与外部风格检索

- 参考仓库：https://github.com/Ling-OuO/zhouzhou-native ，本地只读查看 info architecture、design-tokens.slint、widgets.slint、ui.rs 和实际界面。
- 参考项目自有代码许可证与我们 MIT 不完全一致；本仓库只借鉴架构与设计想法，不复用其代码/资产。
- Fluent 2：Segoe UI Variable、4px 网格、36px 控件、6–16px 圆角（参考项目骨架来源）。
- Retro / pixel 方向：Retro Desktop UI Kit、Retro OS UI、Puxel（现代可访问组件 + 像素强调）、Neo-Brutalism（粗边/硬阴影/像素元素）。
- 中文像素字体：Fusion Pixel / Ark Pixel（SIL OFL 1.1，允许随软件分发并附许可）。本仓库 v2/assets/fonts 采用 Fusion Pixel 12px Proportional zh-Hans。
- 我们自己的图标：使用 v1 的 31 个 24×24 像素 SVG（已按 currentColor 思路复制到 v2 ui 的 icons，渲染时用 colorize 着色），以及 zhouzhou.ico 生成的 32/64/128/256 应用图标。

## 当前已完成（第 10 轮直接执行）

- 设计令牌：`v2/crates/zhouzhou-ui/src/design-tokens.slint`。
- 控件库：`widgets.slint`（Label/Display、ActionButton、NavItem、InputField、StatusChip、PixelCard、Queue/Pending/Sung 行）。
- 工作台壳层：1380×880 首选尺寸、左侧五项主导航与配置分组、顶部状态、总览三栏、队列输入与行操作、待审核行、最近已唱、占位页面。
- 总览与点歌队列页：真实 AppRuntime 数据、队列上移/下移/移除、待审核逐项通过/拒绝、手动歌/盲盒/曲库输入、登录自启开关。
- 本地曲库页与快捷键只读页；弹幕事件/直播管理/点歌统计/叠层编辑/直播设置/点歌规则/关于与更新显示明确占位。
- 版本标识暂为 2.0.0-alpha.1；未签名。
- 既有 54 个 Rust 测试、cargo fmt、cargo clippy --all-targets -- -D warnings 通过；工作台原生截图与页面切换已实测。
- 检查更新（D7A）的上一版实现保存在 git stash：`wip: update check before cute workbench redesign (round10)`，待新 UI / 数据层稳定后按新设计重新接入。

## 尚未完成 / 下一阶段

1. **2C 数据层**：新增 SQLite/事件存储，替换运行时 JSON/JSONL 读写（设置、曲库、事件、会话），保留 v1 数据迁移导入；需要同步改测试与 UI 数据桥。
2. 回接检查更新提示（未签名、仅提示、手动打开下载页）。
3. 接入 DyHub、OBS WebSocket、叠层编辑器/预览、直播管理/统计页面。
4. 设置页（直播间、点歌规则）、快捷键编辑与运行中重载、系统托盘/静默自启。
5. 安装器、签名/未签名流程、正式版本号。
