import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { parseCli } from '../src/main/cli.js';
import { SessionStore, withRequestedTab } from '../src/main/session-store.js';

const tab = (profile, cwd, name = '') => ({ profile, cwd, name });

test('saved tabs come back without unknown profiles and broken entries', () => {
  const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'tw-')), 'session.json');
  const store = new SessionStore(file);
  assert.deepEqual(store.load(['pwsh']), []);
  store.save([{ tabs: [tab('pwsh', 'C:\\a', '빌드'), tab('gone', 'C:\\b'), { profile: 1 }], active: 0 }, { tabs: [tab('gone', 'C:\\c')], active: 0 }]);
  assert.deepEqual(store.load(['pwsh']), [{ tabs: [tab('pwsh', 'C:\\a', '빌드')], active: 0 }]);
  fs.writeFileSync(file, '{ bad');
  assert.deepEqual(store.load(['pwsh']), []);
  fs.rmSync(path.dirname(file), { recursive: true });
});

test('a requested tab is added once', () => {
  const restored = { tabs: [tab('pwsh', 'C:\\Work')], active: 0 };
  assert.deepEqual(withRequestedTab(restored, { profile: 'pwsh', cwd: 'c:\\work' }), restored);
  const added = withRequestedTab(restored, { profile: 'cmd', cwd: 'C:\\Work' });
  assert.equal(added.tabs.length, 2);
  assert.equal(added.active, 1);
});

test('only an explicit folder or profile asks for a tab', () => {
  assert.equal(parseCli([], 'C:\\here').asksForTab, false);
  assert.equal(parseCli(['--default-cwd', 'C:\\home'], 'C:\\here').asksForTab, false);
  assert.equal(parseCli(['--default-cwd', 'C:\\home'], 'C:\\here').cwd, 'C:\\home');
  assert.equal(parseCli(['--cwd', 'C:\\work\\.'], 'C:\\here').cwd, 'C:\\work');
  assert.equal(parseCli(['-p', 'claude'], 'C:\\here').asksForTab, true);
});
