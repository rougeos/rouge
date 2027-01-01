// The compositor's line as this program reads and answers it, over a real socket: this file starts itself
// as the program, with the line's end as its descriptor 3.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { Socket } from "node:net";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const MANY = 50_000;

if (process.argv[2] === "program") {
  globalThis.__kitShellLock = 3;
  // It says when it has read a piece, so that the next one comes by itself, however busy the computer is.
  const { emit } = Socket.prototype;
  Socket.prototype.emit = function (name, ...values) {
    const wasHeard = emit.call(this, name, ...values);
    if (name === "data") {
      process.stdout.write("READ\n");
    }
    return wasHeard;
  };
  const { askForCheck, askForPerson, askToType, sayAloud, sayDrawn, watchKeys, watchLevel, watchLock } = await import("../src/lockLine.ts");
  const heard = state => {
    if (state.typed === 4) {
      // More than the socket holds, while nobody reads it.
      for (let i = 0; i < MANY; i += 1) {
        sayDrawn(state.number);
      }
      return;
    }
    process.stdout.write(`SAW ${JSON.stringify(state)}\n`);
    sayDrawn(state.number);
    if (state.typed === 2) {
      askForCheck();
    }
    if (state.typed === 5) {
      sayAloud(state.number, "de", "\u0001\"\\".repeat(2000));
      sayAloud(state.number, "de", "長\ud800".repeat(1000));
    }
    if (state.typed === 3) {
      askForPerson("tom");
    }
    if (state.layouts?.on === 1) {
      askToType(0);
    }
  };
  watchLevel(change => process.stdout.write(`LEVEL ${JSON.stringify(change)}\n`));
  watchKeys(key => process.stdout.write(`KEY ${JSON.stringify(key)}\n`));
  process.stdout.write(`NOW ${JSON.stringify(watchLock(heard).now ?? null)}\n`);
} else {
  const STATE = { n: 1, stage: "locked", rests: false, moves: true, screens: ["eDP-1", "DP-2"], typed: 0, caps: false, layout: "English (US)", check: "ready", until: null };

  /** What the program says on its output and on the line for these pieces of text, each written by itself. The line
   *  is read once all of them are written, where it is `late`. */
  const run = async (pieces, { late = false } = {}) => {
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), "program"], { stdio: ["ignore", "pipe", "pipe", "pipe"] });
    let out = "", logged = "", said = "";
    child.stdout.on("data", d => { out += d; });
    child.stderr.on("data", d => { logged += d; });
    const listen = () => child.stdio[3].on("data", d => { said += d; });
    if (!late) {
      listen();
    }
    child.stdio[3].on("error", () => {});
    await new Promise(done => child.stdout.once("data", done));
    for (const [i, piece] of pieces.entries()) {
      child.stdio[3].write(piece);
      while (out.split("READ\n").length - 1 <= i) {
        await new Promise(done => setTimeout(done, 1));
      }
    }
    // With the line's end the program has nothing left to wait for, and ends by itself.
    const isOver = new Promise(done => child.once("close", done));
    child.stdio[3].end();
    if (late) {
      listen();
    }
    await isOver;
    const lines = out.split("\n");
    const levels = lines.filter(l => l.startsWith("LEVEL ")).map(l => JSON.parse(l.slice(6)));
    const keys = lines.filter(l => l.startsWith("KEY ")).map(l => JSON.parse(l.slice(4)));
    return { levels, keys, saw: lines.filter(l => l.startsWith("SAW ")).map(l => JSON.parse(l.slice(4))), first: lines[0], said, log: logged.split("\n").filter(l => l !== "") };
  };
  const line = o => `${JSON.stringify(o)}\n`;

  test("each state is told once and can be answered, however its text is cut", async () => {
    const [one, two] = [line({ lock: 1 }) + line(STATE), line({ ...STATE, n: 2, typed: 2, caps: true, check: "wait", until: 90 })];
    const { first, saw, said } = await run([one.slice(0, 5), one.slice(5, 60), one.slice(60) + two.slice(0, 9), two.slice(9)]);
    assert.equal(first, "NOW null");
    assert.deepEqual(saw, [
      { number: 1, stage: "locked", isResting: false, hasMoves: true, isArriving: false, screens: ["eDP-1", "DP-2"], typed: 0, typings: 0, isCapsLockOn: false, layout: "English (US)", check: "ready" },
      { number: 2, stage: "locked", isResting: false, hasMoves: true, isArriving: false, screens: ["eDP-1", "DP-2"], typed: 2, typings: 1, isCapsLockOn: true, layout: "English (US)", check: "wait", until: 90 },
    ]);
    assert.equal(said, '{"drawn":1}\n{"drawn":2}\n{"submit":"now"}\n');
  });

  test("what is to be said is one line that the compositor takes, however long or odd (T2709)", async () => {
    const { said, saw } = await run([line({ lock: 1 }), line({ ...STATE, typed: 5, reader: 3 })]);
    assert.equal(saw[0].readerTurn, 3);
    const lines = said.split("\n").filter(l => l.startsWith('{"say"'));
    assert.equal(lines.length, 2);
    for (const l of lines) {
      assert.ok(Buffer.byteLength(l) <= 4096, `${Buffer.byteLength(l)} bytes of a line`);
      const { text } = JSON.parse(l).say;
      assert.ok(Buffer.byteLength(text) <= 1000 && Buffer.byteLength(text) > 990, `${Buffer.byteLength(text)} bytes of text`);
      assert.doesNotMatch(text, /[\p{Cc}\p{Surrogate}]/u);
    }
  });

  test("the keyboard layouts to choose from are told as they are, and one is asked for by its place (T2485)", async () => {
    const names = ["English (US)", "French"];
    const told = [{ names, on: 0 }, { names, on: 1 }, { names, on: 2 }, { names: ["French", 7], on: 0 }, { names: "French", on: 0 }, { on: 0 }, null];
    const { saw, said } = await run([line({ lock: 1 }), ...told.map((layouts, i) => line({ ...STATE, n: i + 1, layouts }))]);
    // (What is not understood is one alone: the lock itself does not hang on it.)
    assert.deepEqual(saw.map(s => s.layouts), [{ names, on: 0 }, { names, on: 1 }, undefined, undefined, undefined, undefined, undefined]);
    assert.equal(said, '{"drawn":1}\n{"drawn":2}\n{"layout":0}\n' + [3, 4, 5, 6, 7].map(n => `{"drawn":${n}}\n`).join(""));
  });

  test("the way to another person is told whole, or the line is left out", async () => {
    const way = { field: false, others: true, change: false, why: null };
    const bad = [line({ ...STATE, field: true }), line({ ...STATE, ...way, others: 1 }), line({ ...STATE, ...way, why: 7 })];
    const { saw, said } = await run([line({ lock: 1 }), ...bad, line({ ...STATE, ...way, n: 2 }), line({ ...STATE, ...way, n: 3, check: "cannot", field: true, why: "silent" })]);
    assert.deepEqual(saw.map(({ number, between }) => ({ number, between })), [
      { number: 2, between: { hasField: false, hasOthers: true, isChanging: false } },
      { number: 3, between: { hasField: true, hasOthers: true, isChanging: false, why: "silent" } },
    ]);
    assert.equal(said, '{"drawn":2}\n{"drawn":3}\n');
  });

  test("a question for an administrator is told whole, or the line is left out (T2380)", async () => {
    const question = {
      number: "8123456789", screen: "eDP-1", what: "forgetNetwork", thing: "Ho\u202eme", people: [{ name: "Marie", user: "marie", own: false }], more: 2,
      by: [{ name: "Tom", user: "tom", own: false }, { name: " TOM", user: "tom2", own: false }], moreBy: 1, chosen: 1, typed: 3, caps: true, check: "cannot", until: null, why: "memory",
      layouts: { names: ["English (US)", "French"], on: 1 }, app: null, keys: true,
    };
    const open = { ...STATE, stage: "open" };
    const wrong = [
      { number: 8 }, { screen: null }, { what: "else" }, { thing: 7 }, { people: null }, { people: [{ name: "Marie" }] }, { more: -1 }, { by: [] }, { by: [7, 7] }, { moreBy: "1" },
      { chosen: 2 }, { chosen: -1 }, { typed: 14 }, { caps: undefined }, { check: "right" }, { until: "soon" }, { why: 7 }, { keys: undefined }, { what: "unlock" },
      { what: "unlock", app: { id: "a.b.C", sure: "surely" } }, { what: "unlock", app: { id: null, sure: "catalogue" } }, { app: { id: "a.b.C", sure: "catalogue" }, what: "restart" },
    ];
    const bad = [line({ ...open, question: null }), ...wrong.map(w => line({ ...open, question: { ...question, ...w } }))];
    const { saw, said } = await run([line({ lock: 1 }), ...bad, line({ ...open, n: 2, question }), line({ ...open, n: 3 })]);
    assert.deepEqual(saw.map(s => [s.number, s.question]), [
      [2, {
        number: "8123456789", screen: "eDP-1", what: "forgetNetwork", thing: "Home", people: [{ user: "marie", name: "Marie", isNameShared: false }], morePeople: 2,
        administrators: [{ user: "tom", name: "Tom", isNameShared: true }, { user: "tom2", name: "TOM", isNameShared: true }], moreAdministrators: 1, chosen: 1,
        typed: 3, isCapsLockOn: true, check: "cannot", why: "memory", layouts: { names: ["English (US)", "French"], on: 1 }, hasKeys: true,
      }],
      [3, undefined],
    ]);
    assert.equal(said, '{"drawn":2}\n{"drawn":3}\n');
  });

  test("a question whether it is the person says who asks and whether it has the keys (T2530)", async () => {
    const question = {
      number: "1", screen: "eDP-1", what: "sshAgent", thing: null, people: [], more: 0, by: [{ name: "Paul", user: "paul", own: true }], moreBy: 0, chosen: 0, typed: 0, caps: false,
      check: "ready", until: null, why: null, keys: false, app: { id: "a.b.C", sure: "appSays" },
    };
    const open = { ...STATE, stage: "open" };
    const { saw } = await run([line({ lock: 1 }), line({ ...open, question }), line({ ...open, n: 2, question: { ...question, what: "else", app: { id: null, sure: "notKnown" } } })]);
    assert.deepEqual(saw.map(s => [s.question.what, s.question.hasKeys, s.question.app]), [["sshAgent", false, { id: "a.b.C", sure: "appSays" }], ["else", false, { sure: "notKnown" }]]);
    const early = await run([line({ lock: 1 }), line({ ...open, question: { ...question, keys: null } })]);
    assert.deepEqual(early.saw.map(s => s.question.hasKeys), [undefined]);
  });

  test("each question of the base system's lines is one that is told whole (T2530)", async () => {
    const examples = readFileSync(new URL("../../../compositor/test/reauthentication-lines.jsonl", import.meta.url), "utf8").split("\n").filter(l => l !== "").map(l => JSON.parse(l));
    const asks = examples.map(e => e.to_compositor).filter(l => l?.say === "ask");
    // As the compositor tells them to this program (administrator.rs, `told`).
    const WHAT = { reauthenticate: "reauthenticate", unlock: "unlock", command_line: "commandLine", ssh_agent: "sshAgent" };
    const SURE = { catalogue: "catalogue", app_says: "appSays", not_known: "notKnown" };
    const told = asks.map((ask, i) => ({
      number: String(i + 1), screen: "eDP-1", what: WHAT[ask.what] ?? "else", app: { id: ask.sure === "not_known" ? null : ask.app, sure: SURE[ask.sure] }, keys: true,
      thing: null, people: [], more: 0, by: ask.by, moreBy: 0, chosen: 0, typed: 0, caps: false, check: "ready", until: ask.seconds ?? null, why: null,
    }));
    const { saw } = await run([line({ lock: 1 }), ...told.map((question, i) => line({ ...STATE, n: i + 1, stage: "open", question }))]);
    assert.equal(asks.length, 8);
    assert.deepEqual(saw.map(s => [s.question.what, s.question.app.sure]), told.map(q => [q.what, q.app.sure]));
  });

  test("of several that come together the newest whole one is told and answered, and what was typed meanwhile counts", async () => {
    const text = line({ lock: 1 }) + line(STATE) + line({ ...STATE, n: 2, typed: 1 }) + line({ ...STATE, n: 3 }) + line({ key: "down" }) + line({ ...STATE, n: 4, stage: "ajar" });
    const { saw, said } = await run([text, line({ ...STATE, n: 5 })]);
    assert.deepEqual(saw.map(s => [s.number, s.typed, s.typings]), [[3, 0, 1], [5, 0, 1]]);
    assert.equal(said, '{"drawn":3}\n{"drawn":5}\n');
  });

  test("what the compositor does not take at once is said whole, later", async () => {
    const { said } = await run([line({ lock: 1 }), line({ ...STATE, n: 2, typed: 4 }), line({ ...STATE, n: 3 })], { late: true });
    assert.equal(said, '{"drawn":2}\n'.repeat(MANY) + '{"drawn":3}\n');
  });

  test("a line that is not understood is left out, and is not answered", async () => {
    const bad = [
      "rubbish\n", "7\n", "null\n", line({ key: "down" }), line({ ...STATE, stage: "ajar" }), line({ ...STATE, check: "maybe" }), line({ ...STATE, screens: [] }),
      line({ ...STATE, typed: "4" }), line({ ...STATE, layout: undefined }), line({ ...STATE, typed: -1 }), line({ ...STATE, rests: undefined }), line({ ...STATE, moves: undefined }), line({ ...STATE, until: "soon" }),
      line({ ...STATE, typed: 14 }), line({ ...STATE, screens: ["eDP-1", "eDP-1"] }),
    ];
    const { saw, said } = await run([line({ lock: 1 }), ...bad, line({ ...STATE, n: 9 })]);
    assert.deepEqual(saw.map(s => s.number), [9]);
    assert.equal(said, '{"drawn":9}\n');
  });

  test("what a key made of a level is told between the states, and is not answered (T2219)", async () => {
    const level = { level: "volume", at: 4375, muted: true };
    const bad = [{ ...level, at: 10_001 }, { ...level, at: 0.5 }, { ...level, muted: undefined }, { ...level, level: "microphone" }, { ...level, level: undefined }];
    const [whole, light] = [{ kind: "volume", level: 0.4375, isMuted: true }, { kind: "brightness", level: 1 }];
    const { levels, saw, said } = await run([line({ lock: 1 }) + line(STATE) + line(level), ...bad.map(line), line({ level: "brightness", at: 10_000, muted: false })]);
    assert.deepEqual(levels, [whole, light]);
    assert.deepEqual([saw.length, said], [1, '{"drawn":1}\n']);
    // Of several that come together the newest, whichever side of a state it is on.
    const together = await run([line({ lock: 1 }), line({ ...level, at: 0 }) + line(level) + line(STATE), line({ ...STATE, n: 2 }) + line(level)]);
    assert.deepEqual([together.levels, together.said], [[whole, whole], '{"drawn":1}\n{"drawn":2}\n']);
  });

  test("each key of the bar's is told, in order, however many come together (T2219)", async () => {
    const all = [{ key: "tab" }, { key: "return" }, { menu: "closed" }, { bar: "closed" }];
    const bad = [{ key: "a" }, { menu: "open" }, { key: 7 }, { n: 1, key: "tab" }];
    const { keys, saw, said } = await run([line({ lock: 1 }) + all.map(line).join("") + line(STATE) + line({ key: "down" }), ...bad.map(line), line({ key: "up" })]);
    assert.deepEqual(keys, ["tab", "return", "menuClosed", "barClosed", "down", "up"]);
    assert.deepEqual([saw.length, said], [1, '{"drawn":1}\n']);
  });

  test("what became of a network that was chosen here is told, and no other word of it (T2219)", async () => {
    const { saw } = await run([line({ lock: 1 }), ...[{}, { join: "goes" }, { join: "failed" }, { join: "Harbor" }, { join: null }].map((more, i) => line({ ...STATE, n: i + 1, ...more }))]);
    assert.deepEqual(saw.map(s => s.join), [undefined, "goes", "failed", undefined, undefined]);
  });

  /** What is told of the password that counts, beside each of these. */
  const passwordSets = async (...states) => {
    const { saw } = await run([line({ lock: 1 }), ...states.map((more, i) => line({ ...STATE, n: i + 1, ...more }))]);
    assert.equal(saw.length, states.length);
    return saw.map(s => s.passwordSet);
  };

  test("how the password that counts was set is told as the account service's own example says it, beside a wrong one alone (T2499)", async () => {
    const lines = readFileSync(new URL("../../../../os/accounts/first-account.jsonl", import.meta.url), "utf8").split("\n").filter(l => l !== "").map(l => JSON.parse(l));
    const said = lines.map(l => l.answer).filter(a => a?.password_set !== undefined);
    assert.ok(said.length > 0 && said.every(a => a.answer === "wrong"));
    const [{ password_set }] = said;
    assert.deepEqual(await passwordSets({ check: "wrong", password_set }), [{ how: "administrator", time: 1798459200, by: "Eve" }]);
    for (const check of ["ready", "checking", "wait", "cannot"]) {
      assert.deepEqual(await passwordSets({ check, password_set }), [undefined], check);
    }
  });

  test("of a password that was set another way, or by somebody without a name, only what is known is told (T2499)", async () => {
    const [time, eve] = [1798459200, { name: "eve", display_name: "Eve" }];
    const cases = [
      [{ what: "password_by_recovery_key", time }, { how: "recoveryKey", time }],
      [{ what: "password_by_repair", time, by: eve }, { how: "repair", time }],
      [{ what: "password_by_the_moon", time, by: eve }, { how: "unknown", time }],
      [{ what: "constructor", time }, { how: "unknown", time }],
      [{ what: "password_by_administrator", time }, { how: "unknown", time }],
      [{ what: "password_by_administrator", time, by: { name: 7 } }, { how: "unknown", time }],
      [{ what: "password_by_administrator", time, by: { name: "eve" } }, { how: "administrator", time, by: "eve" }],
      [{ what: "password_by_administrator", time, by: { name: "eve", display_name: " \u200B\u3164" } }, { how: "administrator", time, by: "eve" }],
      [{ what: "password_by_administrator", time, by: { name: "eve", display_name: "\u202Eev\nE\u2069" } }, { how: "administrator", time, by: "ev E" }],
      ...[-1, 0.5, "soon", null, undefined, 2 ** 64].map(t => [{ what: "password_by_repair", time: t }, { how: "repair" }]),
      ...[undefined, null, 7, "eve", [], {}, { time }, { what: 7, time }].map(set => [set, undefined]),
    ];
    assert.deepEqual(await passwordSets(...cases.map(([password_set]) => ({ check: "wrong", password_set }))), cases.map(([, want]) => want));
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

  /** What is told for each of these states, each written by itself. */
  const greeter = async (...states) => run([line({ lock: 1 }), ...states.map((change, i) => line({ ...GREETER, n: i + 1, ...change }))]);

  test("of a person's row that an earlier version made their account; a row that says nothing of it did not", async () => {
    const people = [{ ...ANN, old_layout: true }, { ...TOM, old_layout: "yes" }, { ...ANN, user: "eve" }];
    const { saw } = await greeter({ people }, { people, chosen: "tom" });
    assert.deepEqual(saw[0].signIn.people.map(p => p.isFromEarlierVersion), [true, false, false]);
    // Nothing is typed for such an account, whether or not the line says that there is a field.
    assert.deepEqual(saw.map(s => s.signIn.hasField), [false, true]);
  });

  test("the sign-in screen's people, who is chosen and the step are told, and a person can be asked for", async () => {
    const closing = [ANN, TOM].map(p => ({ ...p, state: "closing" }));
    const { saw, said } = await greeter(
      {}, { typed: 3, chosen: null }, { check: "checking", step: "checking", people: closing }, { check: "checking", step: "starting" },
      { check: "checking", step: "showing" }, { check: "cannot", why: "space" }, { check: "cannot", why: "moon" }, { people: closing },
    );
    assert.deepEqual(saw[0].signIn, {
      people: [
        { user: "ann", name: "Ann Example", isNameShared: false, isSignedIn: false, isSigningOut: false, hasUnsaved: false, isFromEarlierVersion: false },
        { user: "tom", name: "tom", isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: true, isFromEarlierVersion: false },
      ],
      isNobodyIn: false, chosen: "ann", hasField: true, canContinue: false, isStarting: false, isBusy: false,
    });
    assert.deepEqual(saw.map(({ signIn: s }) => [s.chosen, s.hasField, s.isStarting, s.why]), [
      // (The third: the field stays while a sign-in runs, also where everybody is being signed out.)
      ["ann", true, false, undefined], [undefined, false, false, undefined], ["ann", true, false, undefined], ["ann", true, true, undefined],
      ["ann", true, true, undefined], ["ann", true, false, "space"], ["ann", true, false, "moon"], ["ann", false, false, undefined],
    ]);
    assert.equal(said, '{"drawn":1}\n{"drawn":2}\n{"choose":"tom"}\n' + [3, 4, 5, 6, 7, 8].map(n => `{"drawn":${n}}\n`).join(""));
  });

  test("with no field, somebody who is signed in can go on to their own locked screen, but not while a change runs", async () => {
    const way = { field: false, others: true, change: false };
    const { saw } = await greeter({ ...way }, { ...way, chosen: "tom" }, { ...way, chosen: "tom", change: true }, { ...way, field: true, chosen: "tom" }, { chosen: "tom" });
    assert.deepEqual(saw.map(({ signIn: s }) => [s.hasField, s.canContinue, s.isBusy]), [[false, false, false], [false, true, false], [false, false, true], [true, false, false], [true, false, false]]);
  });

  test("what a restart comes to at the sign-in screen is told, with those of its people who are signed in (T2455)", async () => {
    const of = (is, more) => ({ leave: { what: "restart", is, closed: false, ...more } });
    const { saw } = await greeter(
      { check: "checking" }, of("begun"), of("held"), of("people", { people: ["tom", "ghost", 7], others: 1 }), of("people", { people: ["tom"] }), of("people", { people: [], others: -1 }), of("dances"),
    );
    assert.equal(saw[0].signIn.isBusy, true);
    assert.deepEqual(saw.slice(1).map(({ leave }) => leave && [leave.is, leave.signedIn && [leave.signedIn.people.map(p => p.user), leave.signedIn.others]]), [
      ["begun", undefined], ["held", undefined], ["people", [["tom"], 3]], ["people", undefined], ["people", undefined], undefined,
    ]);
  });

  test("any state but active is one with a password, also one that is not known (T2507)", async () => {
    const { saw } = await greeter(...["active", "inactive", "open", "moon", "Active", ""].map(state => ({ field: false, others: true, change: false, people: [{ ...ANN, state }] })));
    assert.deepEqual(saw.map(({ signIn: s }) => [s.people[0].isSignedIn, s.people[0].isSigningOut, s.canContinue]), [[true, false, true], ...Array(5).fill([false, false, false])]);
  });

  test("a name is one line that can be seen, and two people who read the same are told apart", async () => {
    const names = {
      a: "Ann\n\tExample\u2028", b: "\u202Eelpmaxe\u2069 nnA\u200F", c: "", d: " \u200B\u2066\u3164", e: "Alex Smith", f: "alex\u00A0\u200DＳmith ", g: "Alex Smithe", h: null, i: "H",
    };
    const { saw: [{ signIn }] } = await greeter({ chosen: null, people: Object.entries(names).map(([user, name]) => ({ ...ANN, user, name })) });
    assert.deepEqual(signIn.people.map(p => [p.user, p.name, p.isNameShared]), [
      ["a", "Ann Example", false], ["b", "elpmaxe nnA", false], ["c", "c", false], ["d", "d", false],
      ["e", "Alex Smith", true], ["f", "alex\u00A0\u200DＳmith", true], ["g", "Alex Smithe", false], ["h", "h", true], ["i", "H", true],
    ]);
  });

  test("a sign-in screen that is not told whole is left out, and is not answered", async () => {
    const bad = [
      { people: undefined }, { people: 7 }, { people: "ann" }, { people: [ANN, null] }, { people: [{ ...ANN, user: undefined }] }, { people: [{ ...ANN, name: 7 }] },
      { people: [{ ...ANN, unsaved: "no" }] }, { people: [{ ...ANN, state: null }] }, { chosen: 0 }, { chosen: undefined }, { step: 1 }, { step: undefined }, { why: {} }, { why: undefined },
      { chosen: "nobody" }, { people: [] }, { people: [ANN, { ...TOM, user: "ann" }] }, { step: "dancing" },
    ];
    // The first ones before it is known to be the sign-in screen's line, and all of them after that.
    const { saw, said } = await greeter(...bad, { n: 40 }, ...bad, { people: undefined, chosen: undefined, step: undefined, why: undefined }, { n: 90, people: [{ ...ANN, state: "sleeping" }] });
    assert.deepEqual(saw.map(s => s.number), [40, 90]);
    assert.equal(said, '{"drawn":40}\n{"drawn":90}\n');
  });
}
