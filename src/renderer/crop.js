export function measureRows(availableHeight, cellHeight, { hideTop, hideBottom }) {
  const visible = Math.max(1, Math.floor(availableHeight / cellHeight + 0.01));
  return { visible, total: visible + hideTop + hideBottom };
}

export function centerOffset(available, used, pixelRatio) {
  return Math.round((Math.max(0, available - used) / 2) * pixelRatio) / pixelRatio;
}

export function firstVisibleRow({ hideTop, cursorRow = null, atOldest = false }) {
  if (atOldest) return 0;
  return cursorRow === null ? hideTop : Math.min(hideTop, cursorRow);
}

// Hides fewer rows at the bottom rather than hiding the cursor, so the top edge never has to move.
export function bottomBelowCursor(hideBottom, { rows, cursorRow }) {
  return Math.min(hideBottom, rows - 1 - cursorRow);
}
