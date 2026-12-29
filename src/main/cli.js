import { parseArgs } from 'node:util';

export function parseCli(argv) {
  const { values } = parseArgs({
    args: argv,
    strict: false,
    options: {
      profile: { type: 'string', short: 'p' },
      cwd: { type: 'string' },
      config: { type: 'string' },
    },
  });
  const read = (key) => (typeof values[key] === 'string' ? values[key] : undefined);
  return { profile: read('profile'), cwd: read('cwd'), config: read('config') };
}
