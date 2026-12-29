const { contextBridge, ipcRenderer } = require('electron');

const send = (channel) => (payload) => ipcRenderer.send(channel, payload);
const listen = (channel) => (handler) => ipcRenderer.on(channel, (_event, payload) => handler(payload));

contextBridge.exposeInMainWorld('host', {
  init: () => ipcRenderer.invoke('init'),
  onSettings: listen('settings'),
  openConfig: send('config:open'),
  pty: {
    start: send('pty:start'),
    input: send('pty:input'),
    resize: send('pty:resize'),
    acknowledge: send('pty:ack'),
    onData: listen('pty:data'),
    onExit: listen('pty:exit'),
  },
  clipboard: {
    read: () => ipcRenderer.invoke('clipboard:read'),
    write: send('clipboard:write'),
  },
  window: {
    minimize: send('window:minimize'),
    maximize: send('window:maximize'),
    close: send('window:close'),
    open: send('window:new'),
  },
});
