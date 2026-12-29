import { APPEARANCE_SCHEMA, matchesSchema } from './appearance-schema.js';

const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
const text = (v) => typeof v === 'string';
const color = (v) => text(v) && /^#[0-9a-f]{6}$/i.test(v);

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
  pick(source, path, errors, (key) =>
    Object.hasOwn(APPEARANCE_SCHEMA, key) && ((value) => matchesSchema(APPEARANCE_SCHEMA[key], value)));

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
