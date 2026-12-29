import assert from 'node:assert/strict';
import test from 'node:test';
import { dropIndex, indexAfterClose, moveItem, neighborIndex } from '../src/renderer/tab-order.js';

test('stepping wraps around both ends', () => {
  assert.equal(neighborIndex(2, 1, 3), 0);
  assert.equal(neighborIndex(0, -1, 3), 2);
});

test('closing a tab before the active one keeps the active tab', () => {
  assert.equal(indexAfterClose(2, 0, 2), 1);
});

test('closing the active tab selects the next one, or the last', () => {
  assert.equal(indexAfterClose(1, 1, 2), 1);
  assert.equal(indexAfterClose(2, 2, 2), 1);
});

test('a dragged tab lands after every tab whose center it passed', () => {
  assert.equal(dropIndex([90, 270], 10), 0);
  assert.equal(dropIndex([90, 270], 100), 1);
  assert.equal(dropIndex([90, 270], 900), 2);
});

test('moving keeps the other tabs in order and clamps the index', () => {
  assert.deepEqual(moveItem(['a', 'b', 'c'], 'a', 1), ['b', 'a', 'c']);
  assert.deepEqual(moveItem(['a', 'b', 'c'], 'a', 9), ['b', 'c', 'a']);
  assert.deepEqual(moveItem(['a', 'b', 'c'], 'b', 0), ['b', 'a', 'c']);
});
