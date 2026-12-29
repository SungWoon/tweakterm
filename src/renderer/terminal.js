import { Unicode11Addon } from '../../node_modules/@xterm/addon-unicode11/lib/addon-unicode11.mjs';
import { WebglAddon } from '../../node_modules/@xterm/addon-webgl/lib/addon-webgl.mjs';
import { Terminal } from '../../node_modules/@xterm/xterm/lib/xterm.mjs';

export function createTerminal(element, options, windowsBuild) {
  const term = new Terminal({
    ...options,
    allowProposedApi: true,
    allowTransparency: true,
    windowsPty: { backend: 'conpty', buildNumber: windowsBuild },
  });
  term.loadAddon(new Unicode11Addon());
  term.unicode.activeVersion = '11';
  term.open(element);
  const webgl = new WebglAddon();
  webgl.onContextLoss(() => webgl.dispose());
  term.loadAddon(webgl);
  return term;
}

export function connectPty(term, pty) {
  let exited = false;
  term.onData((data) => {
    if (!exited) pty.input(data);
  });
  term.onResize(({ cols, rows }) => pty.resize({ cols, rows }));
  pty.onData((data) => term.write(data, () => pty.acknowledge(data.length)));
  pty.onExit((message) => {
    exited = true;
    term.write(`\x1b[?25h\x1b[0m\r\n\x1b[31m[${message}]\x1b[0m\r\n`);
  });
  pty.start({ cols: term.cols, rows: term.rows });
}
