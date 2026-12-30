import path from 'node:path';

export const APP_ROOT = path.join(import.meta.dirname, '..', '..');

export const APP_ID = 'tweakterm';
// Also the <title> of the page, which replaces the first window title.
export const APP_NAME = 'tweakterm';
export const ICON = path.join(APP_ROOT, 'assets', 'terminal.ico');

export const launchArguments = (cwd) => `"${APP_ROOT}" --default-cwd "${cwd}"`;
