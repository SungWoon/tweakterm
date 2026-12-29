import { APPEARANCE_SCHEMA, BEHAVIOR_SCHEMA, matchesSchema, WINDOW_SCHEMA } from './schema.js';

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

const schemaPicker = (schema) => (source, path, errors) =>
  pick(source, path, errors, (key) => Object.hasOwn(schema, key) && ((value) => matchesSchema(schema[key], value)));

export const pickAppearance = schemaPicker(APPEARANCE_SCHEMA);

export const pickBehavior = schemaPicker(BEHAVIOR_SCHEMA);

export const pickWindow = schemaPicker(WINDOW_SCHEMA);

export const pickColors = (source, path, errors) => pick(source, path, errors, () => color);

export const pickKeys = (source, known, errors) =>
  pick(source, 'keys', errors, (key) => Object.hasOwn(known, key) && text);

export const pickLaunch = ({ appearance, ...launch }, path, errors) =>
  pick(launch, path, errors, (key) => ({
    command: (v) => text(v) && v.length > 0,
    args: (v) => Array.isArray(v) && v.every(text),
    cwd: text,
    icon: text,
    env: (v) => isObject(v) && Object.values(v).every(text),
  })[key]);

export { isObject };
