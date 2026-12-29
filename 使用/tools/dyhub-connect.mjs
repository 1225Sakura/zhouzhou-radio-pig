import { fileURLToPath as __u } from 'node:url'; import { dirname as __d, resolve as __r } from 'node:path'; import { existsSync as __existsSync } from 'node:fs';
const TOOLS = __d(__u(import.meta.url)); const __cand = __r(TOOLS, '..'); const ROOT = process.env.BAISHOU_ROOT || __cand;
// VER-01 工具：确保有账号（游客态）并连接 DyHub 房间（用法：node dyhub-connect.mjs <roomId>）
const roomId = process.argv[2];
if (!roomId) { console.error('usage: node dyhub-connect.mjs <roomId>'); process.exit(1); }
const api = 'http://127.0.0.1:8757';
const j = async (path, opt = {}) => {
  const r = await fetch(api + path, { method: opt.method || 'GET', headers: { 'content-type': 'application/json' }, body: opt.body ? JSON.stringify(opt.body) : undefined });
  const text = await r.text(); let data; try { data = JSON.parse(text); } catch { data = text; }
  return { status: r.status, data };
};
let accounts = await j('/api/accounts');
let list = Array.isArray(accounts.data) ? accounts.data : (accounts.data?.accounts || []);
let acc = list.find((a) => a.name === '主播账号') || list.find((a) => a.hasLogin) || list[0];
if (!acc) { const c = await j('/api/accounts', { method: 'POST', body: { name: 'guest' } }); console.log('create account', c.status, JSON.stringify(c.data)); acc = Array.isArray(c.data) ? c.data[0] : (c.data?.account || c.data); }
const accountId = acc && (acc.id || acc.accountId);
console.log('account', JSON.stringify(acc));
const conn = await j('/api/rooms/connect', { method: 'POST', body: { roomId, accountId } });
console.log('connect', conn.status, JSON.stringify(conn.data));