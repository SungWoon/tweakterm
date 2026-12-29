import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { shell } from 'electron';

const WEB_PROTOCOLS = ['http:', 'https:', 'mailto:'];
// Probing a network path would send the user's credentials to a server named by terminal output.
const isLocal = (file) => /^[a-z]:[\\/]/i.test(file);

async function existing(file) {
  try {
    await fs.access(file);
    return file;
  } catch {
    return null;
  }
}

export function resolvePaths({ folder, paths }) {
  return Promise.all(paths.map((name) => {
    const file = path.resolve(folder, name);
    return isLocal(file) ? existing(file) : null;
  }));
}

// Files go to VS Code and are never run, because terminal output may name any program.
export async function openFile({ file, line, column }) {
  const target = path.resolve(file);
  if (!isLocal(target)) return;
  if ((await fs.stat(target)).isDirectory()) {
    // The trailing separator makes sure that Windows treats the target as a folder.
    await shell.openPath(target + path.sep);
    return;
  }
  const position = line ? `:${line}:${column || 1}` : '';
  await shell.openExternal(`vscode://file/${encodeURI(target.replaceAll('\\', '/')).replace(/[#?]/g, encodeURIComponent)}${position}`);
}

export async function openUrl(address) {
  const url = new URL(address);
  if (WEB_PROTOCOLS.includes(url.protocol)) await shell.openExternal(url.href);
  else if (url.protocol === 'file:' && !url.host) await openFile({ file: fileURLToPath(url) });
}
