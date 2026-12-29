export function neighborIndex(index, step, count) {
  return (index + step + count) % count;
}

export function indexAfterClose(activeIndex, closedIndex, remaining) {
  if (closedIndex < activeIndex) return activeIndex - 1;
  return Math.min(activeIndex, remaining - 1);
}

export function dropIndex(otherCenters, pointerX) {
  return otherCenters.filter((center) => center < pointerX).length;
}

export function moveItem(items, item, index) {
  const moved = items.filter((other) => other !== item);
  moved.splice(Math.max(0, Math.min(index, moved.length)), 0, item);
  return moved;
}
