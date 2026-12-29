// 舟粥电台 · reducer 测试
// 对应：AC-02/06/09/11/12 · 任务 T-P1-07
// 契约：02-架构/事件契约.md；02-架构/状态机.md
// 状态：已实现 2026-12-27
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fold, deriveTimers, applyAction, initialState, fmt } from '../../使用/server/lib/reducer.mjs';

// ---- 构造事件的小工具：seq 自动递增，t 由用例给定 ----
function log() {
  const events = []; let seq = 0;
  const add = (t, type, p = {}) => { const e = { seq: ++seq, t, type, p }; events.push(e); return e; };
  return { events, add };
}
const S = { statusTexts: { idle: '待唱', singing: '唱歌中', break: '中场休息', empty: '当前无歌曲排队' }, undoLevels: 1 };
const foldS = (events) => fold(events, S);
const act = (s, events, name, args = {}, draw) => applyAction(s, name, args, { events, draw, now: 1e12 });
// 把 applyAction 返回的事件追加进日志并重新折叠
function commit(L, state, name, args, draw) {
  const r = act(state, L.events, name, args, draw);
  if (r.ok) for (const e of r.events) L.add(1e12 + L.events.length, e.type, e.p);
  return r;
}

test('回放 session_new + queue_add + song_start → x=1、status=singing、N=1', () => {
  const L = log();
  L.add(0, 'session_new', { sessionId: 'a' });
  L.add(1000, 'queue_add', { kind: 'song', value: '晴天' });
  L.add(2000, 'song_start', { itemId: 'q_2' });
  const s = foldS(L.events);
  assert.equal(s.x, 1); assert.equal(s.N, 1); assert.equal(s.status, 'singing');
  assert.equal(s.current.title, '晴天'); assert.equal(s.queue.length, 1);
});

test('计时推导：startedAt 10s 前 → songMs≈10000；休息期间不增长；续上后累加', () => {
  const L = log();
  L.add(0, 'session_new', {}); L.add(10, 'queue_add', { kind: 'song', value: 'A' });
  L.add(1000, 'song_start', { itemId: 'q_2' });
  let s = foldS(L.events);
  assert.equal(deriveTimers(s, 1000 + 10000).songMs, 10000);
  assert.equal(deriveTimers(s, 1000 + 10000).totalMs, 10000);
  L.add(11000, 'break_start', {});
  s = foldS(L.events);
  assert.equal(s.status, 'break'); assert.equal(s.break.resumeTo, 'singing');
  assert.equal(deriveTimers(s, 11000 + 30000).songMs, 10000, '休息 30 秒本首不增长');
  assert.equal(deriveTimers(s, 11000 + 30000).totalMs, 10000, '休息期间整场不增长');
  assert.equal(deriveTimers(s, 11000 + 30000).breakMs, 30000);
  L.add(41000, 'break_end', {});
  s = foldS(L.events);
  assert.equal(s.status, 'singing');
  assert.equal(deriveTimers(s, 41000 + 5000).songMs, 15000, '续上 5 秒后本首 = 10s + 5s');
});

test('F4 撤销最后一条 song_start → x 回退、状态回 idle', () => {
  const L = log();
  L.add(0, 'session_new', {}); L.add(10, 'queue_add', { kind: 'song', value: 'A' });
  let s = foldS(L.events);
  assert.ok(commit(L, s, 'F1').ok);
  s = foldS(L.events); assert.equal(s.x, 1);
  const r = commit(L, s, 'F4');
  assert.ok(r.ok);
  s = foldS(L.events);
  assert.equal(s.x, 0); assert.equal(s.status, 'idle'); assert.equal(s.current.title, 'A');
  assert.deepEqual(s.undone, [4], '撤销的是 song_start（seq 4；seq 3 是自动开播的 session_start）');
  assert.equal(commit(L, s, 'F4').error, 'nothing-to-undo');
});

test('F5 重唱 → x 不变、计时重走、盲盒歌放回候选', () => {
  const L = log();
  L.add(0, 'session_new', {}); L.add(10, 'queue_add', { kind: 'blindbox', value: '流行' });
  L.add(20, 'blindbox_draw', { itemId: 'q_2', tag: '流行', songId: 's1', title: '晴天', roll: ['x', '晴天'] });
  let s = foldS(L.events);
  assert.deepEqual(s.pool.drawn, ['s1']);
  commit(L, s, 'F1'); s = foldS(L.events);
  assert.equal(s.x, 1);
  commit(L, s, 'F5');   // 唱歌态 F5 = 重唱
  s = foldS(L.events);
  assert.equal(s.x, 1, '重唱不加 x');
  assert.equal(s.status, 'singing');
  assert.deepEqual(s.pool.drawn, [], '放回候选');
  assert.ok(s.total.acc >= 0);
});

test('盲盒条目抽过一次后再按 F3 → already-drawn，不重复抽', () => {
  const L = log(); L.add(0, 'session_new', {}); L.add(10, 'queue_add', { kind: 'blindbox', value: '流行' });
  let s = foldS(L.events);
  const draw = (tag, drawn) => ({ ok: true, song: { id: 's1', title: '晴天' }, roll: ['a', 'b', '晴天'] });
  commit(L, s, 'F3', {}, draw); s = foldS(L.events);
  assert.equal(s.current.songId, 's1');
  assert.equal(act(s, L.events, 'F3', {}, draw).error, 'already-drawn');
});

test('待唱态 F5 = 跳过（PROP-02）→ 当前条目出队、盲盒歌放回', () => {
  const L = log();
  L.add(0, 'session_new', {}); L.add(10, 'queue_add', { kind: 'blindbox', value: '流行' });
  L.add(20, 'queue_add', { kind: 'song', value: 'B' });
  L.add(30, 'blindbox_draw', { itemId: 'q_2', tag: '流行', songId: 's1', title: '晴天', roll: [] });
  let s = foldS(L.events);
  const r = commit(L, s, 'F5');
  assert.ok(r.ok);
  s = foldS(L.events);
  assert.equal(s.current.title, 'B'); assert.equal(s.x, 0); assert.deepEqual(s.pool.drawn, []);
});

test('队列唱完 → idle 且 isEmpty；新入队 → N+1、非空、艺术字回待唱（PROP-01 决议）', () => {
  const L = log();
  L.add(0, 'session_new', {}); L.add(10, 'queue_add', { kind: 'song', value: 'A' });
  let s = foldS(L.events);
  assert.equal(deriveTimers(s).isEmpty, false);
  commit(L, s, 'F1'); s = foldS(L.events); commit(L, s, 'F1');   // 开始 → 唱完
  s = foldS(L.events);
  assert.equal(s.status, 'idle'); assert.equal(deriveTimers(s).isEmpty, true);
  assert.equal(s.x, 1); assert.equal(s.N, 1); assert.equal(s.sung.length, 1);
  assert.ok(s.sung[0].ms >= 0);
  commit(L, s, 'addSong', { value: 'B' });
  s = foldS(L.events);
  assert.equal(s.N, 2); assert.equal(s.x, 1); assert.equal(deriveTimers(s).isEmpty, false);
  assert.equal(s.status, 'idle');
});

test('恢复上一场：回放归档日志得到相同状态', () => {
  const L = log();
  L.add(0, 'session_new', { sessionId: 'x' }); L.add(10, 'queue_add', { kind: 'song', value: 'A' });
  L.add(20, 'song_start', { itemId: 'q_2' }); L.add(30, 'song_finish', { itemId: 'q_2' });
  const before = foldS(L.events);
  const archived = JSON.parse(JSON.stringify(L.events));
  archived.push({ seq: 5, t: 40, type: 'session_restore', p: { fromSessionId: 'x' } });
  const after = fold(archived, S);
  assert.deepEqual(after.sung, before.sung); assert.equal(after.x, before.x); assert.equal(after.N, before.N);
});

test('待确认：request_in → pending；F6 通过 → 入队 N+1；F7 拒绝 → 丢弃', () => {
  const L = log();
  L.add(0, 'session_new', {});
  L.add(10, 'request_in', { requestId: 'r1', nick: 'A', badge: null, kind: 'song', value: 'A1', source: 'userscript', ts: 10 });
  L.add(20, 'request_in', { requestId: 'r2', nick: 'B', badge: { name: 'X', level: 3 }, kind: 'song', value: 'B1', source: 'userscript', ts: 20 });
  let s = foldS(L.events);
  assert.equal(s.pending.length, 2);
  commit(L, s, 'F6'); s = foldS(L.events);
  assert.equal(s.pending.length, 1); assert.equal(s.queue[0].value, 'A1'); assert.equal(s.N, 1);
  commit(L, s, 'F7'); s = foldS(L.events);
  assert.equal(s.pending.length, 0); assert.equal(s.queue.length, 1);
  assert.equal(commit(L, s, 'F7').error, 'no-pending');
});

test('request_auto 直接入队；undo 通过后回到待确认', () => {
  const L = log();
  L.add(0, 'session_new', {});
  L.add(10, 'request_auto', { requestId: 'r1', nick: 'A', badge: { name: 'X', level: 9 }, kind: 'song', value: 'A1', source: 'dyhub', ts: 10 });
  let s = foldS(L.events);
  assert.equal(s.pending.length, 0); assert.equal(s.queue.length, 1); assert.equal(s.N, 1);
  commit(L, s, 'F4'); s = foldS(L.events);
  assert.equal(s.queue.length, 0); assert.equal(s.pending.length, 1, '撤销 request_auto → 回到未处理（request_in 也被一并撤销）');
});

test('空队列按 F1/F5 报 queue-empty；F3 非盲盒报 not-blindbox；休息中 F1 报 break', () => {
  const L = log(); L.add(0, 'session_new', {}); L.add(10, 'queue_add', { kind: 'song', value: 'A' });
  let s = foldS(L.events);
  assert.equal(act(s, L.events, 'F3').error, 'not-blindbox');
  commit(L, s, 'F2'); s = foldS(L.events);
  assert.equal(act(s, L.events, 'F1').error, 'break');
  commit(L, s, 'F2'); s = foldS(L.events);
  commit(L, s, 'removeItem', { itemId: s.current.itemId }); s = foldS(L.events);
  assert.equal(act(s, L.events, 'F1').error, 'queue-empty');
  assert.equal(act(s, L.events, 'F5').error, 'queue-empty');
});

test('F3 盲盒：draw 返回 song → blindbox_draw 事件；无候选 → no-match/exhausted', () => {
  const L = log(); L.add(0, 'session_new', {}); L.add(10, 'queue_add', { kind: 'blindbox', value: '流行' });
  let s = foldS(L.events);
  assert.equal(act(s, L.events, 'F3', {}, () => ({ ok: false, reason: 'no-match' })).error, 'no-match');
  const r = act(s, L.events, 'F3', {}, () => ({ ok: true, song: { id: 's1', title: '晴天' }, roll: ['a', 'b', '晴天'] }));
  assert.ok(r.ok); assert.equal(r.events[0].type, 'blindbox_draw');
  L.add(20, r.events[0].type, r.events[0].p); s = foldS(L.events);
  assert.equal(s.current.title, '晴天'); assert.deepEqual(s.reveal.roll, ['a', 'b', '晴天']);
});

test('整场累计 = 已唱完片段 + 当前段；删除正在唱的条目会归档已唱时间', () => {
  const L = log(); L.add(0, 'session_new', {});
  L.add(10, 'queue_add', { kind: 'song', value: 'A' }); L.add(20, 'queue_add', { kind: 'song', value: 'B' });
  L.add(1000, 'song_start', { itemId: 'q_2' }); L.add(11000, 'song_finish', { itemId: 'q_2' });
  L.add(12000, 'song_start', { itemId: 'q_3' });
  let s = foldS(L.events);
  assert.equal(s.sung[0].ms, 10000);
  assert.equal(deriveTimers(s, 12000 + 7000).totalMs, 17000);
  commit(L, s, 'removeItem', { itemId: 'q_3' }); s = foldS(L.events);
  assert.equal(s.status, 'idle'); assert.ok(s.total.acc >= 17000 - 1);
});

test('移除与跳过让 N 减 1（N = 排队曲目总数）；拒绝从不计数', () => {
  const L = log(); L.add(0, 'session_new', {});
  L.add(10, 'queue_add', { kind: 'song', value: 'A' }); L.add(20, 'queue_add', { kind: 'song', value: 'B' }); L.add(30, 'queue_add', { kind: 'song', value: 'C' });
  let s = foldS(L.events); assert.equal(s.N, 3);
  commit(L, s, 'removeItem', { itemId: 'q_3' }); s = foldS(L.events); assert.equal(s.N, 2); assert.equal(s.current.title, 'A');
  commit(L, s, 'F5'); s = foldS(L.events); assert.equal(s.N, 1, '跳过当前条目后 N 减 1'); assert.equal(s.current.title, 'C');
  L.add(100, 'request_in', { requestId: 'r9', nick: 'X', badge: null, kind: 'song', value: 'Z', source: 'dyhub', ts: 100 });
  L.add(110, 'request_reject', { requestId: 'r9' }); s = foldS(L.events); assert.equal(s.N, 1);
});

test('总时长（墙钟）从「开始开播」起算（首次 F1 自动开播），休息不停，结束开播后冻结；纯唱累计不含休息', () => {
  const L = log(); L.add(1000000, 'session_new', { sessionId: 's' }); L.add(1000010, 'queue_add', { kind: 'song', value: 'A' });
  assert.equal(deriveTimers(foldS(L.events), 1005000).wallMs, 0, '未点开始开播 → 总时长 0');
  L.add(1000500, 'session_start', {});
  L.add(1001000, 'song_start', { itemId: 'q_2' }); L.add(1006000, 'break_start', {});
  const s = foldS(L.events);
  const t = deriveTimers(s, 1006000 + 20000);
  assert.equal(t.wallMs, 25500, '墙钟 25.5s（从开始播起算，含休息）');
  L.add(1010000, 'session_end', {}); const s2 = foldS(L.events);
  assert.equal(deriveTimers(s2, 1099999).wallMs, 9500, '结束开播后冻结在 9.5s');
  assert.equal(deriveTimers(s2, 1099999).totalMs, 5000, '纯唱也冻结');
  assert.equal(t.totalMs, 5000, '纯唱 5s');
  assert.equal(fmt.clock(3725000), '01:02:05'); assert.equal(fmt.clock(65000), '01:05');
});

test('fmt：mm:ss 与 时分秒 格式', () => {
  assert.equal(fmt.mmss(0), '00:00'); assert.equal(fmt.mmss(65000), '01:05');
  assert.equal(fmt.hms(3723000), '01时02分03秒');
});