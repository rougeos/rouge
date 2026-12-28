// The compositor's line as this program reads and answers it, over a real socket: this file starts itself
// as the program, with the line's end as its descriptor 3.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

if (process.argv[2] === "program") {
  globalThis.__kitShellLock = 3;
  const { askForCheck, sayDrawn, watchLevel, watchLock } = await import("../src/lockLine.ts");
  const heard = state => {
    process.stdout.write(`SAW ${JSON.stringify(state)}\n`);
    sayDrawn(state.number);
    if (state.typed === 2) {
      askForCheck();
    }
  };
  watchLevel(change => process.stdout.write(`LEVEL ${JSON.stringify(change)}\n`));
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
    // With the line's end the program has nothing left to wait for, and ends by itself.
    const isOver = new Promise(done => child.once("close", done));
    child.stdio[3].end();
    await isOver;
    const lines = out.split("\n");
    const levels = lines.filter(l => l.startsWith("LEVEL ")).map(l => JSON.parse(l.slice(6)));
    return { levels, saw: lines.filter(l => l.startsWith("SAW ")).map(l => JSON.parse(l.slice(4))), first: lines[0], said, log: logged.split("\n").filter(l => l !== "") };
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

  test("a line that is not understood is left out, and is not answered", async () => {
    const bad = [
      "rubbish\n", "7\n", "null\n", line({ key: "down" }), line({ ...STATE, stage: "ajar" }), line({ ...STATE, check: "maybe" }), line({ ...STATE, screens: [] }),
      line({ ...STATE, typed: "4" }), line({ ...STATE, layout: undefined }), line({ ...STATE, typed: -1 }), line({ ...STATE, rests: undefined }), line({ ...STATE, until: "soon" }),
    ];
    const { saw, said } = await run([line({ lock: 1 }) + bad.join(""), line({ ...STATE, n: 9 })]);
    assert.deepEqual(saw.map(s => s.number), [9]);
    assert.equal(said, '{"drawn":9}\n');
  });

  test("what a key made of a level is told between the states, and is not answered (T2219)", async () => {
    const level = { level: "volume", at: 4375, muted: true };
    const bad = [{ ...level, at: 10_001 }, { ...level, at: 0.5 }, { ...level, muted: undefined }, { ...level, level: "microphone" }, { ...level, level: undefined }];
    const { levels, saw, said } = await run([line(level) + line({ lock: 1 }) + line(STATE) + line(level), ...bad.map(line), line({ level: "brightness", at: 10_000, muted: false })]);
    // (The first came before the version.)
    assert.deepEqual(levels, [{ kind: "volume", level: 0.4375, isMuted: true }, { kind: "brightness", level: 1 }]);
    assert.deepEqual([saw.length, said], [1, '{"drawn":1}\n']);
  });

  test("of another version nothing is read, and it is said once", async () => {
    const { saw, said, log } = await run([line({ lock: 2 }) + line(STATE) + line({ ...STATE, n: 2 })]);
    assert.deepEqual([saw, said], [[], ""]);
    assert.equal(log.length, 1);
    assert.match(log[0], /another version/);
  });
}
