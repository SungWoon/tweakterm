import { AppearanceSection } from './appearance-section.js';
import { BehaviorSection } from './behavior-section.js';
import { ColorsSection } from './colors-section.js';
import { button, h } from './dom.js';
import { KeysSection } from './keys-section.js';
import { ProfilesSection } from './profiles-section.js';

export class SettingsPanel {
  #element;
  #host;
  #onClose;
  #onError;
  #activeProfile;
  #sections;
  #current;
  #config = null;
  #view = null;
  #structure = null;

  constructor(element, { host, activeProfile, currentGrid, onClose, onError }) {
    this.#element = element;
    this.#host = host;
    this.#activeProfile = activeProfile;
    this.#onClose = onClose;
    this.#onError = onError;
    const context = {
      config: () => this.#config,
      save: (path, value) => this.#save(path, value),
      rebuild: () => this.#rebuild(),
      pickFile: (kind) => host.config.pickFile(kind),
      activeProfile,
      currentGrid,
    };
    this.#sections = [AppearanceSection, ColorsSection, ProfilesSection, BehaviorSection, KeysSection]
      .map((Section) => new Section(context));
    [this.#current] = this.#sections;
    element.addEventListener('keydown', (event) => {
      if (event.key === 'Escape') this.close();
    });
    host.config.onChange((config) => this.#update(config));
  }

  get isOpen() {
    return !this.#element.hidden;
  }

  async open() {
    this.#config = await this.#host.config.read();
    this.#element.hidden = false;
    this.#rebuild();
    this.#element.focus();
  }

  close() {
    if (!this.isOpen) return;
    // Blurring commits a text field that is still being edited.
    document.activeElement?.blur();
    this.#element.hidden = true;
    this.#onClose();
  }

  toggle() {
    if (this.isOpen) this.close();
    else this.open();
  }

  refresh() {
    if (this.isOpen) this.#view.sync(this.#config);
  }

  async #save(path, value) {
    const error = await this.#host.config.update(path, value);
    if (error) this.#onError(error);
  }

  #update(config) {
    this.#config = config;
    if (!this.isOpen) return;
    if (JSON.stringify(this.#current.structure(config)) === this.#structure) this.#view.sync(config);
    else this.#rebuild();
  }

  #rebuild() {
    this.#structure = JSON.stringify(this.#current.structure(this.#config));
    this.#view = this.#current.build(this.#config);
    const nav = h('nav', {}, ...this.#sections.map((section) =>
      button(section.label, () => {
        this.#current = section;
        this.#rebuild();
      }, { ariaPressed: String(section === this.#current) })));
    const content = h('div', { className: 'content' }, this.#view.element);
    this.#element.replaceChildren(
      h('header', {},
        h('h2', { textContent: '설정' }),
        button('파일 열기', () => this.#host.openConfig()),
        button('닫기', () => this.close())),
      nav,
      content,
    );
    this.#view.sync(this.#config);
  }
}
