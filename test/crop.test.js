import assert from 'node:assert/strict';
import test from 'node:test';
import { bottomBelowCursor, cellPixels, centerOffset, firstVisibleRow, measureRows } from '../src/renderer/crop.js';

test('hidden rows are added on top of the rows that fit', () => {
  assert.deepEqual(measureRows(370, 10, { hideTop: 1, hideBottom: 2 }), { visible: 37, total: 40 });
});

test('at least one row stays visible', () => {
  assert.equal(measureRows(3, 10, { hideTop: 0, hideBottom: 0 }).visible, 1);
});

test('the top edge hides its rows unless the cursor is in them', () => {
  assert.equal(firstVisibleRow({ hideTop: 5 }), 5);
  assert.equal(firstVisibleRow({ hideTop: 5, cursorRow: 39 }), 5);
  assert.equal(firstVisibleRow({ hideTop: 5, cursorRow: 2 }), 2);
});

test('the bottom edge stops right below the cursor', () => {
  assert.equal(bottomBelowCursor(2, { rows: 42, cursorRow: 38 }), 2);
  assert.equal(bottomBelowCursor(6, { rows: 45, cursorRow: 41 }), 3);
  assert.equal(bottomBelowCursor(3, { rows: 42, cursorRow: 41 }), 0);
});

test('the oldest scrollback row is reachable', () => {
  assert.equal(firstVisibleRow({ hideTop: 5, atOldest: true }), 0);
});

test('leftover space is split evenly on whole device pixels', () => {
  assert.equal(centerOffset(32, 600, 580, 1), 10);
  assert.equal(centerOffset(0, 602, 589, 1.5) * 1.5, 10);
  assert.equal(centerOffset(0, 10, 20, 1), 0);
  assert.equal(((7 + centerOffset(7, 600, 580, 1.5)) * 1.5) % 1, 0);
});

test('cell size ignores rounding but not a canvas of another size', () => {
  assert.equal(cellPixels(1066, 41), 26);
  assert.equal(cellPixels(1067, 41), 26);
  assert.equal(cellPixels(1066, 42), null);
  assert.equal(cellPixels(0, 42), null);
});
