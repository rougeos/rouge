// `chooseFolder` and `folderChooser` against a pretend portal (portalStandIn.py) on a bus of the test's
// own, with the real native module and no window: what is sent, what each answer means, and how a
// request ends. Linux, with the module built with the checks' hooks (KIT_ADDON, or the workspace's
// build). Without them the checks are skipped with the reason; where CI is set they fail instead. The
// real front end is tried by packages/components/test/folder_choice_portal.py.
import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { loadHost } from "@rouge-kit/react/platform";
import { chooseFolder, folderChooser } from "../src/index.ts";

const root = mkdtempSync(join(tmpdir(), "kit-chooser-"));
const PORTAL = fileURLToPath(new URL("portalStandIn.py", import.meta.url));
Object.assign(process.env, { XDG_RUNTIME_DIR: root });

function missing() {
  if (process.platform !== "linux") return "the dialog is Linux's";
  if (spawnSync("dbus-daemon", ["--version"]).error) return "no dbus-daemon";
  if (spawnSync("python3", ["-I", "-c", "from gi.repository import Gio"]).status !== 0) return "no GLib for Python";
  try {
    if (!loadHost().chooseFolder) return "the native module is older than the operation";
  } catch (error) {
    return `no native module: ${error.message}`;
  }
  return undefined;
}
const reason = missing();
const skip = process.env.CI && process.platform === "linux" ? false : (reason ?? false);
const options = { skip, timeout: 60_000 };

let bus;
let portal;

async function startBus() {
  // No folder of services: nothing of the machine's, a portal of its own included, is started on it.
  const config = join(root, "bus.conf");
  writeFileSync(config, `<busconfig><type>session</type><listen>unix:path=${root}/bus</listen><auth>EXTERNAL</auth>
    <policy context="default"><allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy></busconfig>`);
  bus = spawn("dbus-daemon", [`--config-file=${config}`, "--nofork", "--print-address"], { stdio: ["ignore", "pipe", "inherit"] });
  const [address] = await once(createInterface({ input: bus.stdout }), "line");
  process.env.DBUS_SESSION_BUS_ADDRESS = address;
}

// Every pretend portal that was started. A test that fails part way leaves none running: its pipe would
// keep the process from ending, and a request with no answer too.
const portals = new Set();

/** The pretend portal, with what it said so far. */
async function startPortal(...args) {
  const child = spawn("python3", ["-I", PORTAL, ...args], { stdio: ["pipe", "pipe", "inherit"] });
  const events = [];
  createInterface({ input: child.stdout }).on("line", line => events.push(JSON.parse(line)));
  const next = async (key, within = 10_000) => {
    for (let waited = 0; waited < within; waited += 10) {
      const at = events.findIndex(event => key in event);
      if (at >= 0) return events.splice(at, 1)[0][key];
      await sleep(10);
    }
    throw new Error(`the portal never said ${key}: ${JSON.stringify(events)}`);
  };
  const say = async command => {
    child.stdin.write(`${JSON.stringify(command)}\n`);
    await next("done");
  };
  const stop = async () => {
    if (child.exitCode === null && child.signalCode === null) {
      child.kill("SIGKILL");
      await once(child, "exit");
    }
  };
  portals.add(stop);
  await next("ready");
  return { events, next, say, stop };
}

/** The request is open: what it answers so far, without waiting. */
const isOpen = async answer => (await Promise.race([answer, sleep(200, "open")])) === "open";

before(async () => {
  if (!skip) await startBus();
});
after(async () => {
  await Promise.all([...portals].map(stop => stop()));
  bus?.kill("SIGKILL");
  rmSync(root, { recursive: true, force: true });
});

test("what is sent: one folder, modal, the title, the start as bytes with its zero", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  const answer = chooseFolder({ title: "Add a Folder\0", folder: "/home/ada/a b%20\nc" });
  const call = await portal.next("call");
  assert.equal(call.title, "Add a Folder");
  assert.equal(call.parent, "", "no window: none is named");
  const { handle_token: token, current_folder: folder, ...rest } = call.options;
  assert.deepEqual(rest, { modal: true, directory: true, multiple: false });
  assert.match(token, /^kit_\d+_\d+$/);
  assert.equal(Buffer.from(folder).toString(), "/home/ada/a b%20\nc\0");
  await portal.say({ do: "respond", code: 1 });
  assert.deepEqual(await answer, { kind: "canceled" });
});

test("a start of bytes goes as they are, and one that is no path is left out", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  for (const [folder, sent] of [[Buffer.from([47, 0xff]), [47, 0xff, 0]], ["relative", undefined], [undefined, undefined]]) {
    const answer = chooseFolder({ title: "t", folder });
    assert.deepEqual((await portal.next("call")).options.current_folder, sent);
    await portal.say({ do: "respond", code: 1 });
    await answer;
  }
});

test("the folder chosen comes back with every byte of its name", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  for (const [uri, folder] of [
    ["file:///home/ada/user/Projects", "/home/ada/user/Projects"],
    ["file:///a%20b/100%25/two%0Alines", "/a b/100%/two\nlines"],
    ["file:///home/%FF%FE", Buffer.from([47, 104, 111, 109, 101, 47, 0xff, 0xfe])],
  ]) {
    const answer = chooseFolder({ title: "t" });
    await portal.next("call");
    await portal.say({ do: "respond", code: 0, uris: [uri] });
    const said = await answer;
    assert.equal(said.kind, "chosen");
    assert.deepEqual(typeof folder === "string" ? said.folder : Buffer.from(said.folder), folder);
  }
});

test("anything but one local file address, or an end that is no cancel, is unavailable", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  for (const [code, uris] of [[0, []], [0, ["file:///a", "file:///b"]], [0, ["sftp://host/a"]], [0, ["file://host/a"]], [2, []]]) {
    const answer = chooseFolder({ title: "t" });
    await portal.next("call");
    await portal.say({ do: "respond", code, uris });
    assert.deepEqual(await answer, { kind: "unavailable" }, `${code} ${uris}`);
  }
});

test("a path of the document portal is not handed out", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  const answer = chooseFolder({ title: "t" });
  await portal.next("call");
  await portal.say({ do: "respond", code: 0, uris: [`file://${root}/doc/1a2b/Projects`] });
  assert.deepEqual(await answer, { kind: "sandboxed" });
});

test("an answer that comes before the call's own reply is heard", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  await portal.say({ do: "next", how: ["early"], uris: ["file:///early"] });
  assert.deepEqual(await chooseFolder({ title: "t" }), { kind: "chosen", folder: "/early" });
});

test("a portal that makes a path of its own is listened to on it", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  await portal.say({ do: "next", how: ["otherPath"] });
  const answer = chooseFolder({ title: "t" });
  await portal.next("call");
  await sleep(300);
  await portal.say({ do: "respond", code: 0, uris: ["file:///there"] });
  assert.deepEqual(await answer, { kind: "chosen", folder: "/there" });
});

test("another program cannot answer", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  const answer = chooseFolder({ title: "t" });
  await portal.next("call");
  await portal.say({ do: "spoof", code: 0, uris: ["file:///etc"] });
  assert.ok(await isOpen(answer));
  await portal.say({ do: "respond", code: 0, uris: ["file:///mine"] });
  assert.deepEqual(await answer, { kind: "chosen", folder: "/mine" });
});

test("a second request while one is open is busy, and leaves the first", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  const first = chooseFolder({ title: "first" });
  await portal.next("call");
  assert.deepEqual(await chooseFolder({ title: "second" }), { kind: "busy" });
  assert.equal(portal.events.filter(event => "call" in event).length, 0, "the second never reached the portal");
  await portal.say({ do: "respond", code: 0, uris: ["file:///first"] });
  assert.deepEqual(await first, { kind: "chosen", folder: "/first" });
});

test("giving up closes the request at the portal, and the next one is not busy", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  const giveUp = new AbortController();
  const first = chooseFolder({ title: "t", signal: giveUp.signal });
  const { path } = await portal.next("call");
  giveUp.abort();
  const second = chooseFolder({ title: "t" });
  assert.deepEqual(await first, { kind: "canceled" });
  assert.equal(await portal.next("closed"), path);
  await portal.next("call");
  await portal.say({ do: "respond", code: 0, uris: ["file:///second"] });
  assert.deepEqual(await second, { kind: "chosen", folder: "/second" });
  assert.deepEqual(await chooseFolder({ title: "t", signal: giveUp.signal }), { kind: "canceled" }, "given up before it began");
});

test("giving up while the portal has not replied closes what it may have", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  await portal.say({ do: "next", how: ["silent"] });
  const giveUp = new AbortController();
  const answer = chooseFolder({ title: "t", signal: giveUp.signal });
  const { path } = await portal.next("call");
  giveUp.abort();
  assert.deepEqual(await answer, { kind: "canceled" });
  assert.equal(await portal.next("closed"), path);
});

test("a portal that never replies is unavailable after ten seconds", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  await portal.say({ do: "next", how: ["silent"] });
  const began = Date.now();
  const answer = chooseFolder({ title: "t" });
  const { path } = await portal.next("call");
  assert.deepEqual(await answer, { kind: "unavailable" });
  assert.ok(Date.now() - began < 14_000);
  assert.equal(await portal.next("closed"), path);
});

test("a portal that ends in the middle is unavailable, and the next call works", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  const answer = chooseFolder({ title: "t" });
  await portal.next("call");
  assert.ok(await isOpen(answer));
  await portal.stop();
  assert.deepEqual(await answer, { kind: "unavailable" });
  portal = await startPortal();
  t.after(portal.stop);
  const again = chooseFolder({ title: "t" });
  await portal.next("call");
  await portal.say({ do: "respond", code: 0, uris: ["file:///again"] });
  assert.deepEqual(await again, { kind: "chosen", folder: "/again" });
});

test("no portal, no file chooser and no bus are unavailable, at once", options, async t => {
  const soon = async () => {
    const began = Date.now();
    assert.deepEqual(await chooseFolder({ title: "t" }), { kind: "unavailable" });
    assert.ok(Date.now() - began < 3000);
  };
  await soon();
  portal = await startPortal("no-chooser");
  t.after(portal.stop);
  await soon();
  const address = process.env.DBUS_SESSION_BUS_ADDRESS;
  process.env.DBUS_SESSION_BUS_ADDRESS = `unix:path=${root}/no-bus`;
  t.after(() => (process.env.DBUS_SESSION_BUS_ADDRESS = address));
  await soon();
});

test("in a sandbox nothing is asked: the call says so, and there is no chooser", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  const sandbox = join(root, "sandbox");
  mkdirSync(sandbox, { recursive: true });
  writeFileSync(join(sandbox, ".flatpak-info"), "[Application]\nname=org.example.App\n");
  process.env.KIT_TEST_ROOT = sandbox;
  t.after(() => delete process.env.KIT_TEST_ROOT);
  assert.deepEqual(await chooseFolder({ title: "t" }), { kind: "sandboxed" });
  const watched = watch();
  t.after(watched.end);
  assert.deepEqual(await watched.next(), { isAvailable: false });
  assert.deepEqual(portal.events, []);
});

/** What `folderChooser` says, as it says it. */
function watch() {
  const values = [];
  const end = folderChooser.observe(value => values.push(value), () => assert.fail("never noService"), () => assert.fail("never unknown again"));
  assert.equal(values.length, 0, "not at once");
  const next = async (within = 10_000) => {
    for (let waited = 0; waited < within; waited += 10) {
      if (values.length) return values.shift();
      await sleep(10);
    }
    return "nothing";
  };
  return { values, next, end };
}

test("folderChooser: none without a portal, none without a file chooser, one with it", options, async t => {
  const none = watch();
  t.after(none.end);
  assert.deepEqual(await none.next(), { isAvailable: false });
  portal = await startPortal("no-chooser");
  t.after(portal.stop);
  assert.equal(await none.next(500), "nothing", "the same answer is not told again");
  const without = watch();
  t.after(without.end);
  assert.deepEqual(await without.next(), { isAvailable: false });
  await portal.stop();
  portal = await startPortal();
  t.after(portal.stop);
  // The first watch hears of the portal's new owner and asks again.
  assert.deepEqual(await none.next(), { isAvailable: true });
  assert.deepEqual(await without.next(), { isAvailable: true });
});

test("folderChooser: asked again only for a new owner of the portal's name, and never to start one", options, async t => {
  portal = await startPortal();
  t.after(portal.stop);
  const watched = watch();
  assert.deepEqual(await watched.next(), { isAvailable: true });
  assert.equal(await portal.next("asked"), "version");
  await sleep(300);
  assert.equal(portal.events.filter(event => "asked" in event).length, 0, "no polling");
  await portal.say({ do: "chooser", on: false });
  await portal.say({ do: "release" });
  await sleep(300);
  assert.deepEqual(watched.values, [], "a portal that ends is left be");
  await portal.say({ do: "own" });
  assert.deepEqual(await watched.next(), { isAvailable: false });
  watched.end();
  await portal.say({ do: "release" });
  await portal.say({ do: "chooser", on: true });
  await portal.say({ do: "own" });
  assert.equal(await watched.next(500), "nothing", "nothing after the end");
});
