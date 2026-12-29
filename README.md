# 舟粥电台

[![CI](https://github.com/1225Sakura/zhouzhou-radio-pig/actions/workflows/ci.yml/badge.svg)](https://github.com/1225Sakura/zhouzhou-radio-pig/actions/workflows/ci.yml)

> 当前状态与待办总表：[STATUS.md](STATUS.md)

抖音唱歌直播用的 OBS 叠层 + 歌单控制台。Windows 本机运行：Node 服务、OBS 浏览器源叠层、独立控制台窗口、AutoHotkey 全局热键，以及可选的 DyHub 弹幕源。

**下载**：[Releases 发行包](https://github.com/1225Sakura/zhouzhou-radio-pig/releases/latest)

**当前状态（2026-12-29）**：可直播使用。叠层/编辑器/控制台/热键/DyHub 链路均已跑通；自动单测 52/52 通过；编辑模式交互已逐项核对。最新进展见 [工作日志](开发/00-索引与溯源/04-工作日志.md)，操作见 [运行手册](开发/docs/运行手册.md)。

## 能做什么

- OBS 浏览器源叠层：4 种形态、4 套主题与自定义颜色、面板透感/宽度/字号、面板装饰、氛围粒子、揭晓层。
- 编辑模式：可拖动、右下角缩放、换字体、改文字、开关显示区域、上传唱片图片；唱片和上传图在编辑态持续旋转。
- 控制台：点歌队列、待确认、已唱历史、曲库、计时、盲盒、恢复上一场、布局/导出/设置。
- AutoHotkey v2 全局热键 F1–F7 + 托盘常驻。
- 弹幕源：DyHub 以 Git submodule 引入（上游 `ymstar/dyhub`，固定提交 `441276b`）；不进 submodule 也可以用控制台手动加歌。

## 快速开始

需要：Windows 10/11、Node.js 20+、AutoHotkey v2、OBS Studio、Microsoft Edge。首次使用建议按 [运行手册](开发/docs/运行手册.md) 操作。

```powershell
git clone --recurse-submodules https://github.com/1225Sakura/zhouzhou-radio-pig.git
cd zhouzhou-radio-pig
.\使用\启动包\① 第一次开播.cmd   # 首次：装依赖、填直播间、扫码
.\使用\启动包\② 继续开播.cmd     # 之后每次开播用这个
```

如果克隆时没有带上 submodule：在仓库根运行 `git submodule update --init --recursive --depth 1`。之后在 OBS 里运行 `使用\启动包\一键配置OBS.cmd` 添加「舟粥电台叠层」源。

## 仓库结构

```
舟粥电台/
├── README.md
├── LICENSE                    MIT（仅本项目自有代码）
├── THIRD_PARTY_NOTICES.md     字体/插画/DyHub 等第三方声明
├── .gitignore
├── 使用/                      可运行系统
│   ├── overlay/                OBS 叠层与编辑模式
│   ├── dock/                   控制台
│   ├── server/                 Node 服务、字体、默认素材
│   ├── hotkeys/                AutoHotkey 热键与托盘
│   ├── 启动包/                 首次配置、启动/停止、OBS 配置、诊断
│   └── tools/                  DyHub submodule 与运行工具
└── 开发/                      文档、测试、调研、userscript、历史记录
    ├── docs/运行手册.md
    ├── 00-索引与溯源/
    ├── tests/                  node:test
    ├── userscript/
    └── 01..05/经验/需求/调研/计划/验收文档
```

## 开发与验证

```powershell
cd 开发
node --test
```

历史需求/调研文档按当时记录保留，当前状态以本 README、运行手册与工作日志为准。

## License

本项目自有代码采用 MIT，见 [LICENSE](LICENSE)。字体、装饰插画、DyHub（含其子依赖）等第三方内容不适用本项目 MIT，见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

