// Opening files in real processes: programs started by their entry's Exec line, and apps of ours on
// a session bus of the test's own. Linux, with the native module built with the checks' hooks
// (KIT_ADDON, or the workspace's build). Without one the checks are skipped with the reason; where
// CI is set they fail instead, so that a green run there means they ran.
//
// Not reached here: the scope a started app gets of the user manager, which no container has, and
// a process in a sandbox (crates/core/src/apps.rs has that answer).
import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { loadHost } from "@rouge-kit/react/platform";
import { appsForFile, openFile, openFileWith } from "../src/index.ts";

const root = mkdtempSync(join(tmpdir(), "kit-apps-test-"));
const at = (...parts) => join(root, ...parts);
const put = (path, text, mode) => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
  if (mode) chmodSync(path, mode);
  return path;
};
const KIND = "x-kit/test";
const receiver = fileURLToPath(new URL("receiver.mjs", import.meta.url));
const children = [];
let bus;

// The image's folder, the person's and the installed apps' are the test's own, and so is the bus.
put(at("image/mime/globs2"), `50:${KIND}:*.kit\n50:x-kit/other:*.other\n`);
put(at("image/applications/mimeapps.list"), "");
Object.assign(process.env, {
  HOME: at("home"),
  XDG_DATA_HOME: at("data"),
  XDG_CONFIG_HOME: at("config"),
  XDG_DATA_DIRS: at("installed"),
  KIT_TEST_IMAGE_SHARE: at("image"),
  KIT_TEST_MIME_DIR: at("image/mime"),
  KIT_PROBE: "ours",
  SESSION_PROBE: "the session's",
});
mkdirSync(at("home"));

async function missing() {
  if (process.platform !== "linux") return "desktop entries are Linux's";
  try {
    if (!loadHost().openFile) return "the native module is older than the operation";
  } catch (error) {
    return `no native module: ${error.message}`;
  }
  const { fileKind } = await appsForFile(put(at("files/probe.kit"), ""));
  return fileKind === KIND ? undefined : "the native module was built without the checks' hooks";
}
const reason = await missing();
const skip = process.env.CI && process.platform === "linux" ? false : (reason ?? false);

before(() => {
  if (skip) return;
  const [address, pid] = execFileSync("dbus-daemon", ["--session", "--fork", "--print-address=1", "--print-pid=1", `--address=unix:path=${at("bus")}`], { encoding: "utf8" }).trim().split("\n");
  process.env.DBUS_SESSION_BUS_ADDRESS = address;
  bus = Number(pid);
});
after(() => {
  for (const pid of [...children, bus]) {
    try {
      if (pid) process.kill(pid, "SIGKILL");
    } catch {}
  }
  rmSync(root, { recursive: true, force: true });
});

const file = (name) => {
  const path = Buffer.concat([Buffer.from(at("files") + "/"), Buffer.from(name)]);
  writeFileSync(path, "");
  return path;
};
const entry = (id, lines, kinds = KIND) => put(at("installed/applications", `${id}.desktop`), `[Desktop Entry]\nType=Application\nName=${id}\nMimeType=${kinds};\n${lines}\n`);
const forget = (...ids) => ids.forEach((id) => rmSync(at("installed/applications", `${id}.desktop`)));
/** A program that writes its report beside itself, then `more`. */
const program = (name, more = "") =>
  put(
    at("bin", name),
    `#!/bin/sh
{ printf '%s\\n' "$@"; echo "kit=\${KIT_PROBE-none} session=\${SESSION_PROBE-none} in=$(pwd)"
  grep SigIgn /proc/self/status; ls /proc/$$/fd | tr '\\n' ' '; readlink /proc/$$/fd/0; } >"$0.part"
mv "$0.part" "$0.report"
${more}
`,
    0o755,
  );
const until = async (is, what, within = 10_000) => {
  const end = Date.now() + within;
  while (!is()) {
    assert.ok(Date.now() < end, `no ${what} within ${within} ms`);
    await sleep(20);
  }
};
const report = async (name) => {
  await until(() => existsSync(at("bin", `${name}.report`)), `report of ${name}`);
  return readFileSync(at("bin", `${name}.report`), "latin1").split("\n");
};
/** An app of ours that runs, serving `id` for `kinds`. */
const running = async (id, kinds = KIND) => {
  const child = spawn(process.execPath, [receiver, id], { env: { ...process.env, KIT_OPENS: kinds }, stdio: ["ignore", "pipe", "inherit"] });
  children.push(child.pid);
  const said = await new Promise((resolve) => {
    child.stdout.once("data", (line) => resolve(String(line).trim()));
    child.once("exit", () => resolve("ended"));
  });
  assert.equal(said, "first", `${id} is on the bus`);
  return child;
};

test("the native module has the operation, and its checks' hooks", { skip }, () => assert.equal(reason, undefined));

test("a program gets the file's exact name, the session's variables and nothing of ours", { skip }, async () => {
  entry("org.example.Exec", `Exec=${program("exec")} --one "two words" %f`);
  const name = Buffer.concat([Buffer.from("a "), Buffer.from([0xff, 0xfe]), Buffer.from("$(x)'.kit")]);
  assert.deepEqual(await openFile(file(name)), { kind: "delivered", app: { id: "org.example.Exec", name: "org.example.Exec" } });
  const [one, two, path, surroundings, ignored, open] = await report("exec");
  assert.deepEqual([one, two, path], ["--one", "two words", `${at("files")}/a \xff\xfe$(x)'.kit`]);
  assert.equal(surroundings, `kit=none session=the session's in=${at("home")}`);
  // No signal ignored: Node ignores SIGPIPE, which a program would inherit.
  assert.match(ignored, /SigIgn:\s*0+$/);
  // Its three standard ones (Node marks the last two as closed when a program begins), and the
  // shell's own: its hold on its script (10 or 255, by the shell) and on the output it set aside.
  assert.match(open, /^0 1 (10 )?2 (255 )?\/dev\/null$/);
  forget("org.example.Exec");
});

test("a started program goes on when the app that started it ends", { skip }, async () => {
  entry("org.example.Exec", `Exec=${program("outlives", 'sleep 1; echo >"$0.done"')} %f`);
  const code = `import { openFile } from ${JSON.stringify(new URL("../src/index.ts", import.meta.url).href)};
    process.exit((await openFile(${JSON.stringify(file("b.kit").toString())})).kind === "delivered" ? 0 : 1);`;
  execFileSync(process.execPath, ["--input-type=module", "-e", code], { stdio: ["ignore", "inherit", "inherit"] });
  assert.ok(!existsSync(at("bin/outlives.done")));
  await until(() => existsSync(at("bin/outlives.done")), "end of the program");
  forget("org.example.Exec");
});

test("no app, several, a choice that is gone, and no file", { skip }, async () => {
  const path = file("c.kit");
  assert.deepEqual(await openFile(path), { kind: "noApp", fileKind: KIND, reason: "noDefault" });
  entry("org.example.A", `Exec=${program("a")} %f`);
  entry("org.example.B", `Exec=${program("b")} %f`);
  const [a, b] = ["org.example.A", "org.example.B"].map((id) => ({ id, name: id }));
  assert.deepEqual(await openFile(path), { kind: "needsChoice", fileKind: KIND, apps: [a, b], reason: "noDefault" });
  assert.deepEqual(await openFileWith(path, b.id), { kind: "delivered", app: b });
  assert.deepEqual(await appsForFile(path), { kind: "apps", fileKind: KIND, apps: [a, b], defaultId: undefined });
  put(at("config/mimeapps.list"), `[Default Applications]\n${KIND}=org.example.A.desktop\n`);
  assert.equal((await appsForFile(path)).defaultId, a.id);
  assert.deepEqual(await openFile(path), { kind: "delivered", app: a });
  forget(a.id);
  assert.deepEqual(await openFile(path), { kind: "needsChoice", fileKind: KIND, apps: [b], reason: "savedAppUnavailable" });
  assert.deepEqual(await openFileWith(path, a.id), { kind: "appMissing" });
  forget(b.id);
  assert.deepEqual(await openFile(path), { kind: "noApp", fileKind: KIND, reason: "savedAppUnavailable" });
  rmSync(at("config/mimeapps.list"));
  assert.deepEqual(await openFile(at("files/none.kit")), { kind: "fileMissing" });
  chmodSync(path, 0);
  if (process.getuid() !== 0) assert.deepEqual(await openFile(path), { kind: "fileUnreadable", code: "EACCES" });
});

test("a program that cannot begin", { skip }, async () => {
  entry("org.example.Bad", `Exec=${put(at("bin/bad"), "no program", 0o755)} %f`);
  assert.equal((await openFile(file("d.kit"))).kind, "startFailed");
  forget("org.example.Bad");
});

test("an app of ours that runs takes a file, and its refusals are told apart", { skip }, async () => {
  const id = "org.example.Ours";
  entry(id, "DBusActivatable=true");
  const app = { id, name: id };
  const ours = await running(id);
  assert.deepEqual(await openFile(file("é %41 b.kit")), { kind: "delivered", app });
  assert.deepEqual(await openFile(file(Buffer.from([0xff, ...Buffer.from(".kit")]))), { kind: "nameNotCarried", app });
  // What its entry says and what the app takes can differ: the app decides.
  entry(id, "DBusActivatable=true", `x-kit/other;${KIND}`);
  assert.deepEqual(await openFile(file("e.other")), { kind: "kindNotOpened", app, fileKind: "x-kit/other" });
  await sleep(1100);
  const many = await Promise.all(Array.from({ length: 16 }, () => openFile(at("files/é %41 b.kit"))));
  const kinds = new Set(many.map((r) => r.kind));
  assert.ok(kinds.has("delivered") && kinds.has("refused"), [...kinds].join());
  assert.deepEqual(many.find((r) => r.kind === "refused"), { kind: "refused", reason: "byApp", app });
  ours.kill("SIGKILL");
  forget(id);
});

test("an app of ours that does not run is started by the bus, or cannot be", { skip }, async () => {
  const id = "org.example.Started";
  entry(id, "DBusActivatable=true");
  const path = file("f.kit");
  assert.deepEqual(await openFile(path), { kind: "startFailed", app: { id, name: id } });
  put(
    at("data/dbus-1/services", `${id}.service`),
    `[D-BUS Service]\nName=${id}\nExec=/bin/sh -c "echo $$ >${at("started.pid")}; exec env KIT_OPENS=${KIND} ${process.execPath} ${receiver} ${id} --from-bus"\n`,
  );
  execFileSync("dbus-send", ["--session", "--print-reply", "--dest=org.freedesktop.DBus", "/", "org.freedesktop.DBus.ReloadConfig"]);
  assert.deepEqual(await openFile(path), { kind: "delivered", app: { id, name: id } });
  children.push(Number(readFileSync(at("started.pid"), "utf8")));
  forget(id);
});

test("an app that never answers is asked once, and can be given up", { skip }, async () => {
  const id = "org.example.Hung";
  const app = { id, name: id };
  entry(id, "DBusActivatable=true");
  const hung = await running(id);
  hung.kill("SIGSTOP");
  const path = file("g.kit");
  const began = Date.now();
  const stop = new AbortController();
  const both = [openFile(path), openFile(path, { signal: stop.signal })];
  await sleep(1000);
  stop.abort();
  assert.deepEqual(await both[1], { kind: "noAnswer", app });
  assert.ok(Date.now() - began < 2000, "at once");
  assert.deepEqual(await both[0], { kind: "noAnswer", app });
  assert.ok(Date.now() - began < 16_000, `${Date.now() - began} ms`);
  hung.kill("SIGKILL");
  forget(id);
});
