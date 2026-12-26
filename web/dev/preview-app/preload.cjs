// Context-isolated preload bridge for the preview shell window.
// Exposes only narrow IPC helpers; the embedded <webview> gets no preload at all.

const { contextBridge, ipcRenderer } = require("electron");

contextBridge.exposeInMainWorld("previewApi", {
  getConfig: () => ipcRenderer.invoke("preview:get-config"),
  getThread: () => ipcRenderer.invoke("preview:get-thread"),
  sendReply: (text) => ipcRenderer.invoke("preview:send-reply", String(text ?? "")),
  setTheme: (source) => ipcRenderer.invoke("preview:set-theme", String(source ?? "system")),
  toggleDevTools: (webContentsId) => ipcRenderer.invoke("preview:toggle-devtools", Number(webContentsId)),
  onThreadUpdate: (listener) => {
    const handler = (_event, payload) => listener(payload);
    ipcRenderer.on("preview:thread-updated", handler);
    return () => ipcRenderer.removeListener("preview:thread-updated", handler);
  },
  onServerStatus: (listener) => {
    const handler = (_event, payload) => listener(payload);
    ipcRenderer.on("preview:server-status", handler);
    return () => ipcRenderer.removeListener("preview:server-status", handler);
  },
});
