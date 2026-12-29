export function neighborIndex(index, step, count) {
  return (index + step + count) % count;
}

export function indexAfterClose(activeIndex, closedIndex, remaining) {
  if (closedIndex < activeIndex) return activeIndex - 1;
  return Math.min(activeIndex, remaining - 1);
}
