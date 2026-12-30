#!/usr/bin/env node
// Supervises a Vite dev server in its own process group and guarantees the entire
// process tree (Yarn -> vite -> workerd/miniflare) exits cleanly both on SIGTERM/SIGINT
// and if the parent Electron host is SIGKILL'd or crashes.
//
// Usage:
//   node vite-runner.mjs --parent-pid <PID> --cwd <webDir> --port <port> [--project-vite | --cmd <bin>] [--arg <arg> ...]

import {execFileSync, spawn} from "node:child_process";

const args = process.argv.slice(2);
let parentPid = 0;
let cwd = "";
let port = 0;
let projectVite = false;
let customCmd = "";
const customArgs = [];

for (let i = 0; i < args.length; i++) {
  const flag = args[i];
  if (flag === "--parent-pid") {
    parentPid = Number.parseInt(args[++i] ?? "", 10);
  } else if (flag === "--cwd") {
    cwd = args[++i] ?? "";
  } else if (flag === "--port") {
    port = Number.parseInt(args[++i] ?? "", 10);
  } else if (flag === "--project-vite") {
    projectVite = true;
  } else if (flag === "--cmd") {
    customCmd = args[++i] ?? "";
  } else if (flag === "--arg") {
    customArgs.push(args[++i] ?? "");
  } else {
    process.stderr.write(`[vite-runner] unknown flag: ${flag}\n`);
    process.exit(2);
  }
}

if (
  !Number.isInteger(parentPid) ||
  parentPid <= 1 ||
  !cwd ||
  !Number.isInteger(port) ||
  port < 1 ||
  port > 65535
) {
  process.stderr.write(
    "[vite-runner] missing or invalid --parent-pid, --cwd, or --port\n"
  );
  process.exit(2);
}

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

function listDescendantPids(rootPid) {
  // Collects any descendant of rootPid (even if a child like workerd started its own PGID).
  try {
    const out = execFileSync("ps", ["-axo", "pid=,ppid="], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    });
    const childrenOf = new Map();
    for (const line of out.split(/\r?\n/)) {
      const parts = line.trim().split(/\s+/);
      if (parts.length < 2) {
        continue;
      }
      const pid = Number.parseInt(parts[0], 10);
      const ppid = Number.parseInt(parts[1], 10);
      if (!Number.isInteger(pid) || !Number.isInteger(ppid)) {
        continue;
      }
      let list = childrenOf.get(ppid);
      if (!list) {
        list = [];
        childrenOf.set(ppid, list);
      }
      list.push(pid);
    }
    const result = [];
    const queue = [rootPid];
    const seen = new Set([rootPid]);
    while (queue.length > 0) {
      const cur = queue.shift();
      for (const child of childrenOf.get(cur) ?? []) {
        if (!seen.has(child)) {
          seen.add(child);
          result.push(child);
          queue.push(child);
        }
      }
    }
    return result;
  } catch {
    return [];
  }
}

const cmd = customCmd || (projectVite ? "./node_modules/.bin/vite" : "./yarn");
const viteArgs = [
  "--host",
  "127.0.0.1",
  "--port",
  String(port),
  "--strictPort",
];
const cmdArgs = customCmd ? customArgs : ["dev", ...viteArgs];

const env = {...process.env};
delete env.ELECTRON_RUN_AS_NODE;

// detached: true places the spawned Vite command in its own process group (PGID = child.pid).
const child = spawn(cmd, cmdArgs, {
  cwd,
  env,
  detached: true,
  stdio: ["ignore", "pipe", "pipe"],
});

const childPid = child.pid ?? 0;
if (!childPid) {
  process.stderr.write("[vite-runner] failed to spawn dev server\n");
  process.exit(1);
}

// Report child PGID to parent Electron host on a structured control line.
process.stdout.write(`__VITE_PGID__:${childPid}\n`);

child.stdout.on("data", chunk => {
  if (!shuttingDown) {
    process.stdout.write(chunk);
  }
});
child.stderr.on("data", chunk => {
  if (!shuttingDown) {
    process.stderr.write(chunk);
  }
});

let shuttingDown = false;
let childExited = false;

function signalTree(signal) {
  const descendants = listDescendantPids(childPid);
  try {
    process.kill(-childPid, signal);
  } catch {
    // Process group may already be gone.
  }
  for (const pid of descendants) {
    try {
      process.kill(pid, signal);
    } catch {
      // Child may already be gone.
    }
  }
}

function treeStillAlive() {
  if (isGroupAlive(childPid)) {
    return true;
  }
  return listDescendantPids(childPid).some(isPidAlive);
}

function shutdown(reason, exitCode = 0) {
  if (shuttingDown) {
    return;
  }
  shuttingDown = true;
  clearInterval(parentPoll);

  signalTree("SIGTERM");

  const deadline = Date.now() + 1500;
  const waitTimer = setInterval(() => {
    if (!treeStillAlive()) {
      clearInterval(waitTimer);
      process.exit(exitCode);
      return;
    }
    if (Date.now() >= deadline) {
      signalTree("SIGKILL");
      // Brief grace so the kernel reaps SIGKILL'd members before exiting.
      setTimeout(() => process.exit(exitCode), 100).unref();
      clearInterval(waitTimer);
    }
  }, 50);
}

child.on("exit", (code, signal) => {
  childExited = true;
  if (!shuttingDown) {
    // Ensure any lingering grandchildren in the group are also terminated.
    shutdown(`child-exit:${code ?? signal ?? 0}`, code ?? 1);
  }
});

child.on("error", err => {
  process.stderr.write(`[vite-runner] spawn error: ${err.message}\n`);
  if (!shuttingDown) {
    shutdown("spawn-error", 1);
  }
});

// A busy server can write to the broken log pipe before we see stdin close.
for (const output of [process.stdout, process.stderr]) {
  output.on("error", () => shutdown("parent-output-closed", 0));
}

// Primary death detector: parent holds stdin pipe open; OS delivers EOF immediately on SIGKILL.
process.stdin.resume();
process.stdin.on("end", () => shutdown("parent-stdin-end", 0));
process.stdin.on("close", () => shutdown("parent-stdin-close", 0));

// Redundant death detector: poll parent PID every 400ms in case stdin was inherited or closed late.
const parentPoll = setInterval(() => {
  if (childExited || shuttingDown) {
    return;
  }
  if (process.ppid !== parentPid || !isPidAlive(parentPid)) {
    shutdown("parent-gone", 0);
  }
}, 400);

process.on("SIGTERM", () => shutdown("sigterm", 0));
process.on("SIGINT", () => shutdown("sigint", 0));
process.on("SIGHUP", () => shutdown("sighup", 0));
