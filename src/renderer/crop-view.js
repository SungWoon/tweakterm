import { bottomBelowCursor, cellPixels, centerOffset, firstVisibleRow, measureRows } from './crop.js';

const SETTLE_MS = 150;

export class CropView {
  #term;
  #stage;
  #clip;
  #slider;
  #crop = { hideTop: 0, hideBottom: 0 };
  #revealCursor = true;
  #cursorShown = true;
  #visible = 1;
  #cell = { width: 0, height: 0 };
  #bottom = 0;
  #revealedRow = null;
  #position = '';
  #timer = null;

  constructor(term, { stage, clip, slider }) {
    this.#term = term;
    this.#stage = stage;
    this.#clip = clip;
    this.#slider = slider;
    this.#trackCursorVisibility();
    new ResizeObserver(() => this.layout()).observe(stage);
    term.onScroll(() => this.#slide());
    term.onRender(() => {
      const { height, width } = this.#cell;
      const cell = this.#cellSize();
      if (cell.height !== height || cell.width !== width) this.layout();
      this.#watchCursor();
    });
    // Rendering pauses while the window is covered, but output keeps moving the cursor.
    term.onWriteParsed(() => this.#watchCursor());
    term.buffer.onBufferChange(() => {
      this.#bottom = this.#crop.hideBottom;
      this.layout();
    });
  }

  configure({ hideTop, hideBottom, revealCursor }) {
    this.#crop = { hideTop, hideBottom };
    this.#revealCursor = revealCursor;
    this.#bottom = hideBottom;
    this.#revealedRow = null;
    this.#position = '';
    this.layout();
  }

  get grid() {
    return { cols: this.#term.cols, rows: this.#visible };
  }

  // Pane size that fits the given number of visible columns and rows.
  sizeOf({ cols, rows }) {
    const { width, height } = this.#cellSize();
    return { width: cols * width, height: rows * height };
  }

  // Scrolls when a buffer row is on the screen of the program but hidden by the crop.
  reveal(line) {
    const row = line - this.#term.buffer.active.viewportY;
    const { hideTop } = this.#crop;
    if (row < hideTop) this.#term.scrollLines(row - hideTop);
    else if (row >= hideTop + this.#visible) this.#term.scrollLines(row - hideTop - this.#visible + 1);
  }

  layout() {
    const { width, height } = this.#cellSize();
    if (!width || !height || !this.#stage.clientHeight) return;
    const { visible, total } = measureRows(this.#stage.clientHeight, height, {
      hideTop: this.#crop.hideTop,
      hideBottom: this.#bottom,
    });
    const cols = Math.max(2, Math.floor(this.#stage.clientWidth / width));
    this.#visible = visible;
    if (cols !== this.#term.cols || total !== this.#term.rows) this.#term.resize(cols, total);
    this.#center(cols * width, visible * height);
    // xterm updates its element size on the next paint, so reuse the size measured above.
    this.#slide(height);
  }

  // TUIs move the cursor around while repainting; only react once it has stayed in place.
  #watchCursor() {
    const { rows, buffer: { active } } = this.#term;
    const position = [rows, active.cursorY, active.viewportY, active.baseY, this.#cursorShown].join();
    if (position === this.#position) return;
    this.#position = position;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.#keepCursorVisible(), SETTLE_MS);
  }

  #keepCursorVisible() {
    const { rows, buffer: { active: { baseY, viewportY, cursorY } } } = this.#term;
    if (this.#revealCursor && this.#cursorShown && viewportY === baseY) {
      this.#revealedRow = cursorY;
      const bottom = bottomBelowCursor(this.#crop.hideBottom, { rows, cursorRow: cursorY });
      if (bottom !== this.#bottom) {
        this.#bottom = bottom;
        this.layout();
        return;
      }
    } else {
      this.#revealedRow = null;
    }
    this.#slide();
  }

  // Rows and columns rarely fill the pane exactly; split the rest evenly between the sides.
  #center(width, height) {
    const { style } = this.#clip;
    const { left, top } = this.#stage.getBoundingClientRect();
    style.width = `${width}px`;
    style.left = `${centerOffset(left, this.#stage.clientWidth, width, devicePixelRatio)}px`;
    style.top = `${centerOffset(top, this.#stage.clientHeight, height, devicePixelRatio)}px`;
  }

  #slide(height = this.#cellSize().height) {
    if (!height) return;
    const { baseY, viewportY } = this.#term.buffer.active;
    const first = firstVisibleRow({
      hideTop: this.#crop.hideTop,
      cursorRow: viewportY === baseY ? this.#revealedRow : null,
      atOldest: baseY > 0 && viewportY === 0,
    });
    this.#clip.style.height = `${this.#visible * height}px`;
    this.#slider.style.transform = `translateY(${-first * height}px)`;
  }

  #cellSize() {
    const screen = this.#slider.querySelector('.xterm-screen');
    if (!screen) return { width: 0, height: 0 };
    const { cols, rows } = this.#term;
    const canvases = screen.querySelectorAll('canvas');
    if (!canvases.length) return { width: screen.offsetWidth / cols, height: screen.offsetHeight / rows };

    const width = cellPixels(canvases[0].width, cols);
    const height = cellPixels(canvases[0].height, rows);
    if (width && height) {
      this.#cell = { width: width / devicePixelRatio, height: height / devicePixelRatio };
      // xterm rounds these to whole CSS pixels, which shifts rows off the pixel grid when scaled.
      for (const { style } of [screen, ...canvases]) {
        style.width = `${cols * this.#cell.width}px`;
        style.height = `${rows * this.#cell.height}px`;
      }
    }
    return this.#cell;
  }

  #trackCursorVisibility() {
    const track = (final, shown) =>
      this.#term.parser.registerCsiHandler({ prefix: '?', final }, (params) => {
        if (params.includes(25)) this.#cursorShown = shown;
        return false;
      });
    track('h', true);
    track('l', false);
    this.#term.parser.registerEscHandler({ final: 'c' }, () => {
      this.#cursorShown = true;
      return false;
    });
  }
}
