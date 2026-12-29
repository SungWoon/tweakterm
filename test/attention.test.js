import assert from 'node:assert/strict';
import test from 'node:test';
import { notificationText, TitleActivity } from '../src/renderer/attention.js';

test('attention is raised once when the busy mark leaves the title', () => {
  const activity = new TitleActivity();
  const titles = ['✳ Claude Code', '◐ Claude Code', '◑ Fix bug', '✳ Fix bug', '✳ Fix bug', 'pwsh'];
  assert.deepEqual(titles.map((title) => activity.stopped(title)), [false, false, false, true, false, false]);
});

test('progress reports are not notifications', () => {
  assert.equal(notificationText('build finished'), 'build finished');
  assert.equal(notificationText('4;1;50'), null);
  assert.equal(notificationText('9;C:\\work'), null);
  assert.equal(notificationText(''), null);
});
