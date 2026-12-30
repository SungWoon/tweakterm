import assert from 'node:assert/strict';
import test from 'node:test';
import { createImeControlKeys, createKeymap, formatShortcut, parseShortcut } from '../src/renderer/keys.js';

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

test('a formatted shortcut matches the event it came from', () => {
  for (const event of [
    press('KeyH', { ctrlKey: true, shiftKey: true }),
    press('Digit1', { altKey: true }),
    press('Comma', { ctrlKey: true }),
    press('F11'),
  ]) assert.ok(parseShortcut(formatShortcut(event))(event));
  assert.equal(formatShortcut(press('KeyH', { ctrlKey: true, shiftKey: true })), 'Ctrl+Shift+H');
});

test('plain keys and lone modifiers are not shortcuts', () => {
  assert.equal(formatShortcut(press('KeyA')), null);
  assert.equal(formatShortcut(press('KeyA', { shiftKey: true })), null);
  assert.equal(formatShortcut(press('ControlLeft', { ctrlKey: true })), null);
});

test('ctrl+letter claimed by an ime is sent once per press', () => {
  const sent = [];
  const handle = createImeControlKeys((character) => sent.push(character));
  const ctrlC = (type, keyCode) => handle({ ...press('KeyC', { ctrlKey: true }), type, keyCode });
  assert.ok(!ctrlC('keydown', 67));
  assert.ok(ctrlC('keydown', 229));
  assert.ok(ctrlC('keydown', 67));
  ctrlC('keyup', 67);
  assert.ok(!ctrlC('keydown', 67));
  assert.deepEqual(sent, ['\x03']);
});

test('text typed through an ime is left alone', () => {
  const handle = createImeControlKeys(() => assert.fail());
  assert.ok(!handle({ ...press('KeyC'), type: 'keydown', keyCode: 229 }));
});
