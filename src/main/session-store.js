import fs from 'node:fs';

const isText = (value) => typeof value === 'string';

function cleanTab({ profile, name, cwd } = {}) {
  return isText(profile) && isText(cwd) ? { profile, cwd, name: isText(name) ? name : '' } : null;
}

// Remembers the tabs of every open window: [{ tabs: [{ profile, name, cwd }], active }].
export class SessionStore {
  #file;
  #saved = '';

  constructor(file) {
    this.#file = file;
  }

  load(knownProfiles) {
    try {
      const { windows } = JSON.parse(fs.readFileSync(this.#file, 'utf8'));
      return windows
        .map(({ tabs, active }) => ({
          tabs: tabs.map(cleanTab).filter((tab) => tab && knownProfiles.includes(tab.profile)),
          active: Number.isInteger(active) ? active : 0,
        }))
        .filter(({ tabs }) => tabs.length);
    } catch {
      return [];
    }
  }

  save(windows) {
    const text = JSON.stringify({ windows }, null, 2);
    if (text === this.#saved) return;
    this.#saved = text;
    fs.writeFileSync(this.#file, text);
  }
}

// Adds the requested tab to a restored window, or selects it when it is already there.
export function withRequestedTab({ tabs, active }, wanted) {
  const same = (a, b) => a.toLowerCase() === b.toLowerCase();
  const index = tabs.findIndex((tab) => tab.profile === wanted.profile && same(tab.cwd, wanted.cwd));
  return index < 0 ? { tabs: [...tabs, { ...wanted, name: '' }], active: tabs.length } : { tabs, active: index };
}
