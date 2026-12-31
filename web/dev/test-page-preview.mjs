// macOS: node web/dev/test-page-preview.mjs
// Add --slow-start to test startup beyond the old 45-second deadline.
// A temporary board, external project and hidden Electron window. No owner input or network.
import assert from "node:assert/strict";
import {execFileSync, spawnSync} from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import {join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {readPageTarget} from "./preview-app/lib.mjs";

const here = import.meta.dirname;
const main = execFileSync(
  "git",
  ["-C", here, "worktree", "list", "--porcelain"],
  {encoding: "utf8"}
)
  .split("\n", 1)[0]
  .slice("worktree ".length);
const build = join(main, "build");
mkdirSync(build, {recursive: true});
const root = mkdtempSync(join(build, "test-page-"));
const tasks = join(root, "tasks");
const project = join(root, "external project");
const task = `T9${Date.now()}`;
const dir = join(build, "preview", task);
const userdata = join(build, "preview", "electron-userdata", task);
const store = join(root, "build", "preview", "targets.json");
const taskFile = join(tasks, `${task}-page.md`);
const args = ["--tasks-dir", tasks, "--task", task];
const launcher = join(here, "preview-mac");
delete process.env.TASK_PREVIEW_STORE;
delete process.env.WEB_PREVIEW_LOCKED;
assert(!existsSync(dir) && !existsSync(userdata));

const writeTarget = entry =>
  writeFileSync(store, JSON.stringify({[task]: entry}));
const readTarget = () => readPageTarget(tasks, task);
const status = () => JSON.parse(readFileSync(join(dir, "status.json"), "utf8"));
const close = () =>
  execFileSync(launcher, [...args, "--close"], {stdio: "pipe", timeout: 10000});
function open(holdMs = 0, script = launcher) {
  execFileSync(
    script,
    [...args, "--headless-smoke", "--headless-hold-ms", String(holdMs)],
    {
      stdio: "pipe",
      timeout: 200000,
    }
  );
  const record = status();
  assert.equal(record.state, "open");
  assert(!JSON.stringify(record).includes(root));
  const result = JSON.parse(
    readFileSync(join(dir, "preview.log"), "utf8")
      .split("\n")
      .find(line => line.startsWith('{"event":"headless-ready"'))
  );
  assert.equal(result.pid, record.pid);
  assert.equal(result.checks.guestHasRequire, false);
  assert.equal(result.checks.threadItems, 1);
  return {...record, pgid: result.vitePgid};
}
function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    if (error.code !== "ESRCH") {
      throw error;
    }
    return false;
  }
}
async function waitClosed(record) {
  for (let i = 0; i < 100; i++) {
    if (
      !alive(record.pid) &&
      !alive(-record.pgid) &&
      (!existsSync(join(dir, "status.json")) || status().state === "closed")
    ) {
      return;
    }
    await delay(100);
  }
  assert.fail(
    "Window, process group or status still active after ten seconds."
  );
}

try {
  mkdirSync(tasks);
  mkdirSync(join(root, "build", "preview"), {recursive: true});
  mkdirSync(join(project, "node_modules", ".bin"), {recursive: true});
  writeFileSync(
    taskFile,
    `---
id: ${task}
title: Page preview test
area: kit
owner: preview test
status: in-progress
preview: page Test page
created: 2026-12-28
updated: 2026-12-28T12:00Z
---

## Thread

- 2026-12-28T12:00Z agent: Example thread entry
`
  );
  // An external Vite stand-in with a worker that ignores SIGTERM. Verify that
  // the supervisor reaps the whole group even after the direct child exits.
  const vite = join(project, "node_modules", ".bin", "vite");
  writeFileSync(
    vite,
    `#!/usr/bin/env node
const args = process.argv.slice(2);
const port = Number(args[4]);
require("node:assert/strict").deepEqual(args, ["dev","--host","127.0.0.1","--port", String(port),"--strictPort"]);
const worker = require("node:child_process").spawn(process.execPath, ["-e",
  'process.on("SIGTERM", () => {}); process.send("started"); setInterval(() => {}, 1000)'],
  { stdio: ["ignore","ignore","ignore","ipc"] });
const slow = require("node:fs").existsSync("slow");
let first = true;
worker.once("message", () => setTimeout(() => require("node:http").createServer((req, res) => {
  if (slow && first) {
    first = false;
    setTimeout(() => {
      if (!res.destroyed) require("node:fs").writeFileSync("completed", "yes");
      res.end("Ready");
    }, 3000);
    return;
  }
  require("node:fs").writeFileSync("route", req.url);
  res.setHeader("Content-Type", "text/html");
  res.end("<title>Page test</title><link rel=icon href=data:,>");
}).listen(port, "127.0.0.1"), slow ? 44000 : 0));
`,
    {mode: 0o755}
  );

  assert.throws(readTarget, /No local preview/);
  for (const url of [
    "http://example.org",
    "file:///private",
    "https://name@example.org",
    "https://x/a b",
  ]) {
    writeTarget({url});
    assert.throws(readTarget, /HTTPS/);
  }
  const url = "https://example.org/a?private=test";
  writeTarget({url});
  const hosted = readTarget();
  assert.equal(hosted.url, url);
  assert.equal(hosted.devServer, undefined);
  for (const devServer of [
    {cwd: "."},
    {cwd: project, route: "//bad"},
    {cwd: root},
  ]) {
    writeTarget({devServer});
    assert.throws(readTarget);
  }
  const failed = spawnSync(launcher, [...args, "--headless-smoke"], {
    timeout: 10000,
  });
  assert.equal(failed.status, 1, failed.stderr.toString());
  assert.match(failed.stderr.toString(), /installed Vite/);
  assert.equal(status().state, "failed");
  assert(!JSON.stringify(status()).includes(project));
  console.log("Passed private target resolution and failed status.");

  // Serve the exact HTTPS request in the guest partition, without making an
  // external request or changing TLS verification in the production launcher.
  const fixtureDev = join(root, "dev");
  mkdirSync(fixtureDev);
  for (const file of ["yarn", ".yarnrc.yml", ".yarn/releases"]) {
    cpSync(join(here, "..", file), join(root, file), {recursive: true});
  }
  const fixtureApp = join(fixtureDev, "preview-app");
  const fixtureLauncher = join(fixtureDev, "preview-mac");
  cpSync(launcher, fixtureLauncher);
  cpSync(join(here, "preview-app"), fixtureApp, {
    recursive: true,
    filter: path => !path.endsWith("/node_modules"),
  });
  const host = join(fixtureApp, "main.mjs");
  writeFileSync(
    host,
    readFileSync(host, "utf8") +
      `
import { session } from "electron";
import { writeFileSync } from "node:fs";
app.whenReady().then(() => {
  session.fromPartition("persist:preview").protocol.handle("https", request => {
    if (request.url !== ${JSON.stringify(url)}) return new Response(null, { status: 404 });
    writeFileSync(join(here, "requested"), "yes");
    return new Response("<title>Hosted page</title>", { headers: { "content-type": "text/html" } });
  });
});
`
  );
  writeTarget({url});
  const direct = open(0, fixtureLauncher);
  assert.equal(direct.port, 0);
  assert.equal(direct.pgid, 0);
  assert.equal(direct.pageKey, hosted.pageKey);
  assert(!JSON.stringify(direct).includes("example.org"));
  assert(existsSync(join(fixtureApp, "requested")));
  assert(!existsSync(join(dir, "web-install.log")));
  console.log("Passed direct HTTPS request with no Vite process.");

  writeTarget({url, devServer: {cwd: project}});
  assert.equal(readTarget().url, undefined);
  const slow = process.argv.includes("--slow-start");
  if (slow) {
    writeFileSync(join(project, "slow"), "");
  }
  const first = open();
  if (slow) {
    assert(
      existsSync(join(project, "completed")),
      "The first slow request was cancelled"
    );
    rmSync(join(project, "slow"));
    console.log("Passed 44-second startup and 3-second first render.");
  }
  assert.equal(first.branch, "@page");
  assert.equal(first.route, "/");
  assert.equal(first.pageKey, readTarget().pageKey);
  assert(first.port > 0 && first.pgid > 1 && alive(-first.pgid));
  assert.equal(open().pid, first.pid);
  writeTarget({devServer: {cwd: project, route: "/catalog"}});
  const second = open();
  assert.notEqual(second.pid, first.pid);
  assert.notEqual(second.pageKey, first.pageKey);
  assert(!alive(-first.pgid));
  assert.equal(readFileSync(join(project, "route"), "utf8"), "/catalog");
  close();
  await waitClosed(second);
  console.log(
    "Passed thread, sandbox, reuse, target change, route and --close."
  );

  const timed = open(1200);
  await waitClosed(timed);
  assert.equal(status().state, "closed");
  const killed = open();
  process.kill(killed.pid, "SIGKILL");
  await waitClosed(killed);
  assert.equal(status().state, "closed");
  console.log(
    "Passed native window close and SIGKILL cleanup, including the worker."
  );

  writeFileSync(vite, "#!/usr/bin/env node\nprocess.exit(1);\n");
  const crashed = spawnSync(launcher, [...args, "--headless-smoke"], {
    timeout: 15000,
  });
  assert.equal(crashed.status, 1, crashed.stderr.toString());
  assert.equal(status().state, "failed");
  console.log(
    "Passed early Vite exit without waiting for the startup timeout."
  );
} finally {
  if (existsSync(join(dir, "status.json"))) {
    close();
  }
  for (const path of [root, dir, userdata]) {
    rmSync(path, {recursive: true, force: true});
  }
}
