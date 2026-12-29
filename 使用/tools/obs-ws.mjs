import { existsSync as __existsSync } from 'node:fs';
import { fileURLToPath as __u } from 'node:url'; import { dirname as __d, resolve as __r } from 'node:path';
// 项目根：环境变量 BAISHOU_ROOT，或“与 tools 目录同级的项目目录”
const __cand = __r(__d(__u(import.meta.url)), '..');
const ROOT = process.env.BAISHOU_ROOT || __cand;
// OBS 配置工具（obs-websocket v5，零依赖）：node obs-ws.mjs <command> [args]
//   probe                      → GetVersion / GetVideoSettings / 当前场景与来源
//   add-overlay [w] [h]        → 在当前场景创建/更新浏览器源「舟粥电台叠层」
//   status                     → 列出来源
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
// obs-websocket v5 鉴权：base64(sha256(base64(pwd)+salt)+challenge)
function obsAuth(password, salt, challenge) {
  const b64 = (s) => Buffer.from(s, 'utf8').toString('base64');
  const sha = (s) => createHash('sha256').update(s, 'utf8').digest('base64');
  return sha(sha(b64(password) + salt) + challenge);
}
let cfg = {};
try { cfg = JSON.parse(readFileSync(process.env.APPDATA + '/obs-studio/plugin_config/obs-websocket/config.json', 'utf8')); } catch {}
const wsPassword = process.env.OBS_WS_PASSWORD || (cfg.auth_required ? cfg.server_password : '');
const url = process.env.OBS_WS_URL || ('ws://127.0.0.1:' + (cfg.server_port || 4455));
const [cmd = 'probe', ...rest] = process.argv.slice(2);

function connect() {
  return new Promise((resolve, reject) => {
    const ws = new WebSocket(url);
    const pending = new Map(); let id = 0; let hello = null;
    const timer = setTimeout(() => { ws.close(); reject(new Error('timeout')); }, 6000);
    ws.addEventListener('error', (e) => { clearTimeout(timer); reject(new Error('connect failed: ' + (e.message || 'ws error'))); });
    ws.addEventListener('open', () => {});
    ws.addEventListener('message', (m) => {
      const d = JSON.parse(typeof m.data === 'string' ? m.data : m.data.toString());
      if (d.op === 0) { hello = d.d; }
      else if (d.op === 2) { clearTimeout(timer); resolve({ call, hello: d.d }); }
      else if (d.op === 7) { const p = pending.get(d.d.requestId); if (!p) return; pending.delete(d.d.requestId); d.d.requestStatus.result ? p.resolve(d.d.responseData) : p.reject(new Error(d.d.requestStatus.comment || d.d.requestStatus.code)); }
    });
    function call(request, data = {}) {
      return new Promise((res, rej) => { const requestId = 'r' + (++id); pending.set(requestId, { resolve: res, reject: rej }); ws.send(JSON.stringify({ op: 6, d: { requestType: request, requestId, requestData: data } })); });
    }
    ws.addEventListener('message', function auth(m) {
      const d = JSON.parse(typeof m.data === 'string' ? m.data : m.data.toString());
      if (d.op !== 0) return; ws.removeEventListener('message', auth);
      const a = d.d.authentication || {};
      const token = wsPassword && a.salt ? obsAuth(wsPassword, a.salt, a.challenge) : '';
      ws.send(JSON.stringify({ op: 1, d: { rpcVersion: 1, authentication: token } }));
    });
  });
}
const { call, hello } = await connect();
const out = {};
if (cmd === 'probe') {
  out.version = await call('GetVersion');
  out.video = await call('GetVideoSettings');
  const sc = await call('GetSceneList'); out.currentScene = sc.currentProgramSceneName;
  const items = await call('GetSceneItemList', { sceneName: sc.currentProgramSceneName });
  out.sources = items.sceneItems.map((i) => ({ name: i.sourceName, kind: i.sourceKind, w: i.sceneItemTransform?.sourceWidth, h: i.sceneItemTransform?.sourceHeight }));
} else if (cmd === 'add-overlay') {
  const v = await call('GetVideoSettings'); const w = Number(rest[0] || v.baseWidth), h = Number(rest[1] || v.baseHeight);
  const sc = await call('GetSceneList'); const scene = sc.currentProgramSceneName;
  const name = '舟粥电台叠层';
  // 注意：width/height 必须是数字；字符串会被 obs-browser 读成 0/1 → 纹理 1×1（2026-12-27 实测踩坑）
  const settings = { url: 'http://127.0.0.1:8787/overlay', width: w, height: h, shutdown_when_not_visible: false, reroute_audio: false, restart_on_activate: true, css: 'body { background-color: rgba(0,0,0,0) !important; }', webpage_control_level: 0 };
  try { await call('GetInputSettings', { inputName: name }); out.existed = true; }
  catch { await call('CreateInput', { sceneName: scene, inputName: name, inputKind: 'browser_source', inputSettings: settings, sceneItemEnabled: true }); out.existed = false; }
  await call('SetInputSettings', { inputName: name, inputSettings: settings, overlay: true });
  const items = await call('GetSceneItemList', { sceneName: scene });
  const it = items.sceneItems.find((i) => i.sourceName === name);
  // 只在新建时归零；已存在的源保留用户摆放的位置/裁切（start-all 与一键配置都会调用本命令）。
  if (it && !out.existed) await call('SetSceneItemTransform', { sceneName: scene, sceneItemId: it.sceneItemId, sceneItemTransform: { positionX: 0, positionY: 0, alignment: 5, boundsType: 'OBS_BOUNDS_NONE', scaleX: 1, scaleY: 1 } });
  if (it) { const tr = it.sceneItemTransform || (await call('GetSceneItemTransform', { sceneName: scene, sceneItemId: it.sceneItemId })).sceneItemTransform; out.positionKept = { x: tr.positionX, y: tr.positionY, cropLeft: tr.cropLeft, cropTop: tr.cropTop }; }
  out.scene = scene; out.canvas = { w, h }; out.source = name;
}
if (cmd === 'verify') {
  const sc = await call('GetSceneList'); const items = await call('GetSceneItemList', { sceneName: sc.currentProgramSceneName });
  out.items = items.sceneItems.map((i) => ({ name: i.sourceName, enabled: i.sceneItemEnabled, w: i.sceneItemTransform.sourceWidth, h: i.sceneItemTransform.sourceHeight }));
  for (const it of items.sceneItems) { try { const s = await call('GetInputSettings', { inputName: it.sourceName }); out['settings:' + it.sourceName] = s; } catch {} }
} else if (cmd === 'cleanup') {
  const sc = await call('GetSceneList'); const scene = sc.currentProgramSceneName;
  const items = await call('GetSceneItemList', { sceneName: scene });
  for (const it of items.sceneItems) {
    if (it.sourceName === '浏览器') { await call('RemoveInput', { inputName: '浏览器' }); out.removed = '浏览器'; continue; }
    if (it.sourceName === '舟粥电台叠层') {
      const tr = await call('GetSceneItemTransform', { sceneName: scene, sceneItemId: it.sceneItemId });
      out.before = tr.sceneItemTransform;
      await call('SetSceneItemTransform', { sceneName: scene, sceneItemId: it.sceneItemId, sceneItemTransform: { positionX: 0, positionY: 0, boundsType: tr.sceneItemTransform.boundsType, alignment: tr.sceneItemTransform.alignment } });
      const tr2 = await call('GetSceneItemTransform', { sceneName: scene, sceneItemId: it.sceneItemId }); out.after = tr2.sceneItemTransform;
    }
  }
  const sc2 = await call('GetSceneItemList', { sceneName: scene }); out.items = sc2.sceneItems.map((i) => i.sourceName);
} else if (cmd === 'active') {
  const sc = await call('GetSceneList'); const items = await call('GetSceneItemList', { sceneName: sc.currentProgramSceneName });
  for (const it of items.sceneItems) { out[it.sourceName] = { active: (await call('GetSourceActive', { sourceName: it.sourceName })).videoActive, tr: (await call('GetSceneItemTransform', { sceneName: sc.currentProgramSceneName, sceneItemId: it.sceneItemId })).sceneItemTransform };
    try { const st = await call('GetStats', {}); out.stats = { activeFps: st.activeFps, renderingMode: st.renderingMode }; } catch {} }
  out.stream = await call('GetStreamStatus', {});
} else if (cmd === 'kinds') {
  out.kinds = (await call('GetInputKindList', {})).inputKinds;
} else if (cmd === 'devices') {
  const sc = await call('GetSceneList'); const scene = sc.currentProgramSceneName;
  const tmpV = 'tmp-dev-v', tmpA = 'tmp-dev-a';
  for (const [n, k] of [[tmpV, 'dshow_input'], [tmpA, 'wasapi_input_capture']]) { try { await call('GetInputSettings', { inputName: n }); } catch { await call('CreateInput', { sceneName: scene, inputName: n, inputKind: k, inputSettings: {}, sceneItemEnabled: false }); } }
  const cams = await call('GetInputPropertiesListPropertyItems', { inputName: tmpV, propertyName: 'video_device_id' });
  const mics = await call('GetInputPropertiesListPropertyItems', { inputName: tmpA, propertyName: 'device_id' });
  out.cameras = cams.propertyItems.map((i) => i.itemName); out.mics = mics.propertyItems.map((i) => i.itemName);
  await call('RemoveInput', { inputName: tmpV }); await call('RemoveInput', { inputName: tmpA });
} else if (cmd === 'addcam') {
  const sc = await call('GetSceneList'); const scene = sc.currentProgramSceneName;
  const [camName, micName] = rest;
  if (camName) { try { await call('GetInputSettings', { inputName: '摄像头' }); await call('SetInputSettings', { inputName: '摄像头', inputSettings: { video_device_id: camName }, overlay: true }); } catch { await call('CreateInput', { sceneName: scene, inputName: '摄像头', inputKind: 'dshow_input', inputSettings: { video_device_id: camName }, sceneItemEnabled: true }); } }
  if (micName) { try { await call('GetInputSettings', { inputName: '麦克风' }); await call('SetInputSettings', { inputName: '麦克风', inputSettings: { device_id: micName }, overlay: true }); } catch { await call('CreateInput', { sceneName: scene, inputName: '麦克风', inputKind: 'wasapi_input_capture', inputSettings: { device_id: micName }, sceneItemEnabled: true }); } }
  // 顺序：摄像头在最底，叠层在最上
  const items = (await call('GetSceneItemList', { sceneName: scene })).sceneItems;
  const cam = items.find((i) => i.sourceName === '摄像头');
  if (cam) await call('SetSceneItemIndex', { sceneName: scene, sceneItemId: cam.sceneItemId, sceneItemIndex: 0 });
  out.items = (await call('GetSceneItemList', { sceneName: scene })).sceneItems.map((i) => i.sourceName);
} else if (cmd === 'green') {
  const sc = await call('GetSceneList'); const scene = sc.currentProgramSceneName;
  const items0 = (await call('GetSceneItemList', { sceneName: scene })).sceneItems;
  if (!items0.some((i) => i.sourceName === '绿幕底')) await call('CreateInput', { sceneName: scene, inputName: '绿幕底', inputKind: 'color_source', inputSettings: { color: '#FF00FF00', width: 1920, height: 1080 }, sceneItemEnabled: true });
  if (!items0.some((i) => i.sourceName === '舟粥电台叠层')) out.warn = 'overlay source missing';
  const items = (await call('GetSceneItemList', { sceneName: scene })).sceneItems;
  const green = items.find((i) => i.sourceName === '绿幕底');
  if (green) { await call('SetSceneItemIndex', { sceneName: scene, sceneItemId: green.sceneItemId, sceneItemIndex: 0 }); const tr = (await call('GetSceneItemTransform', { sceneName: scene, sceneItemId: green.sceneItemId })).sceneItemTransform; await call('SetSceneItemTransform', { sceneName: scene, sceneItemId: green.sceneItemId, sceneItemTransform: { positionX: 0, positionY: 0, boundsType: tr.boundsType, alignment: tr.alignment, scaleX: 1920 / (tr.sourceWidth || 1920), scaleY: 1080 / (tr.sourceHeight || 1080) } }); }
  const ov = items.find((i) => i.sourceName === '舟粥电台叠层' || i.sourceName === '舟粥电台叠层');
  if (ov) await call('SetSceneItemIndex', { sceneName: scene, sceneItemId: ov.sceneItemId, sceneItemIndex: 99 });
  out.items = (await call('GetSceneItemList', { sceneName: scene })).sceneItems.map((i) => i.sourceName + (i.sceneItemEnabled ? '' : '(off)'));
} else if (cmd === 'projector') {
  const type = rest[0] || 'OBS_WEBSOCKET_VIDEO_MIX_TYPE_PROGRAM';
  await call('OpenVideoMixProjector', { videoMixType: type, monitorId: null, windowGeometry: null }); out.ok = true;
} else if (cmd === 'bg') {
  const sc = await call('GetSceneList'); const scene = sc.currentProgramSceneName;
  const v = await call('GetVideoSettings'); const w = v.baseWidth, h = v.baseHeight;
  const name = '背景'; const settings = { url: 'http://127.0.0.1:8787/bg', width: w, height: h, shutdown_when_not_visible: false, reroute_audio: false, css: 'body { margin:0 }', webpage_control_level: 0 };
  try { await call('GetInputSettings', { inputName: name }); await call('SetInputSettings', { inputName: name, inputSettings: settings, overlay: true }); out.existed = true; }
  catch { await call('CreateInput', { sceneName: scene, inputName: name, inputKind: 'browser_source', inputSettings: settings, sceneItemEnabled: true }); out.existed = false; }
  const items = (await call('GetSceneItemList', { sceneName: scene })).sceneItems;
  const bg = items.find((i) => i.sourceName === name); if (bg) await call('SetSceneItemIndex', { sceneName: scene, sceneItemId: bg.sceneItemId, sceneItemIndex: 0 });
  const ov = items.find((i) => i.sourceName === '舟粥电台叠层'); if (ov) await call('SetSceneItemIndex', { sceneName: scene, sceneItemId: ov.sceneItemId, sceneItemIndex: 99 });
  out.items = (await call('GetSceneItemList', { sceneName: scene })).sceneItems.map((i) => i.sourceName);
  const inputs = (await call('GetInputList', {})).inputs.map((i) => i.inputName + ':' + i.inputKind);
  out.inputs = inputs.filter((s) => /audio|麦克风|桌面/.test(s));
  for (const n of ['麦克风/辅助音频', '桌面音频']) { try { const m = await call('GetInputMute', { inputName: n }); out['mute:' + n] = m.inputMuted; } catch {} }
} else if (cmd === 'snow') {   // 用户购买的雪花特效（本地文件，仅本机）；排在叠层下面
  const file = rest[0] || __r(__cand, '..', '开发', '资产', 'obs-snow-effects-v3-free', 'obs-snow-effects-v3-free.html');
  if (!__existsSync(file)) { out.skipped = 'file not found'; }
  else {
    const sc = await call('GetSceneList'); const scene = sc.currentProgramSceneName; const name = '雪花特效';
    const url = 'file:///' + file.replace(/\\/g, '/').split('/').map(encodeURIComponent).join('/');
    const settings = { url, width: 1080, height: 1920, shutdown_when_not_visible: false, reroute_audio: false };
    try { await call('GetInputSettings', { inputName: name }); await call('SetInputSettings', { inputName: name, inputSettings: settings, overlay: true }); out.existed = true; }
    catch { await call('CreateInput', { sceneName: scene, inputName: name, inputKind: 'browser_source', inputSettings: settings, sceneItemEnabled: true }); out.existed = false; }
    const items = (await call('GetSceneItemList', { sceneName: scene })).sceneItems; const it = items.find((i) => i.sourceName === name);
    if (it) await call('SetSceneItemTransform', { sceneName: scene, sceneItemId: it.sceneItemId, sceneItemTransform: { positionX: 0, positionY: 0, boundsType: 'OBS_BOUNDS_NONE', scaleX: 1, scaleY: 1, width: 1080, height: 1920 } });
    const ov = items.find((i) => i.sourceName === '舟粥电台叠层'); if (ov) await call('SetSceneItemIndex', { sceneName: scene, sceneItemId: ov.sceneItemId, sceneItemIndex: 99 });
    out.ok = true;
  }
} else if (cmd === 'refresh') {
  for (const n of rest.length ? rest : ['舟粥电台叠层', '背景']) { try { await call('PressInputPropertiesButton', { inputName: n, propertyName: 'refreshnocache' }); out[n] = 'refreshed'; } catch (e) { out[n] = 'ERR ' + String(e && e.message).slice(0, 60); } }
} else if (cmd === 'vertical') {
  const W = Number(rest[0] || 1080), H = Number(rest[1] || 1920), fps = Number(rest[2] || 60);
  await call('SetVideoSettings', { baseWidth: W, baseHeight: H, outputWidth: W, outputHeight: H, fpsNumerator: fps, fpsDenominator: 1 });
  const sc = await call('GetSceneList'); const scene = sc.currentProgramSceneName;
  for (const n of ['背景', '舟粥电台叠层']) {
    const s = (await call('GetInputSettings', { inputName: n })).inputSettings;
    await call('SetInputSettings', { inputName: n, inputSettings: { ...s, width: W, height: H }, overlay: true });
    const it = (await call('GetSceneItemList', { sceneName: scene })).sceneItems.find((i) => i.sourceName === n);
    if (it) await call('SetSceneItemTransform', { sceneName: scene, sceneItemId: it.sceneItemId, sceneItemTransform: { positionX: 0, positionY: 0, scaleX: 1, scaleY: 1, boundsType: 'OBS_BOUNDS_NONE', alignment: 5 } });
  }
  try { await call('StartVirtualCam'); out.vcam = 'started'; } catch (e) { out.vcam = 'ERR ' + String(e.message).slice(0, 60); }
  out.video = await call('GetVideoSettings');
} else if (cmd === 'vcam') {
  const v = await call('GetVirtualCamStatus'); out.vcam = v;
  if (rest[0] === 'start') { try { await call('StartVirtualCam'); out.started = true; } catch (e) { out.err = String(e.message).slice(0, 80); } }
  if (rest[0] === 'stop') { try { await call('StopVirtualCam'); out.stopped = true; } catch (e) { out.err = String(e.message).slice(0, 80); } }
} else if (cmd === 'shot') {
  const name = rest[0] || '浏览器'; const f = rest[1] || 'obs-shot.png';
  const s = await call('GetSourceScreenshot', { sourceName: name, imageFormat: 'png', imageWidth: 960 });
  const { writeFileSync } = await import('node:fs');
  out.head = String(s.imageData).slice(0, 48); out.keys = Object.keys(s);
  const b64 = String(s.imageData).replace(/^data:[^;]+;base64,/, '');
  writeFileSync(f, Buffer.from(b64, 'base64')); out.saved = f;
} else if (cmd === 'toggle') {
  const sc = await call('GetSceneList'); const items = await call('GetSceneItemList', { sceneName: sc.currentProgramSceneName });
  const it = items.sceneItems.find((i) => i.sourceName === rest[0]); if (it) { await call('SetSceneItemEnabled', { sceneName: sc.currentProgramSceneName, sceneItemId: it.sceneItemId, sceneItemEnabled: rest[1] !== 'off' }); out.ok = true; }
}
console.log(JSON.stringify(out, null, 2));
process.exit(0);