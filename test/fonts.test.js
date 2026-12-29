import assert from 'node:assert/strict';
import test from 'node:test';
import { familyList, primaryFamily } from '../src/renderer/fonts.js';

test('a chosen font comes first and is not repeated', () => {
  assert.equal(familyList('D2Coding'), 'D2Coding, Cascadia Mono, Consolas, Malgun Gothic, monospace');
  assert.equal(familyList('Consolas'), 'Consolas, Cascadia Mono, Malgun Gothic, monospace');
});

test('the first family is recognized with or without quotes', () => {
  assert.equal(primaryFamily('"Monoplex KR", monospace'), 'Monoplex KR');
  assert.equal(primaryFamily('D2Coding'), 'D2Coding');
});
