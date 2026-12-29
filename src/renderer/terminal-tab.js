import { SearchAddon } from '../../node_modules/@xterm/addon-search/lib/addon-search.mjs';
import { Unicode11Addon } from '../../node_modules/@xterm/addon-unicode11/lib/addon-unicode11.mjs';
import { WebglAddon } from '../../node_modules/@xterm/addon-webgl/lib/addon-webgl.mjs';
import { Terminal } from '../../node_modules/@xterm/xterm/lib/xterm.mjs';
import { notificationText, TitleActivity } from './attention.js';
import { CropView } from './crop-view.js';
import { folderAt, installLinks } from './links.js';
import { plainTitle } from './plain-title.js';
import { terminalOptions } from './theme.js';

const { pty, clipboard, links } = window.host;

// ConPTY reports the executable path as the title until the program sets its own.
const EXECUTABLE_PATH = /^[a-z]:\\.*\.exe\s*$/i;

function createElement(className, parent) {
  const element = document.createElement('div');
  element.className = className;
  parent.append(element);
  return element;
}

export class TerminalTab {
  #element;
  #cropView;
  #search = new SearchAddon();
  #webgl = null;
  #hidingRows = true;
  #exited = false;
  needsAttention = false;
  #programTitle;
  #customTitle = '';

  constructor({ id, settings, icon, cwd }, { container, windowsBuild, onKey, onTitle, onAttention, onSearchResults }) {
    this.id = id;
    this.settings = settings;
    this.icon = icon;
    this.cwd = cwd;
    this.#programTitle = settings.profile;
    this.#element = createElement('pane', container);
    const clip = createElement('clip', this.#element);
    const slider = createElement('slider', clip);

    this.term = new Terminal({
      ...terminalOptions(settings),
      allowProposedApi: true,
      allowTransparency: true,
      windowsPty: { backend: 'conpty', buildNumber: windowsBuild },
    });
    this.term.loadAddon(new Unicode11Addon());
    this.term.unicode.activeVersion = '11';
    this.term.loadAddon(this.#search);
    this.term.open(slider);
    installLinks(this.term, { ...links, defaultFolder: cwd });
    this.#search.onDidChangeResults(onSearchResults);
    this.term.attachCustomKeyEventHandler(onKey);
    const activity = new TitleActivity();
    const attend = (message) => onAttention(this, message);
    this.term.onBell(() => attend('벨이 울렸습니다'));
    this.term.parser.registerOscHandler(9, (data) => {
      const text = notificationText(data);
      if (text) attend(text);
      return text !== null;
    });
    this.term.onTitleChange((title) => {
      this.#programTitle = !title || EXECUTABLE_PATH.test(title) ? this.settings.profile : title;
      onTitle();
      if (activity.stopped(title)) attend('작업을 끝냈거나 확인을 기다립니다');
    });
    this.#cropView = new CropView(this.term, { stage: this.#element, clip, slider });
  }

  get title() {
    return plainTitle(this.#customTitle) || plainTitle(this.#programTitle) || this.settings.profile;
  }

  // What it takes to open this tab again.
  get saved() {
    const { baseY, cursorY } = this.term.buffer.active;
    // Full-screen programs hide the prompt, so the last known folder is kept.
    this.cwd = folderAt(this.term, baseY + cursorY) ?? this.cwd;
    return {
      profile: this.settings.profile,
      name: this.#customTitle,
      cwd: this.cwd,
    };
  }

  // An empty name goes back to the title set by the program.
  rename(name) {
    this.#customTitle = name.trim();
  }

  get grid() {
    return this.#cropView.grid;
  }

  // Window size that shows the given number of columns and rows in this tab.
  windowSizeFor(grid) {
    const { width, height } = this.#cropView.sizeOf(grid);
    return {
      width: width + innerWidth - this.#element.clientWidth,
      height: height + innerHeight - this.#element.clientHeight,
    };
  }

  start() {
    this.#updateCrop();
    this.term.onData((data) => {
      if (!this.#exited) pty.input({ id: this.id, data });
    });
    this.term.onResize(({ cols, rows }) => pty.resize({ id: this.id, cols, rows }));
    pty.start({ id: this.id, cols: this.term.cols, rows: this.term.rows });
  }

  // Browsers cap the number of WebGL contexts, so only the shown tab holds one.
  show() {
    this.#element.hidden = false;
    if (!this.#webgl) {
      this.#webgl = new WebglAddon();
      this.#webgl.onContextLoss(() => this.#releaseWebgl());
      this.term.loadAddon(this.#webgl);
    }
    this.#layoutAfterPaint();
    this.term.focus();
  }

  hide() {
    // The keyup of a tab shortcut goes to the next tab; without it xterm ignores the next IME text.
    this.term.textarea.dispatchEvent(new KeyboardEvent('keyup'));
    this.#releaseWebgl();
    this.#element.hidden = true;
  }

  dispose() {
    this.#releaseWebgl();
    this.term.dispose();
    this.#element.remove();
  }

  receive(data) {
    this.term.write(data, () => pty.acknowledge({ id: this.id, length: data.length }));
  }

  fail(message) {
    this.#exited = true;
    this.term.write(`\x1b[?25h\x1b[0m\r\n\x1b[31m[${message}]\x1b[0m\r\n`);
  }

  applySettings(settings) {
    this.settings = settings;
    Object.assign(this.term.options, terminalOptions(settings));
    this.#updateCrop();
    this.#layoutAfterPaint();
  }

  search(text, direction, options) {
    if (!text) {
      this.clearSearch();
      return;
    }
    const found = direction < 0 ? this.#search.findPrevious(text, options) : this.#search.findNext(text, options);
    if (found) this.#cropView.reveal(this.term.getSelectionPosition().start.y);
  }

  clearSearch() {
    this.#search.clearDecorations();
    this.term.clearSelection();
  }

  toggleHide() {
    this.#hidingRows = !this.#hidingRows;
    this.#updateCrop();
  }

  copySelection() {
    if (!this.term.hasSelection()) return;
    clipboard.write(this.term.getSelection());
    this.term.clearSelection();
  }

  async paste() {
    this.term.paste(await clipboard.read());
  }

  #updateCrop() {
    const { hideTop, hideBottom, revealCursor } = this.settings.appearance;
    this.#cropView.configure({
      hideTop: this.#hidingRows ? hideTop : 0,
      hideBottom: this.#hidingRows ? hideBottom : 0,
      revealCursor,
    });
  }

  // Font metrics are only final after xterm has repainted.
  #layoutAfterPaint() {
    requestAnimationFrame(() => requestAnimationFrame(() => this.#cropView.layout()));
  }

  #releaseWebgl() {
    this.#webgl?.dispose();
    this.#webgl = null;
  }
}
