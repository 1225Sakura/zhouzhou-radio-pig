# 舟粥电台 · Style B 静态稿（全部页面）

> 2027-01-02。状态：**除叠层外，所有页面静态稿已完成，等待用户确认；尚未写入 Slint，产品界面仍为参考项目原 UI。** 叠层（OBS 浏览器源）及其编辑器沿用我们之前的 `使用/overlay`，不参与本次 Style B 重设计。

## 已确认的方向

- 视觉：Style B「奶油软糖 Kawaii」。
- I2：用全新 Style B Slint 前端替换参考项目 `ui.rs`，保留参考后端与 SQLite。叠层及其编辑器除外——沿用我们之前的实现，不重设计。
- S3：所有页面静态稿先完成并确认，之后才开始写 UI 代码。
- T3：所有页面改造完成前不切换主界面，不混合旧样式。
- 参考项目原 UI 的 Fluent 风格只保留为当前运行状态，不是目标视觉。

## 页面清单（1380×880）

| 分类 | 页面/状态 | 截图 | HTML |
| --- | --- | --- | --- |
| 主播台 | 总览（完整控件版） | [PNG](page-overview.png) | [HTML](page-overview.html) |
| 主播台 | 总览 · 待开播/空态 | [PNG](page-overview-empty.png) | [HTML](page-overview-empty.html) |
| 主播台 | 点歌队列（六状态） | [PNG](page-queue.png) | [HTML](page-queue.html) |
| 主播台 | 弹幕事件（四阶段） | [PNG](page-danmaku.png) | [HTML](page-danmaku.html) |
| 主播台 | 直播管理 | [PNG](page-live-admin.png) | [HTML](page-live-admin.html) |
| 主播台 | 点歌统计（本场/本周/累计） | [PNG](page-stats.png) | [HTML](page-stats.html) |
| 配置 | 直播设置 | [PNG](page-live-settings.png) | [HTML](page-live-settings.html) |
| 配置 | 点歌规则 | [PNG](page-rules.png) | [HTML](page-rules.html) |
| 配置 | 快捷键 | [PNG](page-hotkeys.png) | [HTML](page-hotkeys.html) |
| 配置 | 本地曲库 | [PNG](page-library.png) | [HTML](page-library.html) |
| 配置 | 本地曲库 · 搜索无结果 | [PNG](page-library-empty.png) | [HTML](page-library-empty.html) |
| 配置 | 关于与更新 | [PNG](page-about.png) | [HTML](page-about.html) |

### 叠层（不重设计）

- 叠层输出与叠层编辑继续使用本项目之前的 `使用/overlay`（v6「随身听」，含原 `editor.js` 与 `?edit=1` 编辑器），不重画、不改版、不为叠层新建 Style B 页面。
- `v2/assets/overlay/` 已恢复为 `使用/overlay/` 的逐文件同哈希副本（2027-01-02）；当前运行时 OBS 浏览器源输出的就是我们自己的旧叠层。
- 主窗口侧栏仍保留「叠层编辑」入口，但后续实现只负责打开/连接旧叠层编辑器，不再提供新的叠层样式编辑界面。
- 先前的 Style B“叠层编辑”静态稿已从交付集撤回/删除；如后续需要旧叠层编辑器的新外壳，需另行确认。

### 关键截图

![总览](page-overview.png)
![点歌队列](page-queue.png)
![本地曲库](page-library.png)

## 弹窗与反馈规范板

| 规范板 | 内容 | 文件 |
| --- | --- | --- |
| 确认弹窗与反馈 | 结束直播、清空队列、新建/恢复/删除场次；预警/成功/危险按钮；Toast 与空状态 | [PNG](dialogs-1380x880.png) · [HTML](dialogs-1380x880.html) |
| 输入与表单弹窗 | 编辑曲目、批量导入、修改队列歌名、删除曲目 | [PNG](dialogs-inputs-1380x880.png) · [HTML](dialogs-inputs-1380x880.html) |

![确认弹窗规范](dialogs-1380x880.png)

## 页面规格与验收

- [page-spec.md](page-spec.md)：逐页字段、控件、操作、空/错误状态、确认弹窗；tab 0–13 与目标信息架构映射；80 条最终验收项；参考实现现状与缺口区分。
- 本目录静态稿用于视觉/布局目标确认；**不表示其中所有控件已在参考后端实现**。实现前需按规格把每个控件绑定到现有 `desktop-ui` 桥接或补准后端能力。

## 统一约定

- 画布 `#FFF6EC` 点阵、蜜桃侧栏 `#FFE3D5`、牛奶纸卡片 `#FFFCF7`、可可棕 `#5B3B4A` 2px 描边、硬偏移阴影、莓果 `#C34A77`；黄油/薄荷/淡紫辅助色。
- 标题 `ZCOOL KuaiLe`，正文 `Microsoft YaHei UI`，数字/快捷键 `Consolas`。
- 所有界面图标来自我们 v1 的 31 个像素 SVG（内联并使用当前文字色）；唯一位图为 `app-icon-64.png`；无外链图片、无新图标库。
- 侧栏版本统一为 `v0.1.1 · 未签名`；应用版本沿用工作区 `0.1.1`，`v2` 是工程代号。
- 侧栏只保留「点歌队列 4 / 本地曲库 8」两个示例角标；移除了未交付的「登录自启」侧栏条与早期 `待接入` 占位，避免把未完成能力画成已可用。
- 侧栏导航顺序：总览、点歌队列、弹幕事件、直播管理、点歌统计；配置：叠层编辑、直播设置、点歌规则、快捷键、本地曲库、关于与更新。
- 点歌记录、待审核、场次统计不再是独立一级页面，分别收进点歌队列、点歌统计与直播管理。

## 参考实现提醒（实现阶段处理）

- 本套静态稿使用合成示例，各页数字不保证互相对齐；实现时由真实数据驱动。
- 规格列出尚属缺口、但静态稿作为目标体验画出的内容：弹幕完整筛选/时间线、事件到队列联动、失败/跳过原因、场次记录数与恢复来源、OBS 预览异常、设置保存/撤回冲突等。
- 直播设置/关于页包含参考原界面没有的按钮或占位设计（例如检测连接、保存设置、检查更新、手动下载）；实现时需映射到真实后端命令，或按后端现状调整，不自动下载、不自动安装、不伪造连接成功。
- 当前快速验证：`cargo test --workspace --all-targets` 223 通过（参考基线移除旧迁移测试后）；产品 UI 尚未切换。

## 早期风格板（保留作风格过程记录）

- `mockup-overview.html` / `overview-1380x880.png` / `overview-1100x760.png`：早期总览与 1100px 响应式布局，已被完整版 `page-overview.*` 取代；1100px 截图仍可用于侧栏收窄参考。
- `mockup-overview-empty.html` / `overview-empty-1380x880.png`：早期总览空态，已被 `page-overview-empty.*` 取代。
- `mockup-library.html` / `library-1380x880.png`：早期曲库风格板，已被 `page-library.*` 与 `page-library-empty.*` 取代。
- 早期风格板不承担功能验收。

## 素材与许可

- `ZCOOLKuaiLe-Regular.ttf`：站酷快乐体，SIL OFL 1.1；许可原文随 `v2/assets/licenses/zcoolkuaile-OFL.txt` 分发。
- `app-icon-64.png`：由本项目自有应用图标生成。
- 参考项目代码及其第三方声明保留在 `v2/LICENSE` 与 `v2/THIRD_PARTY_NOTICES.md`；Style B 静态稿为新增 UI 设计，不修改参考项目许可。
