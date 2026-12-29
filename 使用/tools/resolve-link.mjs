import { fileURLToPath as __u } from 'node:url'; import { dirname as __d, resolve as __r } from 'node:path'; import { existsSync as __existsSync } from 'node:fs';
const TOOLS = __d(__u(import.meta.url)); const __cand = __r(TOOLS, '..'); const ROOT = process.env.BAISHOU_ROOT || __cand;
// 解析抖音分享短链 → 直播间地址（web_rid）
const url = process.argv[2];
let cur = url; const chain = [];
for (let i = 0; i < 6; i++) {
  const r = await fetch(cur, { redirect: 'manual', headers: { 'user-agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120 Safari/537.36' } });
  chain.push(r.status + ' ' + cur.slice(0, 120));
  const loc = r.headers.get('location');
  if (!loc) { const t = await r.text(); const m = t.match(/live\.douyin\.com\/(\d{6,})/) || t.match(/web_rid[=:"']+(\d{6,})/); if (m) chain.push('body→ live.douyin.com/' + m[1]); break; }
  cur = new URL(loc, cur).href;
}
console.log(chain.join('\n'));
const m = cur.match(/live\.douyin\.com\/(\d{6,})/);
console.log('FINAL ' + cur.slice(0, 160));
console.log('WEB_RID ' + (m ? m[1] : 'NOT_FOUND'));