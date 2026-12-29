import { centerOffset, firstVisibleRow, measureRows } from './crop.js';

const SETTLE_MS = 60;

export class CropView {
  #term;
  #stage;
  #clip;
  #slider;
  #crop = { hideTop: 0, hideBottom: 0 };
  #revealCursor = true;
  #cursorShown = true;
  #visible = 1;
  #timer = null;

  constructor(term, { stage, clip, slider }) {
    this.#term = term;
    this.#stage = stage;
    this.#clip = clip;
    this.#slider = slider;
    this.#trackCursorVisibility();
    new ResizeObserver(() => this.layout()).observe(stage);
    term.onScroll(() => this.#slide());
    // TUIs move the cursor around while repainting; only follow it once it has settled.
    term.onRender(() => {
      clearTimeout(this.#timer);
      this.#timer = setTimeout(() => this.#slide(), SETTLE_MS);
    });
  }

  configure({ hideTop, hideBottom, revealCursor }) {
    this.#crop = { hideTop, hideBottom };
    this.#revealCursor = revealCursor;
    this.layout();
  }

  layout() {
    const { width, height } = this.#cellSize();
    if (!width || !height || !this.#stage.clientHeight) return;
    const { visible, total } = measureRows(this.#stage.clientHeight, height, this.#crop);
    const cols = Math.max(2, Math.floor(this.#stage.clientWidth / width));
    this.#visible = visible;
    if (cols !== this.#term.cols || total !== this.#term.rows) this.#term.resize(cols, total);
    this.#center(cols * width, visible * height);
    // xterm updates its element size on the next paint, so reuse the size measured above.
    this.#slide(height);
  }

  // Rows and columns rarely fill the pane exactly; split the rest evenly between the sides.
  #center(width, height) {
    const { style } = this.#clip;
    style.width = `${width}px`;
    style.left = `${centerOffset(this.#stage.clientWidth, width, devicePixelRatio)}px`;
    style.top = `${centerOffset(this.#stage.clientHeight, height, devicePixelRatio)}px`;
  }

  #slide(height = this.#cellSize().height) {
    if (!height) return;
    const { baseY, viewportY, cursorY } = this.#term.buffer.active;
    const following = this.#revealCursor && this.#cursorShown && viewportY === baseY;
    const first = firstVisibleRow({
      hideTop: this.#crop.hideTop,
      visible: this.#visible,
      cursorRow: following ? cursorY : null,
      atOldest: baseY > 0 && viewportY === 0,
    });
    this.#clip.style.height = `${this.#visible * height}px`;
    this.#slider.style.transform = `translateY(${-first * height}px)`;
  }

  #cellSize() {
    const screen = this.#slider.querySelector('.xterm-screen');
    if (!screen) return { width: 0, height: 0 };
    return { width: screen.offsetWidth / this.#term.cols, height: screen.offsetHeight / this.#term.rows };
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
