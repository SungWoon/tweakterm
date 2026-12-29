import { isObject } from './validate.js';

const EDITABLE = ['defaultProfile', 'window', 'behavior', 'appearance', 'profiles', 'keys', 'colorSchemes'];

function seed(defaults, user, [section, name, key]) {
  // A user file without profiles runs on the default ones; editing one must not drop the rest.
  if (section === 'profiles' && user.profiles === undefined) user.profiles = structuredClone(defaults.profiles);
  // A color scheme in the user file replaces the built-in one, so start from its full set of colors.
  if (section === 'colorSchemes' && key && Object.hasOwn(defaults.colorSchemes, name)) {
    user.colorSchemes ??= {};
    user.colorSchemes[name] ??= structuredClone(defaults.colorSchemes[name]);
  }
}

// Returns a copy of the user config with the value at path replaced, or removed when it is undefined.
export function changeConfig(defaults, user, path, value) {
  if (!EDITABLE.includes(path[0]) || path.includes('__proto__')) throw new Error(`cannot edit ${path.join('.')}`);
  const next = structuredClone(user);
  seed(defaults, next, path);
  let target = next;
  for (const key of path.slice(0, -1)) {
    if (!Object.hasOwn(target, key)) {
      if (value === undefined) return next;
      target[key] = {};
    }
    target = target[key];
    if (!isObject(target)) throw new Error(`${key} must be an object`);
  }
  if (value === undefined) delete target[path.at(-1)];
  else target[path.at(-1)] = value;
  return next;
}
