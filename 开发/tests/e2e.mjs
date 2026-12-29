// 舟粥电台 · 端到端自检（一条命令跑完）
// 覆盖：服务 → 签名弹幕 → 规则 → 审核入队 → 唱完 → 曲库 credit → OBS 源贴合 → 字体 → 控制台/叠层（真实 Edge，无报错）
// 运行：node 开发/tests/e2e.mjs   （需先「② 继续开播」）
import { spawn } from 'node:child_process';
import { readFileSync, mkdirSync } from 'node:fs';
import { createHmac } from 'node:crypto';
import { join } from 'node:path';
const ROOT = process.env.ZHOUZHOU_E2E_ROOT || join(import.meta.dirname, '..', '..', '使用');
const BASE = process.env.ZHOUZHOU_E2E_BASE || 'http://127.0.0.1:8787';
const results = []; const ok = (name, cond, info = '') => { results.push({ name, ok: !!cond, info }); console.log((cond ? '✓ ' : '✗ ') + name + (info ? '  — ' + info : '')); };
const J = (r) => r.json(); const post = (u, b) => fetch(BASE + u, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(b) }).then(J);
const settings = JSON.parse(readFileSync(join(ROOT, 'server', 'data', 'settings.json'), 'utf8'));
const sig = (b) => 'sha256=' + createHmac('sha256', settings.dyhubSecret || '').update(b).digest('hex');
const danmaku = (nick, text, lv, ts = Date.now()) => { const raw = JSON.stringify({ type: 'chat', roomId: String(settings.anchor?.roomId || '100000000000001'), ts, data: { content: text }, user: { nickname: nick, fansClub: lv ? { name: '团', level: lv } : null } }); return fetch(BASE + '/ingest/danmaku', { method: 'POST', headers: { 'content-type': 'application/json', 'x-dyhub-signature': sig(raw) }, body: raw }).then(J); };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

console.log('=== 舟粥电台 · e2e 自检 ' + new Date().toLocaleString() + ' ===');
// 1 服务
let h = null; try { h = await J(await fetch(BASE + '/health')); } catch {}
ok('服务健康 /health', h && h.ok, h ? 'DyHub ' + (h.dyhub?.reachable ? '✓' : '✗') + ' · 房间 ' + h.dyhub?.status + ' · AHK ' + (h.ahk ? '✓' : '✗') + ' · OBS ' + (h.obs?.reachable ? '✓ ' + (h.obs.overlaySize || []).join('×') : '✗') : 'unreachable');
if (!h) { done(); }
// 硬规则：直播中（已开始开播且未结束）禁止在真实服务上跑 e2e（会 reset 清空队列）—— 2026-12-28 事故
{ try { const st = (await J(await fetch(BASE + '/state'))).state; if (st.startedAt && !st.endedAt && !process.argv.includes('--force')) { console.log('✗ 检测到正在直播（已开始开播），e2e 拒绝运行以免清空队列；确需运行请加 --force'); process.exit(2); } } catch {} }
// 2 字体
const fonts = await J(await fetch(BASE + '/fonts/system')); ok('系统字体列表无乱码', fonts.length > 50 && fonts.some((n) => /[\u4e00-\u9fff]/.test(n)), fonts.length + ' 款，含中文：' + fonts.filter((n) => /[\u4e00-\u9fff]/.test(n)).slice(0, 3).join('/'));
// 3 规则 + 流程
await post('/action', { name: 'reset' }); await post('/settings', { autoApproveEnabled: false, duplicatePolicy: 'reject', perUserQueueMax: 0 });
let r = await danmaku('测试A', '排队 e2e歌一', 10); ok('自动通过关闭 → 进待确认', r.decision === 'pending', r.decision);
r = await danmaku('测试B', '排队 e2e歌一', null, Date.now() + 50); ok('重复歌 reject', r.decision === 'duplicate-song', r.decision);
let st = (await J(await fetch(BASE + '/state'))).state; ok('待确认里有 1 条', st.pending.length === 1 && st.pending[0].nick === '测试A');
await post('/action', { name: 'approve', args: { requestId: st.pending[0].requestId } }); st = (await J(await fetch(BASE + '/state'))).state; ok('F6 通过 → 入队', st.queue.length === 1 && st.x === 0);
await post('/action', { name: 'F1' }); await sleep(300); await post('/action', { name: 'F1' }); st = (await J(await fetch(BASE + '/state'))).state; ok('F1 开始 → F1 下一首 → 已唱 1 首', st.sung.length === 1 && st.sung[0].nick === '测试A', '已唱 ' + st.sung.map((x) => x.title + '(' + x.nick + ')').join(','));
// 4 credit 注入
await post('/library', { op: 'add', title: 'e2e歌二', tags: [], artist: '测试原唱', lyricist: '测试作词' });
await post('/action', { name: 'addSong', args: { value: 'e2e歌二' } }); await post('/action', { name: 'F1' });
st = (await J(await fetch(BASE + '/state'))).state; ok('曲库 credit 注入当前歌', st.current && st.current.credit && st.current.credit.artist === '测试原唱', JSON.stringify(st.current?.credit || null));
// 5 动作事件（按键反馈）
ok('动作事件 lastActionAt 更新', (await J(await fetch(BASE + '/health'))).lastActionAt > 0);
// 6 OBS
if (process.env.ZHOUZHOU_E2E_ROOT) { ok('OBS 叠层源贴合（隔离测试跳过，避免动真实 OBS）', true, 'isolated'); } else { try { const resp = await fetch(BASE + '/obs/sync-bounds', { method: 'POST', headers: { 'content-type': 'application/json' }, body: '{}' }); const v = await J(resp); ok('OBS 叠层源贴合', v.ok && v.fit && v.fit.w && v.fit.w <= 1080, v.fit ? v.fit.w + '×' + v.fit.h + ' @' + v.fit.x + ',' + v.fit.y : 'HTTP ' + resp.status + ' ' + JSON.stringify(v)); } catch (e) { ok('OBS 叠层源贴合', false, e.message); } }
// 7 热键/托盘进程
const tl = (await import('node:child_process')).execSync('tasklist /FI "IMAGENAME eq AutoHotkey64.exe"', { encoding: 'utf8' }); ok('热键 + 托盘进程', (tl.match(/AutoHotkey64/g) || []).length >= 2, ((tl.match(/AutoHotkey64/g) || []).length) + ' 个');
// 8 真实 Edge：控制台与叠层加载无报错
await edgeChecks();
await post('/action', { name: 'reset' }); await post('/settings', { autoApproveEnabled: true, duplicatePolicy: 'allow' });
done();
function done() { const bad = results.filter((x) => !x.ok); console.log('\n结果：' + (results.length - bad.length) + '/' + results.length + ' 通过' + (bad.length ? '  ✗ ' + bad.map((x) => x.name).join('；') : '')); process.exit(bad.length ? 1 : 0); }
async function edgeChecks() {
  const EDGE = 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe';
  const PORT = 9700 + Math.floor(Math.random() * 200); const profile = join(import.meta.dirname, '..', 'tools', 'e2e-profile-' + Date.now()); mkdirSync(profile, { recursive: true });
  const proc = spawn(EDGE, ['--remote-debugging-port=' + PORT, '--user-data-dir=' + profile, '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--disable-sync', '--disable-features=msEdgeSync,msImplicitSignin,msSeamlessWebToBrowserSignIn,msSyncPopup', '--window-size=570,900', '--app=' + BASE + '/dock/index.html'], { stdio: 'ignore' });
  const j = async (p) => (await fetch('http://127.0.0.1:' + PORT + p)).json();
  let targets = []; for (let i = 0; i < 30; i++) { await sleep(500); try { targets = await j('/json'); if (targets.some((t) => t.url.includes('/dock'))) break; } catch {} }
  const connect = (wsUrl) => new Promise((res) => { const ws = new WebSocket(wsUrl); let id = 0; const pend = new Map(); const errs = []; ws.onmessage = (m) => { const d = JSON.parse(String(m.data)); if (d.id && pend.has(d.id)) { pend.get(d.id)(d); pend.delete(d.id); } else if (d.method === 'Runtime.exceptionThrown') errs.push(String(d.params.exceptionDetails.exception?.description || d.params.exceptionDetails.text).slice(0, 160)); }; ws.onopen = () => res({ send: (method, params = {}) => new Promise((r) => { const i = ++id; pend.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); }), errs, close: () => ws.close() }); });
  const ev = async (c, expr) => (await c.send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true })).result?.result?.value;
  try {
    const page = targets.find((t) => t.type === 'page' && t.url.includes('/dock')); const c = await connect(page.webSocketDebuggerUrl); await c.send('Runtime.enable'); await sleep(6000);
    const d = JSON.parse(await ev(c, "JSON.stringify({ title: document.title, icons: document.querySelectorAll('.ic svg').length, tabs: document.querySelectorAll('.tab').length, rows: (document.querySelector('.tab[data-tab=check]').click(), 0) })")); await sleep(2500);
    const rows = await ev(c, "document.querySelectorAll('#check-list .field').length");
    ok('控制台（Edge）加载无报错', c.errs.length === 0 && d.icons >= 30 && d.tabs === 7, d.title + ' · 图标 ' + d.icons + ' · 分页 ' + d.tabs + ' · 自检 ' + rows + ' 行' + (c.errs.length ? ' · ERR ' + c.errs[0] : ''));
    c.close();
    const o = await connect((await j('/json')).find((t) => t.url.includes('/dock')).webSocketDebuggerUrl); o.close();
    const p2 = await (await fetch('http://127.0.0.1:' + PORT + '/json/new?about:blank', { method: 'PUT' })).json().catch(() => null);
    // 叠层页：直接在新的 Edge 页签打开
    proc.kill();
    const proc2 = spawn(EDGE, ['--remote-debugging-port=' + (PORT + 1), '--user-data-dir=' + profile + '2', '--no-first-run', '--disable-extensions', '--disable-sync', '--window-size=700,1000', BASE + '/overlay/index.html'], { stdio: 'ignore' });
    let t2 = []; for (let i = 0; i < 30; i++) { await sleep(500); try { t2 = await (await fetch('http://127.0.0.1:' + (PORT + 1) + '/json')).json(); if (t2.some((t) => t.url.includes('/overlay'))) break; } catch {} }
    const c2 = await connect(t2.find((t) => t.url.includes('/overlay')).webSocketDebuggerUrl); await c2.send('Runtime.enable'); await sleep(3000);
    const ov = JSON.parse(await ev(c2, "JSON.stringify({ stage: Math.round(document.getElementById('stage').getBoundingClientRect().width), panel: Math.round(document.getElementById('panel').getBoundingClientRect().width), skin: [...document.getElementById('panel').classList].filter(x => x !== 'sel').join(','), bigTitle: document.getElementById('panel').classList.contains('noart'), rowsParent: document.getElementById('rows').parentElement.id, creditHidden: document.getElementById('sec-credit').hidden })"));
    const ratio = ov.panel / ov.stage; const wantW = Number(settings.layout?.panel?.w || 68) / 100;
    ok('叠层（Edge）渲染正确', c2.errs.length === 0 && Math.abs(ratio - wantW) < 0.05 && ov.bigTitle && ov.rowsParent === 'stage' && ov.skin.length > 0, '舞台 ' + ov.stage + '（随窗口）· 面板占比 ' + ratio.toFixed(2) + '（期望 ' + wantW + '）· 皮肤 ' + ov.skin + ' · 大标题 ' + ov.bigTitle + ' · 队列根 ' + ov.rowsParent + (c2.errs.length ? ' · ERR ' + c2.errs[0] : ''));
    c2.close(); proc2.kill();
  } catch (e) { ok('Edge 页面检查', false, String(e.message).slice(0, 120)); try { proc.kill(); } catch {} }
}