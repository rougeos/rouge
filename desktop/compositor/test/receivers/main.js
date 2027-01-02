// An Electron app with one window on the page run.py gives it.
const { app, BrowserWindow } = require("electron");
app.whenReady().then(() => new BrowserWindow({ width: 500, height: 450 }).loadURL(process.argv[process.argv.length - 1].replace(/^--app=/, "")));
