import path from 'node:path';
import { BrowserWindow } from 'electron';
import { PtyProcess } from './pty.js';

const ROOT = path.join(import.meta.dirname, '..');

export class Session {
  #config;
  #pty = null;

  constructor(config, { profile, cwd }) {
    this.#config = config;
    this.settings = config.resolve(profile);
    this.profile = this.settings.profile;
    this.cwd = cwd;
    this.window = new BrowserWindow({
      width: 1000,
      height: 640,
      minWidth: 240,
      minHeight: 120,
      frame: false,
      show: false,
      title: this.profile,
      backgroundColor: this.settings.colors.background,
      opacity: this.settings.appearance.opacity,
      webPreferences: { preload: path.join(ROOT, 'main', 'preload.cjs') },
    });
    this.window.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
    this.window.webContents.on('will-navigate', (event) => event.preventDefault());
    this.window.once('ready-to-show', () => this.window.show());
    this.window.on('closed', () => this.#pty?.kill());
    this.window.loadFile(path.join(ROOT, 'renderer', 'index.html'));
  }

  reloadSettings() {
    this.settings = this.#config.resolve(this.profile);
    this.window.setOpacity(this.settings.appearance.opacity);
    this.window.setBackgroundColor(this.settings.colors.background);
    this.#send('settings', this.settings);
  }

  start(size) {
    if (this.#pty) return;
    const { launch } = this.settings;
    try {
      this.#pty = new PtyProcess({ ...launch, cwd: launch.cwd || this.cwd }, size, {
        onData: (data) => this.#send('pty:data', data),
        onExit: (code) => this.#onExit(code),
      });
    } catch (error) {
      this.#send('pty:exit', `could not start ${launch.command}: ${error.message}`);
    }
  }

  acknowledge(length) {
    this.#pty?.acknowledge(length);
  }

  write(data) {
    this.#pty?.write(data);
  }

  resize({ cols, rows }) {
    this.#pty?.resize(cols, rows);
  }

  #onExit(code) {
    if (code === 0) this.close();
    else this.#send('pty:exit', `process exited with code ${code}`);
  }

  close() {
    if (!this.window.isDestroyed()) this.window.close();
  }

  toggleMaximize() {
    if (this.window.isMaximized()) this.window.unmaximize();
    else this.window.maximize();
  }

  #send(channel, payload) {
    if (!this.window.isDestroyed()) this.window.webContents.send(channel, payload);
  }
}
