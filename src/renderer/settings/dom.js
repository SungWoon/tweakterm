export function h(tag, props = {}, ...children) {
  const element = Object.assign(document.createElement(tag), props);
  element.append(...children.filter((child) => child !== null));
  return element;
}

export const button = (label, onclick, props = {}) =>
  h('button', { type: 'button', textContent: label, onclick, ...props });

export function selectBox(options, value, onPick) {
  const select = h('select', {}, ...options.map(([id, label]) => h('option', { value: id, textContent: label })));
  select.value = value;
  select.onchange = () => onPick(select.value);
  return select;
}

export function nameAdder(placeholder, label, existing, onAdd) {
  const input = h('input', { type: 'text', placeholder, spellcheck: false });
  const submit = (event) => {
    event.preventDefault();
    const name = input.value.trim();
    if (!name || name === '__proto__' || existing.includes(name)) {
      input.setCustomValidity(name ? '이미 있거나 쓸 수 없는 이름입니다' : '이름을 입력하세요');
      input.reportValidity();
      return;
    }
    onAdd(name);
  };
  input.oninput = () => input.setCustomValidity('');
  return h('form', { className: 'adder', onsubmit: submit, noValidate: true }, input, h('button', { textContent: label }));
}
