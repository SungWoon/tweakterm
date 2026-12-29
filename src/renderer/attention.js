// Claude Code prefixes its title with one of these while it works, and drops it when it is done or needs an answer.
const BUSY_TITLE = /^[\u25D0-\u25D3\u2801-\u28FF]\s/;

export class TitleActivity {
  #busy = false;

  // Returns true when the program behind the title has just stopped working.
  stopped(title) {
    const wasBusy = this.#busy;
    this.#busy = BUSY_TITLE.test(title);
    return wasBusy && !this.#busy;
  }
}

// OSC 9 is a notification, except for "9;4;..." progress reports and other numbered ConEmu commands.
export function notificationText(data) {
  return /^\d+(;|$)/.test(data) ? null : data.slice(0, 200) || null;
}
