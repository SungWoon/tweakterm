import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';
import { resolveSettings } from '../src/config/resolve.js';

const defaults = JSON.parse(fs.readFileSync(new URL('../src/config/default-config.json', import.meta.url), 'utf8'));
const resolve = (user, profile) => resolveSettings(defaults, user, profile, { HOME: 'C:\\me' });

test('the shipped config resolves without errors for every profile', () => {
  for (const name of Object.keys(defaults.profiles)) assert.deepEqual(resolve(defaults, name).errors, []);
});

test('profile appearance overrides the shared appearance', () => {
  const user = { appearance: { hideTop: 1, fontSize: 18 }, profiles: { a: { command: 'a.exe', appearance: { hideTop: 3 } } } };
  const { appearance } = resolve(user, 'a');
  assert.equal(appearance.hideTop, 3);
  assert.equal(appearance.fontSize, 18);
  assert.equal(appearance.padding, defaults.appearance.padding);
});

test('invalid values are reported and replaced by defaults', () => {
  const { appearance, errors } = resolve({ appearance: { hideTop: -1, nope: 1 } });
  assert.equal(appearance.hideTop, 0);
  assert.equal(errors.length, 2);
});

test('a missing profile or color scheme is reported', () => {
  const { launch, errors } = resolve({ appearance: { colorScheme: 'gone' } }, 'gone');
  assert.equal(launch.command, 'pwsh.exe');
  assert.equal(errors.length, 2);
});

test('environment variables are expanded', () => {
  const { launch } = resolve({ profiles: { a: { command: '%HOME%\\a.exe', cwd: '%MISSING%' } } }, 'a');
  assert.equal(launch.command, 'C:\\me\\a.exe');
  assert.equal(launch.cwd, '%MISSING%');
});

test('window size falls back per value', () => {
  const { window, errors } = resolve({ window: { cols: 100, rows: 1 } });
  assert.deepEqual(window, { cols: 100, rows: defaults.window.rows });
  assert.equal(errors.length, 1);
});
