import { fileURLToPath as __u } from 'node:url'; import { dirname as __d, resolve as __r } from 'node:path'; import { existsSync as __existsSync } from 'node:fs';
const TOOLS = __d(__u(import.meta.url)); const __cand = __r(TOOLS, '..'); const ROOT = process.env.BAISHOU_ROOT || __cand;
// Phase 1 冒烟 / T-P1-08 验收驱动：node smoke.mjs
const api = 'http://127.0.0.1:8787';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function post(path, body) { const r = await fetch(api + path, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) }); return { status: r.status, ...(await r.json()) }; }
async function get(path) { return (await fetch(api + path)).json(); }
function brief(v) { const s = v.state, t = v.timers; return 'status=' + s.status + ' x=' + s.x + '/' + s.N + ' cur=' + (s.current?.title ?? '—') + ' q=' + s.queue.length + ' pend=' + s.pending.length + ' song=' + Math.round(t.songMs / 1000) + 's total=' + Math.round(t.totalMs / 1000) + 's empty=' + t.isEmpty; }
const out = [];
const step = async (label, path, body) => { const r = body === undefined ? await get(path) : await post(path, body); out.push(label.padEnd(22) + ' → ' + JSON.stringify(r)); return r; };
const show = async (label) => { const v = await get('/state'); out.push(label.padEnd(22) + ' → ' + brief(v)); return v; };

await step('addSong 晴天', '/action', { name: 'addSong', args: { value: '晴天' } });
await step('addSong 听海', '/action', { name: 'addSong', args: { value: '听海' } });
await show('after add');
await step('F1 start', '/action', { name: 'F1' }); await sleep(3200); await show('singing 3s');
await step('F2 break', '/action', { name: 'F2' }); await sleep(2200); await show('break 2s (frozen)');
await step('F2 resume', '/action', { name: 'F2' }); await sleep(1500); await show('resume 1.5s');
await step('F1 finish', '/action', { name: 'F1' }); await show('after finish');
await step('F1 start#2', '/action', { name: 'F1' }); await sleep(1000);
await step('F5 resing', '/action', { name: 'F5' }); await show('after resing');
await step('F4 undo resing', '/action', { name: 'F4' }); await show('after undo');
await step('F4 again (blocked)', '/action', { name: 'F4' });
await step('F1 finish#2', '/action', { name: 'F1' }); await show('queue empty');
await step('F1 on empty', '/action', { name: 'F1' });
// 曲库 + 盲盒
await step('lib add', '/library', { op: 'add', title: '七里香', tags: ['流行', '周杰伦'] });
await step('lib add', '/library', { op: 'add', title: '稻香', tags: ['流行'] });
await step('lib bulk', '/library', { op: 'bulk', text: '听海 | 流行伤感, 张惠妹\n海阔天空 | 摇滚' });
await step('addBlindbox', '/action', { name: 'addBlindbox', args: { value: '流行' } }); await show('blindbox current');
await step('F3 draw', '/action', { name: 'F3' }); await show('after draw');
await step('F1 start#3', '/action', { name: 'F1' }); await sleep(800);
await step('F1 finish#3', '/action', { name: 'F1' }); await show('done');
await step('F3 not blindbox', '/action', { name: 'F3' });
const rec = await (await fetch(api + '/recap')).text(); out.push('recap →\n' + rec);
console.log(out.join('\n'));