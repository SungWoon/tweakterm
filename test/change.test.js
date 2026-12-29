import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';
import { changeConfig } from '../src/config/change.js';
import { appearanceEntry, duplicateShortcuts, schemeColors } from '../src/renderer/settings/model.js';

const defaults = JSON.parse(fs.readFileSync(new URL('../src/config/default-config.json', import.meta.url), 'utf8'));
const change = (user, path, value) => changeConfig(defaults, user, path, value);

test('missing parents are created and unrelated values are kept', () => {
  const user = { note: 1 };
  assert.deepEqual(change(user, ['appearance', 'hideTop'], 2), { note: 1, appearance: { hideTop: 2 } });
  assert.deepEqual(user, { note: 1 });
});

test('undefined removes the value', () => {
  assert.deepEqual(change({ appearance: { hideTop: 2 } }, ['appearance', 'hideTop'], undefined), { appearance: {} });
  assert.deepEqual(change({}, ['appearance', 'hideTop'], undefined), {});
});

test('editing one default profile keeps the others', () => {
  const { profiles } = change({}, ['profiles', 'claude', 'appearance', 'hideBottom'], 1);
  assert.deepEqual(Object.keys(profiles), Object.keys(defaults.profiles));
  assert.equal(profiles.claude.appearance.hideBottom, 1);
  assert.equal(defaults.profiles.claude.appearance.hideBottom, 2);
});

test('editing one color of a built-in scheme keeps its other colors', () => {
  const user = change({}, ['colorSchemes', 'paper', 'red'], '#ff0000');
  assert.deepEqual(schemeColors({ defaults, user }, 'paper'), { ...defaults.colorSchemes.paper, red: '#ff0000' });
});

test('unknown sections and prototype keys are rejected', () => {
  assert.throws(() => change({}, ['other'], 1));
  assert.throws(() => change({}, ['profiles', '__proto__', 'x'], 1));
});

test('a profile value wins over the shared one and can be reset', () => {
  const user = { appearance: { hideBottom: 5 }, profiles: { a: { appearance: { hideBottom: 1 } }, b: {} } };
  const entry = (profile) => {
    const { value, canReset } = appearanceEntry({ defaults, user }, profile, 'hideBottom');
    return [value, canReset];
  };
  assert.deepEqual(entry('a'), [1, true]);
  assert.deepEqual(entry('b'), [5, false]);
  assert.deepEqual(entry(null), [5, true]);
});

test('duplicate shortcuts are found, empty ones ignored', () => {
  assert.deepEqual([...duplicateShortcuts({ a: 'F1', b: 'F1', c: '', d: '' })], ['F1']);
});
