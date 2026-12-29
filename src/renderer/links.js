import { WebLinksAddon } from '../../node_modules/@xterm/addon-web-links/lib/addon-web-links.mjs';
import { findPaths, folderFromPrompt } from './file-paths.js';
import { readLogicalLine } from './logical-line.js';

const HINT = 'Ctrl+클릭으로 열기';

function findPromptFolder(buffer, start, step) {
  for (let y = start; y >= 0 && y < buffer.length; y += step) {
    if (buffer.getLine(y).isWrapped) continue;
    const folder = folderFromPrompt(readLogicalLine(buffer, y).text);
    if (folder) return folder;
  }
  return null;
}

// The folder of the prompt above a row, or of the one below when the screen was cleared in between.
export function folderAt(term, row) {
  const buffer = term.buffer.active;
  if (buffer.type !== 'normal') return null;
  return findPromptFolder(buffer, row, -1) ?? findPromptFolder(buffer, row + 1, 1);
}

const toRange = (cells, index, length) => {
  const first = cells[index];
  const last = cells[index + length - 1];
  return { start: { x: first.x + 1, y: first.y + 1 }, end: { x: last.x + last.width, y: last.y + 1 } };
};

export function installLinks(term, { openUrl, openFile, resolvePaths, defaultFolder }) {
  let hovered = false;
  const hover = {
    hover() {
      hovered = true;
      term.element.title = HINT;
    },
    leave() {
      hovered = false;
      term.element.title = '';
    },
  };
  const whenCtrl = (open) => (event, value) => {
    if (event.ctrlKey) open(value);
  };

  term.options.linkHandler = { activate: whenCtrl(openUrl), allowNonHttpProtocols: true, ...hover };
  term.loadAddon(new WebLinksAddon(whenCtrl(openUrl), hover));
  term.registerLinkProvider({
    async provideLinks(y, callback) {
      const { text, cells } = readLogicalLine(term.buffer.active, y - 1);
      const found = findPaths(text);
      if (!found.length) return callback(undefined);
      const folder = folderAt(term, y - 1) ?? defaultFolder;
      const files = await resolvePaths({ folder, paths: found.map(({ path }) => path) });
      const links = found.flatMap(({ index, length, line, column }, i) => (files[i]
        ? [{
          range: toRange(cells, index, length),
          text: text.slice(index, index + length),
          activate: whenCtrl(() => openFile({ file: files[i], line, column })),
          ...hover,
        }]
        : []));
      return callback(links.length ? links : undefined);
    },
  });

  // Programs that track the mouse would otherwise react to the same Ctrl+click.
  const screen = term.element.querySelector('.xterm-screen');
  for (const type of ['mousedown', 'mouseup']) {
    screen.addEventListener(type, (event) => {
      if (hovered && event.ctrlKey) event.stopPropagation();
    });
  }
}
