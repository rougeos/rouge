// Opening files and starting apps, in real processes: programs started by their entry's Exec line, and apps of ours on
// a session bus of the test's own. Linux, with the native module built with the checks' hooks
// (KIT_ADDON, or the workspace's build). Without one the checks are skipped with the reason; where
// CI is set they fail instead, so that a green run there means they ran.
//
// The user manager is a stand-in (standIn.py), for no container has a real one: what is asked of it
// is checked here, and what the real one makes of it on the image. Not reached here: a process in a
// sandbox (crates/core/src/apps.rs has that answer).
import { after, afterEach, before, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, readlinkSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { loadHost } from "@rouge-kit/react/platform";
import { MAX_FILES, appsForFile, appsForFiles, appsForKind, askApp, openFile, openFileWith, openFiles, openSettings, openableKinds, saveDefaultApp, startApp, takePress } from "../src/index.ts";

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
  // In place of /tmp, where all of this is; and no user manager, unless a test says there is one.
  KIT_TEST_OWN_FOLDER: at("temporary"),
  KIT_TEST_USER_MANAGER: "0",
  KIT_PROBE: "ours",
  SESSION_PROBE: "the session's",
});
mkdirSync(at("home"));

async function missing() {
  if (process.platform !== "linux") return "desktop entries are Linux's";
  try {
    if (!loadHost().openFiles) return "the native module is older than the operation";
  } catch (error) {
    return `no native module: ${error.message}`;
  }
  const { fileKind } = await appsForFile(put(at("files/probe.kit"), ""));
  return fileKind === KIND ? undefined : "the native module was built without the checks' hooks";
}
const reason = await missing();
const skip = process.env.CI && process.platform === "linux" ? false : (reason ?? false);
/** Of every test: the longest takes about 15 s, and one that waits for ever fails here. */
const options = { skip, timeout: 60_000 };
/** Runs Node with `code`, a module, in a process of its own that has to end by itself. */
const inItsOwnProcess = (code, { before = [], output = "inherit" } = {}) => {
  const [command, ...args] = [...before, process.execPath, "--input-type=module", "-e", code];
  execFileSync(command, args, { stdio: ["ignore", output, "inherit"], timeout: 30_000, killSignal: "SIGKILL" });
};
/** The processes that write where this file does: Node's runner gives each file an output of its own,
 *  and waits until nobody has it. None without the runner, where it can be a person's terminal. */
const leftBehind = () => {
  if (!process.env.NODE_TEST_CONTEXT) return [];
  const output = (pid) => {
    try {
      return [1, 2].map((n) => readlinkSync(`/proc/${pid}/fd/${n}`)).filter((to) => /^(socket|pipe):/.test(to));
    } catch {
      return [];
    }
  };
  const ours = output("self");
  const others = readdirSync("/proc").filter((pid) => /^\d+$/.test(pid) && ![process.pid, process.ppid, bus, ...children].includes(Number(pid)));
  return others.filter((pid) => output(pid).some((to) => ours.includes(to)));
};

before(() => {
  if (skip) return;
  const [address, pid] = execFileSync("dbus-daemon", ["--session", "--fork", "--print-address=1", "--print-pid=1", `--address=unix:path=${at("bus")}`], { encoding: "utf8" }).trim().split("\n");
  process.env.DBUS_SESSION_BUS_ADDRESS = address;
  bus = Number(pid);
});
after(async () => {
  const end = (pid) => {
    try {
      if (pid) process.kill(pid, "SIGKILL");
    } catch {}
  };
  [...children, bus].forEach(end);
  if (skip) return rmSync(root, { recursive: true, force: true });
  try {
    await until(() => !leftBehind().length, "end of the programs");
  } finally {
    leftBehind().forEach((pid) => end(Number(pid)));
    rmSync(root, { recursive: true, force: true });
  }
});

// The apps of a test are its own, also when it fails.
afterEach(() => {
  rmSync(at("installed/applications"), { recursive: true, force: true });
  rmSync(at("data/applications"), { recursive: true, force: true });
  rmSync(at("image/applications", "org.example.Image.desktop"), { force: true });
});

const file = (name) => {
  const path = Buffer.concat([Buffer.from(at("files") + "/"), Buffer.from(name)]);
  writeFileSync(path, "");
  return path;
};
const entry = (id, lines, kinds = KIND) => put(at("installed/applications", `${id}.desktop`), `[Desktop Entry]\nType=Application\nName=${id}\nMimeType=${kinds};\n${lines}\n`);
/** The bus's own file for `id`: how it starts the app. */
const service = (id, command) => {
  put(at("data/dbus-1/services", `${id}.service`), `[D-BUS Service]\nName=${id}\nExec=/bin/sh -c "${command}"\n`);
  execFileSync("dbus-send", ["--session", "--print-reply", "--dest=org.freedesktop.DBus", "/", "org.freedesktop.DBus.ReloadConfig"]);
};
/** A stand-in on the bus (standIn.py). A program that the user manager's starts has its variables. */
const standIn = async (...args) => {
  const child = spawn("python3", [fileURLToPath(new URL("standIn.py", import.meta.url)), ...args], {
    env: { ...process.env, KIT_PROBE: "the manager's", SESSION_PROBE: "the manager's" },
    stdio: ["ignore", "pipe", "inherit"],
  });
  children.push(child.pid);
  assert.equal(String((await once(child.stdout, "data"))[0]).trim(), "ready");
  return child;
};
/** Ends the stand-in for the user manager, and waits until the bus has none: one that is asked as it ends
 *  may have the program, and a new one cannot take its name. */
const endManager = async (manager) => {
  manager?.kill("SIGKILL");
  const question = ["--session", "--print-reply=literal", "--dest=org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus.NameHasOwner", "string:org.freedesktop.systemd1"];
  await until(() => /false\s*$/.test(execFileSync("dbus-send", question, { encoding: "utf8" })), "end of the manager");
};
const forget = (...ids) => ids.forEach((id) => rmSync(at("installed/applications", `${id}.desktop`)));
/** A program that writes its report beside itself, then `more`. */
const program = (name, more = "") =>
  put(
    at("bin", name),
    `#!/bin/sh
output=$(readlink /proc/$$/fd/1)
{ printf '%s\\n' "$@"; echo "kit=\${KIT_PROBE-none} session=\${SESSION_PROBE-none} in=$(pwd)"
  grep SigIgn /proc/self/status; ls /proc/$$/fd >"$0.fds"; tr '\\n' ' ' <"$0.fds"; readlink /proc/$$/fd/0; echo "output=$output"; } >"$0.part"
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
/** What the stand-in that takes every launch was sent (`taking`), one after the other. */
const taken = () => readFileSync(at("taken.json"), "utf8").trim().split("\n").map((line) => JSON.parse(line));
/** An app of ours that runs, serving `id` for `kinds`. */
const running = async (id, kinds = KIND, more = {}) => {
  const child = spawn(process.execPath, [receiver, id], { env: { ...process.env, KIT_OPENS: kinds, ...more }, stdio: ["ignore", "pipe", "inherit"] });
  children.push(child.pid);
  const said = await new Promise((resolve) => {
    child.stdout.once("data", (line) => resolve(String(line).trim()));
    child.once("exit", () => resolve("ended"));
  });
  assert.equal(said, "first", `${id} is on the bus`);
  return child;
};

test("the native module has the operation, and its checks' hooks", options, () => assert.equal(reason, undefined));

test("a program gets the file's exact name, the session's variables and nothing of ours", options, async () => {
  entry("org.example.Exec", `Exec=${program("exec")} --one "two words" %f`);
  const name = Buffer.concat([Buffer.from("a "), Buffer.from([0xff, 0xfe]), Buffer.from("$(x)'.kit")]);
  assert.deepEqual(await openFile(file(name)), { kind: "delivered", app: { id: "org.example.Exec", name: "org.example.Exec" } });
  const [one, two, path, surroundings, ignored, open] = await report("exec");
  assert.deepEqual([one, two, path], ["--one", "two words", `${at("files")}/a \xff\xfe$(x)'.kit`]);
  assert.equal(surroundings, `kit=none session=the session's in=${at("home")}`);
  // No signal ignored: Node ignores SIGPIPE, which a program would inherit. Not counted: the two
  // that are the C library's own (32 and 33), which a test run by `timeout` begins with ignored.
  assert.equal(BigInt(`0x${ignored.replace(/SigIgn:\s*/, "")}`) & ~(3n << 31n), 0n, ignored);
  // Its three standard ones (Node marks the last two as closed when a program begins), and the
  // shell's own: its hold on its script (10 or 255, by the shell) and on the output it set aside.
  // Listed into a file: the shell can still hold the ends of a pipe while the first of its programs looks.
  assert.match(open, /^0 1 (10 )?2 (255 )?\/dev\/null$/);
});

test("a program gets the session's folders where this app has its own, and the person's apps and choices are found there", options, async () => {
  const said = `echo "$XDG_DATA_HOME $XDG_CACHE_HOME $XDG_CONFIG_HOME \${HOST_XDG_DATA_HOME-none} \${HOST_XDG_CACHE_HOME-none}" >"$0.part"; mv "$0.part" "$0.folders"`;
  const app = (id, name) => put(at("data/applications", `${id}.desktop`), `[Desktop Entry]\nType=Application\nName=${id}\nExec=${program(name, said)} %f\nMimeType=${KIND};\n`);
  app("org.example.Chosen", "chosen");
  app("org.example.Other", "other");
  put(at("config/mimeapps.list"), `[Default Applications]\n${KIND}=org.example.Chosen.desktop;\n`);
  const own = {
    XDG_DATA_HOME: at("own/data"),
    XDG_CACHE_HOME: at("own/cache"),
    XDG_CONFIG_HOME: at("own/config"),
    HOST_XDG_DATA_HOME: at("data"),
    HOST_XDG_CACHE_HOME: at("cache"),
    HOST_XDG_CONFIG_HOME: at("config"),
  };
  const before = Object.fromEntries(Object.keys(own).map((name) => [name, process.env[name]]));
  Object.assign(process.env, own);
  try {
    assert.deepEqual(await openFile(file("folders.kit")), { kind: "delivered", app: { id: "org.example.Chosen", name: "org.example.Chosen" } });
  } finally {
    for (const [name, value] of Object.entries(before)) {
      if (value === undefined) delete process.env[name];
      else process.env[name] = value;
    }
    rmSync(at("config/mimeapps.list"));
  }
  await until(() => existsSync(at("bin/chosen.folders")), "report of its folders");
  assert.equal(readFileSync(at("bin/chosen.folders"), "utf8"), `${at("data")} ${at("cache")} ${at("config")} none none\n`);
});

test("an installed app's entry is the one of its id, whatever the person's own folder has", options, async () => {
  const id = "org.example.Both";
  const only = "org.example.Persons";
  const written = (folder, of, name, program_) =>
    put(at(folder, `${of}.desktop`), `[Desktop Entry]\nType=Application\nName=${name}\nExec=${program_} %f\nMimeType=${KIND};\n`);
  written("installed/applications", id, "Installed", program("installed-one", 'echo >"$0.ran"'));
  written("data/applications", id, "The Person's", program("persons-one", 'echo >"$0.ran"'));
  written("data/applications", only, "Theirs Alone", program("theirs-alone", 'echo >"$0.ran"'));
  const path = file("both.kit");
  const { apps } = await appsForFile(path);
  assert.deepEqual(apps, [{ id, name: "Installed" }, { id: only, name: "Theirs Alone" }]);
  assert.deepEqual(await openFileWith(path, id), { kind: "delivered", app: { id, name: "Installed" } });
  await until(() => existsSync(at("bin/installed-one.ran")), "start of the installed app");
  assert.ok(!existsSync(at("bin/persons-one.ran")));
  assert.deepEqual(await openFileWith(path, only), { kind: "delivered", app: { id: only, name: "Theirs Alone" } });
  await until(() => existsSync(at("bin/theirs-alone.ran")), "start of the person's own app");
});

test("a started program goes on when the app that started it ends", options, async () => {
  entry("org.example.Exec", `Exec=${program("outlives", 'sleep 1; echo >"$0.done"')} %f`);
  const code = `import { openFile } from ${JSON.stringify(new URL("../src/index.ts", import.meta.url).href)};
    process.exit((await openFile(${JSON.stringify(file("b.kit").toString())})).kind === "delivered" ? 0 : 1);`;
  inItsOwnProcess(code);
  assert.ok(!existsSync(at("bin/outlives.done")));
  await until(() => existsSync(at("bin/outlives.done")), "end of the program");
});

test("a program starts whole from a process that has closed its own input and output", options, async () => {
  entry("org.example.Exec", `Exec=${program("closed")} %f`);
  // The native module is loaded first: its own files would take the two numbers.
  const code = `import { closeSync } from "node:fs";
    import { appsForFile, openFile } from ${JSON.stringify(new URL("../src/index.ts", import.meta.url).href)};
    const path = ${JSON.stringify(file("closed.kit").toString())};
    await appsForFile(path);
    closeSync(0);
    closeSync(1);
    process.exit((await openFile(path)).kind === "delivered" ? 0 : 1);`;
  inItsOwnProcess(code, { output: "ignore" });
  // Its output is nobody's: not the link it was held by, nor the pipe that Node's event loop makes
  // in a process that is forked with its handlers. Both would take the number of ours.
  const [, , , open, output] = await report("closed");
  assert.match(open, /^0 1 (10 )?2 (255 )?\/dev\/null$/);
  assert.equal(output, "output=/dev/null");
});

test("a bus that does not answer keeps a program from starting, and no bus at all does not", options, async () => {
  const id = "org.example.Exec";
  entry(id, `Exec=${program("scoped")} %f`);
  const path = file("scoped.kit");
  const { DBUS_SESSION_BUS_ADDRESS, XDG_RUNTIME_DIR } = process.env;
  const silent = createServer(() => {}).listen(at("silent"));
  await once(silent, "listening");
  try {
    // Started by this process, it would end with it on the image.
    for (const socket of ["nobody", "silent"]) {
      process.env.DBUS_SESSION_BUS_ADDRESS = `unix:path=${at(socket)}`;
      assert.deepEqual(await openFile(path), { kind: "startFailed", app: { id, name: id } }, socket);
    }
    assert.ok(!existsSync(at("bin/scoped.report")));
    delete process.env.DBUS_SESSION_BUS_ADDRESS;
    process.env.XDG_RUNTIME_DIR = at("home");
    assert.equal((await openFile(path)).kind, "delivered");
    await report("scoped");
  } finally {
    process.env.DBUS_SESSION_BUS_ADDRESS = DBUS_SESSION_BUS_ADDRESS;
    delete process.env.XDG_RUNTIME_DIR;
    if (XDG_RUNTIME_DIR !== undefined) process.env.XDG_RUNTIME_DIR = XDG_RUNTIME_DIR;
    silent.close();
  }
});

test("with a user manager, a program is a service of the manager's and has nothing of this app", options, async () => {
  const id = "org.example.my-app";
  entry(id, `Path=${at("bin")}\nExec=${program("service", 'echo $PPID >"$0.part"; mv "$0.part" "$0.parent"')} --one "two words" %f`);
  process.env.KIT_TEST_USER_MANAGER = "1";
  const manager = await standIn("manager", at("asked.json"));
  try {
    const path = file("$HOME ${HOME} %h \\x20'.kit").toString();
    assert.deepEqual(await openFile(path), { kind: "delivered", app: { id, name: id } });
    const { unit, mode, properties } = JSON.parse(readFileSync(at("asked.json"), "utf8"));
    assert.match(unit, /^app-org\.example\.my\\x2dapp@\d+\.service$/);
    assert.equal(mode, "fail");
    assert.deepEqual(properties, {
      Type: "exec",
      ExitType: "cgroup",
      ExecStartEx: [[at("bin/service"), [at("bin/service"), "--one", "two words", path], ["no-env-expand"]]],
      WorkingDirectory: at("bin"),
      Slice: "app.slice",
      Restart: "no",
      CollectMode: "inactive-or-failed",
    });
    const [, , , surroundings] = await report("service");
    assert.equal(surroundings, `kit=the manager's session=the manager's in=${at("bin")}`);
    await until(() => existsSync(at("bin/service.parent")), "report of its parent");
    assert.equal(Number(readFileSync(at("bin/service.parent"), "utf8")), manager.pid);
    // The bus carries text alone: nothing is asked of the manager.
    rmSync(at("asked.json"));
    const notText = file(Buffer.from([0xff, ...Buffer.from(".kit")]));
    assert.deepEqual(await openFile(notText), { kind: "nameNotCarried", app: { id, name: id } });
    entry(id, `Exec=${at("bin/service")} %u`);
    assert.deepEqual(await openFile(notText), { kind: "nameNotCarried", app: { id, name: id } }, "its address is text, it is not");
    assert.ok(!existsSync(at("asked.json")));
    // Several files in one start, but for one that cannot go.
    entry(id, `Exec=${at("bin/service")} --new %F`);
    const [first, second] = [file("z.kit").toString(), file("y.kit").toString()];
    const results = await openFiles([first, notText, second]);
    assert.deepEqual(results.map((r) => r.kind), ["delivered", "nameNotCarried", "delivered"]);
    const { ExecStartEx } = JSON.parse(readFileSync(at("asked.json"), "utf8")).properties;
    assert.deepEqual(ExecStartEx[0][1], [at("bin/service"), "--new", first, second]);
    entry(id, `Exec=${put(at("bin/bad"), "no program", 0o755)} %f`);
    assert.deepEqual(await openFile(path), { kind: "startFailed", app: { id, name: id } });
  } finally {
    process.env.KIT_TEST_USER_MANAGER = "0";
    await endManager(manager);
  }
});

/** A Flatpak's entry as Flatpak writes it, with the program `name` in Flatpak's place. Said to be reached on
 *  the bus too: a Flatpak never is, its files would be of no use to it there. */
const flatpakEntry = (id, name, code, word = "\nX-Rouge-OpensReadOnly=true", kinds = KIND) => {
  const mark = /[uU]/.test(code) ? "@@u" : "@@";
  entry(id, `DBusActivatable=true\nExec=${program(name)} run --branch=stable --file-forwarding ${id} ${mark} ${code} @@\nX-Flatpak=${id}${word}`, kinds);
};
/** What the stand-in for the document portal was asked, one after the other. */
const lent = () => (existsSync(at("documents.json")) ? readFileSync(at("documents.json"), "utf8").trim().split("\n").map((line) => JSON.parse(line)) : []);
const documentPortal = async (...answers) => {
  rmSync(at("documents.json"), { force: true });
  return standIn("documents", at("documents.json"), at("doc"), ...answers);
};
const endDocumentPortal = async (portal) => {
  portal.kill("SIGKILL");
  const question = ["--session", "--print-reply=literal", "--dest=org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus.NameHasOwner", "string:org.freedesktop.portal.Documents"];
  await until(() => /false\s*$/.test(execFileSync("dbus-send", question, { encoding: "utf8" })), "end of the document portal");
};
/** The arguments that the program `name` was started with: all before what it says of itself. */
const argumentsOf = async (name) => {
  const lines = await report(name);
  const args = lines.slice(0, lines.findIndex((line) => line.startsWith("kit=")));
  rmSync(at("bin", `${name}.report`));
  return args;
};

test("a Flatpak that only shows files is given each to read alone, and is started with the documents' paths", options, async () => {
  const id = "org.example.Viewer";
  flatpakEntry(id, "viewer", "%U", undefined, `${KIND};inode/directory`);
  const folder = at("files/shown");
  mkdirSync(folder, { recursive: true });
  const real = file("real.kit").toString();
  symlinkSync(real, at("files/link.kit"));
  const portal = await documentPortal();
  try {
    const paths = [file("one two.kit").toString(), at("files/link.kit"), folder];
    const app = { id, name: id };
    assert.deepEqual(await openFiles(paths), paths.map(() => ({ kind: "delivered", app })));
    // The right to read and no other, a document of its own each time, and the file itself handed over open.
    const asked = lent();
    assert.deepEqual(asked.map((call) => [call.app, call.flags, call.permissions, call.files.map((one) => [one.to, one.leadsOnly])]), [
      [id, 0, ["read"], [[paths[0], true]]],
      [id, 0, ["read"], [[real, true]]],
      [id, 8, ["read"], [[folder, true]]],
    ]);
    assert.deepEqual(await argumentsOf("viewer"), ["run", "--branch=stable", "--file-forwarding", id, `file://${at("doc/d1/one%20two.kit")}`, `file://${at("doc/d2/real.kit")}`, `file://${at("doc/d3/shown")}`]);
  } finally {
    await endDocumentPortal(portal);
  }
});

test("a Flatpak without the word, and a program that has it outside of one, get the file as their line says", options, async () => {
  const path = file("saved.kit").toString();
  const portal = await documentPortal();
  try {
    flatpakEntry("org.example.Editor", "editor", "%f", "");
    assert.equal((await openFile(path)).kind, "delivered");
    assert.deepEqual(await argumentsOf("editor"), ["run", "--branch=stable", "--file-forwarding", "org.example.Editor", "@@", path, "@@"]);
    forget("org.example.Editor");
    entry("org.example.Program", `Exec=${program("plain")} %f\nX-Rouge-OpensReadOnly=true`);
    assert.equal((await openFile(path)).kind, "delivered");
    assert.deepEqual(await argumentsOf("plain"), [path]);
    assert.deepEqual(lent(), []);
  } finally {
    await endDocumentPortal(portal);
  }
});

test("a file that cannot be given to read alone is not opened", options, async () => {
  const id = "org.example.Viewer";
  const app = { id, name: id };
  flatpakEntry(id, "viewer", "%F");
  const path = file("kept.kit").toString();
  const other = file("other.kit").toString();
  const started = () => existsSync(at("bin/viewer.report"));
  // Nobody there.
  assert.deepEqual(await openFile(path), { kind: "startFailed", app });
  for (const answer of ["refused", "none", "badId", "noMount", "silent"]) {
    const portal = await documentPortal(answer);
    try {
      const began = Date.now();
      assert.deepEqual(await openFile(path), { kind: "startFailed", app }, answer);
      assert.ok(Date.now() - began < 15_000, `${answer}: ${Date.now() - began} ms`);
      assert.equal(lent().length, 1, answer);
    } finally {
      await endDocumentPortal(portal);
    }
  }
  assert.ok(!started());
  // One that is refused keeps no other from the app, and is not among its files.
  const portal = await documentPortal("refused");
  try {
    assert.deepEqual(await openFiles([path, other]), [{ kind: "startFailed", app }, { kind: "delivered", app }]);
    assert.deepEqual(await argumentsOf("viewer"), ["run", "--branch=stable", "--file-forwarding", id, at("doc/d1/other.kit")]);
  } finally {
    await endDocumentPortal(portal);
  }
});

test("with a user manager, a Flatpak that only shows files is asked for with the document's path", options, async () => {
  const id = "org.example.Viewer";
  flatpakEntry(id, "viewer", "%u");
  const path = file("managed.kit").toString();
  process.env.KIT_TEST_USER_MANAGER = "1";
  const manager = await standIn("manager", at("asked.json"));
  const portal = await documentPortal();
  try {
    assert.equal((await openFile(path)).kind, "delivered");
    const [[, args]] = JSON.parse(readFileSync(at("asked.json"), "utf8")).properties.ExecStartEx;
    assert.deepEqual(args.slice(1), ["run", "--branch=stable", "--file-forwarding", id, `file://${at("doc/d1/managed.kit")}`]);
    assert.deepEqual(lent().map((call) => call.permissions), [["read"]]);
    await argumentsOf("viewer");
  } finally {
    process.env.KIT_TEST_USER_MANAGER = "0";
    await endDocumentPortal(portal);
    await endManager(manager);
  }
});

test("a program opened by an app with a private /tmp is in none of that app's namespaces", options, async (t) => {
  const own = ["--user", "--map-current-user", "--mount"];
  if (spawnSync("unshare", [...own, "true"]).status !== 0) return t.skip("this machine lets no process make a namespace");
  const id = "org.example.Exec";
  const spaces = `{ readlink /proc/self/ns/mnt /proc/self/ns/user; ls /tmp/the-callers || echo none; } >"$0.part" 2>/dev/null; mv "$0.part" "$0.spaces"`;
  entry(id, `Exec=${program("apart", spaces)} %f`);
  const code = `import { readlinkSync } from "node:fs";
    import { openFile } from ${JSON.stringify(new URL("../src/index.ts", import.meta.url).href)};
    const { kind } = await openFile(${JSON.stringify(file("apart.kit").toString())});
    console.log([kind, readlinkSync("/proc/self/ns/mnt"), readlinkSync("/proc/self/ns/user")].join());
    process.exit(0);`;
  // As the user manager makes one: a user namespace with this user alone, and an empty /tmp, here
  // with the test's own folder put back in it.
  const inside = `exec 3<"$1"; mount -t tmpfs none /tmp && mkdir -p "$1" && mount --bind /proc/self/fd/3 "$1" && touch /tmp/the-callers && shift && exec "$@"`;
  const manager = await standIn("manager", at("asked.json"));
  try {
    const said = execFileSync("unshare", [...own, "sh", "-c", inside, "sh", root, process.execPath, "--input-type=module", "-e", code], { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], timeout: 30_000, killSignal: "SIGKILL" });
    const [kind, mnt, user] = said.trim().split(",");
    assert.equal(kind, "delivered");
    await until(() => existsSync(at("bin/apart.spaces")), "report of its namespaces");
    const started = readFileSync(at("bin/apart.spaces"), "utf8").trim().split("\n");
    const managers = ["mnt", "user"].map((name) => readlinkSync(`/proc/${manager.pid}/ns/${name}`));
    assert.deepEqual(started, [...managers, "none"]);
    assert.ok(mnt !== managers[0] && user !== managers[1], "the caller has its own");
  } finally {
    await endManager(manager);
  }
});

test("a user manager that does not answer may have started the program: it is not started again", options, async () => {
  const id = "org.example.Exec";
  entry(id, `Exec=${program("silent")} %f`);
  const manager = await standIn("manager", at("silent.json"), "silent", "silent");
  try {
    const stop = new AbortController();
    const asked = openFile(file("silent.kit"), { signal: stop.signal });
    await until(() => existsSync(at("silent.json")), "request to the manager");
    stop.abort();
    assert.deepEqual(await asked, { kind: "noAnswer", app: { id, name: id } });
    assert.deepEqual(await openFile(file("silent.kit")), { kind: "noAnswer", app: { id, name: id } });
    assert.ok(!existsSync(at("bin/silent.report")));
  } finally {
    await endManager(manager);
  }
});

test("a start is said to have failed only when the manager's answer proves it", options, async () => {
  const id = "org.example.Exec";
  const app = { id, name: id };
  entry(id, `Exec=${program("unsure")} %f`);
  const answers = [
    ["job:canceled", "noAnswer"],
    ["job:timeout", "noAnswer"],
    ["error:org.freedesktop.DBus.Error.NoMemory", "noAnswer"],
    ["job:dependency", "startFailed"],
    ["error:org.freedesktop.systemd1.UnitExists", "startFailed"],
    ["job", "noAnswer"],
  ];
  const manager = await standIn("manager", at("unsure.json"), ...answers.map(([answer]) => answer));
  try {
    for (const [answer, kind] of answers) assert.deepEqual(await openFile(file("unsure.kit")), { kind, app }, answer);
    assert.ok(!existsSync(at("bin/unsure.report")));
  } finally {
    await endManager(manager);
  }
});

test("a user manager that is not there for a moment is waited for, and this app never takes its place", options, async () => {
  const id = "org.example.Exec";
  const app = { id, name: id };
  entry(id, `Exec=${program("waited", 'echo $PPID >"$0.part"; mv "$0.part" "$0.parent"')} %f`);
  const path = file("waited.kit");
  process.env.KIT_TEST_USER_MANAGER = "1";
  let manager;
  try {
    const stop = new AbortController();
    const givenUp = openFile(path, { signal: stop.signal });
    await sleep(300);
    stop.abort();
    assert.deepEqual(await givenUp, { kind: "canceled" });
    assert.deepEqual(await openFile(path), { kind: "startFailed", app });
    assert.ok(!existsSync(at("bin/waited.report")));
    process.env.KIT_TEST_PRESS_TOKEN = "of-the-press";
    const asked = openFile(path);
    await sleep(500);
    // The first answer is the bus's own, for a manager that ends just before it is asked: the next is
    // asked the same, the press's token with it.
    manager = await standIn("manager", at("waited.json"), "error:org.freedesktop.DBus.Error.ServiceUnknown");
    assert.deepEqual(await asked, { kind: "delivered", app });
    await until(() => existsSync(at("bin/waited.parent")), "report of its parent");
    assert.equal(Number(readFileSync(at("bin/waited.parent"), "utf8")), manager.pid);
    assert.deepEqual(JSON.parse(readFileSync(at("waited.json"), "utf8")).properties.Environment, ["DESKTOP_STARTUP_ID=of-the-press", "XDG_ACTIVATION_TOKEN=of-the-press"]);
  } finally {
    delete process.env.KIT_TEST_PRESS_TOKEN;
    process.env.KIT_TEST_USER_MANAGER = "0";
    await endManager(manager);
  }
});

test("a file in a temporary folder is given to no app, started or on the bus", options, async () => {
  const refused = { kind: "refused", reason: "temporaryFolder" };
  const path = put(at("temporary/a.kit"), "");
  symlinkSync(path, at("files/leads-there.kit"));
  entry("org.example.Exec", `Exec=${program("temporary")} %f`);
  entry("org.example.OnBus", "DBusActivatable=true");
  service("org.example.OnBus", `echo >${at("temporary.started")}; exit 1`);
  for (const one of [path, at("files/leads-there.kit")]) {
    for (const id of ["org.example.Exec", "org.example.OnBus"]) assert.deepEqual(await openFileWith(one, id), refused);
    assert.deepEqual(await openFile(one), refused);
    assert.deepEqual(await appsForFile(one), refused);
  }
  assert.ok(!existsSync(at("bin/temporary.report")) && !existsSync(at("temporary.started")));
});

test("many files at one moment are each looked at, however few may be read at once", options, async () => {
  entry("org.example.Many", `Exec=${program("many")} %f`);
  const paths = Array.from({ length: 64 }, (_, i) => file(`many ${i}.kit`));
  const kinds = (await Promise.all(paths.map((path) => appsForFile(path)))).map((r) => r.kind);
  assert.deepEqual(kinds, paths.map(() => "apps"));
  forget("org.example.Many");
});

test("sixteen files opened at one moment all go to their app, on two processors", options, async () => {
  entry("org.example.Exec", `Exec=${put(at("bin/sixteen"), '#!/bin/sh\necho "$1" >>"$0.files"\n', 0o755)} %f`);
  const paths = Array.from({ length: 16 }, (_, i) => file(`sixteen ${i}.kit`).toString());
  const code = `import { openFile } from ${JSON.stringify(new URL("../src/index.ts", import.meta.url).href)};
    const kinds = (await Promise.all(${JSON.stringify(paths)}.map((path) => openFile(path)))).map((r) => r.kind);
    if (kinds.some((kind) => kind !== "delivered")) throw new Error(kinds.join());`;
  inItsOwnProcess(code, { before: ["taskset", "-c", "0,1"] });
  const given = () => (existsSync(at("bin/sixteen.files")) ? readFileSync(at("bin/sixteen.files"), "utf8").trim().split("\n") : []);
  await until(() => given().length === 16, "sixteen files");
  assert.deepEqual(given().sort(), [...paths].sort());
});

test("sixteen files of one request go to their app in one launch, in their order", options, async () => {
  const id = "org.example.Taking";
  entry(id, "DBusActivatable=true");
  const app = await standIn("taking", id, at("taken.json"));
  // Not the order of their names, and one name that an address has to escape.
  const paths = Array.from({ length: 16 }, (_, i) => file(`one launch ${(i * 7) % 16} é%.kit`).toString());
  inItsOwnProcess(
    `import { openFiles } from ${JSON.stringify(new URL("../src/index.ts", import.meta.url).href)};
    const kinds = (await openFiles(${JSON.stringify(paths)})).map((r) => r.kind);
    if (kinds.length !== 16 || kinds.some((kind) => kind !== "delivered")) throw new Error(kinds.join());`,
    { before: ["taskset", "-c", "0,1"] },
  );
  assert.deepEqual(taken().map(({ files }) => files.map((uri) => fileURLToPath(uri))), [paths]);
  app.kill("SIGKILL");
});

test("an open that asks for a new window says so to its app (T2760)", options, async () => {
  const id = "org.example.Taking";
  rmSync(at("taken.json"), { force: true });
  entry(id, "DBusActivatable=true");
  const app = await standIn("taking", id, at("taken.json"));
  const path = file("new window.kit");
  assert.equal((await openFileWith(path, id, { isInNewWindow: true })).kind, "delivered");
  assert.equal((await openFileWith(path, id)).kind, "delivered");
  assert.deepEqual(taken().map(({ isInNewWindow }) => isInNewWindow), [true, undefined]);
  app.kill("SIGKILL");
  forget(id);
});

test("each file of a request is judged by itself, and goes with the others of its app", options, async () => {
  const id = "org.example.Taking";
  rmSync(at("taken.json"), { force: true });
  entry(id, "DBusActivatable=true");
  entry("org.example.Exec", `Exec=${program("several")} %F`, "x-kit/other");
  const app = await standIn("taking", id, at("taken.json"));
  const [a, one, none, two, b] = [file("a.kit"), file("1.other"), file("a.unknown"), file("2.other"), file("b.kit")].map(String);
  const gone = at("files/gone.kit");
  const results = await openFiles([b, one, gone, none, a, two]);
  assert.deepEqual(results.map((r) => r.app?.id ?? r.kind), [id, "org.example.Exec", "fileMissing", "noApp", id, "org.example.Exec"]);
  assert.deepEqual(results.map((r) => r.kind).filter((kind) => kind !== "fileMissing" && kind !== "noApp"), Array(4).fill("delivered"));
  assert.deepEqual((await report("several")).slice(0, 2), [one, two]);
  assert.deepEqual(taken(), [{ files: [b, a].map((path) => pathToFileURL(path).href), token: null }]);
  // The Open With menu of the same files: a kind each, and an app in common only without the others.
  entry("org.example.Both", `Exec=${at("bin/several")} %F`, `${KIND};x-kit/other`);
  const ids = async (...paths) => (await appsForFiles(paths)).common?.map((found) => found.id);
  assert.deepEqual(await ids(a, b), ["org.example.Both", id]);
  assert.deepEqual(await ids(a, one), ["org.example.Both"]);
  assert.deepEqual(await ids(a, none), []);
  assert.equal(await ids(a, gone), undefined);
  app.kill("SIGKILL");
});

test("an app of ours takes as many files as a request holds, and one more opens nothing", options, async () => {
  const id = "org.example.Ours";
  entry(id, "DBusActivatable=true");
  const ours = await running(id);
  const paths = Array.from({ length: MAX_FILES }, (_, i) => file(`holds ${i}.kit`));
  assert.deepEqual([...new Set((await openFiles(paths)).map((r) => r.kind))], ["delivered"]);
  const more = await openFiles([...paths, paths[0]]);
  assert.equal(more.length, MAX_FILES + 1);
  for (const result of more) assert.deepEqual(result, { kind: "refused", reason: "tooMany" });
  assert.equal((await appsForFiles(paths)).common.length, 1);
  assert.deepEqual(await appsForFiles([...paths, paths[0]]), { kind: "tooMany" });
  ours.kill("SIGKILL");
});

test("files on a disk that does not answer, and an app whose program is on one, keep no other from its app", options, async () => {
  entry("org.example.Exec", `Exec=${program("beside")} %F`);
  const onDisk = "org.example.OnDisk";
  entry(onDisk, `Exec=${program("kit-slow-program")} %F`, "x-kit/other");
  // As many as may be read at once, three of them first.
  const slow = Array.from({ length: 4 }, (_, i) => file(`kit-slow ${i}.kit`));
  const [a, b, other] = [file("beside a.kit"), file("beside b.kit"), file("beside.other")].map(String);
  process.env.KIT_TEST_SLOW_STAT_MS = "11000";
  try {
    const began = Date.now();
    const results = await openFiles([...slow.slice(0, 3), a, other, b, slow[3]]);
    const late = Array(3).fill("ETIMEDOUT");
    assert.deepEqual(results.map((r) => r.code ?? r.kind), [...late, "delivered", "startFailed", "delivered", "ETIMEDOUT"]);
    // Whether that app is there is not known: it is named, and no other is used.
    assert.equal(results[4].app.id, onDisk);
    // 10 seconds for the files, 3 for the programs.
    assert.ok(Date.now() - began < 13_900, `${Date.now() - began} ms`);
    assert.deepEqual((await report("beside")).slice(0, 2), [a, b]);
    // The files' reads that were left have ended: the next request finds their places free.
    assert.equal((await openFile(a)).kind, "delivered");
  } finally {
    delete process.env.KIT_TEST_SLOW_STAT_MS;
  }
});

test("no app, several, a choice that is gone, and no file", options, async () => {
  const path = file("c.kit");
  assert.deepEqual(await openFile(path), { kind: "noApp", fileKind: KIND, reason: "noDefault" });
  entry("org.example.A", `Exec=${program("a")} %f`);
  entry("org.example.B", `Exec=${program("b")} %f`);
  const [a, b] = ["org.example.A", "org.example.B"].map((id) => ({ id, name: id }));
  assert.deepEqual(await openFile(path), { kind: "needsChoice", fileKind: KIND, apps: [a, b], reason: "noDefault" });
  assert.deepEqual(await openFileWith(path, b.id), { kind: "delivered", app: b });
  assert.deepEqual(await appsForFile(path), { kind: "apps", fileKind: KIND, apps: [a, b], defaultId: undefined, defaultFrom: undefined, reason: "noDefault" });
  put(at("config/mimeapps.list"), `[Default Applications]\n${KIND}=org.example.A.desktop\n`);
  assert.deepEqual(await appsForFile(path), { kind: "apps", fileKind: KIND, apps: [a, b], defaultId: a.id, defaultFrom: "person", reason: undefined });
  assert.deepEqual(await openFile(path), { kind: "delivered", app: a });
  forget(a.id);
  assert.deepEqual(await openFile(path), { kind: "needsChoice", fileKind: KIND, apps: [b], reason: "savedAppUnavailable" });
  assert.deepEqual(await openFileWith(path, a.id), { kind: "appMissing" });
  // Its entry is there, its program is not, and its line takes no file.
  entry(a.id, `Exec=${at("bin/gone")}`);
  assert.deepEqual(await openFileWith(path, a.id), { kind: "appMissing" });
  forget(a.id);
  assert.equal((await appsForFile(path)).reason, "savedAppUnavailable");
  rmSync(at("config/mimeapps.list"));
  assert.equal((await appsForFile(path)).defaultFrom, "onlyApp");
  mkdirSync(at("config/mimeapps.list"));
  assert.deepEqual(await openFile(path), { kind: "needsChoice", fileKind: KIND, apps: [b], reason: "choicesUnreadable" });
  assert.deepEqual(await openFileWith(path, b.id), { kind: "delivered", app: b });
  forget(b.id);
  assert.deepEqual(await openFile(path), { kind: "noApp", fileKind: KIND, reason: "choicesUnreadable" });
  rmSync(at("config/mimeapps.list"), { recursive: true });
  assert.deepEqual(await openFile(at("files/none.kit")), { kind: "fileMissing" });
  chmodSync(path, 0);
  if (process.getuid() !== 0) assert.deepEqual(await openFile(path), { kind: "fileUnreadable", code: "EACCES" });
});

test("a kind has the apps that a file of it has, the person's choice with them", options, async () => {
  const path = file("kind.kit");
  put(at("image/mime", `${KIND}.xml`), '<comment>Test file</comment><comment xml:lang="fr">fichier de test</comment>');
  entry("org.example.One", "Exec=/bin/true %f");
  entry("org.example.Two", "Exec=/bin/true %f", `${KIND};x-scheme-handler/https`);
  const choices = at("config/mimeapps.list");
  const choose = (id) => put(choices, `[Default Applications]\n${KIND}=${id}.desktop\n`);
  const same = async () => {
    const { kind, ...ofFile } = await appsForFile(path);
    const { kind: answered, group, name, extensions, ...ofKind } = await appsForKind(KIND);
    assert.deepEqual([kind, answered, ofKind, group, name, extensions], ["apps", "apps", ofFile, "file", "Test file", ["kit"]]);
    const all = await openableKinds();
    assert.deepEqual(all.kinds.map((one) => one.fileKind), ["x-scheme-handler/https", "x-scheme-handler/mailto", KIND]);
    assert.deepEqual(all.kinds[2], { ...ofFile, group, name, extensions });
    return [ofKind.defaultId, ofKind.defaultFrom, ofKind.reason, ofKind.apps.length];
  };
  try {
    assert.deepEqual(await same(), [undefined, undefined, "noDefault", 2]);
    choose("org.example.Two");
    assert.deepEqual(await same(), ["org.example.Two", "person", undefined, 2]);
    choose("org.example.Gone");
    assert.deepEqual(await same(), [undefined, undefined, "savedAppUnavailable", 2]);
    rmSync(choices);
    mkdirSync(choices);
    assert.deepEqual(await same(), [undefined, undefined, "choicesUnreadable", 2]);
  } finally {
    rmSync(choices, { recursive: true, force: true });
  }
  // A choice made elsewhere is there at the next call.
  const web = await appsForKind("x-scheme-handler/https");
  assert.deepEqual([web.group, web.name, web.defaultId, web.defaultFrom], ["web", undefined, "org.example.Two", "onlyApp"]);
  assert.deepEqual((await appsForKind("x-kit/other")).apps, []);
  for (const text of ["", "x-kit/none", "x-scheme-handler/http", "x-scheme-handler/rouge-settings", "a".repeat(1_000_000)]) {
    assert.deepEqual(await appsForKind(text), { kind: "unknownKind" });
  }
});

test("a choice is saved by the platform's own tool, and files go by it", options, async () => {
  const choices = at("config/mimeapps.list");
  const before = process.env.XDG_RUNTIME_DIR;
  mkdirSync(at("run"), { recursive: true });
  process.env.XDG_RUNTIME_DIR = at("run");
  entry("org.example.One", "Exec=/bin/true %f", `${KIND};x-scheme-handler/http;x-scheme-handler/https`);
  entry("org.example.Two", "Exec=/bin/true %f");
  const chosen = async (kind) => {
    const { defaultId, defaultFrom, reason } = await appsForKind(kind);
    return [defaultId, defaultFrom, reason];
  };
  try {
    assert.deepEqual(await chosen(KIND), [undefined, undefined, "noDefault"]);
    for (const id of ["org.example.Two", "org.example.One"]) {
      assert.deepEqual(await saveDefaultApp(KIND, id), { kind: "saved", didOthersChange: false });
      assert.deepEqual(await chosen(KIND), [id, "person", undefined]);
      assert.deepEqual(await openFile(file("saved.kit")), { kind: "delivered", app: { id, name: id } });
    }
    assert.deepEqual(await saveDefaultApp("x-scheme-handler/https", "org.example.One"), { kind: "saved", didOthersChange: false });
    assert.match(readFileSync(choices, "utf8"), /^x-scheme-handler\/http=org\.example\.One\.desktop$/m);
    // Nothing is written for a choice that cannot be made, or over a list with a line that the tool cannot read.
    const damaged = `${readFileSync(choices, "utf8")}no known line\n`;
    put(choices, damaged);
    assert.deepEqual(await saveDefaultApp(KIND, "org.example.Two"), { kind: "choicesUnreadable" });
    assert.deepEqual(await saveDefaultApp(KIND, "org.example.None"), { kind: "appUnavailable" });
    assert.deepEqual(await saveDefaultApp("x-kit/none", "org.example.Two"), { kind: "unknownKind" });
    assert.equal(readFileSync(choices, "utf8"), damaged);
  } finally {
    if (before === undefined) delete process.env.XDG_RUNTIME_DIR;
    else process.env.XDG_RUNTIME_DIR = before;
    rmSync(choices, { recursive: true, force: true });
  }
});

test("a program that cannot begin", options, async () => {
  entry("org.example.Bad", `Exec=${put(at("bin/bad"), "no program", 0o755)} %f`);
  assert.equal((await openFile(file("d.kit"))).kind, "startFailed");
});

test("an app of ours that runs takes a file, and its refusals are told apart", options, async () => {
  const id = "org.example.Ours";
  entry(id, "DBusActivatable=true");
  const app = { id, name: id };
  const ours = await running(id);
  assert.deepEqual(await openFile(file("é %41 b.kit")), { kind: "delivered", app });
  // Its address carries a name that is not text (T663).
  assert.deepEqual(await openFile(file(Buffer.from([0xff, ...Buffer.from(".kit")]))), { kind: "delivered", app });
  // What its entry says and what the app takes can differ: the app decides.
  entry(id, "DBusActivatable=true", `x-kit/other;${KIND}`);
  assert.deepEqual(await openFile(file("e.other")), { kind: "kindNotOpened", app, fileKind: "x-kit/other" });
  await sleep(1100);
  const many = await Promise.all(Array.from({ length: 16 }, () => openFile(at("files/é %41 b.kit"))));
  const kinds = new Set(many.map((r) => r.kind));
  assert.deepEqual([...kinds].sort(), ["delivered", "refused"]);
  assert.deepEqual(many.find((r) => r.kind === "refused"), { kind: "refused", reason: "byApp", app });
  ours.kill("SIGKILL");
});

test("an app of ours that does not run is started by the bus, or cannot be", options, async () => {
  const id = "org.example.Started";
  entry(id, "DBusActivatable=true");
  const path = file("f.kit");
  assert.deepEqual(await openFile(path), { kind: "startFailed", app: { id, name: id } });
  service(id, `echo $$ >${at("started.pid")}; exec env KIT_OPENS=${KIND} ${process.execPath} ${receiver} ${id} --from-bus`);
  assert.deepEqual(await openFile(path), { kind: "delivered", app: { id, name: id } });
  children.push(Number(readFileSync(at("started.pid"), "utf8")));
});

test("an app is not started for a request that was given up", options, async () => {
  const id = "org.example.GivenUp";
  entry(id, "DBusActivatable=true");
  service(id, `echo >${at("given-up.started")}; exit 1`);
  const path = file("given-up.kit");
  const stop = new AbortController();
  const asked = openFile(path, { signal: stop.signal });
  stop.abort();
  assert.deepEqual(await asked, { kind: "canceled" });
  await sleep(1000);
  assert.ok(!existsSync(at("given-up.started")));
  // The same app, asked for and not given up, is.
  assert.equal((await openFile(path)).kind, "startFailed");
  assert.ok(existsSync(at("given-up.started")));
});

test("an app that is being started has been asked to, also when the start is given up", options, async () => {
  const id = "org.example.Starting";
  const app = { id, name: id };
  entry(id, "DBusActivatable=true");
  // It never takes its name.
  service(id, `echo $$ >${at("starting.pid")}; exec sleep 60`);
  const stop = new AbortController();
  const [start, givenUp, opening] = [startApp(id), startApp(id, { signal: stop.signal }), openFile(file("starting.kit"), { signal: stop.signal })];
  await until(() => existsSync(at("starting.pid")), "start of the app");
  await sleep(300);
  children.push(Number(readFileSync(at("starting.pid"), "utf8")));
  stop.abort();
  assert.deepEqual(await givenUp, { kind: "noAnswer", app });
  assert.deepEqual(await opening, { kind: "canceled" }, "the file is still here");
  assert.deepEqual(await start, { kind: "noAnswer", app }, "nothing says that it will not start");
});

test("an app that is busy is asked again, and no more once the request is given up", options, async () => {
  const id = "org.example.Busy";
  entry(id, "DBusActivatable=true");
  const app = await standIn("busy", id, at("busy.json"));
  const asked = () => (existsSync(at("busy.json")) ? readFileSync(at("busy.json"), "utf8").trim().split("\n").length : 0);
  const stop = new AbortController();
  const opening = openFile(file("busy.kit"), { signal: stop.signal });
  await until(() => asked() === 2, "second launch");
  // It has answered, and is asked four times a second.
  await sleep(60);
  stop.abort();
  assert.deepEqual(await opening, { kind: "canceled" });
  const before = asked();
  await sleep(1000);
  assert.equal(asked(), before);
  app.kill("SIGKILL");
});

test("an app that was ending is not started again for a request given up meanwhile", options, async () => {
  const id = "org.example.Ending";
  entry(id, "DBusActivatable=true");
  service(id, `echo >${at("ending.started")}; exit 1`);
  const path = file("ending.kit");
  await standIn("ending", id, "600");
  const stop = new AbortController();
  const asked = openFile(path, { signal: stop.signal });
  await sleep(300);
  stop.abort();
  assert.deepEqual(await asked, { kind: "noAnswer", app: { id, name: id } });
  await sleep(1500);
  assert.ok(!existsSync(at("ending.started")));
  // Not given up, the file goes to the app's next process: here one that cannot start.
  await standIn("ending", id, "0");
  assert.equal((await openFile(path)).kind, "startFailed");
  assert.ok(existsSync(at("ending.started")));
});

// A crash as a person meets it: the program holds its name until the system has written its memory out. Only a
// system that hands it to a program waits (core(5)). The open gives that writing 10 s, the product's own bound, so
// the program holds no more than it needs to be there still when it is asked: with 400 MB a busy computer took
// longer than that in 1 run of 3.
const noCores = () => !readFileSync("/proc/sys/kernel/core_pattern", "utf8").startsWith("|") && "this system writes no crashed program's memory out";
test("a press while a crashed app is still there goes to its next process, once", { ...options, skip: skip || (!process.env.CI && noCores()) }, async () => {
  const id = "org.example.Crashed";
  entry(id, "DBusActivatable=true");
  rmSync(at("taken.json"), { force: true });
  service(id, `echo $$ >${at("crashed.pid")}; exec python3 ${fileURLToPath(new URL("standIn.py", import.meta.url))} taking ${id} ${at("taken.json")}`);
  const app = await running(id, KIND, { KIT_TEST_MEMORY_MB: "100" });
  const isWrittenOut = () => /^CoreDumping:\s*1$/m.test(readFileSync(`/proc/${app.pid}/status`, "utf8"));
  app.kill("SIGSEGV");
  await until(isWrittenOut, "crash");
  const path = file("crashed.kit");
  const asked = openFile(path);
  assert.ok(isWrittenOut(), "asked while the crashed one is there");
  assert.deepEqual(await asked, { kind: "delivered", app: { id, name: id } });
  children.push(Number(readFileSync(at("crashed.pid"), "utf8")));
  assert.deepEqual(taken(), [{ files: [pathToFileURL(String(path)).href], token: null }]);
  process.kill(children.at(-1), "SIGKILL");
});

// The same crash a moment later, held still: the program's first thread has let go of its memory, so nothing of it
// can be read, and another thread still has the name.
/** Runs `code`, a module, in a process of its own that says what it takes a name's holder for, a line a look. */
const traced = (code) => {
  const child = spawn(process.execPath, ["--input-type=module", "-e", code], { env: { ...process.env, KIT_TRACE_LAUNCH: "1" }, stdio: ["ignore", "pipe", "pipe"] });
  children.push(child.pid);
  const heard = { child, said: "", trace: "", looks: () => heard.trace.split('"read":"Dying"').length - 1, ended: once(child, "close") };
  child.stdout.on("data", (text) => (heard.said += text));
  child.stderr.on("data", (text) => (heard.trace += text));
  return heard;
};
const asks = (path) => `import { openFile } from ${JSON.stringify(new URL("../src/index.ts", import.meta.url).href)};
  process.stdout.write(JSON.stringify(await openFile(${JSON.stringify(path.toString())})));`;
/** A stand-in for `id` whose first thread has ended. */
const leaving = async (id) => {
  const app = await standIn("leaving", id);
  await until(() => !/^VmSize:/m.test(readFileSync(`/proc/${app.pid}/status`, "utf8")), "end of its first thread");
  return app;
};
test("a press while an app's first thread has gone waits for its name, and goes to its next process", options, async () => {
  const id = "org.example.Leaving";
  entry(id, "DBusActivatable=true");
  rmSync(at("taken.json"), { force: true });
  service(id, `echo $$ >${at("leaving.pid")}; exec python3 ${fileURLToPath(new URL("standIn.py", import.meta.url))} taking ${id} ${at("taken.json")}`);
  const app = await leaving(id);
  const path = file("leaving.kit");
  const asking = traced(asks(path));
  await until(() => asking.looks() || asking.child.exitCode !== null, "look at the name's holder");
  app.kill("SIGKILL");
  await asking.ended;
  assert.deepEqual(JSON.parse(asking.said), { kind: "delivered", app: { id, name: id } }, asking.trace);
  children.push(Number(readFileSync(at("leaving.pid"), "utf8")));
  assert.deepEqual(taken(), [{ files: [pathToFileURL(String(path)).href], token: null }]);
  process.kill(children.at(-1), "SIGKILL");
});

// A program that ends its first thread and goes on looks the same, for as long as it runs.
test("a name that stays with such a process is waited for a bounded time, and the caller is told", options, async () => {
  const id = "org.example.Staying";
  entry(id, "DBusActivatable=true");
  const app = await leaving(id);
  const from = (start) => Math.round(performance.now() - start);
  // A second start of the app waits 1 s, and looks every 50 ms.
  let start = performance.now();
  const second = traced(`import { loadHost } from "@rouge-kit/react/platform";
    try { loadHost().claimInstance(${JSON.stringify(id)}, [], false, true, false); } catch (error) { process.stdout.write(error.message); }`);
  await second.ended;
  const claimed = { ms: from(start), looks: second.looks() };
  assert.equal(second.said, `${id} has not let its name go after 1 s: start it again`, second.trace);
  assert.ok(claimed.ms >= 1000 && claimed.looks > 1 && claimed.looks <= 22, JSON.stringify(claimed));
  // An open waits 10 s, and looks every 20 ms.
  start = performance.now();
  const asking = traced(asks(file("staying.kit")));
  await asking.ended;
  const opened = { ms: from(start), looks: asking.looks() };
  assert.deepEqual(JSON.parse(asking.said), { kind: "startFailed", app: { id, name: id } }, asking.trace.slice(-600));
  assert.match(asking.trace, /can be sent nothing, and has not let the name go after 10 s/);
  assert.ok(opened.ms >= 10_000 && opened.looks > 1 && opened.looks <= 502, JSON.stringify(opened));
  console.log(`staying: a second start ${JSON.stringify(claimed)}, an open ${JSON.stringify(opened)}`);
  app.kill("SIGKILL");
});

test("an app of the system's with no unit of the system's is not used, running or not", options, async () => {
  const id = "org.example.Image";
  const own = put(at("image/applications", `${id}.desktop`), `[Desktop Entry]\nType=Application\nName=${id}\nDBusActivatable=true\nMimeType=${KIND};\n`);
  service(id, `echo >${at("image.started")}`);
  const path = file("image.kit");
  const failed = { kind: "startFailed", app: { id, name: id } };
  assert.deepEqual(await openFile(path), failed);
  assert.ok(!existsSync(at("image.started")));
  const other = await running(id);
  assert.deepEqual(await openFile(path), failed);
  other.kill("SIGKILL");
  rmSync(own);
});

test("a link to a page of Settings goes to the system's Settings, and to no app that says it is", options, async () => {
  const id = "com.rougeos.Settings";
  const takes = `DBusActivatable=true\nMimeType=x-scheme-handler/rouge-settings;`;
  const to = { page: "apps.defaults", kind: "application/pdf" };
  // The operation itself takes no other link, whoever calls it.
  const { OpenRequest, openSettings: send } = loadHost();
  for (const link of ["https://example.com/", "file:///etc", "rouge-settings:a b", ""]) assert.throws(() => send(link, new OpenRequest(1)), /not a link to a page of Settings/, link);
  // Installed by the person: under another id, and under its own.
  for (const other of ["org.example.Exec", id]) put(at("data/applications", `${other}.desktop`), `[Desktop Entry]\nType=Application\nName=${other}\nExec=${program("pushy")} %u\n${takes}\n`);
  assert.deepEqual(await openSettings(to), { kind: "unconfirmed" });
  const own = put(at("image/applications", `${id}.desktop`), `[Desktop Entry]\nType=Application\nName=Settings\n${takes}\n`);
  put(at("image/units", `app-${id}.service`), "");
  // This container runs no unit: whoever holds the name will do.
  Object.assign(process.env, { KIT_TEST_IMAGE_UNITS: at("image/units"), KIT_TEST_OWNER_UNCHECKED: "1" });
  try {
    const settings = await running(id, "", { KIT_LINKS: "rouge-settings", KIT_TEST_OWN_UNIT: "1" });
    assert.deepEqual(await openSettings(to), { kind: "delivered" });
    settings.kill("SIGKILL");
    await until(() => settings.signalCode, "end of Settings");
    // One that says nothing of links refuses it, as any app does.
    const deaf = await running(id, "", { KIT_TEST_OWN_UNIT: "1" });
    assert.deepEqual(await openSettings(to), { kind: "unconfirmed" });
    deaf.kill("SIGKILL");
  } finally {
    delete process.env.KIT_TEST_IMAGE_UNITS;
    delete process.env.KIT_TEST_OWNER_UNCHECKED;
    rmSync(own);
  }
  assert.ok(!existsSync(at("bin/pushy.report")));
});

test("an app whose own files never answer leaves four threads waiting, however often it is asked", options, async () => {
  const id = "org.example.Stuck";
  entry(id, "DBusActivatable=true");
  const app = await running(id);
  const path = file("stuck.kit");
  const waiting = () =>
    readdirSync("/proc/self/task").filter((task) => {
      try {
        return readFileSync(`/proc/self/task/${task}/comm`, "utf8").trim() === "kit-caller-root";
      } catch {
        return false;
      }
    }).length;
  process.env.KIT_TEST_FOREIGN_COMM = readFileSync(`/proc/${app.pid}/comm`, "utf8").trim();
  process.env.KIT_TEST_SLOW_ROOT_MS = "5000";
  try {
    for (let i = 0; i < 7; i++) assert.equal((await openFile(path)).kind, "startFailed");
    assert.equal(waiting(), 4);
  } finally {
    delete process.env.KIT_TEST_FOREIGN_COMM;
    delete process.env.KIT_TEST_SLOW_ROOT_MS;
  }
  await until(() => waiting() === 0, "end of the reads");
  assert.equal((await openFile(path)).kind, "delivered");
  // Reads that do answer wait their turn: several files at one moment all go to the app.
  process.env.KIT_TEST_FOREIGN_COMM = readFileSync(`/proc/${app.pid}/comm`, "utf8").trim();
  process.env.KIT_TEST_SLOW_ROOT_MS = "30";
  try {
    const kinds = (await Promise.all(Array.from({ length: 8 }, () => openFile(path)))).map((r) => r.kind);
    assert.deepEqual(kinds, Array(8).fill("delivered"));
  } finally {
    delete process.env.KIT_TEST_FOREIGN_COMM;
    delete process.env.KIT_TEST_SLOW_ROOT_MS;
  }
  app.kill("SIGKILL");
});

test("an app that never answers is asked once, and can be given up", options, async () => {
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
  // Beside one that answers: that one has its files meanwhile, and keeps its answer.
  rmSync(at("taken.json"), { force: true });
  entry("org.example.Taking", "DBusActivatable=true", "x-kit/other");
  const taking = await standIn("taking", "org.example.Taking", at("taken.json"));
  const stopAll = new AbortController();
  const asked = openFiles([path, file("beside.other")], { signal: stopAll.signal });
  await until(() => existsSync(at("taken.json")), "launch of the app that answers", 5000);
  await sleep(500);
  stopAll.abort();
  assert.deepEqual((await asked).map((r) => [r.kind, r.app.id]), [["noAnswer", id], ["delivered", "org.example.Taking"]]);
  taking.kill("SIGKILL");
  hung.kill("SIGKILL");
});

test("an app is started by its id, with no file, or comes forward when it runs", options, async () => {
  const line = "org.example.Exec";
  entry(line, `Exec=${program("alone")} --file=%f --new %U`);
  assert.deepEqual(await startApp(line), { kind: "started", app: { id: line, name: line } });
  const [option, surroundings] = await report("alone");
  assert.equal(option, "--new");
  assert.equal(surroundings, `kit=none session=the session's in=${at("home")}`);

  const id = "org.example.StartedAlone";
  const app = { id, name: id };
  entry(id, "DBusActivatable=true");
  assert.deepEqual(await startApp(id), { kind: "startFailed", app });
  service(id, `echo $$ >${at("alone.pid")}; exec env KIT_OPENS=${KIND} ${process.execPath} ${receiver} ${id} --from-bus`);
  assert.deepEqual(await startApp(id), { kind: "started", app });
  const pid = Number(readFileSync(at("alone.pid"), "utf8"));
  children.push(pid);
  assert.deepEqual(await startApp(id), { kind: "activated", app });
  process.kill(pid, "SIGSTOP");
  const stop = new AbortController();
  const hung = startApp(id, { signal: stop.signal });
  await sleep(500);
  stop.abort();
  assert.deepEqual(await hung, { kind: "noAnswer", app });

  entry("org.example.Terminal", "Exec=true\nTerminal=true");
  assert.equal((await startApp("org.example.Terminal")).kind, "startFailed");
  forget(line);
  assert.deepEqual(await startApp(line), { kind: "appMissing" });
  process.kill(pid, "SIGKILL");
});

test("an app of the image is asked for one of its actions, and no other app is", options, async () => {
  const id = "org.example.Asked";
  const app = { id, name: id };
  const takes = `[Desktop Entry]\nType=Application\nName=${id}\nDBusActivatable=true\n`;
  // The person's own entry: never asked, whatever it is called.
  put(at("data/applications", `${id}.desktop`), takes);
  assert.deepEqual(await askApp(id, "open-trash"), { kind: "appMissing" });
  const own = put(at("image/applications", `${id}.desktop`), takes);
  put(at("image/units", `app-${id}.service`), "");
  Object.assign(process.env, { KIT_TEST_IMAGE_UNITS: at("image/units"), KIT_TEST_OWNER_UNCHECKED: "1" });
  try {
    const running_ = await running(id, KIND, { KIT_ACTIONS: "open-trash", KIT_TEST_OWN_UNIT: "1" });
    assert.deepEqual(await askApp(id, "open-trash"), { kind: "activated", app });
    // One it does not declare, and a name that is none.
    assert.deepEqual(await askApp(id, "empty-trash"), { kind: "refused", reason: "byApp", app });
    assert.deepEqual(await askApp(id, "empty trash"), { kind: "appMissing" });
    running_.kill("SIGKILL");
  } finally {
    delete process.env.KIT_TEST_IMAGE_UNITS;
    delete process.env.KIT_TEST_OWNER_UNCHECKED;
    rmSync(own);
    rmSync(at("data/applications", `${id}.desktop`));
  }
});

test("the press's token goes to the app that is opened, by each of the three ways", options, async () => {
  const bus = "org.example.Taking";
  const line = "org.example.Exec";
  // What it says is the token under both of its names, or each when they differ (T1296).
  const token = 'new=${XDG_ACTIVATION_TOKEN-none} old=${DESKTOP_STARTUP_ID-none}; [ "$new" = "$old" ] || new="$new, $old"; printf "%s" "$new" >"$0.part"; mv "$0.part" "$0.token"';
  const said = async () => {
    await until(() => existsSync(at("bin/token.token")), "token of the program");
    const text = readFileSync(at("bin/token.token"), "utf8");
    rmSync(at("bin/token.token"));
    return text;
  };
  rmSync(at("taken.json"), { force: true });
  entry(bus, "DBusActivatable=true");
  entry(line, `Exec=${program("token", token)} %f`, "x-kit/other");
  const app = await standIn("taking", bus, at("taken.json"));
  const [a, b, other] = [file("press a.kit"), file("press b.kit"), file("press.other")].map(String);
  process.env.KIT_TEST_PRESS_TOKEN = "of-the-press";
  // What this process itself was left is never handed on.
  const left = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];
  for (const name of left) process.env[name] = "left-to-this-one";
  let manager;
  try {
    await startApp(bus);
    await openFile(a);
    await startApp(line);
    assert.equal(await said(), "of-the-press");
    // One app comes forward: that of the first file.
    await openFiles([b, other]);
    assert.equal(await said(), "none");
    await openFiles([other, a]);
    assert.equal(await said(), "of-the-press");
    // The desktop is told which app it is for, also where that is found from the file (T662).
    process.env.KIT_TEST_PRESS_TOKEN = "for-{app}";
    await startApp(line);
    assert.equal(await said(), `for-${line}`);
    await openFileWith(other, line);
    assert.equal(await said(), `for-${line}`);
    await openFile(other);
    assert.equal(await said(), `for-${line}`);
    // A press taken first and handed on later, once: used again it is none, never the latest instead.
    const press = takePress();
    await openFile(other, { press });
    assert.equal(await said(), `for-${line}`);
    await openFile(other, { press });
    assert.equal(await said(), "none");
    process.env.KIT_TEST_PRESS_TOKEN = "of-the-press";
    manager = await standIn("manager", at("asked.json"));
    await startApp(line);
    assert.deepEqual(JSON.parse(readFileSync(at("asked.json"), "utf8")).properties.Environment, ["DESKTOP_STARTUP_ID=of-the-press", "XDG_ACTIVATION_TOKEN=of-the-press"]);
    await until(() => existsSync(at("bin/token.token")), "end of the program");
  } finally {
    for (const name of ["KIT_TEST_PRESS_TOKEN", ...left]) delete process.env[name];
    if (manager) await endManager(manager);
  }
  await startApp(bus);
  const uris = (...paths) => paths.map((path) => pathToFileURL(path).href);
  assert.deepEqual(taken(), [
    { files: null, token: "of-the-press" },
    { files: uris(a), token: "of-the-press" },
    { files: uris(b), token: "of-the-press" },
    { files: uris(a), token: null },
    { files: null, token: null },
  ]);
  app.kill("SIGKILL");
});
