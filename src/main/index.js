import os from 'node:os';
import path from 'node:path';
import { app, Menu } from 'electron';
import { ConfigStore } from '../config/store.js';
import { parseCli } from './cli.js';
import { registerIpc } from './ipc.js';
import { Session } from './session.js';

const options = parseCli(process.argv.slice(app.isPackaged ? 1 : 2));
options.cwd ??= process.cwd();

const sessions = new Map();

function start() {
  const configFile = path.resolve(options.config ?? path.join(os.homedir(), '.term-wrapper', 'config.json'));
  const config = new ConfigStore(configFile);

  const openSession = (request) => {
    const session = new Session(config, request);
    const { id } = session.window.webContents;
    sessions.set(id, session);
    session.window.on('closed', () => sessions.delete(id));
  };

  Menu.setApplicationMenu(null);
  registerIpc({ sessionOf: (contents) => sessions.get(contents.id), openSession, configFile });
  config.on('change', () => sessions.forEach((session) => session.reloadSettings()));
  app.on('second-instance', (_event, _argv, _cwd, request) => openSession(request));
  app.on('window-all-closed', () => app.quit());
  openSession(options);
}

// A separate config file gets its own process, so its lock must not collide with the default one.
if (options.config) {
  app.whenReady().then(start);
} else if (app.requestSingleInstanceLock(options)) {
  app.whenReady().then(start);
} else {
  app.quit();
}
