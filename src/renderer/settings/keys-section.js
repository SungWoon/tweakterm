import { formatShortcut } from '../keys.js';
import { button, h } from './dom.js';
import { duplicateShortcuts } from './model.js';

const LABELS = {
  newTab: '새 탭',
  closeTab: '탭 닫기',
  nextTab: '다음 탭',
  previousTab: '이전 탭',
  renameTab: '탭 이름 바꾸기',
  moveTabLeft: '탭을 왼쪽으로',
  moveTabRight: '탭을 오른쪽으로',
  find: '출력에서 찾기',
  toggleHide: '줄 숨김 켜기/끄기',
  toggleTitleBar: '제목 표시줄 켜기/끄기',
  minimize: '창 내리기',
  newWindow: '새 창',
  openSettings: '설정 화면',
  openConfig: '설정 파일 열기',
  copy: '복사',
  paste: '붙여넣기',
};

export class KeysSection {
  label = '단축키';

  #context;

  constructor(context) {
    this.#context = context;
  }

  structure() {
    return null;
  }

  build() {
    const rows = Object.entries(LABELS).map(([key, label]) => this.#row(key, label));
    return {
      element: h('div', {},
        h('p', { textContent: '칸을 누르고 새 단축키를 입력하세요. Backspace는 단축키를 없앱니다.' }),
        ...rows.map((row) => row.element)),
      sync(next) {
        const keys = { ...next.defaults.keys, ...next.user.keys };
        const duplicates = duplicateShortcuts(keys);
        rows.forEach((row) => row.sync(keys, duplicates, next.defaults.keys));
      },
    };
  }

  #row(key, label) {
    const input = h('input', { type: 'text', readOnly: true, placeholder: '없음' });
    const note = h('small');
    const reset = button('↺', () => this.#context.save(['keys', key], undefined), {
      className: 'reset',
      title: '기본값으로 되돌리기',
    });
    input.onkeydown = (event) => {
      if (event.code === 'Escape' || (event.code === 'Tab' && !event.ctrlKey)) return;
      event.preventDefault();
      event.stopPropagation();
      const shortcut = event.code === 'Backspace' ? '' : formatShortcut(event);
      if (shortcut !== null) this.#context.save(['keys', key], shortcut);
    };
    return {
      element: h('div', { className: 'field' },
        h('label', { className: 'row' }, h('span', { textContent: label }), input), reset, note),
      sync(keys, duplicates, defaults) {
        input.value = keys[key];
        reset.style.visibility = keys[key] === defaults[key] ? 'hidden' : 'visible';
        note.textContent = duplicates.has(keys[key]) ? '다른 동작과 겹칩니다' : '';
      },
    };
  }
}
