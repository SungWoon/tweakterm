import { indexAfterClose, neighborIndex } from './tab-order.js';

export class Tabs {
  #items = [];
  #create;
  #onChange;
  #onEmpty;

  active = null;

  constructor({ create, onChange, onEmpty }) {
    this.#create = create;
    this.#onChange = onChange;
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
