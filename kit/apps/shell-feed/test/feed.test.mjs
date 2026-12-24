// The compositor's feed as the parts of the desktop get it, over a real socket: this file starts
// itself as the program, with the feed's end as its descriptor 3, and writes the lines in pieces.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { fileURLToPath } from "node:url";

if (process.argv[2] === "apps") {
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
      ["launcher", "closed"],
      ["launcher", "opened"],
      ["launcher", "closed"],
      ["last", "closed"],
      // The feed's end: nothing is known any more.
      ["focus", null],
      ["capsLock", null],
    ]);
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
        apps: [{ id: "com.example.Mail", windows: 0, answers: false, opening: { since: 12, late: true } }],
        programs: [{ program: 7, ...claims, windows: 2, answers: false }],
      },
    ];
    const { saw, back } = await seen(lines.map((l) => `${JSON.stringify(l)}\n`), "apps");
    assert.deepEqual(saw, [
      [{ id: "com.example.Notes", windows: 1, answers: true }, [], { id: "com.example.Notes" }],
      [
        { id: "com.example.Mail", windows: 0, answers: false, opening: { since: 12, isLate: true } },
        [{ program: 7, claimed: { appId: "com.example.Notes", title: "Notes" }, windows: 2, answers: false }],
        { program: 7 },
      ],
      undefined,
    ].map((told) => (told === undefined ? null : { apps: [told[0]], programs: told[1], focus: told[2] })));
    assert.equal(back, '{"apps":"ask"}\n{"apps":"ask","id":"com.example.Notes"}\n{"apps":"end","program":7}\n');
  });

  test("a feed of another version is not read", async () => {
    assert.deepEqual(await seen(['{"feed":2}\n{"launcher":"opened"}\n']), { saw: [["at first", null]], back: "" });
  });
}
