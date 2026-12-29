import os from 'node:os';
import path from 'node:path';
import { app, Menu } from 'electron';
import { ConfigStore } from '../config/store.js';
import { AppWindow } from './app-window.js';
import { parseCli } from './cli.js';
import { APP_ID } from './identity.js';
import { registerIpc } from './ipc.js';
import { allPtysExited } from './pty.js';

const PTY_EXIT_TIMEOUT_MS = 5000;

const options = parseCli(process.argv.slice(app.isPackaged ? 1 : 2));
options.cwd ??= process.cwd();

const windows = new Map();

function start() {
  const configFile = path.resolve(options.config ?? path.join(os.homedir(), '.term-wrapper', 'config.json'));
  const config = new ConfigStore(configFile);

  const openWindow = (request) => {
    const appWindow = new AppWindow(config, request);
    const { id } = appWindow.window.webContents;
    windows.set(id, appWindow);
    appWindow.window.on('closed', () => windows.delete(id));
  };

  // Windows only shows notifications of an app ID that has a start menu shortcut.
  app.setAppUserModelId(APP_ID);
  Menu.setApplicationMenu(null);
  registerIpc({ windowOf: (contents) => windows.get(contents.id), openWindow, config });
  config.on('change', () => windows.forEach((appWindow) => appWindow.reloadSettings()));
  app.on('second-instance', (_event, _argv, _cwd, request) => openWindow(request));
  app.on('window-all-closed', async () => {
    await allPtysExited(PTY_EXIT_TIMEOUT_MS);
    if (!windows.size) app.quit();
  });
  openWindow(options);
}

// A separate config file gets its own process, so its lock must not collide with the default one.
if (options.config) {
  app.whenReady().then(start);
} else if (app.requestSingleInstanceLock(options)) {
  app.whenReady().then(start);
} else {
  app.quit();
}
