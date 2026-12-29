import { test } from 'node:test';
import assert from 'node:assert/strict';
import { recapMarkdown } from '../../使用/server/lib/recap.mjs';

test('recapMarkdown：当前场次 → 可读歌单 Markdown', () => {
  const md = recapMarkdown({ sessionId: '2026-12-29_x', state: { sung: [{ title: '晴天', ms: 65000 }, { title: '夜曲', ms: 180500 }] }, timers: { totalMs: 245500 } });
  assert.equal(md, ['# 舟粥电台 · 本场歌单 2026-12-29_x', '', '已唱 2 首 · 纯唱 4 分钟', '', '1. 晴天（65s）', '2. 夜曲（181s）'].join('\n'));
});

test('recapMarkdown：空场也生成有效标题与空列表', () => {
  const md = recapMarkdown({ sessionId: 's', state: { sung: [] }, timers: { totalMs: 0 } });
  assert.ok(md.startsWith('# 舟粥电台 · 本场歌单 s'));
  assert.ok(md.includes('已唱 0 首 · 纯唱 0 分钟'));
});
