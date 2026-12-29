// Run through "npm run register" / "npm run unregister".
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { app, shell } from 'electron';
import { APP_ID, ICON, launchArguments } from '../src/main/identity.js';

const SHORTCUT = path.join(app.getPath('appData'), 'Microsoft', 'Windows', 'Start Menu', 'Programs', `${APP_ID}.lnk`);
// The Run dialog looks up "tw" as tw.exe here.
const RUN_KEY = 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\tw.exe';

function register() {
  const created = shell.writeShortcutLink(SHORTCUT, fs.existsSync(SHORTCUT) ? 'replace' : 'create', {
    target: process.execPath,
    args: launchArguments(app.getPath('home')),
    cwd: app.getPath('home'),
    icon: ICON,
    iconIndex: 0,
    appUserModelId: APP_ID,
    description: APP_ID,
  });
  if (!created) throw new Error(`could not write ${SHORTCUT}`);
  execFileSync('reg.exe', ['add', RUN_KEY, '/ve', '/t', 'REG_SZ', '/d', SHORTCUT, '/f'], { stdio: 'ignore' });
  // Explorer keeps showing the previous taskbar icon until it is told to reload icons.
  execFileSync('ie4uinit.exe', ['-show'], { stdio: 'ignore' });
  console.log(`registered: Win+R "tw", ${SHORTCUT}`);
}

function unregister() {
  fs.rmSync(SHORTCUT, { force: true });
  try {
    execFileSync('reg.exe', ['delete', RUN_KEY, '/f'], { stdio: 'ignore' });
  } catch {
    // The key is already gone.
  }
  console.log('unregistered');
}

let exitCode = 0;
try {
  if (process.argv.includes('--remove')) unregister();
  else register();
} catch (error) {
  console.error(error.message);
  exitCode = 1;
}
app.exit(exitCode);
