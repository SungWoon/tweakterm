import { indexAfterClose, moveItem, neighborIndex } from './tab-order.js';

export class Tabs {
  #items = [];
  #create;
  #beforeStart;
  #onChange;
  #onReorder;
  #onEmpty;

  active = null;

  constructor({ create, beforeStart, onChange, onReorder, onEmpty }) {
    this.#create = create;
    this.#beforeStart = beforeStart;
    this.#onChange = onChange;
    this.#onReorder = onReorder;
    this.#onEmpty = onEmpty;
  }

  get items() {
    return this.#items;
  }

  find(id) {
    return this.#items.find((tab) => tab.id === id);
  }

  async open(profile) {
    const tab = await this.#create(profile);
    this.#items.push(tab);
    this.activate(tab);
    await this.#beforeStart(tab);
    tab.start();
  }

  activate(tab) {
    if (tab !== this.active) {
      this.active?.hide();
      this.active = tab;
    }
    tab.show();
    this.#onChange();
  }

  step(direction) {
    this.activate(this.#items[neighborIndex(this.#items.indexOf(this.active), direction, this.#items.length)]);
  }

  move(tab, index) {
    const moved = moveItem(this.#items, tab, index);
    if (moved.every((item, i) => item === this.#items[i])) return;
    this.#items = moved;
    this.#onReorder();
  }

  moveActive(direction) {
    this.move(this.active, Math.max(0, this.#items.indexOf(this.active) + direction));
  }

  close(tab) {
    const closed = this.#items.indexOf(tab);
    if (closed < 0) return;
    const next = indexAfterClose(this.#items.indexOf(this.active), closed, this.#items.length - 1);
    this.#items.splice(closed, 1);
    if (tab === this.active) this.active = null;
    tab.dispose();
    if (this.#items.length) this.activate(this.#items[next]);
    else this.#onEmpty();
  }
}
