// 舟粥电台 · danmaku 测试
// 对应：AC-03 · 任务 T-P2-04
// 契约：02-架构/弹幕输入契约.md；状态机.md
// 状态：已实现 2026-12-27
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHmac } from 'node:crypto';
import { parseCommand, createRouter } from '../../使用/server/lib/danmaku.mjs';
import { validate as dyhubValidate, verifySignature } from '../../使用/server/lib/adapters/dyhubWebhook.mjs';
import { validate as usValidate } from '../../使用/server/lib/adapters/userscriptIngress.mjs';

const S = { autoApproveLevel: 5, queueMax: 0, anchor: { roomId: '100000000000001' } };

test('解析：排队 晴天 / 排 晴天 → song；排队 xx 盲盒 → blindbox；其它忽略', () => {
  assert.deepEqual(parseCommand('排队 晴天'), { kind: 'song', value: '晴天' });
  assert.deepEqual(parseCommand('排  晴天 '), { kind: 'song', value: '晴天' });
  assert.deepEqual(parseCommand('排队 流行伤感 盲盒'), { kind: 'blindbox', value: '流行伤感' });
  assert.equal(parseCommand('排队 盲盒'), null);
  assert.equal(parseCommand('今天天气不错'), null);
  assert.equal(parseCommand(''), null);
});

test('软优先级：灯牌≥5 自动通过；等级不足/无灯牌进待确认', () => {
  const r = createRouter();
  const a = r.route({ nick: 'A', badge: { name: '', level: 9 }, text: '排队 晴天', ts: 1, roomId: '100000000000001' }, S, { queue: [] }, 1000);
  assert.equal(a.decision, 'auto'); assert.equal(a.events[0].type, 'request_auto'); assert.equal(a.events[0].p.value, '晴天');
  const b = r.route({ nick: 'B', badge: { name: '', level: 3 }, text: '排 听海', ts: 2, roomId: '100000000000001' }, S, { queue: [] }, 2000);
  assert.equal(b.decision, 'pending'); assert.equal(b.events[0].type, 'request_in'); assert.equal(b.events[0].p.badge.level, 3);
  const c = r.route({ nick: 'C', badge: null, text: '排队 海阔天空', ts: 3, roomId: '100000000000001' }, S, { queue: [] }, 3000);
  assert.equal(c.decision, 'pending'); assert.equal(c.events[0].p.badge, null);
  const d = r.route({ nick: 'D', badge: { level: 2 }, text: '排队 稻香', ts: 4, roomId: '100000000000001' }, { ...S, autoApproveLevel: 999 }, { queue: [] }, 4000);
  assert.equal(d.decision, 'pending', '阈值 999 = 关闭自动通过');
});

test('队列满 → pending 且 full:true；非指令 → ignored；锁定 → locked', () => {
  const r = createRouter();
  const full = r.route({ nick: 'A', badge: null, text: '排队 X', ts: 1, roomId: '100000000000001' }, { ...S, queueMax: 2 }, { queue: [{}, {}] }, 1000);
  assert.equal(full.decision, 'pending'); assert.equal(full.events[0].p.full, true);
  assert.equal(r.route({ nick: 'A', badge: null, text: '你好', ts: 2, roomId: '100000000000001' }, S, { queue: [] }, 2000).decision, 'ignored');
  assert.equal(r.route({ nick: 'A', badge: null, text: '排队 X', ts: 3, roomId: '100000000000001' }, S, { queue: [], locked: true }, 3000).decision, 'locked');
});

test('去重：同 (nick,text) 3 秒内重复 → duplicate；房间不匹配 → room-not-allowed', () => {
  const r = createRouter();
  const first = r.route({ nick: 'A', badge: null, text: '排队 晴天', ts: 1, roomId: '100000000000001' }, S, { queue: [] }, 1000);
  const dup = r.route({ nick: 'A', badge: null, text: '排队 晴天', ts: 2, roomId: '100000000000001' }, S, { queue: [] }, 2500);
  const later = r.route({ nick: 'A', badge: null, text: '排队 晴天', ts: 3, roomId: '100000000000001' }, S, { queue: [] }, 4200);
  assert.equal(first.decision, 'pending'); assert.equal(dup.decision, 'duplicate'); assert.equal(later.decision, 'pending');
  assert.equal(r.route({ nick: 'Z', badge: null, text: '排队 晴天', ts: 4, roomId: '708764876300' }, S, { queue: [] }, 5000).decision, 'room-not-allowed');
});

test('DyHub 适配器：只取 chat；fansClub → badge；去表情占位；HMAC 校验', () => {
  const ev = { type: 'chat', roomId: '100000000000001', ts: 1798378000000, user: { nickname: '小A', fansClub: { name: '', level: 12, status: 1, anchorId: '2000000000000001' } }, data: { content: '排队 晴天[比心]' } };
  const v = dyhubValidate(ev);
  assert.equal(v.badge.level, 12); assert.equal(v.text, '排队 晴天'); assert.equal(v.source, 'dyhub'); assert.equal(v.roomId, '100000000000001');
  assert.equal(dyhubValidate({ type: 'gift', user: { nickname: 'x' }, data: {} }), null);
  assert.equal(dyhubValidate({ type: 'chat', user: { nickname: 'x' }, data: { content: '[比心]' } }), null, '纯表情无文本 → 忽略');
  const secret = 's3cret'; const raw = JSON.stringify(ev);
  const sig = 'sha256=' + createHmac('sha256', secret).update(raw).digest('hex');
  assert.equal(verifySignature(raw, { 'x-dyhub-signature': sig }, secret), true);
  assert.equal(verifySignature(raw, { 'x-dyhub-signature': 'sha256=' + '0'.repeat(64) }, secret), false);
  assert.equal(verifySignature(raw, {}, ''), true, '未配置 secret 时不校验');
});

// ---- PROP-07：自动通过开关 / 仅粉丝团 / 每人上限 / 重复歌 ----
const input = (nick, text, level = null) => ({ nick, badge: level == null ? null : { name: '团', level }, text, ts: 1, source: 'dyhub', roomId: '100000000000001' });
test('自动通过：开关关闭时，即使灯牌 ≥ 档位也进待确认', () => {
  const r = createRouter();
  const d = r.route(input('A', '排队 晴天', 10), { ...S, autoApproveEnabled: false }, { queue: [], pending: [] });
  assert.equal(d.decision, 'pending');
  assert.equal(r.route(input('B', '排队 稻香', 10), { ...S }, { queue: [], pending: [] }).decision, 'auto', '默认开启');
});
test('自动通过：仅粉丝团可自动通过 → 无灯牌者即使档位为 0 也不自动', () => {
  const r = createRouter();
  const st = { ...S, autoApproveLevel: 1, autoApproveFanClubOnly: true };
  assert.equal(r.route(input('A', '排队 晴天', null), st, { queue: [], pending: [] }).decision, 'pending');
  assert.equal(r.route(input('B', '排队 稻香', 3), st, { queue: [], pending: [] }).decision, 'auto');
});
test('每人同时排队上限：同一昵称在队列+待确认里达到上限后拒绝', () => {
  const r = createRouter();
  const st = { ...S, perUserQueueMax: 2 };
  const state = { queue: [{ itemId: 'q1', nick: 'A', title: '晴天', kind: 'song' }], pending: [{ requestId: 'r1', nick: 'A', value: '稻香', kind: 'song' }] };
  assert.equal(r.route(input('A', '排队 夜曲', 20), st, state).decision, 'per-user-cap');
  assert.equal(r.route(input('C', '排队 夜曲', 20), st, state).decision, 'auto', '其他人不受影响');
});
test('重复歌处理：reject 拒绝；notify 进待确认并带 dup 标记；allow 放行', () => {
  const r = createRouter();
  const state = { queue: [{ itemId: 'q1', nick: 'A', title: '晴天', kind: 'song' }], pending: [] };
  assert.equal(r.route(input('B', '排队 晴天', null), { ...S, duplicatePolicy: 'reject' }, state).decision, 'duplicate-song');
  assert.equal(r.route(input('B', '排队 晴 天！', null), { ...S, duplicatePolicy: 'reject' }, state).decision, 'duplicate-song', '忽略空格与标点');
  const n = r.route(input('C', '排队 晴天', null), { ...S, duplicatePolicy: 'notify' }, state);
  assert.equal(n.decision, 'pending'); assert.equal(n.events[0].p.dup, true);
  assert.equal(r.route(input('D', '排队 晴天', null), { ...S }, state).decision, 'pending', 'allow 不去重');
});

test('油猴适配器：必须显式 badge 字段（可为 null）', () => {
  assert.equal(usValidate({ source: 'userscript', nick: 'A', text: '排队 X', ts: 1 }), null, '缺 badge 字段 → 拒绝');
  assert.equal(usValidate({ source: 'userscript', nick: 'A', text: '排队 X', ts: 1, badge: { name: '星光', level: '8' } }).badge.level, 8);
  assert.equal(usValidate({ source: 'userscript', nick: 'A', text: '排队 X', ts: 1, badge: undefined }), null, '缺 badge 字段 → 拒绝');
  assert.equal(usValidate({ source: 'other', nick: 'A', text: '排队 X', badge: null }), null);
});