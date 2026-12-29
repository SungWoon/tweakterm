import fs from 'node:fs';
import os from 'node:os';
import { setTimeout as delay } from 'node:timers/promises';
import pty from 'node-pty';

const HIGH_WATER = 1024 * 1024;
const LOW_WATER = 128 * 1024;
const INHERITED_TERMINAL_VARS = ['WT_SESSION', 'WT_PROFILE_ID', 'TERM_PROGRAM_VERSION'];

function childEnv(extra) {
  const env = { ...process.env, TERM: 'xterm-256color', COLORTERM: 'truecolor', TERM_PROGRAM: 'term-wrapper' };
  for (const name of INHERITED_TERMINAL_VARS) delete env[name];
  return { ...env, ...extra };
}

const running = new Set();

// Quitting while node-pty still waits for a shell to exit crashes the whole process.
export async function allPtysExited(timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  while (running.size && Date.now() < deadline) await delay(20);
}

export class PtyProcess {
  #pty;
  #pending = 0;
  #paused = false;
  #alive = true;

  constructor({ command, args, cwd, env }, { cols, rows }, { onData, onExit }) {
    this.#pty = pty.spawn(command, args, {
      cols,
      rows,
      cwd: cwd && fs.existsSync(cwd) ? cwd : os.homedir(),
      env: childEnv(env),
      name: 'xterm-256color',
    });
    running.add(this);
    this.#pty.onData((data) => {
      this.#pending += data.length;
      if (!this.#paused && this.#pending > HIGH_WATER) {
        this.#paused = true;
        this.#pty.pause();
      }
      onData(data);
    });
    this.#pty.onExit(({ exitCode }) => {
      running.delete(this);
      if (!this.#alive) return;
      this.#alive = false;
      onExit(exitCode);
    });
  }

  acknowledge(length) {
    this.#pending -= length;
    if (this.#paused && this.#pending < LOW_WATER) {
      this.#paused = false;
      this.#pty.resume();
    }
  }

  write(data) {
    if (this.#alive) this.#pty.write(data);
  }

  resize(cols, rows) {
    if (this.#alive) this.#pty.resize(cols, rows);
  }

  kill() {
    if (!this.#alive) return;
    this.#alive = false;
    this.#pty.kill();
  }
}
