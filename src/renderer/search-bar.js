import { button, h } from './settings/dom.js';

const MATCH_COLORS = {
  matchBackground: '#5c4a1e',
  matchOverviewRuler: '#d9a93a',
  activeMatchBackground: '#b5651d',
  activeMatchColorOverviewRuler: '#ff9f43',
};

export class SearchBar {
  #element;
  #input;
  #count;
  #activeTab;

  constructor(element, activeTab) {
    this.#element = element;
    this.#activeTab = activeTab;
    this.#input = h('input', { type: 'text', placeholder: '출력에서 찾기', spellcheck: false });
    this.#count = h('span', { className: 'count' });
    this.#input.addEventListener('input', () => this.#find(-1, true));
    element.addEventListener('keydown', (event) => {
      if (event.isComposing) return;
      if (event.key === 'Escape') this.close();
      else if (event.key === 'Enter' && event.target === this.#input) this.#find(event.shiftKey ? 1 : -1);
      else return;
      event.preventDefault();
    });
    element.append(
      this.#input,
      this.#count,
      button('↑', () => this.#find(-1), { title: '이전 (Enter)' }),
      button('↓', () => this.#find(1), { title: '다음 (Shift+Enter)' }),
      button('✕', () => this.close(), { title: '닫기 (Esc)' }),
    );
  }

  open() {
    this.#element.hidden = false;
    this.#input.focus();
    this.#input.select();
    if (this.#input.value) this.#find(-1, true);
  }

  close() {
    if (this.#element.hidden) return;
    this.#element.hidden = true;
    this.#activeTab()?.clearSearch();
    this.#activeTab()?.term.focus();
  }

  showResults({ resultIndex, resultCount }) {
    if (!this.#input.value) this.#count.textContent = '';
    else if (!resultCount) this.#count.textContent = '없음';
    else this.#count.textContent = resultIndex < 0 ? `${resultCount}개 이상` : `${resultIndex + 1}/${resultCount}`;
  }

  // Goes from the newest output upwards, because that is where one usually looks first.
  #find(direction, incremental = false) {
    this.#activeTab().search(this.#input.value, direction, { incremental, decorations: MATCH_COLORS });
    if (!this.#input.value) this.#count.textContent = '';
  }
}
