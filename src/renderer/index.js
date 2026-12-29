import { CropView } from './crop-view.js';
import { createKeymap } from './keys.js';
import { connectPty, createTerminal } from './terminal.js';
import { applyPageTheme, terminalOptions } from './theme.js';
import { showToast } from './toast.js';

const { host } = window;
const byId = (id) => document.getElementById(id);

const { settings: initial, windowsBuild } = await host.init();
let settings = initial;
let hidingRows = true;
let titleBar = initial.appearance.titleBar;
let findAction;

applyPageTheme(settings);
const term = createTerminal(byId('slider'), terminalOptions(settings), windowsBuild);
const cropView = new CropView(term, { stage: byId('stage'), clip: byId('clip'), slider: byId('slider') });

function updateCrop() {
  const { hideTop, hideBottom, revealCursor } = settings.appearance;
  cropView.configure({
    hideTop: hidingRows ? hideTop : 0,
    hideBottom: hidingRows ? hideBottom : 0,
    revealCursor,
  });
}

function updateTitleBar() {
  document.body.classList.toggle('no-titlebar', !titleBar);
}

function copySelection() {
  if (!term.hasSelection()) return;
  host.clipboard.write(term.getSelection());
  term.clearSelection();
}

const actions = {
  toggleHide() {
    hidingRows = !hidingRows;
    updateCrop();
  },
  toggleTitleBar() {
    titleBar = !titleBar;
    updateTitleBar();
  },
  newWindow: () => host.window.open(),
  openConfig: () => host.openConfig(),
  copy: copySelection,
  paste: async () => term.paste(await host.clipboard.read()),
};

function applySettings(next) {
  settings = next;
  titleBar = next.appearance.titleBar;
  findAction = createKeymap(next.keys, actions);
  applyPageTheme(next);
  Object.assign(term.options, terminalOptions(next));
  updateTitleBar();
  updateCrop();
  // Font metrics are only final after xterm has repainted.
  requestAnimationFrame(() => requestAnimationFrame(() => cropView.layout()));
  showToast(next.errors.join('\n'));
}

term.attachCustomKeyEventHandler((event) => {
  if (event.type !== 'keydown') return true;
  const isCtrlC = event.ctrlKey && !event.shiftKey && !event.altKey && event.code === 'KeyC';
  const action = isCtrlC && term.hasSelection() ? copySelection : findAction(event);
  if (!action) return true;
  event.preventDefault();
  action();
  return false;
});

const setTitle = (title) => {
  document.title = title;
  byId('title').textContent = title;
};
setTitle(settings.profile);
term.onTitleChange((title) => setTitle(title || settings.profile));

byId('minimize').addEventListener('click', () => host.window.minimize());
byId('maximize').addEventListener('click', () => host.window.maximize());
byId('close').addEventListener('click', () => host.window.close());
window.addEventListener('focus', () => term.focus());

applySettings(settings);
host.onSettings(applySettings);
connectPty(term, host.pty);
term.focus();
