// The demo as an Electron app: one BrowserWindow loading the built page from disk.
// Usage: electron main.cjs   (env DEMO_DIST = the demo's dist folder, DEMO_QUERY = query string)
const { app, BrowserWindow, crashReporter } = require("electron");
const path = require("node:path");

// No telemetry exists in Electron itself; keep crash uploads off explicitly.
crashReporter.start({ uploadToServer: false, submitURL: "" });

app.whenReady().then(() => {
  const win = new BrowserWindow({ width: 800, height: 600, title: process.env.APP_TITLE || "electron-demo", backgroundColor: "#f4f5f8" });
  const query = Object.fromEntries(new URLSearchParams(process.env.DEMO_QUERY || ""));
  win.loadFile(path.join(process.env.DEMO_DIST, "index.html"), { query });
});
app.on("window-all-closed", () => app.quit());
