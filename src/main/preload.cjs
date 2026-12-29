const { contextBridge, ipcRenderer } = require('electron');

const send = (channel) => (payload) => ipcRenderer.send(channel, payload);
const listen = (channel) => (handler) => ipcRenderer.on(channel, (_event, payload) => handler(payload));

contextBridge.exposeInMainWorld('host', {
  init: () => ipcRenderer.invoke('init'),
  openConfig: send('config:open'),
  config: {
    read: () => ipcRenderer.invoke('config:read'),
    update: (path, value) => ipcRenderer.invoke('config:update', { path, value }),
    pickImage: () => ipcRenderer.invoke('config:pick-image'),
    onChange: listen('config:changed'),
  },
  tabs: {
    open: (profile) => ipcRenderer.invoke('tab:open', profile),
    close: send('tab:close'),
    activate: send('tab:activate'),
    popupMenu: send('tab:menu'),
    onAdd: listen('tab:add'),
    onSettings: listen('tab:settings'),
  },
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
    resize: (size) => ipcRenderer.invoke('window:resize', size),
    show: send('window:show'),
    minimize: send('window:minimize'),
    maximize: send('window:maximize'),
    close: send('window:close'),
    open: send('window:new'),
  },
});
