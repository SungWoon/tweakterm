const number = (min, max, step = 1) => ({ type: 'number', min, max, step });
const flag = { type: 'boolean' };
const text = { type: 'string' };

export const APPEARANCE_SCHEMA = {
  hideTop: { ...number(0, 50), integer: true },
  hideBottom: { ...number(0, 50), integer: true },
  revealCursor: flag,
  titleBar: flag,
  padding: number(0, 200),
  opacity: number(0.2, 1, 0.01),
  backgroundImage: text,
  backgroundImageOpacity: number(0, 1, 0.01),
  fontFamily: text,
  fontSize: number(6, 72),
  lineHeight: number(1, 3, 0.05),
  cursorStyle: { type: 'string', options: ['bar', 'block', 'underline'] },
  cursorBlink: flag,
  scrollback: number(0, 1000000, 1000),
  colorScheme: text,
};

// Size of a new window in visible columns and rows.
export const WINDOW_SCHEMA = {
  cols: { ...number(40, 500), integer: true, applyWhenDone: true },
  rows: { ...number(5, 200), integer: true, applyWhenDone: true },
};

export const BEHAVIOR_SCHEMA = {
  restoreTabs: flag,
  desktopNotifications: flag,
};

export function matchesSchema({ type, min, max, integer, options }, value) {
  if (type === 'number') {
    return Number.isFinite(value) && value >= min && value <= max && (!integer || Number.isInteger(value));
  }
  return typeof value === type && (!options || options.includes(value));
}
