// 舟粥电台 · 本机服务入口（零依赖）
// 对应：FR-02/03/04/05/06/07/08/13/14/15 · ADR-001/002/003/005/007/008 · 任务 T-P1-01
// 契约：02-架构/架构总览.md §3；事件契约；状态机
// 状态：已实现 2026-12-27（待 Phase 1 验收 T-P1-08）

import { createServer } from 'node:http';
import { readFile, writeFile, mkdir, appendFile, readdir, stat } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { join, extname, normalize, sep } from 'node:path';
import { execSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { fold, applyAction, deriveTimers } from './lib/reducer.mjs';
import { recapMarkdown } from './lib/recap.mjs';
import * as log from './lib/eventLog.mjs';
import { draw as blindDraw, parseBulk, nextId } from './lib/blindbox.mjs';
import { createSseHub } from './lib/sse.mjs';
import { createRouter as createDanmakuRouter } from './lib/danmaku.mjs';
import { fitOverlaySource, obsReachable, callObs } from './lib/obs.mjs';
import { shouldAutoStart } from './lib/autoStart.mjs';
import * as dyhubAdapter from './lib/adapters/dyhubWebhook.mjs';
import * as userscriptAdapter from './lib/adapters/userscriptIngress.mjs';

const ROOT = fileURLToPath(new URL('../', import.meta.url));      // 项目根（server/ 的上一级）
const DATA = fileURLToPath(new URL('./data/', import.meta.url));
const PORT = Number(process.env.PORT ?? 8787);
const hub = createSseHub();
const MIME = { '.webp': 'image/webp', '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8', '.json': 'application/json; charset=utf-8', '.svg': 'image/svg+xml', '.png': 'image/png', '.ttf': 'font/ttf', '.otf': 'font/otf', '.woff2': 'font/woff2' };

let settings = {};
let library = { songs: [] };
let lastActionAt = null;
let lastDanmakuAt = { userscript: null, dyhub: null };
let dedupDropped = 0;
const danmakuRouter = createDanmakuRouter();
// DyHub 探针：每 5 秒读一次房间状态（供 Dock 指示灯区分「未运行 / 未开播 / 安静 / 正常」）
let dyhubProbe = { at: 0, data: { reachable: false, status: 'unknown', msgs: 0, step: '', startedAt: null } };
const DYHUB = process.env.DYHUB_URL || 'http://127.0.0.1:8757';
async function probeDyhub() {
  if (Date.now() - dyhubProbe.at < 5000) return dyhubProbe.data;
  dyhubProbe.at = Date.now();
  try {
    const r = await fetch(DYHUB + '/api/rooms', { signal: AbortSignal.timeout(1500) });
    const j = await r.json();
    const room = (j.rooms || []).find((x) => String(x.roomId) === String(settings.anchor?.roomId || '')) || null;
    dyhubProbe.data = { reachable: true, status: room ? room.status : 'not-connected', step: room?.progress?.step || '', msgs: room?.stats?.msgCount || 0, startedAt: room?.startedAt || null };
  } catch { dyhubProbe.data = { reachable: false, status: 'unknown', msgs: 0, step: '', startedAt: null }; }
  // 自动重连：房间 closed/error 时每 60 秒尝试一次（开播后无需手动重连）——后台执行，不阻塞 /health
  if (dyhubProbe.data.reachable && ['closed', 'error'].includes(dyhubProbe.data.status) && dyhubProbe.data.step !== 'listening' && Date.now() - (probeDyhub.lastReconnect || 0) > 300000 && settings.anchor?.roomId) {
    probeDyhub.lastReconnect = Date.now();
    (async () => { try {
      let accountId; try { const a = await (await fetch(DYHUB + '/api/accounts', { signal: AbortSignal.timeout(1500) })).json(); const list = Array.isArray(a) ? a : (a.accounts || []); accountId = (list.find((x) => x.name === '主播账号') || list.find((x) => x.hasLogin) || list[0])?.id; } catch {}
      const r = await fetch(DYHUB + '/api/rooms/connect', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ roomId: String(settings.anchor.roomId), accountId }), signal: AbortSignal.timeout(8000) });
      dyhubProbe.data.lastReconnectResult = r.status;
    } catch (e) { dyhubProbe.data.lastReconnectResult = 'ERR ' + String(e && e.message).slice(0, 40); } })();
  }
  // Webhook 自愈：DyHub 重启会丢注册；发现缺失即补注册——后台执行，不阻塞 /health
  if (dyhubProbe.data.reachable && settings.anchor?.roomId && Date.now() - (probeDyhub.lastWebhookCheck || 0) > 15000) {
    probeDyhub.lastWebhookCheck = Date.now();
    (async () => { try {
      const w = await (await fetch(DYHUB + '/api/webhooks', { signal: AbortSignal.timeout(1500) })).json();
      const list = w.webhooks || w || [];
      const ours = Array.isArray(list) && list.some((x) => String(x.url || '').includes('/ingest/danmaku') && String(x.roomId) === String(settings.anchor.roomId));
      if (!ours) {
        const r = await fetch(DYHUB + '/api/webhooks', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ roomId: String(settings.anchor.roomId), url: 'http://127.0.0.1:8787/ingest/danmaku', secret: settings.dyhubSecret || '' }), signal: AbortSignal.timeout(3000) });
        dyhubProbe.data.webhookReRegistered = r.status;
      } else dyhubProbe.data.webhook = 'ok';
    } catch (e) { dyhubProbe.data.webhook = 'ERR ' + String(e && e.message).slice(0, 30); } })();
  }
  return dyhubProbe.data;
}
let danmakuStats = { accepted: 0, auto: 0, pending: 0, ignored: 0, duplicate: 0, roomBlocked: 0, lastDecision: null };

// ---------- 持久化 ----------
async function loadJson(path, fallback) { try { return JSON.parse(await readFile(path, 'utf8')); } catch { return fallback; } }
async function saveJson(path, data) { await writeFile(path, JSON.stringify(data, null, 2)); }

// ---------- 状态视图 ----------
function state() { return fold(log.get().events, settings, library); }
const normTitle = (v) => String(v || '').toLowerCase().replace(/[\s·・,，.。!！?？'"“”‘’()（）\-—_~～]/g, '');
function creditFor(title) { const t = library.songs.find((x) => normTitle(x.title) === normTitle(title)); if (!t) return null; const c = { artist: t.artist || '', lyricist: t.lyricist || '', composer: t.composer || '' }; return (c.artist || c.lyricist || c.composer) ? c : null; }
function cueFor(title) { const t = library.songs.find((x) => normTitle(x.title) === normTitle(title)); return t && t.cue ? String(t.cue).slice(0, 200) : null; }   // カンペ（只给控制台，不上叠层）
function view() {
  const s = state();
  // 曲目 credit（原唱/作词/作曲）从曲库按歌名匹配注入（PROP-09）
  try { const items = [s.current, ...(s.queue || [])].filter((i) => i && i.kind === 'song' && i.title); for (const it of items) { const c = creditFor(it.title); if (c) it.credit = c; else delete it.credit; const q = cueFor(it.title); if (q) it.cue = q; else delete it.cue; } } catch {}
  const last = log.getLast();
  return { state: s, timers: deriveTimers(s), last: last ? { sessionId: last.sessionId, ...last.summary } : null, serverTime: Date.now() };
}
function push() { hub.broadcast('state', view()); }

// 房间 live → 自动开始开播（PROP-12；settings.autoStartOnLive 默认开）
setInterval(async () => { try { const s = state(); if (s.startedAt && !s.endedAt) return; const d = await probeDyhub(); if (!shouldAutoStart(s, d, settings)) return; if (s.endedAt) { await log.reset(Date.now(), { keepLast: true }); push(); s = state(); } const r = applyAction(s, 'startStream', {}, { events: log.get().events }); if (r.ok) { await log.appendAll(r.events); push(); } } catch {} }, 10000);

// ---------- 动作 ----------
async function handleAction(body) {
  const name = String(body?.name ?? '');
  const args = body?.args ?? {};
  lastActionAt = Date.now();
  if (name === 'reset') { await log.reset(); push(); return { ok: true, reset: true }; }
  if (name === 'restore') {
    if (!log.getLast()) return { ok: false, error: 'nothing-to-restore' };
    await log.restore(); push(); return { ok: true, restored: true };
  }
  if (name === 'dismissRestore') { log.dismissLast?.(); push(); return { ok: true }; }
  // 已结束后的下一次开播/加歌/通过：一律归档上一场（可恢复）并开全新一场，不再用 10 分钟阈值让人误以为『新一场』还继承旧计时。
  // 想继续上一场请明确点顶部的「恢复上一场」；按钮写着『开始开播（新一场）』就必须真的清零。
  const endedAt = state().endedAt;
  if ((name === 'startStream' || name === 'F1' || name === 'addSong' || name === 'addBlindbox' || name === 'approve') && endedAt) { await log.reset(Date.now(), { keepLast: true }); push(); }
  const s = state();
  const r = applyAction(s, name, args, { events: log.get().events, library, draw: (tag, drawn) => blindDraw(library, tag, drawn) });
  if (!r.ok) return r;
  await log.appendAll(r.events);
  if (name === 'endStream' || name === 'endSession') { settings.autoStartBlockedAt = Date.now(); await saveJson(join(DATA, 'settings.json'), settings); }   // 手动结束：同一场直播不再自动开播（重置/忽略/重启后仍有效）
  hub.broadcast('action', { name, at: Date.now() });   // 控制台按键反馈（PROP-07）
  if (name === 'updateSettings') { settings = { ...settings, ...(args.patch || {}) }; await saveJson(join(DATA, 'settings.json'), settings); }
  push();
  return { ok: true, events: r.events };
}

// ---------- 歌单导入（网易云 / QQ 音乐）· PROP-11 ----------
async function importPlaylist(url) {
  const u = String(url || '').trim();
  if (/163\.com/.test(u)) {
    const id = (u.match(/playlist\/(\d+)/) || u.match(/[?&]id=(\d+)/) || [])[1];
    if (!id) throw new Error('网易云链接里没找到歌单 ID（请复制「分享 → 复制链接」）');
    const r = await fetch('https://music.163.com/api/v6/playlist/detail', { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded', referer: 'https://music.163.com/', cookie: 'os=pc; appver=2.9.7', 'user-agent': 'Mozilla/5.0' }, body: 'id=' + id + '&n=1000&s=0', signal: AbortSignal.timeout(12000) });
    const j = await r.json().catch(() => null); const pl = j && j.playlist;
    if (!pl) throw new Error('网易云返回异常（歌单可能为私有或需登录）');
    return { provider: 'netease', name: pl.name, songs: (pl.tracks || []).map((t) => ({ title: t.name, artist: (t.ar || []).map((a) => a.name).join('/') })) };
  }
  if (/y\.qq\.com/.test(u)) {
    let finalUrl = u; let id = (u.match(/playlist\/(\d+)/) || u.match(/[?&]disstid=(\d+)/) || u.match(/[?&]id=(\d+)/) || [])[1];
    if (!id) { const r0 = await fetch(u, { redirect: 'follow', headers: { 'user-agent': 'Mozilla/5.0' }, signal: AbortSignal.timeout(12000) }); finalUrl = r0.url; id = (finalUrl.match(/playlist\/(\d+)/) || finalUrl.match(/[?&]id=(\d+)/) || [])[1]; }
    if (!id) throw new Error('QQ 音乐链接里没找到歌单 ID（请复制「分享 → 复制链接」）');
    const r = await fetch('https://c.y.qq.com/qzone/fcg-bin/fcg_ucc_getcdinfo_byids_cp.fcg?type=1&json=1&utf8=1&onlysong=0&disstid=' + id, { headers: { referer: 'https://y.qq.com/', 'user-agent': 'Mozilla/5.0' }, signal: AbortSignal.timeout(12000) });
    const txt = await r.text(); let j; try { j = JSON.parse(txt); } catch { j = JSON.parse(txt.replace(/^[^({]*\(/, '').replace(/\);?\s*$/, '')); }
    const cd = j && j.cdlist && j.cdlist[0];
    if (!cd) throw new Error('QQ 音乐返回异常（歌单可能为私有或需登录）');
    return { provider: 'qq', name: cd.dissname, songs: (cd.songlist || []).map((s) => ({ title: s.songname || s.name || s.title, artist: (s.singer || []).map((a) => a.name).join('/') })) };
  }
  throw new Error('暂只支持网易云 / QQ 音乐歌单链接');
}

// ---------- 热键：settings.hotkeys → hotkeys/keys.ahk，并重启热键脚本（PROP-17） ----------
const HOTKEY_KEYS = ['startNext', 'break', 'draw', 'undo', 'resingOrSkip', 'approve', 'reject', 'toggleHidden'];
async function writeHotkeysFile() {
  const hk = { ...(settings.defaultHotkeys || {}), ...(settings.hotkeys || {}) };
  const lines = HOTKEY_KEYS.map((k) => '  "' + String(hk[k] || '').replace(/[^A-Za-z0-9^!#+\-]/g, '') + '", "' + ({ startNext: 'F1', break: 'F2', draw: 'F3', undo: 'F4', resingOrSkip: 'F5', approve: 'F6', reject: 'F7', toggleHidden: 'toggleHidden' })[k] + '",');
  const content = '; 由控制台「设置 → 热键」生成，勿手改\nKeys := Map(\n' + lines.join('\n') + '\n)\n';
  await mkdir(join(ROOT, 'hotkeys'), { recursive: true });
  await writeFile(join(ROOT, 'hotkeys', 'keys.ahk'), '\uFEFF' + content, 'utf8');
}
function restartHotkeys() { try { const exe = join('C:\\Program Files\\AutoHotkey\\v2', 'AutoHotkey64.exe'); if (existsSync(exe)) spawn(exe, [join(ROOT, 'hotkeys', 'baishou.ahk')], { detached: true, stdio: 'ignore', windowsHide: true }).unref(); } catch {} }
async function writeWindowFile() { try { const w = settings.windowBounds; await writeFile(join(ROOT, 'hotkeys', 'window.txt'), w ? [w.x, w.y, w.w, w.h].join(',') : '', 'utf8'); } catch {} }

// ---------- 曲库 ----------
async function handleLibrary(body) {
  const op = String(body?.op ?? '');
  const songs = library.songs;
  let changed = false;
  if (op === 'add') { const title = String(body.title ?? '').trim(); if (!title) return { ok: false, error: 'empty' }; const credit = (k) => String(body[k] ?? '').trim(); songs.push({ id: nextId(library), title, tags: Array.isArray(body.tags) ? body.tags.map(String).map((t) => t.trim()).filter(Boolean) : [], artist: credit('artist'), lyricist: credit('lyricist'), composer: credit('composer'), cue: credit('cue') }); changed = true; }
  else if (op === 'update') { const s = songs.find((x) => x.id === body.id); if (!s) return { ok: false, error: 'not-found' }; if (body.title != null) s.title = String(body.title).trim(); if (body.tags != null) s.tags = Array.isArray(body.tags) ? body.tags.map(String).map((t) => t.trim()).filter(Boolean) : []; for (const k of ['artist', 'lyricist', 'composer', 'cue']) if (body[k] != null) s[k] = String(body[k]).trim(); changed = true; }
  else if (op === 'delete') { const i = songs.findIndex((x) => x.id === body.id); if (i < 0) return { ok: false, error: 'not-found' }; songs.splice(i, 1); changed = true; }
  else if (op === 'bulk') { const items = parseBulk(String(body.text ?? '')); for (const it of items) { it.id = nextId(library); songs.push(it); } changed = items.length > 0; }
  else return { ok: false, error: 'unknown-op' };
  if (changed) {
    await saveJson(join(DATA, 'library.json'), library);
    await appendFile(join(DATA, 'library.log'), JSON.stringify({ t: Date.now(), op, body }) + '\n').catch(() => {});
    push();
  }
  return { ok: changed, count: songs.length };
}

// ---------- 设置 ----------
let lastBounds = null, fitTimer = null;
// 启动后恢复上次上报的范围（服务重启不丢贴合）
setTimeout(() => { try { if (!lastBounds && settings.layout && settings.layout.bounds) { lastBounds = settings.layout.bounds; scheduleFit(); } } catch {} }, 2500);
let ahkCache = { t: 0, v: false };
function ahkRunning() { if (Date.now() - ahkCache.t < 10000) return ahkCache.v; let v = false; try { v = /AutoHotkey64/i.test(execSync('tasklist /FI "IMAGENAME eq AutoHotkey64.exe"', { encoding: 'utf8', windowsHide: true, timeout: 3000 })); } catch {} ahkCache = { t: Date.now(), v }; return v; }
let obsCache = { t: 0, v: null };
async function obsStatus() { if (Date.now() - obsCache.t < 10000) return obsCache.v; let v = { reachable: false }; try { if (obsReachable()) { const sc = await callObs('GetSceneList', {}, 1500); const items = await callObs('GetSceneItemList', { sceneName: sc.currentProgramSceneName }, 1500); const it = items.sceneItems.find((i) => i.sourceName === '舟粥电台叠层'); const vc = await callObs('GetVirtualCamStatus', {}, 1500); v = { reachable: true, scene: sc.currentProgramSceneName, overlay: !!it, overlaySize: it ? [Math.round(it.sceneItemTransform.width), Math.round(it.sceneItemTransform.height)] : null, vcam: !!vc.outputActive }; } } catch (e) { v = { reachable: false, error: String(e.message).slice(0, 60) }; } obsCache = { t: Date.now(), v }; return v; }
let lastFitInput = null;
function scheduleFit() { clearTimeout(fitTimer); fitTimer = setTimeout(async () => {
  if (settings.overlayFit === false || !lastBounds || !obsReachable()) return;
  const q = { x: Math.round(lastBounds.x / 4) * 4, y: Math.round(lastBounds.y / 4) * 4, w: Math.round(lastBounds.w / 4) * 4, h: Math.round(lastBounds.h / 4) * 4 };   // 量化，避免亚像素抖动
  if (lastFitInput && Math.abs(lastFitInput.x - q.x) < 8 && Math.abs(lastFitInput.y - q.y) < 8 && Math.abs(lastFitInput.w - q.w) < 8 && Math.abs(lastFitInput.h - q.h) < 8) return;   // 滞回：<8px 不重贴（每次重贴都会重载页面 → 闪烁）
  lastFitInput = q; try { await fitOverlaySource(q); } catch {}
}, 1500); }
async function handleSettings(patch) {
  settings = { ...settings, ...(patch || {}) };
  if (patch && patch.style) settings.style = { ...(settings.style || {}), ...patch.style };
  if (patch && patch.statusTexts) settings.statusTexts = { ...(settings.statusTexts || {}), ...patch.statusTexts };
  await saveJson(join(DATA, 'settings.json'), settings);
  push();
  if (patch && patch.layout) scheduleFit();
  if (patch && patch.hotkeys) { await writeHotkeysFile(); restartHotkeys(); }
  return settings;
}

// ---------- 弹幕入口（Phase 2：两个适配器 → 统一归一化 → 路由 → 事件） ----------
async function handleDanmaku(rawBody, headers) {
  let body; try { body = JSON.parse(rawBody || '{}'); } catch { return { ok: false, error: 'invalid-json' }; }
  const source = body?.source === 'userscript' ? 'userscript' : 'dyhub';
  lastDanmakuAt[source] = Date.now();
  if (source === 'dyhub' && !dyhubAdapter.verifySignature(rawBody, headers, settings.dyhubSecret || '')) return { ok: false, error: 'bad-signature' };
  const input = source === 'dyhub' ? dyhubAdapter.validate(body) : userscriptAdapter.validate(body);
  if (!input) { danmakuStats.ignored++; return { ok: true, ignored: true }; }
  // 房间硬约束：DyHub 事件自带 roomId；油猴脚本应带上页面房间号，缺省时用配置房间
  if (!input.roomId) input.roomId = settings.anchor?.roomId || '';
  const r = danmakuRouter.route(input, settings, state());
  danmakuStats.lastDecision = r.decision;
  if (r.decision === 'duplicate') dedupDropped++;
  danmakuStats[r.decision === 'room-not-allowed' ? 'roomBlocked' : r.decision] = (danmakuStats[r.decision === 'room-not-allowed' ? 'roomBlocked' : r.decision] || 0) + 1;
  if (!r.events.length) return { ok: true, decision: r.decision };
  await log.appendAll(r.events);
  danmakuStats.accepted++;
  push();
  return { ok: true, decision: r.decision, events: r.events };
}

// ---------- 静态文件 ----------
const STATIC = [
  { prefix: '/overlay/', dir: join(ROOT, 'overlay') },
  { prefix: '/dock/', dir: join(ROOT, 'dock') },
  { prefix: '/shared/', dir: join(ROOT, 'server', 'lib') },
  { prefix: '/bg/', dir: join(ROOT, 'server', 'bg') },
  { prefix: '/fonts/', dir: join(ROOT, 'server', 'fonts') },
  { prefix: '/deco/', dir: join(ROOT, 'server', 'deco') },
  { prefix: '/frames/', dir: join(DATA, 'frames') },
];
let systemFontsCache = null;
function listSystemFonts() {
  if (systemFontsCache) return systemFontsCache;
  const names = new Set();
  try {
    for (const key of ['HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Fonts', 'HKCU\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Fonts']) {
      try { const buf = execSync('reg query "' + key + '"', { windowsHide: true, timeout: 15000, maxBuffer: 4 << 20 }); const out = new TextDecoder('gbk').decode(buf);   /* reg.exe 输出为 ANSI/GBK，按 UTF-8 读会乱码 */ for (const line of out.split(/\r?\n/)) { const m = line.match(/^\s+(.+?)\s+REG_SZ\s+(.+)$/); if (!m) continue; let name = m[1].replace(/\s*\((TrueType|OpenType|All res|Vietnamese|Thai|日本語|簡|繁體|中國|Korean|Cyrillic|Greek|Baltic|Turkish|Hebrew|Arabic|OEM|Western|Central Europe|Eastern Europe| Cyrillic)\)\s*/gi, '').trim(); name = name.replace(/\s+(Regular|Bold|Italic|Bold Italic|Light|Medium|Semibold|Black|Thin|Heavy|ExtraBold|ExtraLight|Ultra|Narrow|Condensed|Mono|UI)$/i, ''); if (name) names.add(name); } } catch {}
    }
  } catch {}
  systemFontsCache = [...names].sort((a, b) => a.localeCompare(b, 'zh-CN'));
  return systemFontsCache;
}
async function serveFontManifest(res) {
  const m = await loadJson(join(ROOT, 'server', 'fonts', 'manifest.json'), []);
  json(res, 200, m);
}
// 用户背景图：server/data/bg.jpg 或 bg.png（放到目录即生效）
async function serveBgImage(res) {
  for (const f of ['bg.jpg', 'bg.jpeg', 'bg.png', 'bg.webp']) {
    try { const data = await readFile(join(DATA, f)); res.writeHead(200, { 'content-type': 'image/' + (f.endsWith('png') ? 'png' : f.endsWith('webp') ? 'webp' : 'jpeg'), 'cache-control': 'no-store', 'access-control-allow-origin': '*' }); res.end(data); return true; } catch {}
  }
  return false;
}
async function serveStatic(req, res, url) {
  if (url === '/' ) { res.writeHead(302, { location: '/dock' }); res.end(); return true; }
  if (url === '/overlay' || url === '/dock' || url === '/bg') { const qi = req.url.indexOf('?'); res.writeHead(302, { location: url + '/index.html' + (qi >= 0 ? req.url.slice(qi) : '') }); res.end(); return true; }   // 保留查询参数（叠层贴合偏移）
  for (const s of STATIC) {
    if (!url.startsWith(s.prefix)) continue;
    let rel = normalize(decodeURIComponent(url.slice(s.prefix.length))).replace(/^(\.\.[\\/])+/, '');
    if (rel === '' || rel === '.') rel = 'index.html';
    const path = join(s.dir, rel);
    if (!path.startsWith(s.dir + sep)) { res.writeHead(403); res.end(); return true; }
    try {
      const data = await readFile(path);
      const immutable = /\.(ttf|otf|woff2?|png|webp|jpe?g)$/i.test(path);
      const headers = { 'content-type': MIME[extname(path)] || 'application/octet-stream', 'cache-control': immutable ? 'public, max-age=31536000, immutable' : 'no-cache', 'access-control-allow-origin': '*' };
      if (!immutable) { const st = await stat(path); headers.etag = '"' + st.size.toString(16) + '-' + Math.floor(st.mtimeMs).toString(16) + '"'; if ((req.headers['if-none-match'] || '') === headers.etag) { res.writeHead(304, headers); res.end(); return true; } }
      res.writeHead(200, headers);
      res.end(data);
    } catch { res.writeHead(404); res.end('not found'); }
    return true;
  }
  return false;
}

function readRawBody(req) {
  return new Promise((resolve, reject) => {
    let buf = ''; req.on('data', (c) => { buf += c; if (buf.length > 1e6) { reject(new Error('body too large')); req.destroy(); } });
    req.on('end', () => resolve(buf));
    req.on('error', reject);
  });
}
async function readBody(req) { const buf = await readRawBody(req); try { return buf ? JSON.parse(buf) : {}; } catch { throw new Error('invalid json'); } }
const json = (res, code, data) => { res.writeHead(code, { 'content-type': 'application/json; charset=utf-8', 'access-control-allow-origin': '*', 'access-control-allow-private-network': 'true' }); res.end(JSON.stringify(data)); };

async function handler(req, res) {
  const url = (req.url || '/').split('?')[0];
  res.setHeader('access-control-allow-origin', '*');
  res.setHeader('access-control-allow-private-network', 'true');
  if (req.method === 'OPTIONS') { res.writeHead(204, { 'access-control-allow-methods': 'GET,POST,OPTIONS', 'access-control-allow-headers': 'content-type,x-dyhub-signature' }); res.end(); return; }
  try {
    if (req.method === 'POST' && url === '/shutdown') { json(res, 200, { ok: true, bye: true }); setTimeout(() => process.exit(0), 50); return; }   // 本机运维：优雅退出
    if (req.method === 'GET' && url === '/fonts/manifest') { await serveFontManifest(res); return; }
    if (req.method === 'GET' && url === '/fonts/system') { json(res, 200, listSystemFonts()); return; }
    if (req.method === 'GET' && url === '/frames') { let files = []; try { files = (await readdir(join(DATA, 'frames'))).filter((f) => /\.(png|webp|jpg)$/i.test(f)); } catch {} json(res, 200, files); return; }
    if (req.method === 'POST' && url === '/frames') { const b = await readBody(req); try { await mkdir(join(DATA, 'frames'), { recursive: true }); const name = String(b.name || 'frame.png').replace(/[^\w.\-]/g, '_').slice(0, 60); const buf = Buffer.from(String(b.data || '').replace(/^data:[^,]+,/, ''), 'base64'); if (buf.length < 100) throw new Error('empty'); await writeFile(join(DATA, 'frames', name), buf); json(res, 200, { ok: true, name }); } catch (e) { json(res, 200, { ok: false, error: String(e.message || e) }); } return; }
    if (req.method === 'GET' && url === '/backup') { json(res, 200, { version: 1, exportedAt: new Date().toISOString(), settings, library }); return; }
    if (req.method === 'POST' && url === '/backup') { const b = await readBody(req); try { if (!b || !b.settings) throw new Error('bad backup'); settings = { ...settings, ...b.settings }; if (b.library && Array.isArray(b.library.songs)) library = b.library; await saveJson(join(DATA, 'settings.json'), settings); await saveJson(join(DATA, 'library.json'), library); push(); json(res, 200, { ok: true, songs: library.songs.length }); } catch (e) { json(res, 200, { ok: false, error: String(e.message || e) }); } return; }
    if (req.method === 'GET' && url === '/deco/manifest') { json(res, 200, await loadJson(join(ROOT, 'server', 'deco', 'manifest.json'), [])); return; }
    if (req.method === 'GET' && url === '/bg/image') { if (!(await serveBgImage(res))) { res.writeHead(404); res.end(); } return; }
    if (req.method === 'GET' && url === '/health') {
      json(res, 200, { ok: true, ahk: ahkRunning(), obs: await obsStatus(), lastEventAt: log.get()?.events.at(-1)?.t ?? null, lastActionAt, lastDanmakuAt, dedupDropped, danmaku: danmakuStats, dyhub: await probeDyhub(), clients: hub.size, sessionId: log.get()?.sessionId, anchor: settings.anchor?.roomId }); return;
    }
    if (req.method === 'GET' && url === '/state') { json(res, 200, view()); return; }
    if (req.method === 'GET' && url === '/events') { hub.add(res); hub.send(res, 'state', view()); return; }
    if (req.method === 'POST' && url === '/action') { const body = await readBody(req); const r = await handleAction(body); json(res, r.ok ? 200 : 409, r); return; }
    if (req.method === 'POST' && url === '/ingest/danmaku') { const raw = await readRawBody(req); const r = await handleDanmaku(raw, req.headers); json(res, 200, r); return; }
    if (req.method === 'POST' && url === '/library/import') { const b = await readBody(req); try { const pl = await importPlaylist(b.url); let added = 0, skipped = 0; const norm = (v) => String(v || '').toLowerCase().replace(/[\s·・,，.。!！?？'"“”‘’()（）\-—_~～]/g, ''); const have = new Set(library.songs.map((s) => norm(s.title))); for (const t of pl.songs) { if (!t.title) continue; if (have.has(norm(t.title))) { skipped++; continue; } library.songs.push({ id: nextId(library), title: String(t.title).slice(0, 60), tags: [pl.name.slice(0, 12)], artist: t.artist || '', lyricist: '', composer: '', cue: '' }); have.add(norm(t.title)); added++; } if (added) { await saveJson(join(DATA, 'library.json'), library); push(); } json(res, 200, { ok: true, provider: pl.provider, name: pl.name, total: pl.songs.length, added, skipped }); } catch (e) { json(res, 200, { ok: false, error: String(e.message || e).slice(0, 120) }); } return; }
    if (req.method === 'GET' && url === '/library') { json(res, 200, library); return; }
    if (req.method === 'POST' && url === '/library') { const body = await readBody(req); const r = await handleLibrary(body); json(res, r.ok ? 200 : 400, r); return; }
    if (req.method === 'GET' && url === '/settings') { json(res, 200, settings); return; }
    if (req.method === 'POST' && url === '/window/size') { const b = await readBody(req); if (b && b.w > 200 && b.h > 200) { settings.windowBounds = { x: Math.round(b.x) || 0, y: Math.round(b.y) || 0, w: Math.round(b.w), h: Math.round(b.h) }; await saveJson(join(DATA, 'settings.json'), settings); await writeWindowFile(); } json(res, 200, { ok: true }); return; }
    if (req.method === 'POST' && url === '/layout/bounds') { const b = await readBody(req); if (b && b.w > 0 && b.h > 0) { lastBounds = b; settings.layout = { ...(settings.layout || {}), bounds: b }; saveJson(join(DATA, 'settings.json'), settings).catch(() => {}); scheduleFit(); } json(res, 200, { ok: true }); return; }
    if (req.method === 'POST' && url === '/fix/reconnect') { probeDyhub.lastReconnect = 0; probeDyhub.lastWebhookCheck = 0; const d = await probeDyhub(); json(res, 200, { ok: true, dyhub: d.data }); return; }
    if (req.method === 'POST' && url === '/obs/sync-bounds') { try { const r = lastBounds ? await fitOverlaySource(lastBounds) : null; json(res, 200, { ok: true, bounds: lastBounds, fit: r }); } catch (e) { json(res, 200, { ok: false, error: String(e.message) }); } return; }
    if (req.method === 'POST' && url === '/window/top') { const b = await readBody(req); const on = !!(b && b.on); try { const out = execSync('powershell -NoProfile -ExecutionPolicy Bypass -File "' + join(ROOT, 'tools', 'pin.ps1') + '" -On ' + (on ? 1 : 0), { encoding: 'utf8', windowsHide: true, timeout: 8000 }).trim(); const v = Number(out) || 0; json(res, 200, { ok: true, on, windows: Math.floor(v / 100), topped: v % 100 }); } catch (e) { json(res, 200, { ok: false, error: String(e.message).slice(0, 80) }); } return; }
    if (req.method === 'GET' && url === '/settings/defaults') { json(res, 200, (await loadJson(join(DATA, 'settings.default.json'), {})) || {}); return; }
    if (req.method === 'POST' && url === '/settings') { const body = await readBody(req); json(res, 200, await handleSettings(body)); return; }
    if (req.method === 'GET' && url === '/recap') {
      const s = state(); const t = deriveTimers(s);
      const md = recapMarkdown({ sessionId: log.get()?.sessionId ?? '', state: s, timers: t });
      res.writeHead(200, { 'content-type': 'text/markdown; charset=utf-8' }); res.end(md); return;
    }
    if (await serveStatic(req, res, url)) return;
    json(res, 404, { error: 'not-found', url });
  } catch (e) {
    json(res, 500, { error: 'internal', message: String(e?.message || e) });
  }
}

async function main() {
  await mkdir(join(DATA, 'sessions', 'archive'), { recursive: true });
  listSystemFonts();   // 预热系统字体列表（reg query ~100ms）
  const defaults = await loadJson(join(DATA, 'settings.default.json'), {});
  settings = await loadJson(join(DATA, 'settings.json'), null) ?? { ...defaults };
  if (!settings.hotkeys) settings.hotkeys = { ...(settings.defaultHotkeys || {}) };
  await writeHotkeysFile(); await writeWindowFile();   // 热键键位文件 + 窗口记忆（PROP-17）
  if (!(await loadJson(join(DATA, 'settings.json'), null))) await saveJson(join(DATA, 'settings.json'), settings);
  if (!settings.dyhubSecret) { settings.dyhubSecret = 'bs-' + Math.random().toString(36).slice(2, 10) + Math.random().toString(36).slice(2, 10); await saveJson(join(DATA, 'settings.json'), settings); }   // 发行包首次运行自动生成
  settings.layout = settings.layout || defaults.layout || null;
  settings.timers = settings.timers || { totalMode: 'wallclock' };
  settings.style = { font: '', colorTitle: '#ffffff', colorText: '#ffffff', colorAccent: '#ffd166', colorBg: 'rgba(0,0,0,0.35)', opacity: 1, cardRadius: 18, statusFont: '', statusWeight: 700, statusColor: '#ffd166', ...(settings.style || {}) };
  library = await loadJson(join(DATA, 'library.json'), { songs: [] });
  await log.init();
  createServer(handler).listen(PORT, '127.0.0.1', () => {
    console.log('舟粥电台 服务 http://127.0.0.1:' + PORT + '  叠层 /overlay  控制台 /dock  事件 /events');
    console.log('场次 ' + log.get().sessionId + (log.getLast() ? '（上一场可恢复：' + log.getLast().sessionId + '）' : ''));
  });
}
main().catch((e) => { console.error('启动失败', e); process.exit(1); });