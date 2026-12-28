// The compositor's line as this program reads and answers it, over a real socket: this file starts itself
// as the program, with the line's end as its descriptor 3.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

if (process.argv[2] === "program") {
  globalThis.__kitShellLock = 3;
  const { askForCheck, askForPerson, sayDrawn, watchLock } = await import("../src/lockLine.ts");
  const heard = state => {
    process.stdout.write(`SAW ${JSON.stringify(state)}\n`);
    sayDrawn(state.number);
    if (state.typed === 2) {
      askForCheck();
    }
    if (state.typed === 3) {
      askForPerson("tom");
    }
  };
  process.stdout.write(`NOW ${JSON.stringify(watchLock(heard).now ?? null)}\n`);
} else {
  const STATE = { n: 1, stage: "locked", rests: false, screens: ["eDP-1", "DP-2"], typed: 0, caps: false, layout: "English (US)", check: "ready", until: null };

  /** What the program says on its output and on the line for these pieces of text, each written by itself. */
  const run = async (pieces) => {
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), "program"], { stdio: ["ignore", "pipe", "pipe", "pipe"] });
    let out = "", logged = "", said = "";
    child.stdout.on("data", d => { out += d; });
    child.stderr.on("data", d => { logged += d; });
    child.stdio[3].on("data", d => { said += d; });
    child.stdio[3].on("error", () => {});
    await new Promise(done => child.stdout.once("data", done));
    for (const piece of pieces) {
      child.stdio[3].write(piece);
      await new Promise(done => setTimeout(done, 30));
    }
    await new Promise(done => setTimeout(done, 200));
    child.kill();
    const lines = out.split("\n");
    return { saw: lines.filter(l => l.startsWith("SAW ")).map(l => JSON.parse(l.slice(4))), first: lines[0], said, log: logged.split("\n").filter(l => l !== "") };
  };
  const line = o => `${JSON.stringify(o)}\n`;

  test("each state is told once and can be answered, however its text is cut", async () => {
    const text = line({ lock: 1 }) + line(STATE) + line({ ...STATE, n: 2, typed: 2, caps: true, check: "wait", until: 90 });
    const { first, saw, said } = await run([text.slice(0, 5), text.slice(5, 60), text.slice(60)]);
    assert.equal(first, "NOW null");
    assert.deepEqual(saw, [
      { number: 1, stage: "locked", isResting: false, screens: ["eDP-1", "DP-2"], typed: 0, isCapsLockOn: false, layout: "English (US)", check: "ready" },
      { number: 2, stage: "locked", isResting: false, screens: ["eDP-1", "DP-2"], typed: 2, isCapsLockOn: true, layout: "English (US)", check: "wait", until: 90 },
    ]);
    assert.equal(said, '{"drawn":1}\n{"drawn":2}\n{"submit":"now"}\n');
  });

  test("the way to another person is told whole, or the line is left out", async () => {
    const way = { field: false, others: true, change: false, why: null };
    const bad = [line({ ...STATE, field: true }), line({ ...STATE, ...way, others: 1 }), line({ ...STATE, ...way, why: 7 })];
    const { saw, said } = await run([line({ lock: 1 }) + bad.join("") + line({ ...STATE, ...way, n: 2 }), line({ ...STATE, ...way, n: 3, check: "cannot", field: true, why: "silent" })]);
    assert.deepEqual(saw.map(({ number, between }) => ({ number, between })), [
      { number: 2, between: { hasField: false, hasOthers: true, isChanging: false } },
      { number: 3, between: { hasField: true, hasOthers: true, isChanging: false, why: "silent" } },
    ]);
    assert.equal(said, '{"drawn":2}\n{"drawn":3}\n');
  });

  test("a line that is not understood is left out, and is not answered", async () => {
    const bad = [
      "rubbish\n", "7\n", "null\n", line({ key: "down" }), line({ ...STATE, stage: "ajar" }), line({ ...STATE, check: "maybe" }), line({ ...STATE, screens: [] }),
      line({ ...STATE, typed: "4" }), line({ ...STATE, layout: undefined }), line({ ...STATE, typed: -1 }), line({ ...STATE, rests: undefined }), line({ ...STATE, until: "soon" }),
    ];
    const { saw, said } = await run([line({ lock: 1 }) + bad.join(""), line({ ...STATE, n: 9 })]);
    assert.deepEqual(saw.map(s => s.number), [9]);
    assert.equal(said, '{"drawn":9}\n');
  });

  test("of another version nothing is read, and it is said once", async () => {
    const { saw, said, log } = await run([line({ lock: 2 }) + line(STATE) + line({ ...STATE, n: 2 })]);
    assert.deepEqual([saw, said], [[], ""]);
    assert.equal(log.length, 1);
    assert.match(log[0], /another version/);
  });

  const ANN = { user: "ann", name: "Ann Example", state: "inactive", unsaved: false };
  const TOM = { user: "tom", name: null, state: "active", unsaved: true };
  const GREETER = { ...STATE, people: [ANN, TOM], chosen: "ann", step: null, why: null };

  test("the sign-in screen's people, who is chosen and the step are told, and a person can be asked for", async () => {
    const closing = [ANN, TOM].map(p => ({ ...p, state: "closing" }));
    const { saw, said } = await run([line({ lock: 1 }) + [
      GREETER,
      { ...GREETER, n: 2, typed: 3, chosen: null },
      { ...GREETER, n: 3, check: "checking", step: "checking", people: closing },
      { ...GREETER, n: 4, check: "checking", step: "starting" },
      { ...GREETER, n: 5, check: "cannot", why: "space" },
      { ...GREETER, n: 6, people: closing },
      { ...GREETER, n: 7, field: false, others: false, change: false },
      { ...STATE, n: 8 },
    ].map(line).join("")]);
    assert.deepEqual(saw[0].signIn, {
      people: [
        { user: "ann", name: "Ann Example", isSignedIn: false, isSigningOut: false, hasUnsaved: false },
        { user: "tom", name: "tom", isSignedIn: true, isSigningOut: false, hasUnsaved: true },
      ],
      chosen: "ann", hasField: true, isStarting: false,
    });
    assert.deepEqual(saw.map(({ signIn: s }) => s && [s.chosen, s.hasField, s.isStarting, s.why]), [
      ["ann", true, false, undefined], [undefined, false, false, undefined], ["ann", true, false, undefined], ["ann", true, true, undefined],
      ["ann", true, false, "space"], ["ann", false, false, undefined], ["ann", false, false, undefined], undefined,
    ]);
    assert.equal(said, '{"drawn":1}\n{"drawn":2}\n{"choose":"tom"}\n' + [3, 4, 5, 6, 7, 8].map(n => `{"drawn":${n}}\n`).join(""));
  });

  test("a sign-in screen that is not told whole is left out, and is not answered", async () => {
    const bad = [
      { people: undefined }, { people: "ann" }, { people: [ANN, null] }, { people: [{ ...ANN, user: undefined }] }, { people: [{ ...ANN, name: 7 }] },
      { people: [{ ...ANN, unsaved: "no" }] }, { chosen: 0 }, { chosen: undefined }, { step: 1 }, { why: {} },
    ].map(change => line({ ...GREETER, ...change }).replace('{"n"', change.people === undefined && "people" in change ? '{"people":7,"n"' : '{"n"'));
    const { saw, said } = await run([line({ lock: 1 }) + bad.join(""), line({ ...GREETER, n: 9 })]);
    assert.deepEqual(saw.map(s => s.number), [9]);
    assert.equal(said, '{"drawn":9}\n');
  });
}
