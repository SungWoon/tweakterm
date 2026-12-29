import assert from 'node:assert/strict';
import test from 'node:test';
import { isNotification, TitleActivity } from '../src/renderer/attention.js';

test('attention is raised once when the busy mark leaves the title', () => {
  const activity = new TitleActivity();
  const titles = ['✳ Claude Code', '◐ Claude Code', '◑ Fix bug', '✳ Fix bug', '✳ Fix bug', 'pwsh'];
  assert.deepEqual(titles.map((title) => activity.stopped(title)), [false, false, false, true, false, false]);
});

test('progress reports are not notifications', () => {
  assert.equal(isNotification('build finished'), true);
  assert.equal(isNotification('4;1;50'), false);
  assert.equal(isNotification('9;C:\\work'), false);
  assert.equal(isNotification(''), false);
});
