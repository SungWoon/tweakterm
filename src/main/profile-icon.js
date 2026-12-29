import fs from 'node:fs';
import path from 'node:path';
import { app, nativeImage } from 'electron';

const IMAGE_FILE = /\.(png|jpe?g|ico)$/i;
const SIZE = 32;
const cache = new Map();

function findExecutable(command) {
  if (path.isAbsolute(command)) return command;
  const extensions = ['', ...(process.env.PATHEXT ?? '.EXE').split(';')];
  for (const folder of (process.env.PATH ?? '').split(path.delimiter).filter(Boolean)) {
    for (const extension of extensions) {
      const file = path.join(folder, command + extension);
      if (path.extname(file) && fs.existsSync(file)) return file;
    }
  }
  return null;
}

async function load(file) {
  try {
    const image = IMAGE_FILE.test(file)
      ? nativeImage.createFromPath(file).resize({ width: SIZE, height: SIZE, quality: 'best' })
      : await app.getFileIcon(file, { size: 'normal' });
    return image.isEmpty() ? null : image.toPNG();
  } catch {
    return null;
  }
}

function pngOf({ icon, command }) {
  const file = icon || findExecutable(command);
  if (!file) return null;
  if (!cache.has(file)) cache.set(file, load(file));
  return cache.get(file);
}

export async function iconUrl(launch) {
  const png = await pngOf(launch);
  return png && `data:image/png;base64,${png.toString('base64')}`;
}

export async function menuIcon(launch) {
  const png = await pngOf(launch);
  return png ? nativeImage.createFromBuffer(png, { scaleFactor: 2 }) : undefined;
}
