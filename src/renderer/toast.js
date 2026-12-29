const DURATION_MS = 6000;
const element = document.getElementById('toast');
let timer = null;

export function showToast(message) {
  clearTimeout(timer);
  element.textContent = message;
  element.hidden = !message;
  if (message) timer = setTimeout(() => { element.hidden = true; }, DURATION_MS);
}
