import { matchesSchema } from '../../config/schema.js';
import { h } from './dom.js';

const WRITE_DELAY_MS = 120;

function debounce(run) {
  let timer = null;
  return (value) => {
    clearTimeout(timer);
    timer = setTimeout(() => run(value), WRITE_DELAY_MS);
  };
}

function checkbox(_schema, save) {
  const input = h('input', { type: 'checkbox' });
  input.onchange = () => save(input.checked);
  return { element: input, set: (value) => { input.checked = value; } };
}

function choice({ options }, save) {
  const select = h('select', {}, ...options.map((name) => h('option', { value: name, textContent: name })));
  select.onchange = () => save(select.value);
  return { element: select, set: (value) => { select.value = value; } };
}

function numberBox(schema, save) {
  const { min, max, step } = schema;
  const input = h('input', { type: 'number', min, max, step });
  const write = debounce(save);
  // Typing 120 passes through 1 and 12, so sizes are only applied once the edit is finished.
  input[schema.applyWhenDone ? 'onchange' : 'oninput'] = () => {
    const valid = input.value !== '' && matchesSchema(schema, input.valueAsNumber);
    input.classList.toggle('invalid', !valid);
    if (valid) write(input.valueAsNumber);
  };
  return {
    element: input,
    set(value) {
      input.value = value;
      input.classList.remove('invalid');
    },
  };
}

function slider({ min, max, step }, save) {
  const input = h('input', { type: 'range', min, max, step });
  const output = h('output');
  const write = debounce(save);
  input.oninput = () => {
    output.textContent = input.value;
    write(input.valueAsNumber);
  };
  return {
    element: h('span', { className: 'slider-field' }, input, output),
    set(value) {
      input.value = value;
      output.textContent = value;
    },
  };
}

export function textBox(_schema, save) {
  const input = h('input', { type: 'text', spellcheck: false });
  input.onchange = () => save(input.value);
  return { element: input, set: (value) => { input.value = value; } };
}

export function createControl(schema, save) {
  if (schema.options) return choice(schema, save);
  if (schema.type === 'boolean') return checkbox(schema, save);
  if (schema.type === 'number') return (schema.step < 1 ? slider : numberBox)(schema, save);
  return textBox(schema, save);
}
