import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { app } from 'electron';

const PAGE_CODE = ['renderer', 'config', path.join('main', 'preload.cjs')];
const LINKED_FOLDERS = ['node_modules', 'assets'];

// Every window loads the page from disk. Copying the code at startup keeps later windows in step with
// this process when the app is updated while it runs. Returns the src folder of the copy.
export function snapshotPage(appRoot) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'term-wrapper-'));
  const src = path.join(root, 'src');
  for (const part of PAGE_CODE) fs.cpSync(path.join(appRoot, 'src', part), path.join(src, part), { recursive: true });
  for (const name of LINKED_FOLDERS) fs.symlinkSync(path.join(appRoot, name), path.join(root, name), 'junction');

  app.on('quit', () => {
    try {
      // The links go first and on their own, so that nothing behind them can be deleted.
      for (const name of LINKED_FOLDERS) fs.unlinkSync(path.join(root, name));
      fs.rmSync(root, { recursive: true, force: true });
    } catch {
      // Windows cleans up the temp folder.
    }
  });
  return src;
}
