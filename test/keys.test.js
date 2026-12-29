import assert from 'node:assert/strict';
import test from 'node:test';
import { createKeymap, parseShortcut } from '../src/renderer/keys.js';

const press = (code, modifiers = {}) =>
  ({ code, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, ...modifiers });

test('modifiers must match exactly', () => {
  const matches = parseShortcut('Ctrl+Shift+H');
  assert.ok(matches(press('KeyH', { ctrlKey: true, shiftKey: true })));
  assert.ok(!matches(press('KeyH', { ctrlKey: true })));
});

test('named keys and an empty shortcut', () => {
  assert.ok(parseShortcut('Ctrl+Comma')(press('Comma', { ctrlKey: true })));
  assert.ok(!parseShortcut('')(press('KeyA')));
});

test('keymap returns the action of the pressed shortcut', () => {
  const copy = () => {};
  const find = createKeymap({ copy: 'Ctrl+Shift+C' }, { copy });
  assert.equal(find(press('KeyC', { ctrlKey: true, shiftKey: true })), copy);
  assert.equal(find(press('KeyC')), undefined);
});
