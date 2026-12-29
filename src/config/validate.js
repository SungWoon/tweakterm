const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
const text = (v) => typeof v === 'string';
const flag = (v) => typeof v === 'boolean';
const number = (min, max) => (v) => Number.isFinite(v) && v >= min && v <= max;
const rowCount = (v) => Number.isInteger(v) && v >= 0 && v <= 50;
const oneOf = (...values) => (v) => values.includes(v);
const color = (v) => text(v) && /^#[0-9a-f]{6}$/i.test(v);

const APPEARANCE_RULES = {
  hideTop: rowCount,
  hideBottom: rowCount,
  revealCursor: flag,
  titleBar: flag,
  padding: number(0, 200),
  opacity: number(0.2, 1),
  backgroundImage: text,
  backgroundImageOpacity: number(0, 1),
  fontFamily: text,
  fontSize: number(6, 72),
  lineHeight: number(1, 3),
  cursorStyle: oneOf('bar', 'block', 'underline'),
  cursorBlink: flag,
  scrollback: number(0, 1000000),
  colorScheme: text,
};

function pick(source, path, errors, ruleFor) {
  if (source === undefined) return {};
  if (!isObject(source)) {
    errors.push(`${path} must be an object`);
    return {};
  }
  const valid = {};
  for (const [key, value] of Object.entries(source)) {
    const rule = ruleFor(key);
    if (!rule) errors.push(`${path}.${key} is not a known setting`);
    else if (!rule(value)) errors.push(`${path}.${key} has an invalid value: ${JSON.stringify(value)}`);
    else valid[key] = value;
  }
  return valid;
}

export const pickAppearance = (source, path, errors) =>
  pick(source, path, errors, (key) => Object.hasOwn(APPEARANCE_RULES, key) && APPEARANCE_RULES[key]);

export const pickColors = (source, path, errors) => pick(source, path, errors, () => color);

export const pickKeys = (source, known, errors) =>
  pick(source, 'keys', errors, (key) => Object.hasOwn(known, key) && text);

export const pickLaunch = ({ appearance, ...launch }, path, errors) =>
  pick(launch, path, errors, (key) => ({
    command: (v) => text(v) && v.length > 0,
    args: (v) => Array.isArray(v) && v.every(text),
    cwd: text,
    env: (v) => isObject(v) && Object.values(v).every(text),
  })[key]);

export { isObject };
