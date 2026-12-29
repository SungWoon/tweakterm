import { spawn } from 'node:child_process';
import os from 'node:os';
import { clipboard, dialog, ipcMain, shell } from 'electron';
import { openFile, openUrl, resolvePaths } from './opener.js';

async function openInEditor(file) {
  const error = await shell.openPath(file);
  if (error) spawn('notepad.exe', [file], { detached: true, stdio: 'ignore' }).unref();
}

const FILE_FILTERS = {
  image: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp'] }],
  icon: [{ name: 'Icons', extensions: ['ico', 'png', 'jpg', 'jpeg', 'exe'] }],
};

async function pickFile({ window }, kind) {
  const { filePaths } = await dialog.showOpenDialog(window, { properties: ['openFile'], filters: FILE_FILTERS[kind] });
  return filePaths[0] ?? null;
}

export function registerIpc({ windowOf, openWindow, config }) {
  const on = (channel, handler) =>
    ipcMain.on(channel, (event, payload) => {
      const appWindow = windowOf(event.sender);
      if (appWindow) handler(appWindow, payload);
    });

  ipcMain.handle('init', (event) => ({
    ...windowOf(event.sender).initial,
    windowsBuild: Number(os.release().split('.')[2]),
  }));
  ipcMain.handle('tab:open', (event, request) => windowOf(event.sender).openTab(request));
  ipcMain.handle('window:resize', (event, size) => windowOf(event.sender).resize(size));
  ipcMain.handle('config:read', () => config.snapshot);
  ipcMain.handle('config:update', (_event, { path, value }) => config.update(path, value));
  ipcMain.handle('config:pick-file', (event, kind) => pickFile(windowOf(event.sender), kind));
  ipcMain.handle('clipboard:read', () => clipboard.readText());
  ipcMain.on('clipboard:write', (_event, text) => clipboard.writeText(text));

  on('tab:close', (appWindow, id) => appWindow.closeTab(id));
  on('tab:activate', (appWindow, id) => appWindow.activateTab(id));
  on('window:attention', (appWindow) => appWindow.requestAttention());
  on('session:save', (appWindow, session) => appWindow.saveSession(session));
  on('tab:menu', (appWindow) => appWindow.popupProfileMenu());

  on('pty:start', (appWindow, request) => appWindow.startPty(request));
  on('pty:input', (appWindow, { id, data }) => appWindow.ptyOf(id)?.write(data));
  on('pty:resize', (appWindow, { id, cols, rows }) => appWindow.ptyOf(id)?.resize(cols, rows));
  on('pty:ack', (appWindow, { id, length }) => appWindow.ptyOf(id)?.acknowledge(length));

  ipcMain.handle('links:resolve', (_event, request) => resolvePaths(request));
  const onOpen = (channel, open) => on(channel, async (appWindow, target) => {
    try {
      await open(target);
    } catch (error) {
      appWindow.showError(`could not open the link: ${error.message}`);
    }
  });
  onOpen('links:open-url', openUrl);
  onOpen('links:open-file', openFile);

  on('window:show', (appWindow) => appWindow.window.show());
  on('window:minimize', (appWindow) => appWindow.window.minimize());
  on('window:maximize', (appWindow) => appWindow.toggleMaximize());
  on('window:close', (appWindow) => appWindow.close());
  on('window:new', ({ activeProfile, cwd }) => openWindow({ tabs: [{ profile: activeProfile, cwd }], active: 0 }));
  on('config:open', () => openInEditor(config.file));
}
