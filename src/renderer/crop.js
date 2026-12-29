export function measureRows(availableHeight, cellHeight, { hideTop, hideBottom }) {
  const visible = Math.max(1, Math.floor(availableHeight / cellHeight + 0.01));
  return { visible, total: visible + hideTop + hideBottom };
}

export function centerOffset(available, used, pixelRatio) {
  return Math.round((Math.max(0, available - used) / 2) * pixelRatio) / pixelRatio;
}

export function firstVisibleRow({ hideTop, visible, cursorRow = null, atOldest = false }) {
  if (atOldest) return 0;
  if (cursorRow === null) return hideTop;
  if (cursorRow < hideTop) return cursorRow;
  return Math.max(hideTop, cursorRow - visible + 1);
}
