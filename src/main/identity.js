import path from 'node:path';

const APP_ROOT = path.join(import.meta.dirname, '..', '..');

export const APP_ID = 'term-wrapper';
export const ICON = path.join(APP_ROOT, 'assets', 'terminal.ico');

export const launchArguments = (cwd) => `"${APP_ROOT}" --default-cwd "${cwd}"`;
