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
} else if (process.argv[2] === "lock") {
  globalThis.__kitShellFeed = 3;
  const { askForLock, watchCanLock } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  // Before any line: nothing is ordered.
  say("sent", askForLock());
  say("at first", watchCanLock((canLock) => {
    say("canLock", canLock);
    say("sent", askForLock());
  }).now ?? null);
} else if (process.argv[2] === "behind") {
  globalThis.__kitShellFeed = 3;
  const { watchBehind } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  say("at first", watchBehind((isBehind) => say(isBehind)).now ?? null);
} else if (process.argv[2] === "levels") {
  globalThis.__kitShellFeed = 3;
  const { sayLevel, watchSystemKeys } = await import("../src/index.ts");
  const levels = {
    volumeUp: { kind: "volume", level: 1.5, isMuted: false },
    mute: { kind: "volume", level: 0.4375, isMuted: true },
    brightnessDown: { kind: "brightness", level: 0.00004, isMuted: false },
    brightnessUp: { kind: "brightness", level: 0 / 0, isMuted: false },
  };
  // Before any line: nothing is said.
  sayLevel(levels.mute);
  watchSystemKeys((key) => sayLevel(levels[key]));
} else if (process.argv[2] === "desktops") {
  globalThis.__kitShellFeed = 3;
  const { askForDesktop, watchDesktops } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  say("at first", watchDesktops((row) => {
    say(row ?? null);
    if (row?.all.length === 2) {
      askForDesktop(row.all[0]);
    }
  }).now ?? null);
  // Before any line: nothing is said.
  askForDesktop(1);
} else if (process.argv[2] === "typing") {
  globalThis.__kitShellFeed = 3;
  const { askForTyping, watchTyping } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  say("at first", watchTyping((typing) => {
    say(typing ?? null);
    if (typing?.on === 0) {
      typing.methods.toReversed().forEach(askForTyping);
    }
  }).now ?? null);
  // Before any line: nothing is said.
  askForTyping({ typing: "korean" });
} else if (process.argv[2] === "memory") {
  globalThis.__kitShellFeed = 3;
  const { onMemoryOrderRefused, orderOfMemory, sayMemoryDrawn, watchPausedMemory } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  // Before any line: nothing is paused, so nothing is ordered.
  say("sent", orderOfMemory("goOn"));
  onMemoryOrderRefused(() => say("refused"));
  say("at first", watchPausedMemory((paused) => {
    say(paused ?? null);
    if (paused?.number !== undefined) {
      sayMemoryDrawn(paused.number);
    } else if (paused?.units.length === 2) {
      orderOfMemory({ end: ["1", "3"] });
    } else if (paused?.units.length === 3) {
      // More than a line has room for.
      orderOfMemory({ end: Array.from({ length: 200 }, (_, i) => String(10_000 + i)) });
    } else if (paused) {
      orderOfMemory("goOn");
    }
  }).now ?? null);
} else if (process.argv[2] === "words") {
  globalThis.__kitShellFeed = 3;
  const { chooseWord, sayWordsDrawn, watchWords } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  say("at first", watchWords((words) => {
    say(words ?? null);
    if (words) {
      sayWordsDrawn(words.number);
      chooseWord(words.number, 1);
    }
  }).now ?? null);
  // With no words there is nothing to say.
  sayWordsDrawn(1);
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
} else if (process.argv[2] === "game") {
  globalThis.__kitShellFeed = 3;
  const { sayOfGameMode, watchGameMode } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  say("at first", watchGameMode((game) => {
    say(game ?? null);
    if (game?.isOn) {
      sayOfGameMode("stop", game.id);
      sayOfGameMode("allow", game.id);
    }
  }).now ?? null);
  // Before any line: nothing is said.
  sayOfGameMode("stop", "org.example.Chess");
} else if (process.argv[2] === "launcher") {
  globalThis.__kitShellFeed = 3;
  const { openLauncher, watchCapsLock } = await import("../src/index.ts");
  // Before any line: nothing is said.
  openLauncher();
  watchCapsLock((isOn) => {
    process.stdout.write(`SAW ${JSON.stringify(isOn ?? null)}\n`);
    openLauncher();
  });
} else if (process.argv[2] === "launcherView") {
  globalThis.__kitShellFeed = 3;
  const { goToLauncherView, sayLauncherDrawn, watchLauncher, watchLauncherView } = await import("../src/index.ts");
  // Before any line: nothing is said.
  goToLauncherView("shortcuts");
  const say = (what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  watchLauncher(say);
  watchLauncherView(({ view, number }) => {
    say(view);
    if (view === "shortcuts") goToLauncherView("apps");
    else sayLauncherDrawn(number);
  });
} else if (process.argv[2] === "reopen") {
  globalThis.__kitShellFeed = 3;
  const { sayReopenAfterEnd, sayReopenSetting, watchCapsLock, watchReopening } = await import("../src/index.ts");
  watchCapsLock((isOn) => {
    // Before the compositor has said anything of apps that come back: nothing is said.
    if (isOn === false) sayReopenSetting(false), sayReopenAfterEnd(false);
  });
  watchReopening((isOn) => {
    process.stdout.write(`SAW ${JSON.stringify(isOn)}\n`);
    if (isOn) {
      sayReopenSetting(false);
      sayReopenAfterEnd(true);
    }
  });
} else if (process.argv[2] === "apps") {
  globalThis.__kitShellFeed = 3;
  const { askApps, endProgram, watchApps } = await import("../src/index.ts");
  watchApps((told) => {
    process.stdout.write(`SAW ${JSON.stringify(told ?? null)}\n`);
    if (told?.programs.length === 1) {
      askApps();
      askApps("com.example.Notes");
      endProgram(told.programs[0].program);
    }
  });
} else if (process.argv[2] === "quit") {
  globalThis.__kitShellFeed = 3;
  const { quitApps, watchApps, watchQuit } = await import("../src/index.ts");
  watchQuit((said) => process.stdout.write(`SAW ${JSON.stringify(said)}\n`));
  let isAsked = false;
  watchApps(() => {
    if (!isAsked) {
      isAsked = true;
      const sent = (ids) => process.stdout.write(`SAW ${JSON.stringify(quitApps("disk", ids))}\n`);
      sent(Array.from({ length: 40 }, (_, i) => `org.example.App${100 + i}`));
      sent(["a".repeat(255), "b".repeat(255)]);
      sent(Array.from({ length: 70 }, () => "a"));
      quitApps("dock", []);
    }
  });
} else if (process.argv[2] === "windows") {
  globalThis.__kitShellFeed = 3;
  const { bringWindow, moveWindow, showDock, watchWindows } = await import("../src/index.ts");
  // Before any line: nothing is said.
  bringWindow(1);
  moveWindow(1);
  showDock();
  watchWindows((windows) => {
    process.stdout.write(`SAW ${JSON.stringify(windows ?? null)}\n`);
    if (windows?.length === 2) {
      // No number of a window's: the compositor would hear nothing more.
      [Number.NaN, Infinity, 1.5, -1, 2 ** 60].forEach((n) => (bringWindow(n), moveWindow(n)));
      bringWindow(windows[1].window);
      moveWindow(windows[0].window);
      showDock();
    }
  });
} else if (process.argv[2] === "leaves") {
  globalThis.__kitShellFeed = 3;
  const { orderEnd, sayJoins, sayLeaves, watchJoin, watchLeave } = await import("../src/index.ts");
  watchLeave((order, number) => {
    process.stdout.write(`SAW ${JSON.stringify([order, number])}\n`);
    if (order === "restart") {
      orderEnd("begins", number);
      orderEnd("begins");
      sayLeaves("work", number);
    }
  });
  watchJoin(({ savedId, number, isLate }) => {
    process.stdout.write(`SAW ${JSON.stringify([savedId, number, isLate()])}\n`);
    sayJoins("failed", number);
  });
} else if (process.argv[2] === "program") {
  globalThis.__kitShellFeed = 3;
  const { askForLauncher, launcherOpening, watchCapsLock, watchFocus, watchLauncher, watchSystemKeys, watchWaitingKey } = await import("../src/index.ts");
  const say = (...what) => process.stdout.write(`SAW ${JSON.stringify(what)}\n`);
  watchFocus((app) => say("focus", app ?? null));
  watchCapsLock((isOn) => say("capsLock", isOn ?? null));
  watchSystemKeys((key, isRepeat) => say("key", key, isRepeat));
  watchWaitingKey((place) => say("waiting", place));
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
  /** All that the last program logged. */
  let logged = "";
  /** What the program saw of `writes`, each written on its own, and what it said back. */
  const seen = async (writes, program = "program") => {
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), program], { stdio: ["ignore", "pipe", "pipe", "pipe"], timeout: 20_000 });
    const closed = once(child, "close");
    let out = "";
    logged = "";
    child.stderr.setEncoding("utf8").on("data", (chunk) => (logged += chunk));
    let back = "";
    child.stdout.setEncoding("utf8").on("data", (chunk) => (out += chunk));
    child.stdio[3].setEncoding("utf8").on("data", (chunk) => (back += chunk));
    child.stdio[3].on("error", () => {}); // a program that ended early is said by its exit
    for (const text of writes) {
      child.stdio[3].write(text);
      await new Promise((done) => setTimeout(done, 20));
    }
    child.stdio[3].end();
    assert.deepEqual(await closed, [0, null], `the program ends by itself once the feed does: ${logged}`);
    const saw = out.split("\n").filter((l) => l.startsWith("SAW ")).map((l) => JSON.parse(l.slice(4)));
    logged += out.split("\n").filter((l) => !l.startsWith("SAW ")).join("\n");
    return { saw, back };
  };

  test("what is started at the locked screen comes with its number, which goes back with each word of it", async () => {
    // By the clock that the compositor and this machine's programs share.
    const now = Number(process.hrtime.bigint() / 1_000_000n);
    const [by, before] = [now + 60_000, now - 1];
    const lines = [
      { feed: 1 },
      { focus: null, canEnd: true },
      { leave: "restart", n: 7, by },
      { leave: "back", n: 7 },
      { leave: "signOut", n: 8, by },
      { leave: "sleep", by },
      { join: "a1", n: 9, by },
      { join: "b2", by },
      { join: 7, n: 10, by },
      // Too late, or with no time: none of them is begun.
      { leave: "sleep", n: 11, by: before },
      { leave: "restart", n: 12 },
      { join: "c3", n: 13, by: before },
    ].map((l) => `${JSON.stringify(l)}\n`);
    const { saw, back } = await seen(lines, "leaves");
    assert.deepEqual(saw, [["restart", 7], ["back", 7], ["a1", 9, false], ["c3", 13, true]]);
    assert.deepEqual(back.trimEnd().split("\n").map((l) => JSON.parse(l)), [
      { end: "begins", n: 7 }, { end: "begins" }, { leaves: "work", n: 7 }, { joins: "failed", n: 9 },
      { leaves: "failed", n: 11 }, { leaves: "failed", n: 12 }, { joins: "failed", n: 13 },
    ]);
  });

  test("the state, the keys and the launcher's panel come in order; what is not known is skipped", async () => {
    const lines = [
      { feed: 1 },
      { focus: { app_id: "com.example.Notes", title: "Notes" }, capsLock: false, launcher: "closed", launcherOpenings: 0 },
      { key: "volumeUp", repeat: false },
      { launcher: "wanted" },
      { waiting: "banner" },
      { waiting: "banner" },
      { waiting: "elsewhere" },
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
      ["waiting", "banner"],
      ["waiting", "banner"],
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

  test("the game with game mode is told as the compositor says it, and it is turned off and on by its app's id (T1961)", async () => {
    const chess = (on, stopped) => ({ focus: null, awake: [], game: { id: "org.example.Chess", on, stopped } });
    const lines = [{ feed: 1 }, { focus: null, awake: [] }, chess(true, false), { ...chess(true, false), capsLock: true }, chess(false, true), { focus: null, awake: [] }].map((l) => `${JSON.stringify(l)}\n`);
    const { saw, back } = await seen(lines, "game");
    const id = "org.example.Chess";
    assert.deepEqual(saw, [["at first", null], [{ id, isOn: true, isStopped: false }], [{ id, isOn: false, isStopped: true }], [null]]);
    assert.equal(back, `{"game":"stop","id":"${id}"}\n{"game":"allow","id":"${id}"}\n`);
  });

  test("the screen is ordered locked only while the compositor says it can be (T2200)", async () => {
    const lines = [{ feed: 1 }, { focus: null }, { focus: null, canLock: true }, { focus: null, canLock: false }].map((l) => `${JSON.stringify(l)}\n`);
    const { saw, back } = await seen(lines, "lock");
    assert.deepEqual(saw, [["sent", false], ["at first", null], ["canLock", false], ["sent", false], ["canLock", true], ["sent", true], ["canLock", false], ["sent", false]]);
    assert.equal(back, '{"lock":"now"}\n');
  });

  test("what a key made of a level is said only while the compositor asks for it, which is behind the lock (T2219)", async () => {
    const key = (name) => ({ key: name, repeat: false });
    const lines = [{ feed: 1 }, { focus: null }, key("mute"), { focus: null, levels: true }, key("volumeUp"), key("brightnessUp"), key("mute"), key("brightnessDown"), { focus: null }, key("mute")];
    const { back } = await seen(lines.map((l) => `${JSON.stringify(l)}\n`), "levels");
    // (Amplified above full is said as full, and what is no number is not said.)
    assert.equal(back, '{"level":"volume","at":10000,"muted":false}\n{"level":"volume","at":4375,"muted":true}\n{"level":"brightness","at":0,"muted":false}\n');
  });

  test("the launcher is opened for a press only where the compositor says that it takes the word (T780)", async () => {
    const lines = (more) => [false, true].map((capsLock) => ({ focus: null, launcher: "closed", launcherOpenings: 0, ...more, capsLock })).map((l) => `${JSON.stringify(l)}\n`);
    const back = async (more) => (await seen(['{"feed":1}\n', ...lines(more)], "launcher")).back;
    assert.equal(await back({}), "");
    // (The first change comes as the first line is read, before the word is known.)
    assert.equal(await back({ launcherOnPress: true }), '{"launcher":"open"}\n');
  });

  test("what the launcher is to show comes before it is there, and the program can ask for the other (T741)", async () => {
    const line = (launcher, launcherView, launcherViews) => `${JSON.stringify({ focus: null, launcher, launcherOpenings: 0, launcherView, launcherViews })}\n`;
    const { saw, back } = await seen(
      ['{"feed":1}\n', line("closed", "apps", 0), line("closed", "shortcuts", 1), line("opened", "shortcuts", 1), line("closed", "apps", 2), line("opened", "shortcuts", 3), line("opened", "else", 4)],
      "launcherView",
    );
    assert.deepEqual(saw, ["apps", "closed", "shortcuts", "opened", "apps", "closed", "shortcuts", "opened"]);
    const [turns, drawn] = ['{"launcher":"open","view":"apps"}\n', (n) => `{"launcher":"drawn","n":${n}}\n`];
    assert.equal(back, drawn(0) + turns + drawn(2) + turns);
  });

  test("the setting of opening apps again, and the word for one end, are lines of their own (T1806)", async () => {
    const { saw, back } = await seen([`{"feed":1}\n`, `{"focus":null,"capsLock":false}\n`, `{"focus":null,"restore":{"on":true,"start":[],"offer":[]}}\n`], "reopen");
    assert.deepEqual(saw, [true]);
    assert.equal(back, '{"restore":"setting","on":false}\n{"restore":"end","on":true}\n');
  });

  test("how each app is comes whole at each change, and the program can ask and end (T662)", async () => {
    const claims = { app_id: "com.example.Notes", title: "Notes" };
    const lines = [
      { feed: 1 },
      { focus: null },
      { focus: { ...claims, id: "com.example.Notes" }, apps: [{ id: "com.example.Notes", windows: 1, answers: true }, null, { id: 3 }], programs: [] },
      // Only what is not about the apps changed: nothing is said.
      { focus: { ...claims, title: "Other", id: "com.example.Notes" }, apps: [{ id: "com.example.Notes", windows: 1, answers: true }, null, { id: 3 }], programs: [] },
      {
        focus: { ...claims, program: 7 },
        apps: [{ id: "com.example.Mail", windows: 0, answers: false, opening: { since: 12, late: true }, waiting: 14 }],
        programs: [{ program: 7, ...claims, windows: 2, answers: false, unit: "com.example.Term" }],
        closed: ["com.example.Notes", 3],
      },
    ];
    const { saw, back } = await seen(lines.map((l) => `${JSON.stringify(l)}\n`), "apps");
    assert.deepEqual(saw, [
      [{ id: "com.example.Notes", windows: 1, answers: true }, [], { id: "com.example.Notes" }],
      [
        { id: "com.example.Mail", windows: 0, answers: false, opening: { since: 12, isLate: true }, waitingSince: 14 },
        [{ program: 7, claimed: { appId: "com.example.Notes", title: "Notes" }, windows: 2, answers: false, unit: "com.example.Term" }],
        { program: 7 },
        ["com.example.Notes"],
      ],
      undefined,
    ].map((told) => (told === undefined ? null : { apps: [told[0]], programs: told[1], focus: told[2], ...(told[3] && { closed: told[3] }) })));
    assert.equal(back, '{"apps":"ask"}\n{"apps":"ask","id":"com.example.Notes"}\n{"apps":"end","program":7}\n');
  });

  test("an order to quit more apps than one line holds is cut, and says which are in it (T111)", async () => {
    const lines = [{ feed: 1 }, { focus: null, apps: [], programs: [] }, { quit: "refused", by: "disk" }, { quit: "kept", by: "disk", id: "org.example.Draw" }];
    const { saw, back } = await seen(lines.map((l) => `${JSON.stringify(l)}\n`), "quit");
    const [order, long, short, takenBack] = back.trimEnd().split("\n");
    assert.equal(JSON.parse(long).ids.length, 1, "one id of 255 characters fits, the second is left out");
    assert.equal(JSON.parse(short).ids.length, 64);
    assert.deepEqual(saw.slice(3), [{ word: "refused", by: "disk" }, { word: "kept", by: "disk", appId: "org.example.Draw" }]);
    assert.ok(Buffer.byteLength(order) <= 512 && Buffer.byteLength(order) > 512 - 24, `${Buffer.byteLength(order)} bytes`);
    assert.deepEqual(JSON.parse(order).ids, saw[0]);
    assert.equal(saw[0][0], "org.example.App100");
    assert.equal(takenBack, '{"apps":"quit","by":"dock","ids":[]}');
  });

  test("the person's windows come at each change, one is brought by its number, and no title is logged (T2390)", async () => {
    const mail = { window: 4, id: "com.example.Mail", title: "A private title", minimized: true, picture: [48, 30] };
    const loose = { window: 9, program: 3, title: "Another private title", front: true, fullscreen: true, moving: true, coming: 1, picture: [0, "30"] };
    const lines = [
      { feed: 1 },
      { focus: null, windows: [] },
      { focus: null, windows: [loose, mail, null, { window: 5, title: "Of nobody" }, { id: "com.example.Mail" }] },
      // Only something else changed: nothing is said.
      { focus: null, capsLock: true, windows: [loose, mail, null, { window: 5, title: "Of nobody" }, { id: "com.example.Mail" }] },
      // The screen is locked, and open again.
      { focus: null },
      { focus: null, windows: [mail] },
    ].map((l) => `${JSON.stringify(l)}\n`);
    // A line cut short, as by a fault: it is said that there was one, and nothing of what was in it.
    const { saw, back } = await seen([...lines, `${lines[2].slice(0, -20)}\n`, "x".repeat(1_100_000)], "windows");
    const told = [{ window: 9, app: { program: 3 }, title: "Another private title", isInFront: true, isMinimized: false, isFullscreen: true, isMoving: true, isComing: false }, { window: 4, app: { id: "com.example.Mail" }, title: "A private title", isInFront: false, isMinimized: true, isFullscreen: false, isMoving: false, isComing: false, picture: [48, 30] }];
    assert.deepEqual(saw, [[], told, null, [told[1]], null]);
    assert.equal(back, '{"bring":4}\n{"move":9}\n{"dock":"look"}\n');
    assert.match(logged, /not JSON.*\n[^]*no line end/);
    assert.doesNotMatch(logged, /private/);
  });

  test("64 windows of 64 programs and 128 apps, with the longest titles and names, are one line that is read (T2390, T109)", async () => {
    const each = (of) => Array.from({ length: 64 }, (_, i) => of(i));
    const windows = each((i) => ({ window: i, program: i, title: "\u{1d54f}".repeat(128) }));
    const programs = each((i) => ({ program: i, app_id: "a".repeat(255), title: "\u{1d54f}".repeat(512), windows: 1, answers: true }));
    const apps = Array.from({ length: 128 }, (_, i) => ({ id: `${"a".repeat(251)}.${100 + i}`, windows: 1, answers: true }));
    const { saw } = await seen([`{"feed":1}\n${JSON.stringify({ focus: null, apps, programs, windows })}\n`], "windows");
    assert.equal(saw[0]?.length, 64);
  });

  test("a feed of another version is not read", async () => {
    assert.deepEqual(await seen(['{"feed":2}\n{"launcher":"opened"}\n']), { saw: [["at first", null]], back: "" });
  });

  test("the bar's desktops are told as the compositor says them, and one is asked for by its number (T629)", async () => {
    const lines = [
      { feed: 1 },
      { focus: null, area: { end: 0, backs: 0 }, desktops: { all: [1], inSight: 1 } },
      { focus: null, capsLock: true, area: { end: 0, backs: 0 }, desktops: { all: [1], inSight: 1 } },
      { focus: null, area: { end: 0, backs: 0 }, desktops: { all: [1, 7], inSight: 7 } },
      { focus: null, area: { end: 0, backs: 0 }, desktops: { all: [1, 7], inSight: 9 } },
    ].map((l) => `${JSON.stringify(l)}\n`);
    assert.deepEqual(await seen(lines, "desktops"), {
      // (One that is not understood shows none, as does the feed's end.)
      saw: [["at first", null], [{ all: [1], inSight: 1 }], [{ all: [1, 7], inSight: 7 }], [null]],
      back: '{"desktop":1}\n',
    });
    assert.deepEqual(await seen(['{"feed":1}\n{"focus":null}\n'], "desktops"), { saw: [["at first", null]], back: "" }, "a compositor that has one is asked for none");
  });

  test("the ways of typing are told as the compositor says them, and one is asked for as it was named (T1922)", async () => {
    const methods = [{ layout: "us", name: "English (US)" }, { typing: "korean" }, { layout: "ch", variant: "fr", name: "French (Switzerland)" }];
    const line = (typing) => `${JSON.stringify({ focus: null, area: { end: 0, backs: 0 }, desktops: { all: [1], inSight: 1 }, ...(typing && { typing }) })}\n`;
    const lines = ['{"feed":1}\n', line(), line({ methods, on: 0, plain: null }), line({ methods, on: 1, plain: "app" }), line({ methods, on: 1, plain: "later" }), line({ methods, on: 3, plain: null }), line({ methods: [{ ...methods[2], variant: 1 }], on: 0, plain: null }), line({ methods, on: 1, plain: "field" }), line()];
    assert.deepEqual(await seen(lines, "typing"), {
      // (A reason not known is none, and one that is not understood shows no item.)
      saw: [["at first", null], [{ methods, on: 0 }], [{ methods, on: 1, plain: "app" }], [{ methods, on: 1 }], [null], [{ methods, on: 1, plain: "field" }], [null]],
      back: '{"method":{"layout":"ch","variant":"fr"}}\n{"method":{"typing":"korean"}}\n{"method":{"layout":"us"}}\n',
    });
  });

  test("the words of a typing method are told as they change, and one is asked for by its place in them (T1922)", async () => {
    const line = (words) => `${JSON.stringify({ focus: null, words })}\n`;
    const page = { n: 1, rows: ["ni", "in"], marked: 0, before: false, after: true };
    const lines = ['{"feed":1}\n', line(null), line(page), line(page), line({ ...page, n: 2, rows: ["ni"], marked: null, after: false, text: "ni" }), line({ n: 3, rows: "ni" }), line({ ...page, n: 4 }), line(null)];
    const first = { number: 1, rows: ["ni", "in"], marked: 0, hasBefore: false, hasAfter: true };
    const { saw, back } = await seen(lines, "words");
    // (One that is not understood is none.)
    assert.deepEqual(saw, [["at first", null], [first], [{ number: 2, rows: ["ni"], hasBefore: false, hasAfter: false, text: "ni" }], [null], [{ ...first, number: 4 }], [null]]);
    assert.equal(back, [1, 2, 4].map((n) => `{"words":"drawn","n":${n}}\n{"words":"choose","n":${n},"at":1}\n`).join(""));
  });

  test("what is paused when memory runs out is told whole, nothing of it behind the lock, and an order goes back only while something is paused (T2487)", async () => {
    const draw = { id: "1", app: "org.example.Draw", name: "app-org.example.Draw-1.scope", kind: "app", windows: 2, bytes: 5000 };
    const box = { id: "3", app: null, name: "libpod-1.scope", kind: "container", windows: 0, bytes: 3000 };
    const line = (memory) => `${JSON.stringify({ focus: null, ...(memory && { memory }) })}\n`;
    const lines = ['{"feed":1}\n', line(), line({ enough: true, others: 700, units: [draw, box, { id: 7 }] }), '{"memory":"refused"}\n', line({ locked: true }), line({ enough: false, units: [{ ...draw, ending: true }] }), line()];
    const [drawn, boxed] = [
      { id: "1", app: "org.example.Draw", name: draw.name, isContainer: false, windowCount: 2, bytes: 5000, isEnding: false },
      { id: "3", name: box.name, isContainer: true, windowCount: 0, bytes: 3000, isEnding: false },
    ];
    assert.deepEqual(await seen(lines, "memory"), {
      saw: [["sent", false], ["at first", null], [{ units: [drawn, boxed], otherBytes: 700, isEnough: true }], ["refused"], [null], [{ units: [{ ...drawn, isEnding: true }], otherBytes: 0, isEnough: false }], [null]],
      back: '{"memory":"end","ids":["1","3"]}\n{"memory":"goOn"}\n',
    });
  });

  test("a state with a number is told again where only that changed, and its picture is said by it (T2487)", async () => {
    const line = (n) => `${JSON.stringify({ focus: null, memory: { n, enough: true, units: [] } })}\n`;
    const of = (number) => [{ units: [], otherBytes: 0, isEnough: true, number }];
    assert.deepEqual(await seen(['{"feed":1}\n', line(7), line(7), line(8)], "memory"), {
      saw: [["sent", false], ["at first", null], of(7), of(8), [null]],
      back: '{"memory":"drawn","n":7}\n{"memory":"drawn","n":8}\n',
    });
  });

  test("an order to end more units than one line has room for names the first ones, in a line that the compositor takes (T2487)", async () => {
    const units = [1, 2, 3].map((n) => ({ id: String(n), app: null, name: `${n}.scope`, kind: "scope", windows: 0, bytes: 1 }));
    const { back } = await seen(['{"feed":1}\n', `${JSON.stringify({ focus: null, memory: { enough: true, units } })}\n`], "memory");
    const { ids } = JSON.parse(back);
    assert.ok(back.length - 1 <= 512 && back.length - 1 > 500, `${back.length - 1} bytes`);
    assert.deepEqual(ids, Array.from(ids, (_, i) => String(10_000 + i)));
  });

  test("another session in front is told, and its end, once each (T2489)", async () => {
    const lines = [{ feed: 1 }, { focus: null, capsLock: false }, { focus: null, behind: true }, { focus: null, behind: true, levels: true }, { focus: null, levels: true }];
    const { saw } = await seen(lines.map((l) => `${JSON.stringify(l)}\n`), "behind");
    assert.deepEqual(saw, [["at first", null], [false], [true], [false]]);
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
