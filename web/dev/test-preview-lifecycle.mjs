#!/usr/bin/env node
// Automated unit + integration lifecycle test for web/dev/preview-mac and preview-app.
// Runs completely headless (--headless-test) so no GUI window is left open on macOS.

import assert from "node:assert/strict";
import {execFileSync, spawn} from "node:child_process";
import {
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import http from "node:http";
import net from "node:net";
import {dirname, join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {fileURLToPath} from "node:url";
import {
  buildLocalPreviewUrl,
  findTaskFile,
  isValidBranch,
  isValidRoute,
  normalizeTaskId,
  parseTaskThread,
  parseTaskWebPreviewFile,
  parseWebPreviewValue,
  readStatus,
  writeStatusAtomic,
} from "./preview-app/lib.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const worktree = dirname(dirname(here));
const mainRoot = execFileSync(
  "git",
  ["-C", here, "worktree", "list", "--porcelain"],
  {
    encoding: "utf8",
  }
)
  .split(/\r?\n/)
  .find(line => line.startsWith("worktree "))
  ?.slice("worktree ".length);

assert.ok(mainRoot, "failed to resolve main checkout via git worktree list");

const previewMac = join(here, "preview-mac");
const viteRunner = join(here, "preview-app", "vite-runner.mjs");
const taskTool = join(mainRoot, "tools", "task");
const currentBranch = execFileSync(
  "git",
  ["-C", worktree, "rev-parse", "--abbrev-ref", "HEAD"],
  {
    encoding: "utf8",
  }
).trim();

function isPidAlive(pid) {
  if (!Number.isInteger(pid) || pid <= 1) {
    return false;
  }
  try {
    process.kill(pid, 0);
    return true;
  } catch (err) {
    return err && err.code === "EPERM";
  }
}

function isGroupAlive(pgid) {
  if (!Number.isInteger(pgid) || pgid <= 1) {
    return false;
  }
  try {
    process.kill(-pgid, 0);
    return true;
  } catch (err) {
    return err && err.code === "EPERM";
  }
}

function processStartEpoch(pid) {
  const out = execFileSync("ps", ["-o", "lstart=", "-p", String(pid)], {
    env: {...process.env, LC_ALL: "C", TZ: "UTC0"},
    encoding: "utf8",
    stdio: ["ignore", "pipe", "ignore"],
  }).trim();
  assert.ok(out, `ps lstart empty for pid ${pid}`);
  return Math.floor(Date.parse(`${out} UTC`) / 1000);
}

function allocatePort() {
  return new Promise((resolve, reject) => {
    const s = net.createServer();
    s.listen(0, "127.0.0.1", () => {
      const addr = s.address();
      const port = typeof addr === "object" && addr ? addr.port : 0;
      s.close(err => (err ? reject(err) : resolve(port)));
    });
  });
}

function httpGetStatus(url) {
  return new Promise(resolve => {
    const req = http.get(url, {timeout: 2000}, res => {
      res.resume();
      resolve(res.statusCode ?? 0);
    });
    req.once("timeout", () => {
      req.destroy();
      resolve(0);
    });
    req.once("error", () => resolve(0));
  });
}

async function waitFor(predicate, timeoutMs, intervalMs = 100) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (await predicate()) {
      return true;
    }
    await sleep(intervalMs);
  }
  return false;
}

// ------------------------------------------------------------------ 1. Unit tests
console.log(
  "[test] 1/4 unit tests (validation, parsing, status atomic write)..."
);

assert.equal(normalizeTaskId("T1650"), "T1650");
assert.equal(normalizeTaskId("t5"), "T005");
assert.equal(normalizeTaskId("42"), "T042");
assert.equal(normalizeTaskId("bad"), undefined);
assert.equal(normalizeTaskId("T1;rm"), undefined);

assert.equal(isValidBranch("branding/t1650-web-preview"), true);
assert.equal(isValidBranch("main"), true);
assert.equal(isValidBranch("../escape"), false);
assert.equal(isValidBranch("a//b"), false);
assert.equal(isValidBranch("branch.lock"), false);
assert.equal(isValidBranch("branch/"), false);
assert.equal(isValidBranch("branch."), false);
assert.equal(isValidBranch("bad branch"), false);

assert.equal(isValidRoute("/"), true);
assert.equal(isValidRoute("/rfds/D018"), true);
assert.equal(isValidRoute("/guide/getting_started~1.html"), true);
assert.equal(isValidRoute(""), false);
assert.equal(isValidRoute("rfds"), false);
assert.equal(isValidRoute("/rfds?q=1"), false);
assert.equal(isValidRoute("/rfds#top"), false);
assert.equal(isValidRoute("/../etc/passwd"), false);
assert.equal(isValidRoute("//evil.example"), false);
assert.equal(isValidRoute("/bad route"), false);

assert.deepEqual(parseWebPreviewValue("web branding/t1650-web-preview: /"), {
  kind: "web",
  branch: "branding/t1650-web-preview",
  route: "/",
});
assert.deepEqual(parseWebPreviewValue("web branding/t1645-home: /rfds"), {
  kind: "web",
  branch: "branding/t1645-home",
  route: "/rfds",
});
assert.equal(parseWebPreviewValue("canvas kit/x: Button"), undefined);
assert.equal(parseWebPreviewValue("page home"), undefined);
assert.equal(parseWebPreviewValue("web branding/ok: /bad?query=1"), undefined);
assert.equal(parseWebPreviewValue("web branding/ok: /a/../b"), undefined);

assert.equal(
  buildLocalPreviewUrl(41234, "/guide"),
  "http://127.0.0.1:41234/guide"
);
assert.throws(() => buildLocalPreviewUrl(41234, "//evil.com"));
assert.throws(() => buildLocalPreviewUrl(0, "/"));

const sampleMd = `---
id: T99999
title: Sample Web Preview
status: in-progress
owner: agent
area: branding
preview: web branding/t1650-web-preview: /
created: 2026-12-26
updated: 2026-12-26T12:00Z
---

## Goal

Test task.

\`\`\`markdown
## Thread

- 2026-12-26T10:00Z agent: ignored inside code fence
\`\`\`

## Thread

- 2026-12-26T12:00Z agent, iteration 1: First pass on hero layout
  - Tightened spacing
  - Added dark mode tokens
- 2026-12-26T12:05Z owner: Looks clean, tighten the subtitle
- 2026-12-26T12:06Z agent, state: seen

## Log

- 2026-12-26T12:00Z started
`;
const parsedThread = parseTaskThread(sampleMd);
assert.equal(parsedThread.title, "Sample Web Preview");
assert.equal(parsedThread.malformed, false);
assert.equal(parsedThread.entries.length, 3);
assert.equal(parsedThread.entries[0].kind, "iteration");
assert.equal(parsedThread.entries[0].iteration, 1);
assert.deepEqual(parsedThread.entries[0].lines, [
  "First pass on hero layout",
  "Tightened spacing",
  "Added dark mode tokens",
]);
assert.equal(parsedThread.entries[1].who, "owner");
assert.equal(parsedThread.entries[2].kind, "state");

// ------------------------------------------------------------------ 2. vite-runner lifecycle tests
console.log(
  "[test] 2/4 vite-runner process-group cleanup (SIGTERM + parent SIGKILL)..."
);

const tmpRoot = join(
  mainRoot,
  "build",
  "tmp",
  `web-preview-test-${process.pid}`
);
mkdirSync(tmpRoot, {recursive: true});

// A mock dev server that spawns a grandchild HTTP server (simulating Yarn -> vite -> workerd).
const mockServerScript = join(tmpRoot, "mock-dev-server.mjs");
writeFileSync(
  mockServerScript,
  `import { spawn } from "node:child_process";
import http from "node:http";
const port = Number(process.argv[2]);
const role = process.argv[3] || "parent";
if (role === "parent") {
  const grand = spawn(process.execPath, [process.argv[1], String(port), "grandchild"], { stdio: "inherit" });
  console.log("__GRAND_PID__:" + grand.pid);
  setInterval(() => {}, 10000);
} else {
  const srv = http.createServer((_req, res) => { res.writeHead(200); res.end("ok"); });
  srv.listen(port, "127.0.0.1", () => console.log("__LISTENING__:" + port));
}
`,
  "utf8"
);

async function testViteRunnerNormalClose() {
  const port = await allocatePort();
  const runner = spawn(
    process.execPath,
    [
      viteRunner,
      "--parent-pid",
      String(process.pid),
      "--cwd",
      tmpRoot,
      "--port",
      String(port),
      "--cmd",
      process.execPath,
      "--arg",
      mockServerScript,
      "--arg",
      String(port),
      "--arg",
      "parent",
    ],
    {stdio: ["pipe", "pipe", "pipe"]}
  );
  let pgid = 0;
  let grandPid = 0;
  runner.stdout.on("data", buf => {
    for (const line of buf.toString("utf8").split(/\r?\n/)) {
      if (line.startsWith("__VITE_PGID__:")) {
        pgid = Number(line.split(":")[1]);
      }
      if (line.startsWith("__GRAND_PID__:")) {
        grandPid = Number(line.split(":")[1]);
      }
    }
  });

  const up = await waitFor(
    async () => (await httpGetStatus(`http://127.0.0.1:${port}/`)) === 200,
    5000
  );
  assert.equal(up, true, "mock dev server did not start listening");
  assert.ok(pgid > 1 && grandPid > 1, "expected child PGID and grandchild PID");

  runner.kill("SIGTERM");
  const gone = await waitFor(
    async () =>
      !isPidAlive(runner.pid) &&
      !isGroupAlive(pgid) &&
      !isPidAlive(grandPid) &&
      (await httpGetStatus(`http://127.0.0.1:${port}/`)) === 0,
    4000
  );
  assert.equal(
    gone,
    true,
    "SIGTERM failed to terminate vite-runner tree and listener"
  );
}

async function testViteRunnerParentSigkill() {
  const port = await allocatePort();
  const mockHostScript = join(tmpRoot, "mock-host.mjs");
  writeFileSync(
    mockHostScript,
    `import { spawn } from "node:child_process";
const runner = spawn(process.execPath, ${JSON.stringify([
      viteRunner,
      "--parent-pid",
      "__SELF__",
      "--cwd",
      tmpRoot,
      "--port",
      String(port),
      "--cmd",
      process.execPath,
      "--arg",
      mockServerScript,
      "--arg",
      String(port),
      "--arg",
      "parent",
    ])}.map((a) => (a === "__SELF__" ? String(process.pid) : a)), { stdio: ["pipe", "inherit", "inherit"] });
console.log("__RUNNER_PID__:" + runner.pid);
setInterval(() => {}, 10000);
`,
    "utf8"
  );

  const host = spawn(process.execPath, [mockHostScript], {
    stdio: ["ignore", "pipe", "pipe"],
  });
  let runnerPid = 0;
  let pgid = 0;
  let grandPid = 0;
  host.stdout.on("data", buf => {
    for (const line of buf.toString("utf8").split(/\r?\n/)) {
      if (line.startsWith("__RUNNER_PID__:")) {
        runnerPid = Number(line.split(":")[1]);
      }
      if (line.startsWith("__VITE_PGID__:")) {
        pgid = Number(line.split(":")[1]);
      }
      if (line.startsWith("__GRAND_PID__:")) {
        grandPid = Number(line.split(":")[1]);
      }
    }
  });

  const up = await waitFor(
    async () => (await httpGetStatus(`http://127.0.0.1:${port}/`)) === 200,
    5000
  );
  assert.equal(up, true, "mock host + vite-runner did not start listening");
  assert.ok(
    runnerPid > 1 && pgid > 1 && grandPid > 1,
    "expected runner, pgid, and grandchild PIDs"
  );

  // Hard-kill the parent host process with SIGKILL.
  process.kill(host.pid, "SIGKILL");

  const gone = await waitFor(
    async () =>
      !isPidAlive(host.pid) &&
      !isPidAlive(runnerPid) &&
      !isGroupAlive(pgid) &&
      !isPidAlive(grandPid) &&
      (await httpGetStatus(`http://127.0.0.1:${port}/`)) === 0,
    5000
  );
  assert.equal(
    gone,
    true,
    "SIGKILL of parent left orphaned vite-runner/grandchild/listener"
  );
}

try {
  await testViteRunnerNormalClose();
  await testViteRunnerParentSigkill();

  // ------------------------------------------------------------------ 3. End-to-end preview-mac + Electron + real Vite test
  console.log(
    "[test] 3/4 end-to-end preview-mac + Electron + real Vite (normal --close AND SIGKILL)..."
  );

  // Allow one minute for dependency installation before the launcher's
  // three-minute window deadline, even when reopening an existing preview.
  const launchTimeoutMs = 240_000;
  const testTid = "T99999";
  const tmpTasksDir = join(tmpRoot, "tasks");
  mkdirSync(tmpTasksDir, {recursive: true});
  const testTaskPath = join(
    tmpTasksDir,
    `${testTid}-web-preview-lifecycle-test.md`
  );
  writeFileSync(
    testTaskPath,
    `---
id: ${testTid}
title: Web preview lifecycle test
status: in-progress
owner: web preview agent
area: branding
preview: web ${currentBranch}: /
created: 2026-12-26
updated: 2026-12-26T12:00Z
---

## Goal

Automated lifecycle test task.

## Log

- 2026-12-26T12:00Z created for test
`,
    "utf8"
  );

  // Also test fallback task parser + tools/task thread owner round-trip on the temp task.
  assert.equal(findTaskFile(tmpTasksDir, testTid), testTaskPath);
  const parsedPreview = parseTaskWebPreviewFile(testTaskPath);
  assert.equal(parsedPreview.branch, currentBranch);
  assert.equal(parsedPreview.route, "/");

  execFileSync(
    "python3",
    [
      taskTool,
      "--dir",
      tmpTasksDir,
      "thread",
      "owner",
      testTid,
      "Automated thread check",
    ],
    {
      encoding: "utf8",
    }
  );
  const afterReply = parseTaskThread(readFileSync(testTaskPath, "utf8"));
  assert.equal(afterReply.entries.length, 1);
  assert.equal(afterReply.entries[0].who, "owner");
  assert.equal(afterReply.entries[0].lines[0], "Automated thread check");

  // Snapshot macOS ~/Library/Caches/electron mtime before launching preview-mac.
  const homeDir = process.env.HOME || "";
  const libElectronCache = join(homeDir, "Library", "Caches", "electron");
  const libElectronAppSupport = join(
    homeDir,
    "Library",
    "Application Support",
    "Electron"
  );
  const cacheMtimeBefore = existsSync(libElectronCache)
    ? statSync(libElectronCache).mtimeMs
    : null;
  const appSupportMtimeBefore = existsSync(libElectronAppSupport)
    ? statSync(libElectronAppSupport).mtimeMs
    : null;

  const previewDir = join(mainRoot, "build", "preview", testTid);
  const statusPath = join(previewDir, "status.json");
  const logPath = join(previewDir, "preview.log");
  const userDataPath = join(
    mainRoot,
    "build",
    "preview",
    "electron-userdata",
    testTid
  );

  try {
    // 3A. Launch via preview-mac --headless-test and close cleanly via --close.
    execFileSync(
      previewMac,
      ["--task", testTid, "--tasks-dir", tmpTasksDir, "--headless-test"],
      {
        encoding: "utf8",
        stdio: ["ignore", "pipe", "pipe"],
        timeout: launchTimeoutMs,
      }
    );

    const st1 = readStatus(statusPath);
    assert.ok(st1, "status.json missing after preview-mac launch");
    assert.equal(st1.state, "open");
    assert.equal(st1.branch, currentBranch);
    assert.equal(st1.route, "/");
    assert.equal(Number.isInteger(st1.pid) && st1.pid > 1, true);
    assert.equal(Number.isInteger(st1.port) && st1.port > 0, true);
    assert.equal(isPidAlive(st1.pid), true, "Electron PID is not alive");
    const procStart1 = processStartEpoch(st1.pid);
    assert.ok(
      st1.since + 2 >= procStart1,
      `status.since (${st1.since}) < process start (${procStart1})`
    );

    const httpCode1 = await httpGetStatus(`http://127.0.0.1:${st1.port}/`);
    assert.equal(
      httpCode1,
      200,
      `expected HTTP 200 from live Vite server, got ${httpCode1}`
    );

    const log1 = readFileSync(logPath, "utf8");
    const readyLine1 = log1
      .split(/\r?\n/)
      .map(l => {
        try {
          return JSON.parse(l);
        } catch {
          return null;
        }
      })
      .find(o => o && o.event === "headless-ready");
    assert.ok(readyLine1, "missing headless-ready line in preview.log");
    assert.equal(
      readyLine1.userData,
      userDataPath,
      "Electron userData escaped build/preview/electron-userdata"
    );
    assert.ok(readyLine1.checks, "missing hidden shell UI checks");
    assert.equal(
      readyLine1.checks.hasNodeRequire,
      false,
      "shell must keep nodeIntegration disabled"
    );
    assert.equal(
      readyLine1.checks.guestHasRequire,
      false,
      "webview guest must keep nodeIntegration disabled"
    );
    assert.equal(
      readyLine1.checks.desktopMode,
      "desktop",
      "Desktop (1280) viewport toggle failed"
    );
    assert.equal(
      readyLine1.checks.mobileMode,
      "mobile",
      "Mobile (390) viewport toggle failed"
    );
    assert.equal(
      readyLine1.checks.fullMode,
      "full",
      "Full viewport toggle failed"
    );
    assert.equal(
      readyLine1.checks.darkMatches,
      true,
      "Dark nativeTheme.themeSource did not propagate to webview"
    );
    assert.equal(
      readyLine1.checks.lightMatches,
      true,
      "Light nativeTheme.themeSource did not propagate to webview"
    );
    assert.equal(
      readyLine1.checks.threadItems,
      1,
      "Thread panel did not render initial owner entry"
    );
    assert.deepEqual(
      readyLine1.checks.navInitial,
      {route: "/", backDisabled: true, forwardDisabled: true},
      "Initial Back/Forward state should be disabled at /"
    );
    assert.deepEqual(
      readyLine1.checks.navAfterSpa,
      {route: "/guide", backDisabled: false, forwardDisabled: true},
      "SPA pushState navigation should enable Back and update route pill"
    );
    assert.deepEqual(
      readyLine1.checks.navAfterBackBtn,
      {route: "/", backDisabled: true, forwardDisabled: false},
      "Back button click should navigate back to / and enable Forward"
    );
    assert.deepEqual(
      readyLine1.checks.navAfterForwardBtn,
      {route: "/guide", backDisabled: false, forwardDisabled: true},
      "Forward button click should navigate forward to /guide"
    );
    assert.deepEqual(
      readyLine1.checks.navAfterFull,
      {route: "/help", backDisabled: false, forwardDisabled: true},
      "Full navigation to /help should keep Back enabled and update route pill"
    );
    assert.deepEqual(
      readyLine1.checks.navAfterShortcutBack,
      {route: "/guide", backDisabled: false, forwardDisabled: false},
      "Back keyboard shortcut should navigate back from /help to /guide with both Back and Forward enabled"
    );
    assert.deepEqual(
      readyLine1.checks.navAfterShortcutForward,
      {route: "/help", backDisabled: false, forwardDisabled: true},
      "Forward keyboard shortcut should navigate forward from /guide to /help"
    );
    assert.deepEqual(
      readyLine1.checks.navAfterEditableArrow,
      {route: "/help", backDisabled: false, forwardDisabled: true},
      "Cmd+Left / Alt+Left inside #thread-input must not trigger browser navigation"
    );
    assert.ok(
      readyLine1.checks.title.includes(testTid) &&
        readyLine1.checks.title.includes(currentBranch),
      `Unexpected window title: ${readyLine1.checks.title}`
    );
    const vitePgid1 = readyLine1.vitePgid;
    assert.ok(Number.isInteger(vitePgid1) && vitePgid1 > 1, "missing vitePgid");

    // Close cleanly via preview-mac --close.
    execFileSync(
      previewMac,
      ["--task", testTid, "--tasks-dir", tmpTasksDir, "--close"],
      {
        encoding: "utf8",
        stdio: ["ignore", "pipe", "pipe"],
        timeout: 15_000,
      }
    );

    const closed1 = await waitFor(
      async () =>
        !isPidAlive(st1.pid) &&
        !isGroupAlive(vitePgid1) &&
        (await httpGetStatus(`http://127.0.0.1:${st1.port}/`)) === 0,
      5000
    );
    assert.equal(
      closed1,
      true,
      "preview-mac --close left Electron, Vite PGID, or port alive"
    );
    assert.equal(
      existsSync(statusPath),
      false,
      "status.json should be removed by --close"
    );

    // 3B. Re-launch via preview-mac --headless-test and hard-kill Electron with SIGKILL.
    execFileSync(
      previewMac,
      ["--task", testTid, "--tasks-dir", tmpTasksDir, "--headless-test"],
      {
        encoding: "utf8",
        stdio: ["ignore", "pipe", "pipe"],
        timeout: launchTimeoutMs,
      }
    );

    const st2 = readStatus(statusPath);
    assert.ok(
      st2 && st2.state === "open",
      "second launch did not reach state=open"
    );
    assert.equal(
      await httpGetStatus(`http://127.0.0.1:${st2.port}/`),
      200,
      "second Vite server not HTTP 200"
    );

    const log2 = readFileSync(logPath, "utf8");
    const readyLine2 = log2
      .split(/\r?\n/)
      .map(l => {
        try {
          return JSON.parse(l);
        } catch {
          return null;
        }
      })
      .find(o => o && o.event === "headless-ready");
    assert.ok(readyLine2 && readyLine2.vitePgid > 1, "missing second vitePgid");
    const vitePgid2 = readyLine2.vitePgid;

    // Hard-kill Electron with SIGKILL.
    process.kill(st2.pid, "SIGKILL");

    const cleanedAfterKill = await waitFor(async () => {
      const cur = readStatus(statusPath);
      return (
        !isPidAlive(st2.pid) &&
        !isGroupAlive(vitePgid2) &&
        (await httpGetStatus(`http://127.0.0.1:${st2.port}/`)) === 0 &&
        cur?.state === "closed"
      );
    }, 6000);
    assert.equal(
      cleanedAfterKill,
      true,
      "SIGKILL of Electron failed to terminate Vite PGID, close port, or mark status.json closed"
    );

    // ------------------------------------------------------------------ 4. Mac hygiene check
    console.log("[test] 4/4 verifying zero writes outside build/...");
    const cacheMtimeAfter = existsSync(libElectronCache)
      ? statSync(libElectronCache).mtimeMs
      : null;
    const appSupportMtimeAfter = existsSync(libElectronAppSupport)
      ? statSync(libElectronAppSupport).mtimeMs
      : null;
    assert.equal(
      cacheMtimeAfter,
      cacheMtimeBefore,
      "~/Library/Caches/electron was modified!"
    );
    assert.equal(
      appSupportMtimeAfter,
      appSupportMtimeBefore,
      "~/Library/Application Support/Electron was modified!"
    );

    // Quick atomic status write check.
    const tmpStatus = join(tmpRoot, "status.json");
    writeStatusAtomic(tmpStatus, {
      state: "building",
      branch: currentBranch,
      pid: process.pid,
      since: 1,
      estimate: 10,
    });
    assert.deepEqual(readStatus(tmpStatus), {
      state: "building",
      branch: currentBranch,
      pid: process.pid,
      since: 1,
      estimate: 10,
    });
  } finally {
    // Ensure any lingering test preview is stopped and test artifacts removed.
    try {
      execFileSync(
        previewMac,
        ["--task", testTid, "--tasks-dir", tmpTasksDir, "--close"],
        {
          stdio: "ignore",
          timeout: 10_000,
        }
      );
    } catch {
      // Already closed.
    }
    rmSync(previewDir, {recursive: true, force: true});
    rmSync(userDataPath, {recursive: true, force: true});
  }
} finally {
  rmSync(tmpRoot, {recursive: true, force: true});
}

console.log(
  "[test] ALL PASS: unit, vite-runner (SIGTERM + SIGKILL), preview-mac E2E (close + SIGKILL), Mac hygiene"
);
