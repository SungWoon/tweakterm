import path from 'node:path';
import { parseArgs } from 'node:util';

export function parseCli(argv, currentFolder) {
  const { values } = parseArgs({
    args: argv,
    strict: false,
    options: {
      profile: { type: 'string', short: 'p' },
      cwd: { type: 'string' },
      'default-cwd': { type: 'string' },
      config: { type: 'string' },
    },
  });
  const read = (key) => (typeof values[key] === 'string' ? values[key] : undefined);
  const cwd = read('cwd');
  return {
    profile: read('profile'),
    cwd: path.resolve(currentFolder, cwd ?? read('default-cwd') ?? '.'),
    config: read('config'),
    // Without either option the previous tabs come back and nothing else is opened.
    asksForTab: cwd !== undefined || read('profile') !== undefined,
  };
}
