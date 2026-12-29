import { button, h, nameAdder, selectBox } from './dom.js';
import { appearanceEntry, isBuiltInScheme, schemeColors, schemeNames } from './model.js';

const LABELS = {
  background: '배경',
  foreground: '글자',
  cursor: '커서',
  selectionBackground: '선택 영역',
  black: '검정',
  red: '빨강',
  green: '초록',
  yellow: '노랑',
  blue: '파랑',
  magenta: '자홍',
  cyan: '청록',
  white: '흰색',
  brightBlack: '밝은 검정',
  brightRed: '밝은 빨강',
  brightGreen: '밝은 초록',
  brightYellow: '밝은 노랑',
  brightBlue: '밝은 파랑',
  brightMagenta: '밝은 자홍',
  brightCyan: '밝은 청록',
  brightWhite: '밝은 흰색',
};

export class ColorsSection {
  label = '색';

  #context;
  #scheme = null;

  constructor(context) {
    this.#context = context;
  }

  structure(config) {
    return schemeNames(config);
  }

  build(config) {
    const names = schemeNames(config);
    if (!names.includes(this.#scheme)) {
      const current = appearanceEntry(config, this.#context.activeProfile(), 'colorScheme').value;
      this.#scheme = names.includes(current) ? current : names[0];
    }
    const scheme = this.#scheme;
    const picker = selectBox(names.map((name) => [name, name]), scheme, (name) => {
      this.#scheme = name;
      this.#context.rebuild();
    });
    const inputs = Object.keys(LABELS).map((key) => {
      const input = h('input', { type: 'color' });
      input.onchange = () => this.#context.save(['colorSchemes', scheme, key], input.value);
      return [key, input];
    });
    const adder = nameAdder('새 색상표 이름', '복사해서 추가', names, async (name) => {
      this.#scheme = name;
      await this.#context.save(['colorSchemes', name], schemeColors(this.#context.config(), scheme));
    });
    const remove = button(isBuiltInScheme(config, scheme) ? '원래 색으로 되돌리기' : '이 색상표 삭제', () =>
      this.#context.save(['colorSchemes', scheme], undefined));
    return {
      element: h('div', {},
        h('label', { className: 'row' }, h('span', { textContent: '편집할 색상표' }), picker),
        h('div', { className: 'colors' },
          ...inputs.map(([key, input]) => h('label', {}, input, h('span', { textContent: LABELS[key] })))),
        remove,
        adder),
      sync(next) {
        const colors = schemeColors(next, scheme);
        for (const [key, input] of inputs) input.value = colors[key];
      },
    };
  }
}
