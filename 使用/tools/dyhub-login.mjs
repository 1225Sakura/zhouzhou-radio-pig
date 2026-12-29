import { fileURLToPath as __u } from 'node:url'; import { dirname as __d, resolve as __r } from 'node:path'; import { existsSync as __existsSync } from 'node:fs';
const TOOLS = __d(__u(import.meta.url)); const __cand = __r(TOOLS, '..'); const ROOT = process.env.BAISHOU_ROOT || __cand;
// 为 DyHub 创建/复用「主播账号」账号并发起扫码登录；之后轮询登录状态
// 用法：node dyhub-login.mjs [start|status]
const api = 'http://127.0.0.1:8757';
const mode = process.argv[2] || 'status';
const j = async (path, opt = {}) => { const r = await fetch(api + path, { method: opt.method || 'GET', headers: { 'content-type': 'application/json' }, body: opt.body ? JSON.stringify(opt.body) : undefined }); const t = await r.text(); try { return JSON.parse(t); } catch { return t; } };
let accounts = await j('/api/accounts');
let list = Array.isArray(accounts) ? accounts : (accounts.accounts || []);
let acc = list.find((a) => a.name === '主播账号') || list.find((a) => a.hasLogin) || null;
if (!acc && mode === 'start') { const c = await j('/api/accounts', { method: 'POST', body: { name: '主播账号' } }); acc = Array.isArray(c) ? c[0] : (c.account || c); console.log('created account', JSON.stringify(acc)); }
console.log('account:', JSON.stringify(acc));
if (mode === 'start' && acc) { const r = await j('/api/accounts/' + acc.id + '/login', { method: 'POST', body: {} }); console.log('login:', JSON.stringify(r).slice(0, 300)); }
if (mode === 'status') { for (let i = 0; i < 24; i++) { await new Promise(r => setTimeout(r, 5000)); const a = await j('/api/accounts'); const l = Array.isArray(a) ? a : (a.accounts || []); const me = l.find((x) => x.id === acc.id); console.log(new Date().toLocaleTimeString(), 'hasLogin=' + me.hasLogin, 'hasCookie=' + me.hasCookie); if (me.hasLogin || me.hasCookie) { console.log('LOGGED_IN'); process.exit(0); } } console.log('TIMEOUT'); process.exit(1); }