const PATH = /(?:[A-Za-z]:[\\/]|\.{1,2}[\\/])?[\p{L}\p{N}_.@~+-]+(?:[\\/][\p{L}\p{N}_.@~+-]+)*(?::\d+(?::\d+)?|\(\d+(?:,\d+)?\))?/gu;
const POSITION = /^(.*?)(?::(\d+)(?::(\d+))?|\((\d+)(?:,(\d+))?\))$/;
const LOOKS_LIKE_PATH = /[\\/]|\.[A-Za-z][A-Za-z0-9]{0,9}$/;
const PROMPTS = [/^(?:\([^)]*\) )?PS ([A-Za-z]:\\[^>]*)>/, /^(?:\([^)]*\) )?([A-Za-z]:\\[^>]*)>/];

// Finds text that may be a file, such as "src/main/index.js:42:7" or "C:\\a.cs(12,3)".
export function findPaths(text) {
  return [...text.matchAll(PATH)].flatMap(({ 0: whole, index }) => {
    // A URL is handled as a link of its own, and network paths are never probed.
    const before = text.slice(0, index);
    if (/[a-z][a-z0-9+.-]*:[\\/]*$/i.test(before) || /[\\/]$/.test(before)) return [];
    const match = whole.replace(/\.+$/, '');
    const [, path = match, line, column, line2, column2] = match.match(POSITION) ?? [];
    if (!LOOKS_LIKE_PATH.test(path)) return [];
    return [{ index, length: match.length, path, line: Number(line ?? line2 ?? 0), column: Number(column ?? column2 ?? 0) }];
  });
}

export function folderFromPrompt(text) {
  for (const prompt of PROMPTS) {
    const match = text.match(prompt);
    if (match) return match[1];
  }
  return null;
}
