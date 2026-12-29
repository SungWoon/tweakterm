import { dropIndex } from './tab-order.js';

const LEFT_BUTTON = 0;
const MIDDLE_BUTTON = 1;
const DRAG_THRESHOLD_PX = 5;

export class TabStrip {
  #container;
  #handlers;
  #elements = new Map();
  #drag = null;

  constructor(container, { onSelect, onClose, onMove, onRename }) {
    this.#container = container;
    this.#handlers = { onSelect, onClose, onMove, onRename };
    container.addEventListener('pointermove', (event) => this.#dragTo(event));
    container.addEventListener('pointerup', () => this.#endDrag());
    container.addEventListener('pointercancel', () => this.#endDrag());
  }

  render({ items, active }) {
    for (const [tab, element] of this.#elements) {
      if (items.includes(tab)) continue;
      element.remove();
      this.#elements.delete(tab);
    }
    items.forEach((tab, index) => {
      if (!this.#elements.has(tab)) this.#elements.set(tab, this.#createElement(tab));
      const element = this.#elements.get(tab);
      element.ariaSelected = String(tab === active);
      element.classList.toggle('attention', tab.needsAttention);
      element.title = tab.title;
      element.querySelector('.tab-title').textContent = tab.title;
      const icon = element.querySelector('.tab-icon');
      icon.hidden = !tab.icon;
      if (tab.icon && icon.src !== tab.icon) icon.src = tab.icon;
      const current = this.#container.children[index];
      if (current !== element) this.#container.insertBefore(element, current ?? null);
    });
  }

  editTitle(tab) {
    const title = this.#elements.get(tab)?.querySelector('.tab-title');
    if (!title || title.hidden) return;
    const input = document.createElement('input');
    input.className = 'tab-name';
    input.value = tab.title;
    input.spellcheck = false;

    const finish = (name) => {
      if (title.hidden === false) return;
      title.hidden = false;
      input.remove();
      this.#handlers.onRename(tab, name);
    };
    input.addEventListener('pointerdown', (event) => event.stopPropagation());
    input.addEventListener('blur', () => finish(input.value === tab.title ? null : input.value));
    input.addEventListener('keydown', (event) => {
      if (event.isComposing) return;
      if (event.key === 'Enter') input.blur();
      if (event.key === 'Escape') finish(null);
    });
    title.hidden = true;
    title.after(input);
    input.focus();
    input.select();
  }

  #createElement(tab) {
    const element = document.createElement('div');
    element.className = 'tab';
    element.role = 'tab';

    const icon = document.createElement('img');
    icon.className = 'tab-icon';
    icon.alt = '';
    icon.draggable = false;

    const title = document.createElement('span');
    title.className = 'tab-title';

    const close = document.createElement('button');
    close.className = 'tab-close';
    close.ariaLabel = 'Close tab';
    close.tabIndex = -1;
    close.textContent = '\uE8BB';
    close.addEventListener('pointerdown', (event) => event.stopPropagation());
    close.addEventListener('click', () => this.#handlers.onClose(tab));

    element.addEventListener('pointerdown', (event) => {
      if (event.button !== LEFT_BUTTON) return;
      this.#handlers.onSelect(tab);
      this.#drag = { tab, startX: event.clientX, moving: false };
    });
    title.addEventListener('dblclick', () => this.editTitle(tab));
    element.addEventListener('auxclick', (event) => {
      if (event.button === MIDDLE_BUTTON) this.#handlers.onClose(tab);
    });
    element.append(icon, title, close);
    return element;
  }

  #dragTo({ pointerId, clientX }) {
    if (!this.#drag) return;
    const { tab, startX } = this.#drag;
    if (!this.#drag.moving) {
      if (Math.abs(clientX - startX) < DRAG_THRESHOLD_PX) return;
      this.#drag.moving = true;
      // The container keeps the capture because reordering re-inserts the tab element itself.
      this.#container.setPointerCapture(pointerId);
      this.#elements.get(tab)?.classList.add('dragging');
    }
    const centers = [...this.#container.children]
      .filter((element) => element !== this.#elements.get(tab))
      .map((element) => element.getBoundingClientRect())
      .map(({ left, width }) => left + width / 2);
    this.#handlers.onMove(tab, dropIndex(centers, clientX));
  }

  #endDrag() {
    this.#elements.get(this.#drag?.tab)?.classList.remove('dragging');
    this.#drag = null;
  }
}
