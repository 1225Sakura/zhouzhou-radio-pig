import { test } from 'node:test';
import assert from 'node:assert/strict';
import { shouldAutoStart } from '../../使用/server/lib/autoStart.mjs';
import { fold } from '../../使用/server/lib/reducer.mjs';

test('autoStart：新开播可以自动开始，正在直播不重复开始', () => {
  assert.equal(shouldAutoStart({ startedAt: null, endedAt: null }, { status: 'live', startedAt: 100 }, {}), true);
  assert.equal(shouldAutoStart({ startedAt: 100, endedAt: null }, { status: 'live', startedAt: 100 }, {}), false);
});

test('autoStart：手动结束后，同一场直播不再被每10秒拉起；下一场新 live 才自动开始', () => {
  const ended = { startedAt: 100, endedAt: 200 };
  assert.equal(shouldAutoStart(ended, { status: 'live', startedAt: 100 }, {}), false);
  assert.equal(shouldAutoStart(ended, { status: 'live', startedAt: 250 }, {}), true);
  assert.equal(shouldAutoStart({ startedAt: 100, endedAt: 200 }, { status: 'live' }, {}), false);
  assert.equal(shouldAutoStart(ended, { status: 'closed', startedAt: 250 }, {}), false);
  assert.equal(shouldAutoStart(ended, { status: 'live', startedAt: 250 }, { autoStartOnLive: false }), false);
});

test('session_start（继续开播）后 locked=false，新的点歌弹幕不被永久拦住', () => {
  const events = [
    { seq: 1, t: 1, type: 'session_new', p: { sessionId: 's' } },
    { seq: 2, t: 2, type: 'session_start', p: {} },
    { seq: 3, t: 3, type: 'session_end' },
    { seq: 4, t: 4, type: 'session_start', p: {} },
  ];
  const s = fold(events, {}, { songs: [] });
  assert.equal(s.locked, false);
  assert.equal(s.endedAt, null);
});
