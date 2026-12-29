import { spawn } from 'node:child_process';
import os from 'node:os';
import { clipboard, ipcMain, shell } from 'electron';

async function openInEditor(file) {
  const error = await shell.openPath(file);
  if (error) spawn('notepad.exe', [file], { detached: true, stdio: 'ignore' }).unref();
}

export function registerIpc({ sessionOf, openSession, configFile }) {
  const on = (channel, handler) =>
    ipcMain.on(channel, (event, payload) => {
      const session = sessionOf(event.sender);
      if (session) handler(session, payload);
    });

  ipcMain.handle('init', (event) => ({
    settings: sessionOf(event.sender).settings,
    windowsBuild: Number(os.release().split('.')[2]),
  }));
  ipcMain.handle('clipboard:read', () => clipboard.readText());
  ipcMain.on('clipboard:write', (_event, text) => clipboard.writeText(text));

  on('pty:start', (session, size) => session.start(size));
  on('pty:input', (session, data) => session.write(data));
  on('pty:resize', (session, size) => session.resize(size));
  on('pty:ack', (session, length) => session.acknowledge(length));

  on('window:minimize', (session) => session.window.minimize());
  on('window:maximize', (session) => session.toggleMaximize());
  on('window:close', (session) => session.close());
  on('window:new', (session) => openSession({ profile: session.profile, cwd: session.cwd }));
  on('config:open', () => openInEditor(configFile));
}
