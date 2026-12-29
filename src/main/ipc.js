import { spawn } from 'node:child_process';
import os from 'node:os';
import { clipboard, ipcMain, shell } from 'electron';

async function openInEditor(file) {
  const error = await shell.openPath(file);
  if (error) spawn('notepad.exe', [file], { detached: true, stdio: 'ignore' }).unref();
}

export function registerIpc({ windowOf, openWindow, configFile }) {
  const on = (channel, handler) =>
    ipcMain.on(channel, (event, payload) => {
      const appWindow = windowOf(event.sender);
      if (appWindow) handler(appWindow, payload);
    });

  ipcMain.handle('init', (event) => ({
    profile: windowOf(event.sender).initialProfile,
    windowsBuild: Number(os.release().split('.')[2]),
  }));
  ipcMain.handle('tab:open', (event, profile) => windowOf(event.sender).openTab(profile));
  ipcMain.handle('clipboard:read', () => clipboard.readText());
  ipcMain.on('clipboard:write', (_event, text) => clipboard.writeText(text));

  on('tab:close', (appWindow, id) => appWindow.closeTab(id));
  on('tab:activate', (appWindow, id) => appWindow.activateTab(id));
  on('tab:menu', (appWindow) => appWindow.popupProfileMenu());

  on('pty:start', (appWindow, request) => appWindow.startPty(request));
  on('pty:input', (appWindow, { id, data }) => appWindow.ptyOf(id)?.write(data));
  on('pty:resize', (appWindow, { id, cols, rows }) => appWindow.ptyOf(id)?.resize(cols, rows));
  on('pty:ack', (appWindow, { id, length }) => appWindow.ptyOf(id)?.acknowledge(length));

  on('window:minimize', (appWindow) => appWindow.window.minimize());
  on('window:maximize', (appWindow) => appWindow.toggleMaximize());
  on('window:close', (appWindow) => appWindow.close());
  on('window:new', ({ activeProfile, cwd }) => openWindow({ profile: activeProfile, cwd }));
  on('config:open', () => openInEditor(configFile));
}
