// 舟粥电台 · blindbox 测试
// 对应：AC-04/10 · 任务 T-P3-07（随 T-P1 提前）
// 契约：02-架构/事件契约.md；02-架构/状态机.md
// 状态：已实现 2026-12-27
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { candidates, draw, parseBulk, matchesTag, nextId } from '../../使用/server/lib/blindbox.mjs';

const lib = { songs: [
  { id: 's1', title: '晴天', tags: ['流行', '周杰伦'] },
  { id: 's2', title: '听海', tags: ['流行伤感', '张惠妹'] },
  { id: 's3', title: '海阔天空', tags: ['摇滚', 'Beyond'] },
]};

test('模糊匹配：少一字 / 多空格 / 大小写 仍命中', () => {
  assert.ok(matchesTag(lib.songs[1], '流行伤'));
  assert.ok(matchesTag(lib.songs[1], '流行 伤感'));
  assert.ok(matchesTag(lib.songs[0], ' 流行 '));
  assert.ok(matchesTag({ tags: ['POP'] }, 'pop'));
  assert.ok(!matchesTag(lib.songs[2], '流行伤感'));
  assert.equal(candidates(lib, '流行').length, 2);
});

test('draw 排除 drawn 中的歌；结果与 roll 正确', () => {
  const first = draw(lib, '流行', []);
  assert.ok(first.ok); assert.ok(['s1', 's2'].includes(first.song.id));
  const second = draw(lib, '流行', [first.song.id]);
  assert.ok(second.ok); assert.notEqual(second.song.id, first.song.id);
  const third = draw(lib, '流行', ['s1', 's2']);
  assert.deepEqual(third, { ok: false, reason: 'exhausted' });
  assert.equal(draw(lib, '不存在', []).reason, 'no-match');
  const big = { songs: Array.from({ length: 6 }, (_, i) => ({ id: 'b' + i, title: 'T' + i, tags: ['x'] })) };
  const r = draw(big, 'x', []);
  assert.equal(r.roll.length, 3); assert.equal(r.roll[2], r.song.title);
});

test('parseBulk 解析「歌名 | 标签1, 标签2」三行，跳过空行，支持中文逗号', () => {
  const out = parseBulk('晴天 | 流行, 周杰伦\n\n听海 | 流行伤感，张惠妹\n海阔天空\n');
  assert.equal(out.length, 3);
  assert.deepEqual(out[0].tags, ['流行', '周杰伦']);
  assert.deepEqual(out[1].tags, ['流行伤感', '张惠妹']);
  assert.deepEqual(out[2].tags, []);
  assert.notEqual(nextId({ songs: [] }), nextId({ songs: [] }));
});