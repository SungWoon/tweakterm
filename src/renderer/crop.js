export function measureRows(availableHeight, cellHeight, { hideTop, hideBottom }) {
  const visible = Math.max(1, Math.floor(availableHeight / cellHeight + 0.01));
  return { visible, total: visible + hideTop + hideBottom };
}

// start is the position of the available space in the window; the result ends on a whole device pixel.
export function centerOffset(start, available, used, pixelRatio) {
  const centered = start + Math.max(0, available - used) / 2;
  return Math.round(centered * pixelRatio) / pixelRatio - start;
}

// Cells are whole device pixels, but the canvas may be off by a pixel after rounding to CSS pixels.
// Returns null when the canvas still has the size of an earlier grid.
export function cellPixels(canvasSize, count) {
  const pixels = Math.round(canvasSize / count);
  return pixels > 0 && Math.abs(canvasSize - pixels * count) <= 2 ? pixels : null;
}

export function firstVisibleRow({ hideTop, cursorRow = null, atOldest = false }) {
  if (atOldest) return 0;
  return cursorRow === null ? hideTop : Math.min(hideTop, cursorRow);
}

// Hides fewer rows at the bottom rather than hiding the cursor, so the top edge never has to move.
export function bottomBelowCursor(hideBottom, { rows, cursorRow }) {
  return Math.min(hideBottom, rows - 1 - cursorRow);
}
