import path from 'node:path';

export const APP_ROOT = path.join(import.meta.dirname, '..', '..');

export const APP_ID = 'term-wrapper';
// Also the <title> of the page, which replaces the first window title.
export const APP_NAME = 'term-wrapper';
export const ICON = path.join(APP_ROOT, 'assets', 'terminal.ico');

export const launchArguments = (cwd) => `"${APP_ROOT}" --default-cwd "${cwd}"`;
