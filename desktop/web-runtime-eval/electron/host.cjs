// A minimal shared engine: one Electron process, started once "by the OS", that opens each app as a
// window of its own. Electron is used here only as a small Chromium embedder (the content layer
// without Chrome's browser features): no extensions, no sync, no component updater.
//   electron host.cjs        env HOST_SOCKET = Unix socket path
// Each line written to the socket is a JSON request {"url": ..., "app": ...}; the app gets its own
// storage partition (cookies, storage, cache) and a sandboxed renderer.
const { app, BrowserWindow } = require("electron");
const net = require("node:net");
const fs = require("node:fs");

const sock = process.env.HOST_SOCKET;

app.whenReady().then(() => {
  try { fs.unlinkSync(sock); } catch {}
  net.createServer((c) => {
    let buf = "";
    c.on("data", (d) => {
      buf += d;
      let i;
      while ((i = buf.indexOf("\n")) >= 0) {
        const req = JSON.parse(buf.slice(0, i));
        buf = buf.slice(i + 1);
        const win = new BrowserWindow({
          width: 800, height: 600, title: req.app, backgroundColor: "#f4f5f8",
          webPreferences: { partition: `persist:${req.app}`, sandbox: true, contextIsolation: true },
        });
        win.loadURL(req.url);
        c.write("ok\n");
      }
    });
  }).listen(sock);
});
// The engine stays up with no window, as a system service would.
app.on("window-all-closed", () => {});
