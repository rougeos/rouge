// The record of a design round's window follows its process (dev/preview-record, dev/preview-mac;
// T823): closed when the window ends, whoever ends it, and never another program's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { chmodSync, cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const DEV = fileURLToPath(new URL("../dev/", import.meta.url));
const RECORD = join(DEV, "preview-record");
const TOOL = fileURLToPath(new URL("../../../../tools/task", import.meta.url));

const now = () => Math.floor(Date.now() / 1000);
const read = (path) => JSON.parse(readFileSync(path, "utf8"));

/** Waits for `isSo`; the limit is only for giving up. */
async function until(isSo, what) {
  const end = Date.now() + 30_000;
  while (!isSo()) {
    assert.ok(Date.now() < end, `given up waiting for ${what}`);
    await new Promise((r) => setTimeout(r, 20));
  }
}

function folder(t) {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), "preview-record-")));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
}

function window(t) {
  const p = spawn("sleep", ["600"], { stdio: "ignore" });
  t.after(() => p.kill("SIGKILL"));
  return p;
}

function record(dir, id, fields) {
  mkdirSync(join(dir, id), { recursive: true });
  const path = join(dir, id, "status.json");
  writeFileSync(path, JSON.stringify({ branch: "kit/a", ...fields }));
  return path;
}

const isRunning = (path) => spawnSync(RECORD, ["is-running", path]).status === 0;

test("a record names a running window until its process has ended, and no program that came later", (t) => {
  const dir = folder(t);
  assert.ok(isRunning(record(dir, "T001", { state: "open", pid: process.pid, since: now() })));
  // The number was given again: this process started long after that record was written.
  assert.ok(!isRunning(record(dir, "T001", { state: "open", pid: process.pid, since: now() - 3600 })));
  for (const fields of [{ state: "open", pid: 999999, since: now() }, { state: "open", pid: 1, since: now() }, { state: "open", pid: process.pid },
    { state: "failed", pid: process.pid, since: now() }, { state: "closed" }]) {
    assert.ok(!isRunning(record(dir, "T001", fields)), JSON.stringify(fields));
  }
  assert.ok(!isRunning(join(dir, "none.json")));
});

test("followed, a record says closed once the window's process ends; one that became another window's is left", async (t) => {
  const dir = folder(t);
  const one = window(t), two = window(t);
  const first = record(dir, "T001", { state: "open", pid: one.pid, since: now() });
  const second = record(dir, "T002", { state: "open", pid: two.pid, since: now() });
  const followers = [first, second].map((path) => spawn(RECORD, ["follow", path], { stdio: ["ignore", "pipe", "ignore"] }));
  await Promise.all(followers.map((f) => new Promise((r) => f.stdout.once("data", r))));
  const ended = followers.map((f) => new Promise((r) => f.on("exit", r)));
  assert.equal(read(first).state, "open");
  one.kill();
  assert.equal(await ended[0], 0);
  assert.equal(read(first).state, "closed");
  assert.equal(read(first).branch, "kit/a");
  // Opened again on another branch before the end of the first was seen.
  const next = { state: "building", branch: "kit/b", pid: process.pid, since: now() };
  writeFileSync(second, JSON.stringify(next));
  two.kill();
  assert.equal(await ended[1], 0);
  assert.deepEqual(read(second), next);
});

test("a window that ended before it was followed is closed at once; a sweep closes the ones nobody followed", async (t) => {
  const dir = folder(t);
  const gone = record(dir, "T001", { state: "open", pid: 999999, since: now() });
  execFileSync(RECORD, ["follow", gone]);
  assert.equal(read(gone).state, "closed");
  const stale = record(dir, "T002", { state: "open", pid: process.pid, since: now() - 3600 });
  const open = record(dir, "T003", { state: "open", pid: process.pid, since: now() });
  const failed = record(dir, "T004", { state: "failed", reason: "it did not build" });
  execFileSync(RECORD, ["sweep", dir]);
  assert.deepEqual([stale, open, failed].map((p) => read(p).state), ["closed", "open", "failed"]);
});

test("Open Preview: the branch's window opens, the record follows it, and another program is never ended", { skip: process.platform !== "darwin" && "the previews' script is for the Mac" }, async (t) => {
  // A repository of its own, with the real launcher and a branch whose focused canvas is a `sleep`.
  const root = folder(t);
  const git = (...args) => execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", ...args], { cwd: root, stdio: "ignore" });
  const dev = join(root, "kit/apps/canvas/dev");
  mkdirSync(dev, { recursive: true });
  mkdirSync(join(root, "tools"));
  for (const f of ["preview-mac", "preview-record", "addon-inputs"]) cpSync(join(DEV, f), join(dev, f));
  cpSync(TOOL, join(root, "tools/task"));
  writeFileSync(join(dev, "focus-mac"), `#!/usr/bin/env bash
while (( $# )); do case $1 in --status) status=$2 ;; --branch) branch=$2 ;; esac; shift; done
echo "\${KIT_WINDOW_FOR_OWNER:-unmarked}" >> "$(dirname "$status")/mark"
nohup sleep 600 > /dev/null 2>&1 < /dev/null &
python3 -c 'import json, sys, time; json.dump({"state": "open", "branch": sys.argv[2], "pid": int(sys.argv[3]), "since": int(time.time())}, open(sys.argv[1], "w"))' "$status" "$branch" $!
`);
  chmodSync(join(dev, "focus-mac"), 0o755);
  writeFileSync(join(root, ".gitignore"), "build/\ntasks/\n");
  git("init", "-q", "-b", "kit/a");
  git("add", "-A");
  git("commit", "-q", "-m", "x");
  const task = (...args) => execFileSync("python3", [join(root, "tools/task"), "--dir", join(root, "tasks"), ...args], { stdio: "ignore" });
  task("new", "A round", "--owner", "an agent", "--area", "kit", "--goal", "g");
  task("preview", "T001", "--branch", "kit/a", "--entry", "X");
  const open = (...more) => execFileSync(join(dev, "preview-mac"), ["--task", "T001", ...more], { cwd: root, stdio: "ignore", env: { ...process.env, KIT_APP_ID: "", KIT_WINDOW_FOR_OWNER: "" } });
  const path = join(root, "build/preview/T001/status.json");

  // A record from before the machine started again names a program of the person's now.
  const other = window(t);
  record(join(root, "build/preview"), "T001", { state: "open", branch: "kit/old", pid: other.pid, since: now() - 3600 });
  open();
  const first = read(path);
  t.after(() => { try { process.kill(first.pid, "SIGKILL"); } catch { /* it has ended */ } });
  assert.equal(first.state, "open");
  // Asked of the system: this process, which would be told of its child's end, was waiting for the script.
  assert.match(execFileSync("ps", ["-o", "state=", "-p", String(other.pid)]).toString(), /^[SR]/, "the other program was ended");
  assert.ok(isRunning(path));
  // Pressed again: the same window.
  open();
  assert.equal(read(path).pid, first.pid);
  // The person closes it.
  process.kill(first.pid);
  await until(() => read(path).state === "closed", "the record to say closed");
  // Opened and closed by the script: no record is left, and none is written after.
  open();
  open("--close");
  await until(() => spawnSync("pgrep", ["-f", `follow ${path}`]).status === 1, "the follower to end");
  assert.throws(() => read(path), /ENOENT/);
  // Who the window is for (T2924): run by hand, nobody is named; run by the Tasks app, the person.
  const marks = () => readFileSync(join(root, "build/preview/T001/mark"), "utf8").trim().split("\n");
  assert.ok(marks().every((mark) => mark === "unmarked"), `${marks()}`);
  t.after(() => { try { process.kill(read(path).pid, "SIGKILL"); } catch { /* it has ended */ } });
  const press = (parent, env) => {
    // `; :` keeps the shell, whose command line stands for the process that started the script.
    execFileSync("bash", ["-c", '"$PREVIEW" --task T001; :', "node", ...parent], { cwd: root, stdio: "ignore", env: { ...process.env, KIT_APP_ID: "", KIT_WINDOW_FOR_OWNER: "", PREVIEW: join(dev, "preview-mac"), ...env } });
    const mark = marks().at(-1);
    open("--close");
    return mark;
  };
  const tasksApp = ["start", "--bundle", `${realpathSync(root)}/build/kit-mac/tasks/app.mjs`, "--hot"];
  assert.equal(press([], { KIT_WINDOW_FOR_OWNER: "1" }), "1", "the Tasks app marks its press");
  assert.equal(press(tasksApp), "1", "one open since before the mark is known as the process that starts the script");
  assert.equal(press(["start", "--bundle", `${realpathSync(root)}/build/kit-mac/other/app.mjs`, "--hot"]), "unmarked", "another app is not");
  assert.equal(press([], { KIT_APP_ID: "com.rougeos.Tasks" }), "unmarked", "an id that anybody can set is not");
});
