import { existsSync as __existsSync } from 'node:fs';
import { fileURLToPath as __u } from 'node:url'; import { dirname as __d, resolve as __r } from 'node:path';
// 项目根：环境变量 BAISHOU_ROOT，或“与 tools 目录同级的项目目录”
const __cand = __r(__d(__u(import.meta.url)), '..');
const ROOT = process.env.BAISHOU_ROOT || __cand;
// Phase 2 端到端：注册 DyHub Webhook（带密钥）+ 用签名伪造事件自测 /ingest/danmaku
// 用法：node e2e-danmaku.mjs register | fake [level] [text]
import { readFileSync } from 'node:fs';
import { createHmac } from 'node:crypto';
const settings = JSON.parse(readFileSync(ROOT + '/server/data/settings.json', 'utf8'));
const [mode = 'register', levelArg = '9', text = '排队 晴天'] = process.argv.slice(2);
const room = settings.anchor.roomId, secret = settings.dyhubSecret;
if (mode === 'register') {
  const r = await fetch('http://127.0.0.1:8757/api/webhooks', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ roomId: room, url: 'http://127.0.0.1:8787/ingest/danmaku', secret }) });
  console.log('register', r.status, await r.text());
  const l = await (await fetch('http://127.0.0.1:8757/api/webhooks')).json(); console.log('webhooks', JSON.stringify(l).replace(/"secret":"[^"]+"/g, '"secret":"***"'));
} else {
  const level = Number(levelArg);
  const ev = { id: 'fake_' + Date.now(), roomId: room, platform: 'douyin', type: 'chat', ts: Date.now(), receivedAt: Date.now(),
    user: { id: '1', nickname: '测试观众', fansClub: level > 0 ? { name: '', level, status: 1, anchorId: settings.anchor.uid } : undefined },
    data: { content: text } };
  const raw = JSON.stringify(ev);
  const sig = 'sha256=' + createHmac('sha256', secret).update(raw).digest('hex');
  const r = await fetch('http://127.0.0.1:8787/ingest/danmaku', { method: 'POST', headers: { 'content-type': 'application/json', 'x-dyhub-signature': sig }, body: raw });
  console.log('ingest', r.status, await r.text());
  const bad = await fetch('http://127.0.0.1:8787/ingest/danmaku', { method: 'POST', headers: { 'content-type': 'application/json', 'x-dyhub-signature': 'sha256=' + '0'.repeat(64) }, body: raw });
  console.log('bad signature →', bad.status, await bad.text());
  const st = await (await fetch('http://127.0.0.1:8787/state')).json();
  console.log('state', JSON.stringify({ pending: st.state.pending.map(p => p.nick + ':' + p.value + ':牌' + (p.badge ? p.badge.level : '无')), queue: st.state.queue.map(q => q.value), N: st.state.N }));
  const h = await (await fetch('http://127.0.0.1:8787/health')).json(); console.log('health.danmaku', JSON.stringify(h.danmaku));
}