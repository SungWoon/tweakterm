import { EventEmitter } from 'node:events';
import fs from 'node:fs';
import path from 'node:path';
import { changeConfig } from './change.js';
import { profileNames, resolveSettings } from './resolve.js';
import { isObject } from './validate.js';

const DEFAULTS_FILE = path.join(import.meta.dirname, 'default-config.json');
const RELOAD_DELAY_MS = 100;

export class ConfigStore extends EventEmitter {
  #defaults = JSON.parse(fs.readFileSync(DEFAULTS_FILE, 'utf8'));
  #user = {};
  #source = null;
  #parseError = null;
  #timer = null;

  constructor(file) {
    super();
    this.file = file;
    fs.mkdirSync(path.dirname(file), { recursive: true });
    if (!fs.existsSync(file)) fs.copyFileSync(DEFAULTS_FILE, file);
    this.#load();
    // Watch the directory: editors often replace the file instead of writing to it.
    fs.watch(path.dirname(file), (_event, name) => {
      if (name && name !== path.basename(file)) return;
      clearTimeout(this.#timer);
      this.#timer = setTimeout(() => this.#reload(), RELOAD_DELAY_MS);
    });
  }

  get profiles() {
    return profileNames(this.#defaults, this.#user);
  }

  get snapshot() {
    return { defaults: this.#defaults, user: this.#user };
  }

  resolve(profile) {
    const settings = resolveSettings(this.#defaults, this.#user, profile);
    if (this.#parseError) settings.errors.unshift(this.#parseError);
    return settings;
  }

  // Returns an error message, or null when the change was saved.
  update(keyPath, value) {
    this.#reload();
    if (this.#parseError) return this.#parseError;
    try {
      const next = changeConfig(this.#defaults, this.#user, keyPath, value);
      fs.writeFileSync(this.file, `${JSON.stringify(next, null, 2)}\n`);
    } catch (error) {
      return error.message;
    }
    this.#reload();
    return null;
  }

  #reload() {
    if (this.#load()) this.emit('change');
  }

  #load() {
    const previous = this.#source;
    try {
      this.#source = fs.readFileSync(this.file, 'utf8').replace(/^\uFEFF/, '');
      if (this.#source === previous) return false;
      const parsed = JSON.parse(this.#source);
      if (!isObject(parsed)) throw new Error('the top level must be an object');
      this.#user = parsed;
      this.#parseError = null;
    } catch (error) {
      this.#parseError = `${path.basename(this.file)}: ${error.message}`;
    }
    return true;
  }
}
