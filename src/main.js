const { app, BrowserWindow, BrowserView, ipcMain, session, shell } = require('electron')
const path = require('path')

let windowRef
let tabs = []
let activeId = null
let nextId = 1
const homeUrl = 'file://' + path.join(__dirname, 'home.html')

function makeTab(url = homeUrl) {
  const id = nextId++
  const view = new BrowserView({ webPreferences: { contextIsolation: true, sandbox: true } })
  view.webContents.setWindowOpenHandler(({ url: target }) => { openTab(target); return { action: 'deny' } })
  const tab = { id, view, title: 'Breeze', url }
  tabs.push(tab)
  view.webContents.on('did-start-loading', () => sendState())
  view.webContents.on('did-stop-loading', () => sendState())
  view.webContents.on('page-title-updated', (_, title) => { tab.title = title || 'Breeze'; sendState() })
  view.webContents.on('did-navigate', (_, target) => { tab.url = target; sendState() })
  view.webContents.on('did-navigate-in-page', (_, target) => { tab.url = target; sendState() })
  view.webContents.on('render-process-gone', () => { tab.title = '页面已恢复'; sendState() })
  view.webContents.on('will-navigate', (_, target) => { tab.url = target; sendState() })
  view.webContents.loadURL(url)
  return tab
}

function openTab(url = homeUrl) {
  const tab = makeTab(url)
  activateTab(tab.id)
  return tab.id
}

function activeTab() { return tabs.find(tab => tab.id === activeId) }
function activateTab(id) {
  const tab = tabs.find(item => item.id === id)
  if (!tab) return
  activeId = id
  windowRef.removeBrowserView(...tabs.filter(item => item.id !== id).map(item => item.view))
  windowRef.addBrowserView(tab.view)
  layout()
  sendState()
}
function closeTab(id) {
  const index = tabs.findIndex(tab => tab.id === id)
  if (index < 0) return
  const tab = tabs[index]
  windowRef.removeBrowserView(tab.view)
  tab.view.webContents.destroy()
  tabs.splice(index, 1)
  if (!tabs.length) openTab()
  else if (id === activeId) activateTab(tabs[Math.max(0, index - 1)].id)
  else sendState()
}
function layout() {
  const bounds = windowRef.getContentBounds()
  const top = 112
  const sidebar = 0
  const tab = activeTab()
  if (tab) tab.view.setBounds({ x: sidebar, y: top, width: bounds.width, height: Math.max(120, bounds.height - top) })
}
function normalize(input) {
  const value = input.trim()
  if (!value) return homeUrl
  if (/^[a-z][a-z\d+.-]*:\/\//i.test(value)) return value
  if (/^localhost(:\d+)?(\/.*)?$/i.test(value) || /^([\w-]+\.)+[a-z]{2,}([/:].*)?$/i.test(value)) return 'https://' + value
  return 'https://www.google.com/search?q=' + encodeURIComponent(value)
}
function sendState() {
  if (!windowRef || windowRef.isDestroyed()) return
  const current = activeTab()
  windowRef.webContents.send('browser-state', {
    activeId, tabs: tabs.map(tab => ({ id: tab.id, title: tab.title, url: tab.url })),
    url: current ? current.url : homeUrl, loading: current ? current.view.webContents.isLoading() : false,
    canGoBack: current ? current.view.webContents.canGoBack() : false,
    canGoForward: current ? current.view.webContents.canGoForward() : false
  })
}
function createWindow() {
  windowRef = new BrowserWindow({ width: 1440, height: 900, minWidth: 900, minHeight: 600, title: 'Breeze Browser', backgroundColor: '#10131a', frame: false, webPreferences: { preload: path.join(__dirname, 'preload.js'), contextIsolation: true } })
  windowRef.loadFile(path.join(__dirname, 'index.html'))
  windowRef.on('resize', layout)
  windowRef.on('maximize', layout)
  windowRef.on('unmaximize', layout)
  windowRef.webContents.on('did-finish-load', () => { openTab(); layout(); sendState() })
}

app.whenReady().then(() => {
  session.defaultSession.setPermissionRequestHandler((_, __, callback) => callback(true))
  createWindow()
  app.on('activate', () => { if (!BrowserWindow.getAllWindows().length) createWindow() })
})
app.on('window-all-closed', () => { if (process.platform !== 'darwin') app.quit() })

ipcMain.on('navigate', (_, value) => { const tab = activeTab(); if (tab) tab.view.webContents.loadURL(normalize(value)) })
ipcMain.on('new-tab', (_, value) => openTab(value || homeUrl))
ipcMain.on('close-tab', (_, id) => closeTab(id))
ipcMain.on('activate-tab', (_, id) => activateTab(id))
ipcMain.on('go-back', () => activeTab()?.view.webContents.goBack())
ipcMain.on('go-forward', () => activeTab()?.view.webContents.goForward())
ipcMain.on('reload', () => activeTab()?.view.webContents.reload())
ipcMain.on('stop', () => activeTab()?.view.webContents.stop())
ipcMain.on('window-action', (_, action) => { if (action === 'minimize') windowRef.minimize(); if (action === 'maximize') windowRef.isMaximized() ? windowRef.unmaximize() : windowRef.maximize(); if (action === 'close') windowRef.close() })
ipcMain.on('open-external', (_, value) => shell.openExternal(value))
ipcMain.handle('snapshot', () => activeTab()?.view.webContents.capturePage().then(image => image.toDataURL()))
