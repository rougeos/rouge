// The compositor's feed as the parts of the desktop get it, over a real socket: this file starts
// itself as the program, with the feed's end as its descriptor 3, and writes the lines in pieces.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { fileURLToPath } from "node:url";

if (process.argv[2] === "area") {
  globalThis.__kitShellFeed = 3;
  const { askForDesktopEdge, sayMotion, watchDesktopArea, watchLocked } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  let isAsked = false;
  say("locked at first", watchLocked((isLocked) => say("locked", isLocked)).now ?? null);
  watchDesktopArea((area) => {
    say("area", area ?? null);
    if (area !== undefined && !isAsked) {
      isAsked = true;
      sayMotion(true);
      askForDesktopEdge(392);
      askForDesktopEdge(undefined);
      sayMotion(false);
    }
  });
  // Before any line: nothing is known of the compositor, so nothing is said to it.
  sayMotion(true);
  askForDesktopEdge(392);
} else if (process.argv[2] === "pictures") {
  globalThis.__kitShellFeed = 3;
  const { sayOfApp, sayOfPictures, watchKeepsPictures } = await import("../src/index.ts");
  const count = Number(process.argv[3]);
  const say = () => {
    // The third is too long for a line of the compositor's by one byte, the fourth just fits.
    const long = (bytes) => "x".repeat(bytes - JSON.stringify({ restore: "pictures", id: "", on: true }).length);
    sayOfPictures(["org.example.Film", 'odd"\\é', long(513), long(512), ...Array.from({ length: count }, (_, i) => `org.example.App${i}`)], true);
    sayOfPictures(["org.example.Film"], false);
    sayOfApp("started", "org.example.Mail");
    process.stdout.write("SAID\n");
  };
  sayOfPictures(["org.example.Early"], true);
  if (watchKeepsPictures(say).now) say();
} else if (process.argv[2] === "awake") {
  globalThis.__kitShellFeed = 3;
  const { askToStayAwake, sayOfAwakeApp, watchAwake } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  let isAsked = false;
  say("at first", watchAwake((awake) => {
    say("awake", awake ?? null);
    if (awake?.apps.length && !isAsked) {
      isAsked = true;
      sayOfAwakeApp("stop", "org.example.Film");
      sayOfAwakeApp("allow", "org.example.Film");
      askToStayAwake(3600);
      askToStayAwake(0);
    }
  }).now ?? null);
  // Before any line: nothing is known of the compositor, so nothing is said to it.
  askToStayAwake(3600);
} else if (process.argv[2] === "program") {
  globalThis.__kitShellFeed = 3;
  const { askForLauncher, launcherOpening, watchCapsLock, watchFocus, watchLauncher, watchSystemKeys } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  watchFocus((app) => say("focus", app ?? null));
  watchCapsLock((isOn) => say("capsLock", isOn ?? null));
  watchSystemKeys((key, isRepeat) => say("key", key, isRepeat));
  let closings = 0;
  const { now, stop } = watchLauncher((event) => {
    say("launcher", event);
    if (event === "closed" && ++closings === 3) {
      stop();
      say("last", watchLauncher(() => {}).now);
      askForLauncher(launcherOpening());
    }
  });
  say("at first", now ?? null);
} else {
  /** What the program saw of `writes`, each written on its own, and what it said back. */
  const seen = async (writes, program = "program") => {
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), program], { stdio: ["ignore", "pipe", "inherit", "pipe"], timeout: 20_000 });
    const closed = once(child, "close");
    let out = "";
    let back = "";
    child.stdout.setEncoding("utf8").on("data", (chunk) => (out += chunk));
    child.stdio[3].setEncoding("utf8").on("data", (chunk) => (back += chunk));
    child.stdio[3].on("error", () => {}); // a program that ended early is said by its exit
    for (const text of writes) {
      child.stdio[3].write(text);
      await new Promise((done) => setTimeout(done, 20));
    }
    child.stdio[3].end();
    assert.deepEqual(await closed, [0, null], "the program ends by itself once the feed does");
    const saw = out.split("\n").filter((l) => l.startsWith("SAW ")).map((l) => JSON.parse(l.slice(4)));
    return { saw, back };
  };

  test("the state, the keys and the launcher's panel come in order; what is not known is skipped", async () => {
    const lines = [
      { feed: 1 },
      { focus: { app_id: "com.example.Notes", title: "Notes" }, capsLock: false, launcher: "closed", launcherOpenings: 0 },
      { key: "volumeUp", repeat: false },
      { launcher: "wanted" },
      { focus: { app_id: "com.example.Notes", title: "Notes" }, capsLock: false, launcher: "opened", launcherOpenings: 1 },
      { launcher: "sideways" },
      // The same state again, for something else that changed: nothing became of the panel.
      { focus: { app_id: "com.example.Notes", title: "Notes" }, capsLock: true, launcher: "opened", launcherOpenings: 1 },
      { key: "play", repeat: false },
      { key: "unheardOf", repeat: false },
      { key: "brightnessUp", repeat: false },
      { key: "brightnessDown", repeat: true },
      { key: "keyboardLightUp", repeat: false },
      { key: "keyboardLightDown", repeat: true },
      { focus: { app_id: "com.example.Notes", title: "Notes" }, capsLock: true, launcher: "closed", launcherOpenings: 1 },
      // It came and went between two lines.
      { focus: { app_id: "com.example.Notes", title: "Notes" }, capsLock: true, launcher: "closed", launcherOpenings: 2 },
      { focus: { app_id: "com.example.Notes", title: "Notes" }, capsLock: true, launcher: "opened", launcherOpenings: 3 },
    ].map((l) => `${JSON.stringify(l)}\n`).join("");
    const { saw, back } = await seen([lines.slice(0, 40), lines.slice(40, 131), "", lines.slice(131)]);
    assert.equal(back, '{"launcher":"open","opening":2}\n', "the panel is asked for by the number of its opening until then");
    assert.deepEqual(saw, [
      ["at first", null],
      ["focus", { appId: "com.example.Notes", title: "Notes" }],
      ["capsLock", false],
      ["launcher", "closed"],
      ["key", "volumeUp", false],
      ["launcher", "wanted"],
      ["launcher", "opened"],
      ["capsLock", true],
      ["key", "play", false],
      ["key", "brightnessUp", false],
      ["key", "brightnessDown", true],
      ["key", "keyboardLightUp", false],
      ["key", "keyboardLightDown", true],
      ["launcher", "closed"],
      ["launcher", "opened"],
      ["launcher", "closed"],
      ["last", "closed"],
      // The feed's end: nothing is known any more.
      ["focus", null],
      ["capsLock", null],
    ]);
  });

  const keeps = '{"feed":1}\n{"focus":null,"restore":{"on":true,"start":[],"offer":[],"pictures":true}}\n';

  test("which apps may be pictured is told to a compositor that says it keeps pictures, and to no other (T426)", async () => {
    const without = await seen([keeps.replace(',"pictures":true', "")], "pictures");
    assert.equal(without.back, "");
    // Said once, however often the compositor says that it does.
    const { back } = await seen([keeps, keeps.split("\n")[1] + "\n"], "pictures");
    const lines = back.split("\n").slice(0, -1);
    assert.deepEqual(lines.map((line) => Buffer.byteLength(line) > 512), lines.map(() => false));
    const said = lines.map((line) => JSON.parse(line));
    assert.deepEqual(said.map(({ restore, id, on }) => [restore, id.slice(0, 20), on]), [
      ["pictures", "org.example.Film", true], ["pictures", 'odd"\\é', true], ["pictures", "x".repeat(20), true],
      ["pictures", "org.example.Film", false], ["started", "org.example.Mail", undefined],
    ]);
  });

  test("all of them reach a compositor that reads nothing for a while, whole and in order (T426)", async () => {
    const count = 20_000;
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), "pictures", String(count)], { stdio: ["ignore", "pipe", "inherit", "pipe"], timeout: 20_000 });
    const closed = once(child, "close");
    const feed = child.stdio[3];
    feed.write(keeps);
    // It has said all that it had to say, and its socket has been full since.
    await once(child.stdout, "data");
    await new Promise((done) => setTimeout(done, 300));
    let back = "";
    let isAll;
    const all = new Promise((done) => (isAll = done));
    feed.setEncoding("utf8").on("data", (chunk) => {
      back += chunk;
      if (back.endsWith('"on":false}\n')) isAll();
    });
    await all;
    feed.end();
    assert.deepEqual(await closed, [0, null]);
    const ids = back.split("\n").slice(0, -1).map((line) => JSON.parse(line)).filter(({ restore }) => restore === "pictures").map(({ id }) => id);
    assert.equal(ids.length, count + 4);
    assert.deepEqual(ids.slice(3, -1), Array.from({ length: count }, (_, i) => `org.example.App${i}`));
    assert.equal(ids.at(-1), "org.example.Film", "what was said last comes last");
  });

  test("what keeps the screen on is told as the compositor says it, and only a compositor that says it is told anything (T868)", async () => {
    const without = await seen(['{"feed":1}\n{"focus":null}\n'], "awake");
    assert.deepEqual(without, { saw: [["at first", null]], back: "" });
    const lines = [
      { feed: 1 },
      { focus: null, awake: [] },
      { focus: null, awake: [{ id: "org.example.Film", stopped: false }], awakeUntil: 1767040860000 },
      // The same again, for something else that changed: said once.
      { focus: null, capsLock: true, awake: [{ id: "org.example.Film", stopped: false }], awakeUntil: 1767040860000 },
      { focus: null, awake: [{ id: "org.example.Film", stopped: true }] },
    ].map((l) => `${JSON.stringify(l)}\n`);
    const { saw, back } = await seen(lines, "awake");
    const film = (isStopped) => [{ id: "org.example.Film", isStopped }];
    assert.deepEqual(saw, [
      ["at first", null],
      ["awake", { apps: [] }],
      ["awake", { apps: film(false), until: 1767040860000 }],
      ["awake", { apps: film(true) }],
      ["awake", null],
    ]);
    assert.equal(back, '{"awake":"stop","id":"org.example.Film"}\n{"awake":"allow","id":"org.example.Film"}\n{"awake":"hold","seconds":3600}\n{"awake":"hold","seconds":0}\n');
  });

  test("a feed of another version is not read", async () => {
    assert.deepEqual(await seen(['{"feed":2}\n{"launcher":"opened"}\n']), { saw: [["at first", null]], back: "" });
  });

  test("the desktop's edge is told as the compositor says it, and only a compositor that says it is told anything (T1732)", async () => {
    const without = await seen(['{"feed":1}\n{"focus":null,"capsLock":false}\n'], "area");
    assert.deepEqual(without, { saw: [["locked at first", null], ["locked", false]], back: "" });
    const lines = [
      { feed: 1 },
      { focus: null, area: { end: 0, backs: 0 }, locked: true },
      // The same again, for something else that changed: said once.
      { capsLock: true, area: { end: 0, backs: 0 } },
      { focus: null, area: { end: 392, backs: 0 }, locked: false },
      { area: { end: 0, backs: 1, why: "press" } },
    ].map((l) => `${JSON.stringify(l)}\n`);
    const { saw, back } = await seen(lines, "area");
    const areas = saw.filter(([what]) => what === "area");
    assert.deepEqual(areas.map(([, area]) => area && [area.end, area.backs, area.why ?? null]), [[0, 0, null], [392, 0, null], [0, 1, "press"], null]);
    // The lock is told before the edge of the same line.
    assert.deepEqual(saw.slice(0, 5).map(([what, value]) => what === "area" ? [what] : [what, value]),
      [["locked at first", null], ["locked", true], ["area"], ["locked", false], ["area"]]);
    assert.equal(back, '{"motion":"reduced"}\n{"area":"in","end":392}\n{"area":"back"}\n{"motion":"full"}\n');
  });
}
