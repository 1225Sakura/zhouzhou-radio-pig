# PROP-12 · 按用户下载的三款实物复刻皮肤 · PNG 边框 · 自动开播 · 隐藏叠层 · 备份

| 项 | 内容 |
| --- | --- |
| 状态 | **已接受（2026-12-28，用户选项：加 PNG 边框导入 / 要自动开播 / 备份恢复 / 一键隐藏）** |
| 关联 | PROP-11 · LOG-040 |

## 用户下载的素材（开发/资产/）
| 包 | 内容 | 用法 |
| --- | --- | --- |
| OverlayFrame-Free-Sakura-Chatting（商用OK） | 1920×1080 全屏横版 PNG + 动画 HTML | 不能整体用于竖屏；**裁出右侧白色面板**（580×792，粉描边圆角、内部透明）→ `server/data/frames/sakura_white.png` 九宫格边框；并按其风格复刻皮肤 **onair（ON AIR 桜）** |
| utawaku_setlist（目玉焼き┆配信素材） | 单文件 HTML（walkman 随身听风、くすみパステル四色玻璃） | 复刻皮肤 **walkman / walkman-lav / walkman-mint / walkman-beige**（rgba 玻璃 + 白边 + 内高光 + blur） |
| UtaRack-Free-NowSinging-Mini | 单文件 HTML（粉格纹 + NOW SINGING 药丸 + 均衡器） | 复刻皮肤 **utabadge（NOW SINGING）** |

## 新增能力
- 皮肤 23 套；前 6 套按实物复刻；编辑器缩略图为真实渲染
- **PNG 边框**：`server/data/frames/` 下的图自动出现在皮肤栏末尾（framed + frame 配置，支持 fill 填充色、slice、width、repeat）；编辑器可上传
- **自动开播**：每 10s 检测 DyHub 房间 live → 自动 session_start（settings.autoStartOnLive 可关）
- **隐藏叠层**：F9 / 布局页按钮 → overlay_hidden 事件 → body.overlay-hidden
- **备份/恢复**：GET/POST /backup（设置 + 曲库，不含登录信息）
- 测试后关闭测试浏览器（用户要求）：脚本结尾统一 Stop-Process edge-profile*

## 验证
单测 29/29；e2e 13/13；皮肤渲染截图 开发/tools/skin-*.png

## 任务
| 任务 | 状态 |
| --- | --- |
| T-P4-19 三款实物复刻（onair/walkman×4/utabadge） | ✅ |
| T-P4-20 PNG 边框（裁剪/注册/上传/fill） | ✅ |
| T-P4-21 自动开播 / 隐藏叠层 F9 / 备份恢复 | ✅ |
| T-P4-22 用户验收 | 🔄 |
