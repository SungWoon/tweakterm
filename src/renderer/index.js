import { loadFonts } from './fonts.js';
import { createImeControlKeys, createKeymap } from './keys.js';
import { SearchBar } from './search-bar.js';
import { SettingsPanel } from './settings/panel.js';
import { TabStrip } from './tab-strip.js';
import { Tabs } from './tabs.js';
import { TerminalTab } from './terminal-tab.js';
import { applyPageTheme } from './theme.js';
import { showToast } from './toast.js';

const { host } = window;
const byId = (id) => document.getElementById(id);
const { tabs: savedTabs, active: savedActive, windowsBuild } = await host.init();

let titleBarOverride = null;
let restoring = true;
let findAction = () => undefined;

const tabs = new Tabs({
  create: async (request) => {
    const opened = await host.tabs.open(request);
    showToast(opened.settings.errors.join('\n'));
    await loadFonts(opened.settings.appearance.fontFamily);
    const tab = new TerminalTab(opened, {
      container: byId('stage'),
      windowsBuild,
      onKey: handleKey,
      onTitle: renderTabs,
      onAttention: raiseAttention,
      onSearchResults: (results) => searchBar.showResults(results),
    });
    tab.rename(request?.name ?? '');
    return tab;
  },
  // The shell of the first tab should start with the final window size.
  beforeStart: (tab) => (tabs.items.length === 1 ? fitWindow(tab) : undefined),
  onChange() {
    searchBar.close();
    tabs.active.needsAttention = false;
    host.tabs.activate(tabs.active.id);
    applyActiveSettings();
    renderTabs();
    settingsPanel.refresh();
    saveSession();
  },
  onReorder() {
    renderTabs();
    saveSession();
  },
  onEmpty() {
    saveSession();
    host.window.close();
  },
});

const tabStrip = new TabStrip(byId('tabs'), {
  onSelect: (tab) => tabs.activate(tab),
  onClose: closeTab,
  onMove: (tab, index) => tabs.move(tab, index),
  onRename(tab, name) {
    if (name !== null) tab.rename(name);
    saveSession();
    renderTabs();
    tabs.active?.term.focus();
  },
});

const searchBar = new SearchBar(byId('search'), () => tabs.active);
const settingsPanel = new SettingsPanel(byId('settings'), {
  host,
  activeProfile: () => tabs.active.settings.profile,
  currentGrid: () => tabs.active.grid,
  onClose: () => tabs.active?.term.focus(),
  onError: showToast,
});

function saveSession() {
  if (restoring) return;
  host.tabs.saveSession({ tabs: tabs.items.map((tab) => tab.saved), active: Math.max(0, tabs.items.indexOf(tabs.active)) });
}

function raiseAttention(tab) {
  if (!tab.settings.behavior.notifications) return;
  const watched = tab === tabs.active && document.hasFocus();
  if (watched || tab.needsAttention) return;
  tab.needsAttention = true;
  renderTabs();
  host.window.requestAttention();
}

async function fitWindow(tab) {
  await host.window.resize(tab.windowSizeFor(tab.settings.window));
}

function closeTab(tab) {
  host.tabs.close(tab.id);
  tabs.close(tab);
}

const actions = {
  newTab: () => tabs.open(),
  closeTab: () => closeTab(tabs.active),
  nextTab: () => tabs.step(1),
  previousTab: () => tabs.step(-1),
  renameTab() {
    if (!titleBarShown()) actions.toggleTitleBar();
    tabStrip.editTitle(tabs.active);
  },
  moveTabLeft: () => tabs.moveActive(-1),
  moveTabRight: () => tabs.moveActive(1),
  find: () => searchBar.open(),
  toggleHide: () => tabs.active.toggleHide(),
  toggleTitleBar() {
    titleBarOverride = !titleBarShown();
    updateTitleBar();
  },
  minimize: () => host.window.minimize(),
  newWindow: () => host.window.open(),
  openSettings: () => settingsPanel.toggle(),
  openConfig: () => host.openConfig(),
  copy: () => tabs.active.copySelection(),
  paste: () => tabs.active.paste(),
};

const titleBarShown = () => titleBarOverride ?? tabs.active.settings.appearance.titleBar;

function updateTitleBar() {
  document.body.classList.toggle('no-titlebar', !titleBarShown());
}

function applyActiveSettings() {
  const { settings } = tabs.active;
  findAction = createKeymap(settings.keys, actions);
  applyPageTheme(settings);
  updateTitleBar();
}

function renderTabs() {
  tabStrip.render(tabs);
}

const sendImeControlKey = createImeControlKeys((character) => tabs.active.term.input(character));

function handleKey(event) {
  if (event.type !== 'keydown') {
    sendImeControlKey(event);
    return true;
  }
  const isCtrlC = event.ctrlKey && !event.shiftKey && !event.altKey && event.code === 'KeyC';
  const action = isCtrlC && tabs.active.term.hasSelection() ? actions.copy : findAction(event);
  if (!action) {
    if (!sendImeControlKey(event)) return true;
    event.preventDefault();
    return false;
  }
  event.preventDefault();
  action();
  return false;
}

host.tabs.onAdd((profile) => tabs.open({ profile }));
host.tabs.onSettings(async ({ id, settings }) => {
  const tab = tabs.find(id);
  if (!tab) return;
  tab.latestSettings = settings;
  await loadFonts(settings.appearance.fontFamily);
  // Newer settings may have arrived, or the tab may have closed, while the font was loading.
  if (tab.latestSettings !== settings || !tabs.items.includes(tab)) return;
  const { cols, rows } = tab.settings.window;
  tab.applySettings(settings);
  if (tab !== tabs.active) return;
  titleBarOverride = null;
  applyActiveSettings();
  if (settings.window.cols !== cols || settings.window.rows !== rows) fitWindow(tab);
  showToast(settings.errors.join('\n'));
});
host.tabs.onIcon(({ id, icon }) => {
  const tab = tabs.find(id);
  if (!tab) return;
  tab.icon = icon;
  renderTabs();
});
host.onError(showToast);
host.pty.onData(({ id, data }) => tabs.find(id)?.receive(data));
host.pty.onExit(({ id, failure }) => {
  const tab = tabs.find(id);
  if (!tab) return;
  if (failure) tab.fail(failure);
  else closeTab(tab);
});

// Keeps the keyboard focus in the terminal while the title bar is clicked.
byId('titlebar').addEventListener('mousedown', (event) => {
  if (!(event.target instanceof HTMLInputElement)) event.preventDefault();
});
byId('new-tab').addEventListener('click', () => actions.newTab());
byId('open-settings').addEventListener('click', () => settingsPanel.toggle());
byId('tab-menu').addEventListener('click', () => host.tabs.popupMenu());
byId('minimize').addEventListener('click', () => host.window.minimize());
byId('maximize').addEventListener('click', () => host.window.maximize());
byId('close').addEventListener('click', () => host.window.close());
window.addEventListener('focus', () => {
  if (tabs.active?.needsAttention) {
    tabs.active.needsAttention = false;
    renderTabs();
  }
  if (!settingsPanel.isOpen) tabs.active?.term.focus();
});
// Shortcuts that reach the page itself were not handled by a focused terminal.
byId('settings').addEventListener('keydown', (event) => {
  if (findAction(event) !== actions.openSettings) return;
  event.preventDefault();
  settingsPanel.close();
});

// Shells change folders without telling, so the folders are read again whenever the window is left.
window.addEventListener('blur', saveSession);
window.addEventListener('beforeunload', saveSession);

for (const saved of savedTabs) await tabs.open(saved);
if (tabs.items[savedActive]) tabs.activate(tabs.items[savedActive]);
restoring = false;
saveSession();
host.window.show();
