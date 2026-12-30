// After opening any preview, run node web/dev/test-preview-links.cjs.
// Exercise the real webview event bridge without opening a window or sending input.
const assert = require("node:assert/strict");
const {mkdirSync, mkdtempSync, rmSync} = require("node:fs");
const {join} = require("node:path");
const {setTimeout: wait} = require("node:timers/promises");

// Let Electron finish flushing its profile before removing the temporary files.
if (!process.versions.electron) {
  const {execFileSync} = require("node:child_process");
  const main = execFileSync(
    "git",
    ["-C", __dirname, "worktree", "list", "--porcelain"],
    {encoding: "utf8"}
  )
    .split("\n", 1)[0]
    .slice("worktree ".length);
  const build = join(main, "build");
  const electron = require(
    join(build, "web-preview-runtime/node_modules/electron")
  );
  const root = mkdtempSync(join(build, "preview-links-"));
  try {
    execFileSync(electron, [__filename, root], {
      stdio: "inherit",
      timeout: 45000,
      env: {...process.env, TMPDIR: root},
    });
  } finally {
    rmSync(root, {force: true, recursive: true});
  }
  return;
}

const {app, BrowserWindow, ipcMain, session} = require("electron");
const shell = join(__dirname, "preview-app");
const root = process.argv[2];
for (const name of ["userData", "sessionData", "logs", "crashDumps", "temp"]) {
  const dir = join(root, name);
  mkdirSync(dir);
  app.setPath(name, dir);
}
if (process.platform === "darwin") {
  app.setActivationPolicy("prohibited");
}
app.commandLine.appendSwitch("disable-renderer-backgrounding");

async function check() {
  const url = "https://preview.example/guide/";
  const html =
    '<title>Guide</title><a href="../catalog?q=tools#results">Catalog</a>';
  session
    .fromPartition("persist:preview")
    .protocol.handle(
      "https",
      () => new Response(html, {headers: {"Content-Type": "text/html"}})
    );
  ipcMain.handle("preview:get-config", () => ({
    url,
    isPage: true,
    taskId: "T1",
    title: "Guide",
    branch: "@page",
    route: "/",
    navState: {},
  }));
  ipcMain.handle("preview:get-nav-state", () => ({}));
  ipcMain.handle("preview:get-thread", () => ({entries: []}));

  const window = new BrowserWindow({
    width: 800,
    height: 560,
    show: false,
    webPreferences: {
      preload: join(shell, "preload.cjs"),
      webviewTag: true,
      sandbox: true,
    },
  });
  const host = window.webContents;
  const loaded = new Promise(resolve => {
    host.once("did-attach-webview", (_, guest) =>
      guest.once("did-finish-load", () => resolve(guest))
    );
  });
  await window.loadFile(join(shell, "shell.html"));
  const guest = await loaded;
  const target = await guest.executeJavaScript(
    'document.querySelector("a").href'
  );

  async function read(text) {
    for (let i = 0; i < 100; i++) {
      const info = await host.executeJavaScript(`(() => {
        const label = document.getElementById("link-target");
        const rect = label.getBoundingClientRect();
        return {
          text: label.textContent,
          visible: label.getClientRects().length > 0,
          corner: rect.left < 16 && innerHeight - rect.bottom < 16,
          fits: rect.right <= document.getElementById("thread-pane").getBoundingClientRect().left,
          ellipsis: label.scrollWidth > label.clientWidth && getComputedStyle(label).textOverflow === "ellipsis",
          hit: document.elementFromPoint(rect.left + 2, rect.top + 2)?.id,
        };
      })()`);
      if (info.text === text) {
        return info;
      }
      await wait(20);
    }
    assert.fail("The shell did not receive the link target");
  }

  assert.equal((await read("")).visible, false);
  // Send Electron's notification at the guest boundary. The shell receives the
  // normal webview event. No user input or site-side instrumentation is needed.
  guest.emit("update-target-url", {}, target);
  const short = await read("https://preview.example/catalog?q=tools#results");
  assert(short.visible && short.corner && short.fits && !short.ellipsis);
  assert.equal(short.hit, "preview-webview");

  const long = url + "very-long/".repeat(60);
  guest.emit("update-target-url", {}, long);
  const clipped = await read(long);
  assert(clipped.visible && clipped.corner && clipped.fits && clipped.ellipsis);
  assert.equal(clipped.hit, "preview-webview");

  guest.emit("update-target-url", {}, "");
  assert.equal((await read("")).visible, false);
  guest.emit("update-target-url", {}, target);
  assert((await read(target)).visible);
  guest.reload();
  assert.equal((await read("")).visible, false);
  console.log(
    "Passed link target, truncation, corner, hit testing, empty target and navigation."
  );
}

const timer = setTimeout(() => {
  console.error("Link preview test timed out");
  app.exit(1);
}, 30000);
app
  .whenReady()
  .then(check)
  .then(() => {
    clearTimeout(timer);
    app.exit(0);
  })
  .catch(error => {
    console.error(error);
    app.exit(1);
  });
