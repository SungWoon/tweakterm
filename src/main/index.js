import os from 'node:os';
import path from 'node:path';
import { app, Menu } from 'electron';
import { ConfigStore } from '../config/store.js';
import { AppWindow } from './app-window.js';
import { parseCli } from './cli.js';
import { APP_ID, APP_ROOT } from './identity.js';
import { registerIpc } from './ipc.js';
import { snapshotPage } from './page-snapshot.js';
import { allPtysExited } from './pty.js';
import { SessionStore, withRequestedTab } from './session-store.js';

const PTY_EXIT_TIMEOUT_MS = 5000;

const options = parseCli(process.argv.slice(app.isPackaged ? 1 : 2), process.cwd());
const windows = new Map();

function start() {
  const configFile = path.resolve(options.config ?? path.join(os.homedir(), '.term-wrapper', 'config.json'));
  const config = new ConfigStore(configFile);
  const store = new SessionStore(path.join(path.dirname(configFile), 'session.json'));
  const pageRoot = snapshotPage(APP_ROOT);
  const restoresTabs = () => config.resolve().behavior.restoreTabs;

  const saveSession = () => {
    if (!restoresTabs()) return;
    store.save([...windows.values()].map(({ session }) => session).filter(({ tabs }) => tabs.length));
  };

  const openWindow = (session) => {
    const appWindow = new AppWindow(config, session, { pageRoot, onSession: saveSession });
    const { id } = appWindow.window.webContents;
    windows.set(id, appWindow);
    appWindow.window.on('closed', () => {
      windows.delete(id);
      // The tabs of the last window stay saved for the next start.
      if (windows.size) saveSession();
    });
  };

  const requestedTab = ({ profile, cwd }) => ({ profile: config.resolve(profile).profile, cwd });
  const openRequested = (request) => openWindow({ tabs: [requestedTab(request)], active: 0 });

  const openFirstWindows = () => {
    const [first, ...others] = restoresTabs() ? store.load(config.profiles) : [];
    if (!first) {
      openRequested(options);
      return;
    }
    others.forEach(openWindow);
    openWindow(options.asksForTab ? withRequestedTab(first, requestedTab(options)) : first);
  };

  // Windows only shows notifications of an app ID that has a start menu shortcut.
  app.setAppUserModelId(APP_ID);
  Menu.setApplicationMenu(null);
  registerIpc({ windowOf: (contents) => windows.get(contents.id), openWindow, config });
  config.on('change', () => windows.forEach((appWindow) => appWindow.reloadSettings()));
  app.on('second-instance', (_event, _argv, _cwd, request) => openRequested(request));
  app.on('window-all-closed', async () => {
    await allPtysExited(PTY_EXIT_TIMEOUT_MS);
    if (!windows.size) app.quit();
  });
  openFirstWindows();
}

// A separate config file gets its own process, so its lock must not collide with the default one.
if (options.config) {
  app.whenReady().then(start);
} else if (app.requestSingleInstanceLock(options)) {
  app.whenReady().then(start);
} else {
  app.quit();
}
