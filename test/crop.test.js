import assert from 'node:assert/strict';
import test from 'node:test';
import { firstVisibleRow, measureRows } from '../src/renderer/crop.js';

test('hidden rows are added on top of the rows that fit', () => {
  assert.deepEqual(measureRows(370, 10, { hideTop: 1, hideBottom: 2 }), { visible: 37, total: 40 });
});

test('at least one row stays visible', () => {
  assert.equal(measureRows(3, 10, { hideTop: 0, hideBottom: 0 }).visible, 1);
});

test('the view starts below the hidden top rows', () => {
  assert.equal(firstVisibleRow({ hideTop: 1, visible: 37 }), 1);
  assert.equal(firstVisibleRow({ hideTop: 1, visible: 37, cursorRow: 37 }), 1);
});

test('the view slides just far enough to show the cursor', () => {
  assert.equal(firstVisibleRow({ hideTop: 2, visible: 37, cursorRow: 0 }), 0);
  assert.equal(firstVisibleRow({ hideTop: 1, visible: 37, cursorRow: 39 }), 3);
});

test('the oldest scrollback row is reachable', () => {
  assert.equal(firstVisibleRow({ hideTop: 5, visible: 37, atOldest: true }), 0);
});
