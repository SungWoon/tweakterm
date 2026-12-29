const MODIFIERS = { ctrl: 'ctrlKey', shift: 'shiftKey', alt: 'altKey', win: 'metaKey' };

function toCode(key) {
  if (/^[a-z]$/i.test(key)) return `Key${key.toUpperCase()}`;
  if (/^\d$/.test(key)) return `Digit${key}`;
  return key;
}

// Matches on event.code so shortcuts keep working while a Korean IME is active.
export function parseShortcut(shortcut) {
  const wanted = { ctrlKey: false, shiftKey: false, altKey: false, metaKey: false };
  let code = null;
  for (const part of shortcut.split('+').map((p) => p.trim()).filter(Boolean)) {
    const modifier = MODIFIERS[part.toLowerCase()];
    if (modifier) wanted[modifier] = true;
    else code = toCode(part);
  }
  return (event) =>
    code !== null && event.code === code && Object.entries(wanted).every(([name, on]) => event[name] === on);
}

const MODIFIER_CODE = /^(Control|Shift|Alt|Meta)(Left|Right)$/;

// Returns null while the pressed keys do not form a usable shortcut yet.
export function formatShortcut({ code, ctrlKey, shiftKey, altKey, metaKey }) {
  if (!code || MODIFIER_CODE.test(code)) return null;
  if (!ctrlKey && !altKey && !metaKey && !/^F\d+$/.test(code)) return null;
  const modifiers = [[ctrlKey, 'Ctrl'], [shiftKey, 'Shift'], [altKey, 'Alt'], [metaKey, 'Win']];
  const key = code.replace(/^Key(?=[A-Z]$)|^Digit(?=\d$)/, '');
  return [...modifiers.filter(([on]) => on).map(([, name]) => name), key].join('+');
}

export function createKeymap(keys, actions) {
  const bindings = Object.entries(keys)
    .filter(([name]) => actions[name])
    .map(([name, shortcut]) => ({ matches: parseShortcut(shortcut), run: actions[name] }));
  return (event) => bindings.find(({ matches }) => matches(event))?.run;
}
