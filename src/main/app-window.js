import path from 'node:path';
import { app, BrowserWindow, Menu, screen } from 'electron';
import { APP_ID, APP_NAME, ICON, launchArguments } from './identity.js';
import { iconUrl, menuIcon } from './profile-icon.js';
import { PtyProcess } from './pty.js';

const SHOW_TIMEOUT_MS = 5000;
// Longer than the minimize animation of Windows.
const MINIMIZE_ANIMATION_MS = 400;

export class AppWindow {
  #config;
  #tabs = new Map();
  #activeId = null;
  #nextId = 1;
  #onSession;

  constructor(config, { tabs, active }, { pageRoot, onSession }) {
    this.#config = config;
    this.#onSession = onSession;
    this.initial = { tabs, active };
    this.session = this.initial;
    const { cwd, profile } = tabs[active] ?? tabs[0];
    this.cwd = cwd;
    const { appearance, colors } = config.resolve(profile);
    this.window = new BrowserWindow({
      width: 1000,
      height: 640,
      minWidth: 300,
      minHeight: 120,
      frame: false,
      show: false,
      title: APP_NAME,
      icon: ICON,
      backgroundColor: colors.background,
      opacity: appearance.opacity,
      webPreferences: { preload: path.join(pageRoot, 'main', 'preload.cjs') },
    });
    this.window.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
    this.window.webContents.on('will-navigate', (event) => event.preventDefault());
    // Pinning the window to the taskbar must start this app, not a bare electron.exe.
    this.window.setAppDetails({
      appId: APP_ID,
      appIconPath: ICON,
      relaunchCommand: `"${process.execPath}" ${launchArguments(app.getPath('home'))}`,
      relaunchDisplayName: APP_ID,
    });
    // The page shows the window once it has the configured size; this covers a page that failed to load.
    const showTimer = setTimeout(() => this.window.show(), SHOW_TIMEOUT_MS);
    this.window.once('show', () => clearTimeout(showTimer));
    this.window.once('closed', () => clearTimeout(showTimer));
    this.window.on('restore', () => this.#applyOpacity());
    this.window.on('focus', () => this.window.flashFrame(false));
    this.window.on('closed', () => this.#tabs.forEach((tab) => tab.pty?.kill()));
    this.window.loadFile(path.join(pageRoot, 'renderer', 'index.html'));
  }

  get activeProfile() {
    return this.#tabs.get(this.#activeId)?.profile ?? this.initial.tabs[0].profile;
  }

  async openTab({ profile = this.activeProfile, cwd = this.cwd } = {}) {
    const settings = this.#config.resolve(profile);
    const id = this.#nextId++;
    this.#tabs.set(id, { profile: settings.profile, settings, cwd, pty: null });
    return { id, settings, cwd: settings.launch.cwd || cwd, icon: await iconUrl(settings.launch) };
  }

  saveSession(session) {
    this.session = session;
    this.#onSession();
  }

  closeTab(id) {
    this.#tabs.get(id)?.pty?.kill();
    this.#tabs.delete(id);
  }

  activateTab(id) {
    this.#activeId = id;
    this.#applyWindowStyle();
  }

  // Turns the window invisible first, because the minimize animation cannot be switched off.
  minimize() {
    this.window.setOpacity(0);
    this.window.minimize();
    setTimeout(() => this.#applyOpacity(), MINIMIZE_ANIMATION_MS);
  }

  // Electron's Notification is avoided: it adds an "Electron" shortcut with this app's ID to the
  // start menu, and the taskbar then shows the default Electron icon.
  requestAttention() {
    if (!this.window.isFocused()) this.window.flashFrame(true);
  }

  async popupProfileMenu() {
    const items = await Promise.all(this.#config.profiles.map(async (profile) => ({
      label: profile.replaceAll('&', '&&'),
      icon: await menuIcon(this.#config.resolve(profile).launch),
      click: () => this.#send('tab:add', profile),
    })));
    if (this.window.isDestroyed()) return;
    Menu.buildFromTemplate(items).popup({ window: this.window });
  }

  reloadSettings() {
    this.#send('config:changed', this.#config.snapshot);
    for (const [id, tab] of this.#tabs) {
      // A tab outlives its deleted profile and keeps the last settings.
      if (!this.#config.profiles.includes(tab.profile)) continue;
      tab.settings = this.#config.resolve(tab.profile);
      this.#send('tab:settings', { id, settings: tab.settings });
      iconUrl(tab.settings.launch).then((icon) => this.#send('tab:icon', { id, icon }));
    }
    this.#applyWindowStyle();
  }

  startPty({ id, cols, rows }) {
    const tab = this.#tabs.get(id);
    if (!tab || tab.pty) return;
    const { launch } = tab.settings;
    try {
      tab.pty = new PtyProcess({ ...launch, cwd: launch.cwd || tab.cwd }, { cols, rows }, {
        onData: (data) => this.#send('pty:data', { id, data }),
        onExit: (code) => this.#send('pty:exit', {
          id,
          failure: code === 0 ? null : `process exited with code ${code}`,
        }),
      });
    } catch (error) {
      this.#send('pty:exit', { id, failure: `could not start ${launch.command}: ${error.message}` });
    }
  }

  ptyOf(id) {
    return this.#tabs.get(id)?.pty;
  }

  showError(message) {
    this.#send('error', message);
  }

  close() {
    if (!this.window.isDestroyed()) this.window.close();
  }

  resize({ width, height }) {
    if (this.window.isMaximized() || this.window.isFullScreen()) return;
    const { workArea } = screen.getDisplayMatching(this.window.getBounds());
    // One spare pixel keeps the last row when the size is rounded to device pixels.
    const size = {
      width: Math.min(Math.ceil(width) + 1, workArea.width),
      height: Math.min(Math.ceil(height) + 1, workArea.height),
    };
    const { x, y } = this.window.getBounds();
    this.window.setBounds({
      ...size,
      x: Math.max(workArea.x, Math.min(x, workArea.x + workArea.width - size.width)),
      y: Math.max(workArea.y, Math.min(y, workArea.y + workArea.height - size.height)),
    });
  }

  toggleMaximize() {
    if (this.window.isMaximized()) this.window.unmaximize();
    else this.window.maximize();
  }

  #applyWindowStyle() {
    const settings = this.#tabs.get(this.#activeId)?.settings;
    if (!settings) return;
    this.#applyOpacity();
    this.window.setBackgroundColor(settings.colors.background);
  }

  #applyOpacity() {
    const settings = this.#tabs.get(this.#activeId)?.settings;
    if (!this.window.isDestroyed()) this.window.setOpacity(settings?.appearance.opacity ?? 1);
  }

  #send(channel, payload) {
    if (!this.window.isDestroyed()) this.window.webContents.send(channel, payload);
  }
}
