import { Notification } from 'electron';
import { ICON } from './identity.js';

// A notification loses its click handler once it is garbage collected.
const shown = new Set();

export function notify({ title, body, onClick }) {
  if (!Notification.isSupported()) return;
  const notification = new Notification({ title, body, icon: ICON });
  shown.add(notification);
  const forget = () => shown.delete(notification);
  notification.on('click', () => {
    forget();
    onClick();
  });
  notification.on('close', forget);
  notification.on('failed', forget);
  notification.show();
}
