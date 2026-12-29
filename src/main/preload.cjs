const { contextBridge, ipcRenderer } = require('electron');

const send = (channel) => (payload) => ipcRenderer.send(channel, payload);
const listen = (channel) => (handler) => ipcRenderer.on(channel, (_event, payload) => handler(payload));

contextBridge.exposeInMainWorld('host', {
  init: () => ipcRenderer.invoke('init'),
  onError: listen('error'),
  openConfig: send('config:open'),
  config: {
    read: () => ipcRenderer.invoke('config:read'),
    update: (path, value) => ipcRenderer.invoke('config:update', { path, value }),
    pickFile: (kind) => ipcRenderer.invoke('config:pick-file', kind),
    onChange: listen('config:changed'),
  },
  tabs: {
    open: (request) => ipcRenderer.invoke('tab:open', request),
    saveSession: send('session:save'),
    close: send('tab:close'),
    activate: send('tab:activate'),
    popupMenu: send('tab:menu'),
    notify: send('tab:notify'),
    onReveal: listen('tab:reveal'),
    onAdd: listen('tab:add'),
    onSettings: listen('tab:settings'),
    onIcon: listen('tab:icon'),
  },
  links: {
    resolvePaths: (request) => ipcRenderer.invoke('links:resolve', request),
    openUrl: send('links:open-url'),
    openFile: send('links:open-file'),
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
