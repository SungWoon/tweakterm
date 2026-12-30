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

const IME_KEY_CODE = 229;

// A Korean IME may claim Ctrl+letter. xterm then skips the key, so Ctrl+C would not reach the program.
export function createImeControlKeys(send) {
  let sentCode = null;
  // Returns true when the event is dealt with and xterm must not see it.
  return ({ type, code, keyCode, ctrlKey, shiftKey, altKey, metaKey }) => {
    if (type === 'keyup' && code === sentCode) sentCode = null;
    if (type !== 'keydown' || !ctrlKey || shiftKey || altKey || metaKey || !/^Key[A-Z]$/.test(code)) return false;
    // The IME may pass the same press on afterwards; sending it twice would quit some programs.
    if (keyCode !== IME_KEY_CODE) return code === sentCode;
    sentCode = code;
    send(String.fromCharCode(code.charCodeAt(3) - 64));
    return true;
  };
}
