// 舟粥电台 · 编码/路径回归测试（PROP-18）：Windows PowerShell 5.1 读 UTF-8 无 BOM 会把中文路径吃成「鏃ュ織」；.cmd 必须 ASCII + CRLF。
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
const ROOT = join(import.meta.dirname, '..', '..', '使用');
const PKG = join(ROOT, '启动包');
const files = (d) => readdirSync(d).filter((n) => statSync(join(d, n)).isFile());
test('启动包 .ps1 全部带 UTF-8 BOM（Windows PowerShell 5.1 中文不乱码）', () => {
  const list = files(PKG).filter((n) => n.endsWith('.ps1'));
  assert.ok(list.includes('_common.ps1'));
  for (const n of list) { const b = readFileSync(join(PKG, n)); assert.ok(b[0] === 0xEF && b[1] === 0xBB && b[2] === 0xBF, n + ' 缺少 UTF-8 BOM'); }
});
test('用户入口 .cmd 全部为 ASCII + CRLF（无中文解析乱码）', () => {
  const list = files(PKG).filter((n) => n.endsWith('.cmd')); assert.ok(list.length >= 6);
  for (const n of list) { const b = readFileSync(join(PKG, n)); assert.ok(!/[^\x00-\x7F]/.test(b.toString('latin1')), n + ' 含非 ASCII'); assert.ok(b.includes(Buffer.from('\r\n')), n + ' 不是 CRLF'); }
});
test('项目目录/文件名没有 GBK↔UTF-8 乱码（node_modules 除外）', () => {
  const bad = /[鏃缂璺鍙锟鈥锛銆浜鍚鐨涓绛]/; const hits = [];
  const walk = (d) => { for (const e of readdirSync(d, { withFileTypes: true })) { if (e.name === 'node_modules' || e.name === '.git') continue; const p = join(d, e.name); if (bad.test(e.name)) hits.push(p); if (e.isDirectory()) walk(p); } };
  walk(join(ROOT, '..')); assert.deepEqual(hits, []);
});
test('房间 live 自动开始开播使用 probeDyhub 的扁平返回值', () => {
  const s = readFileSync(join(ROOT, 'server', 'server.mjs'), 'utf8');
  assert.match(s, /const d = await probeDyhub\(\); if \(!shouldAutoStart\(s, d, settings\)\) return;/);
  assert.ok(!s.includes('d.data.status'));
});
test('第一次开播每次强制重置直播间 ID 与抖音登录，再要求重新扫码', () => {
  const s = readFileSync(join(PKG, 'first-run.ps1'), 'utf8');
  assert.match(s, /setup\.ps1'\) -Reset/); assert.ok(!s.includes('跳过首次配置向导'));
  const q = readFileSync(join(PKG, 'setup.ps1'), 'utf8');
  assert.match(q, /\[switch\]\$Reset/); assert.ok(q.includes('已清除原有直播间 ID'));
  assert.ok(q.includes("'/cookie'")); assert.ok(q.includes('已重置原有抖音登录，需重新扫码'));
});
test('tray.ahk 使用 AHK v2 合法多行赋值，不再用逗号多语句 / && 触发 Unexpected }', () => {
  const s = readFileSync(join(ROOT, 'hotkeys', 'tray.ahk'), 'utf8');
  assert.ok(!s.includes('&&')); assert.ok(!/, bx := Integer/.test(s)); assert.ok(s.includes(' and Integer('));
});

test('全项目源码 .ps1 带 BOM、.cmd 为 ASCII + CRLF（旧发行包除外）', () => {
  const root = join(ROOT, '..'); const ps = []; const cs = [];
  const walk = (d) => { for (const e of readdirSync(d, { withFileTypes: true })) { if (e.name === 'node_modules' || e.name === 'dist' || e.name === '.git') continue; const q = join(d, e.name); if (e.isDirectory()) walk(q); else if (e.name.endsWith('.ps1')) ps.push(q); else if (e.name.endsWith('.cmd')) cs.push(q); } };
  walk(root); assert.ok(ps.length >= 10 && cs.length >= 6);
  for (const f of ps) { const b = readFileSync(f); assert.ok(b[0] === 0xEF && b[1] === 0xBB && b[2] === 0xBF, f + ' 缺少 UTF-8 BOM'); }
  for (const f of cs) { const b = readFileSync(f); assert.ok(!/[^\x00-\x7F]/.test(b.toString('latin1')), f + ' 含非 ASCII'); assert.ok(b.includes(Buffer.from('\r\n')), f + ' 不是 CRLF'); }
});

test('编辑器：点「自定义」颜色会立即重绘出取色器，形态宽/内部字号标签在形态下方', () => {
  const e = readFileSync(join(ROOT, 'overlay', 'editor.js'), 'utf8');
  const themeLine = e.split('\n').find((l) => l.includes("panel.querySelectorAll('[data-theme]')") && l.includes('.onclick'));
  assert.ok(themeLine && themeLine.includes('applyPanel(); draw();'));
  assert.ok(e.includes('形态宽 %') && e.includes('内部字号 %'));
  assert.equal((e.match(/id="p-w"/g) || []).length, 1);
  assert.ok(e.includes('两个都勾会同时显示两列'));
});
test('面板装饰：角落丝带的裁剪盒已放大，横带不再强制隐藏丝带/闪烁星', () => {
  const c = readFileSync(join(ROOT, 'overlay', 'overlay.css'), 'utf8');
  assert.ok(c.includes('#panel.deco1 .deco-rib { display: block; position: absolute; top: -.3em; left: -.3em; width: 5em; height: 5em;'));
  assert.ok(!c.includes('#panel.form-band #pending-badge, #panel.form-band .deco-rib'));
});

test('编辑模式拖拽缩放手柄存在且只作用于编辑页；热键脚本隐藏重复托盘图标', () => {
  const e = readFileSync(join(ROOT, 'overlay', 'editor.js'), 'utf8');
  const h = readFileSync(join(ROOT, 'overlay', 'index.html'), 'utf8');
  const c = readFileSync(join(ROOT, 'overlay', 'overlay.css'), 'utf8');
  assert.ok(h.includes('id="resize-handle"'));
  assert.ok(c.includes('body.edit #resize-handle { display: flex; }'));
  assert.ok(e.includes("document.getElementById('resize-handle')"));
  assert.ok(e.includes('p.scale = Math.round'));
  assert.match(readFileSync(join(ROOT, 'hotkeys', 'baishou.ahk'), 'utf8'), /^A_IconHidden := true/m);
});

test('编辑模式波形预览会动；闪烁星移到左侧空白并提高对比度', () => {
  const e = readFileSync(join(ROOT, 'overlay', 'editor.js'), 'utf8');
  const c = readFileSync(join(ROOT, 'overlay', 'overlay.css'), 'utf8');
  assert.ok(e.includes('requestAnimationFrame(drawWavePreview)'));
  assert.ok(e.includes('performance.now() / 1000'));
  assert.ok(c.includes('left: 1.2em; right: auto; top: 4.2em;'));
  assert.ok(c.includes('color: #ff6fa8;'));
});

test('安全区参考线已移除；示例数据改为按钮开关（默认关），需要时可打开', () => {
  const e = readFileSync(join(ROOT, 'overlay', 'editor.js'), 'utf8');
  const c = readFileSync(join(ROOT, 'overlay', 'overlay.css'), 'utf8');
  assert.ok(!e.includes('e-safe') && !e.includes('safezones'));
  assert.ok(!c.includes('#safezones'));
  assert.ok(e.includes('id="e-sample"'));
  assert.ok(e.includes('function sample('));
  assert.ok(e.includes("sample(!document.body.classList.contains('sample-on'))"));
  assert.ok(!e.slice(e.indexOf('(async () => {')).includes('sample(true)'));
});

test('唱片编辑态旋转（含上传图片），日语界面文案已中文化', () => {
  const c = readFileSync(join(ROOT, 'overlay', 'overlay.css'), 'utf8');
  const e = readFileSync(join(ROOT, 'overlay', 'editor.js'), 'utf8');
  const h = readFileSync(join(ROOT, 'overlay', 'index.html'), 'utf8');
  assert.ok(c.includes('body.edit .disc { animation-play-state: running; }'));
  assert.ok(c.includes('animation: spin 12s linear infinite'));
  assert.ok(e.includes('移除图片') && !e.includes('外す'));
  assert.ok(e.includes('面板透感') && !e.includes('透け感'));
  assert.ok(e.includes('装饰插画（可商用）'));
  assert.ok(h.includes('下一首 ▶') && !h.includes('次の曲'));
  assert.ok(!readFileSync(join(ROOT, 'dock', 'dock.js'), 'utf8').includes('カンペ'));
  assert.ok(!readFileSync(join(ROOT, 'server', 'deco', 'manifest.json'), 'utf8').includes('イラスト'));
});

const OLD_BRAND = '\u767e\u9996\u8fde\u5531';
test('品牌词条：运行中可见文案不再出现旧名（目录路径/旧名兼容除外）', () => {
  const sv = readFileSync(join(ROOT, 'server', 'server.mjs'), 'utf8');
  assert.ok(sv.includes('recapMarkdown'));
  assert.ok(readFileSync(join(ROOT, 'server', 'lib', 'recap.mjs'), 'utf8').includes('# 舟粥电台 · 本场歌单'));
  assert.ok(sv.includes("console.log('舟粥电台 服务"));
  assert.ok(!sv.includes(OLD_BRAND));
  assert.ok(readFileSync(join(ROOT, 'server', 'bg', 'index.html'), 'utf8').includes('<title>舟粥电台 · 背景'));
  assert.ok(!readFileSync(join(ROOT, 'hotkeys', 'baishou.ps1'), 'utf8').includes(OLD_BRAND));
  assert.ok(!readFileSync(join(ROOT, '启动包', 'README-安装说明.md'), 'utf8').includes(OLD_BRAND));
  assert.ok(!readFileSync(join(ROOT, 'dock', 'dock.js'), 'utf8').includes(OLD_BRAND));
});

test('性能观感（D2B/D4B）：去掉无用的 backdrop blur 与重绘动画，限制粒子画布分辨率，改善小字对比', () => {
  const c = readFileSync(join(ROOT, 'overlay', 'overlay.css'), 'utf8');
  const o = readFileSync(join(ROOT, 'overlay', 'overlay.js'), 'utf8');
  assert.ok(!/backdrop-filter:\s*blur/.test(c));
  assert.ok(c.includes('@keyframes sweep { 0% { opacity: 1; transform: translateX(-80%); }'));
  assert.ok(!c.includes('@keyframes glow'));
  assert.ok(!c.includes('@property --ang'));
  assert.ok(c.includes('--sub: #6F5061'));
  assert.ok(c.includes('font-size: .95em; font-weight: 700'));
  assert.ok(o.includes('Math.min(2, Math.max(1, window.devicePixelRatio || 1))'));
  assert.ok(o.includes('document.hidden'));
  assert.ok(o.includes("visibilitychange"));
});

test('静态资源缓存：HTML/JS/CSS 用 ETag 304 重新验证，字体/图片仍长期 immutable', () => {
  const sv = readFileSync(join(ROOT, 'server', 'server.mjs'), 'utf8');
  assert.ok(sv.includes("cache-control': immutable ? 'public, max-age=31536000, immutable' : 'no-cache'"));
  assert.ok(sv.includes("req.headers['if-none-match']"));
  assert.ok(sv.includes('res.writeHead(304, headers)'));
});

test('一键配置OBS检查 BrowserHWAccel：开启显示✓，false 给明确设置指引', () => {
  const c = readFileSync(join(ROOT, '启动包', 'configure-obs.ps1'), 'utf8');
  assert.ok(c.includes('BrowserHWAccel'));
  assert.ok(c.includes('浏览器源硬件加速已开启'));
  assert.ok(c.includes('浏览器源硬件加速未开启'));
  assert.ok(c.includes('设置 → 高级 → 来源'));
});

test('Bugfix：隐藏失效、自动贴合移动、空上一场、忽略不持久', () => {
  const dockCss = readFileSync(join(ROOT, 'dock', 'dock.css'), 'utf8');
  assert.match(dockCss, /\[hidden\]\s*\{\s*display:\s*none\s*!important;/);
  const obs = readFileSync(join(ROOT, 'server', 'lib', 'obs.mjs'), 'utf8');
  assert.ok(obs.includes('Number(tr.positionX) || 0) - (Number(tr.cropLeft) || 0)'));
  assert.ok(obs.includes('positionX: x + offsetX') && obs.includes('positionY: y + offsetY'));
  assert.ok(obs.includes('lastApplied = key'));
  const ws = readFileSync(join(ROOT, 'tools', 'obs-ws.mjs'), 'utf8');
  assert.ok(ws.includes('if (it && !out.existed) await call(\'SetSceneItemTransform\''));
  const el = readFileSync(join(ROOT, 'server', 'lib', 'eventLog.mjs'), 'utf8');
  assert.ok(el.includes('const dismissed = await readFile(DISMISSED'));
  assert.ok(el.includes('sm.sung > 0 || sm.totalMs > 0'));
  assert.ok(el.includes('markDismissed(oldId)'));
});
