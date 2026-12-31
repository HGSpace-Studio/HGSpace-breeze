const { contextBridge, ipcRenderer } = require('electron')
contextBridge.exposeInMainWorld('breeze', {
  navigate: value => ipcRenderer.send('navigate', value),
  newTab: value => ipcRenderer.send('new-tab', value),
  closeTab: id => ipcRenderer.send('close-tab', id),
  activateTab: id => ipcRenderer.send('activate-tab', id),
  back: () => ipcRenderer.send('go-back'),
  forward: () => ipcRenderer.send('go-forward'),
  reload: () => ipcRenderer.send('reload'),
  stop: () => ipcRenderer.send('stop'),
  windowAction: action => ipcRenderer.send('window-action', action),
  onState: callback => ipcRenderer.on('browser-state', (_, state) => callback(state)),
  snapshot: () => ipcRenderer.invoke('snapshot')
})
