// The first account of a new computer (src/firstAccountOperation.ts): the checks that
// docs/proposals/first-account.md names, over a socket of the test's own, over the stand-in, and over
// connections that the test holds by hand. The lines are the service's own (firstAccountLines.mjs). Run
// with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import fs, { readdirSync, readFileSync, renameSync, statSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { getHeapSnapshot, setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { transformSync } from "esbuild";
import * as React from "react";
import { act, create as render } from "react-test-renderer";
import { connectTo, firstAccountOver, keyMarkIn } from "../src/firstAccountOperation.ts";
import { fakeFirstAccount, sampleRecoveryKey } from "../src/firstAccountTesting.ts";
import { ANSWERS_BY_NAME, ASKED, KEY, SAID, STEPS_BEFORE } from "./firstAccountLines.mjs";

// The hook is rendered with no native host; the renderer's notice that it is deprecated is not of ours.
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const ANSWERS = { user: "ann", name: "Ann B.", language: "fr_CH.UTF-8", layout: "ch", variant: "fr" };
// Fewer characters than bytes.
const PASSWORD = "pässwörd 雪";
// Of the form that the service's own words have.
const PLAIN_PASSWORD = "correct-horse";

/** A state in a word, with what tells it from others of its kind. */
const labelOf = (state) => {
  if (state.kind === "ready" && state.before) return ["ready", state.before.kind, state.before.reason].filter(Boolean).join(" ");
  if (state.kind === "signingIn") return `signingIn ${state.step}${state.isSlow ? ", slow" : ""}`;
  if (state.kind === "confirming") return `confirming${state.isSlow ? ", slow" : ""}`;
  if (state.kind === "notKnown") return state.isKeyConfirmed ? "notKnown, key confirmed" : "notKnown";
  return state.kind;
};

const press = (state, move) => (move === "create" ? state.create(ANSWERS, PASSWORD) : state[move]());

//
// Every row of the page's table: what the service says, what is pressed in which state, the states that
// follow, and what is sent.
//

const START = ["asking", "ready"];
const TO_KEY = [...START, "making", "key"];
const TO_CONFIRM = [...TO_KEY, "confirming"];
const CONFIRMED = { ready: ["create"], key: ["confirm"] };
const SENT = ["state", "create", "confirm"];

const ROWS = {
  "start: new": [{}, {}, START, ["state"]],
  "start: not new": [{ state: ["not-new"] }, {}, ["asking", "over"], ["state"]],
  "start: no answer, then new": [{ state: ["closed", "unavailable", "new"] }, {}, START, ["state", "state", "state"]],
  "start: silence, and the person asks again": [{ state: ["never", "new"] }, { notKnown: ["askAgain"] }, ["asking", "notKnown", ...START], ["state", "state"]],
  ...Object.fromEntries(["user", "name", "password", "space", "memory", "request", "error", "busy"].map((reason) => [
    `create: ${reason}`, [{ create: [reason] }, { ready: ["create"] }, [...START, "making", `ready refused ${reason}`], ["state", "create"]],
  ])),
  "create: busy, and the person tries again": [
    { create: ["busy", "key"] }, { ready: ["create", "create"] }, [...START, "making", "ready refused busy", "making", "key"], ["state", "create", "create"],
  ],
  "create: not new": [{ create: ["not-new"], state: ["new", "not-new"] }, { ready: ["create"] }, [...START, "making", "over"], ["state", "create", "state"]],
  "create: not new, but the computer says new": [
    { create: ["not-new"] }, { ready: ["create"] }, [...START, "making", "over", "ready refused error"], ["state", "create", "state"],
  ],
  "create: closed": [{ create: ["closed"] }, { ready: ["create"] }, [...START, "making", "ready refused noAnswer"], ["state", "create"]],
  "create: the person leaves": [{ create: ["never"] }, { ready: ["create"], making: ["leave"] }, [...START, "making", "ready"], undefined],
  "key: the person leaves": [{}, { ready: ["create"], key: ["leave"] }, [...TO_KEY, "ready undone"], ["state", "create"]],
  "key: closed": [{ held: "closed" }, { ready: ["create"] }, [...TO_KEY, "ready undone"], ["state", "create"]],
  "confirm: again": [{ confirm: ["again"] }, CONFIRMED, [...TO_CONFIRM, "ready undone"], SENT],
  ...Object.fromEntries(["unavailable", "closed"].flatMap((word) => [
    [`confirm: ${word}, and not new`, [{ confirm: [word], state: ["new", "not-new"] }, CONFIRMED, [...TO_CONFIRM, "over"], [...SENT, "state"]]],
    [`confirm: ${word}, and new`, [{ confirm: [word] }, CONFIRMED, [...TO_CONFIRM, "ready undone"], [...SENT, "state"]]],
  ])),
  "confirm: closed, silence, and the person asks again": [
    { confirm: ["closed"], state: ["new", "never", "not-new"] }, { ...CONFIRMED, notKnown: ["askAgain"] },
    [...TO_CONFIRM, "notKnown, key confirmed", "confirming", "over"], [...SENT, "state", "state"],
  ],
  ...Object.fromEntries(Object.entries(STEPS_BEFORE).map(([word, steps]) => [
    `signin: ${word}`,
    // It is in its first step from the moment it is asked, so the service's first line changes nothing to see.
    [{ signin: [word] }, CONFIRMED, [...TO_CONFIRM, "signingIn checking", ...steps.map((step) => `signingIn ${step}`), "over"], [...SENT, "signin"]],
  ])),
  "signin: closed, and the state is asked until it is answered": [
    { signin: ["closed"], state: ["new", "closed", "unavailable", "not-new"] }, CONFIRMED,
    [...TO_CONFIRM, "signingIn checking", "over"], [...SENT, "signin", "state", "state", "state"],
  ],
  "signin: closed, but the computer says new": [
    { signin: ["closed"] }, CONFIRMED, [...TO_CONFIRM, "signingIn checking", "over", "ready undone"], [...SENT, "signin", "state"],
  ],
};

/** Presses what the row says, once a state is there, and gathers the states. */
function follower(presses, current) {
  const queue = Object.fromEntries(Object.entries(presses).map(([kind, moves]) => [kind, [...moves]]));
  const seen = [];
  let last;
  return {
    seen,
    look: () => {
      const state = current();
      if (state === last) return;
      last = state;
      seen.push(labelOf(state));
      const move = queue[state.kind]?.shift();
      if (move) setImmediate(() => act(() => press(state, move)));
    },
  };
}

/** The service, on a socket, as `script` says. `wrong` has what it was sent in another form than its own. */
async function startService(t, script) {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const path = join(folder, "first-account");
  const words = { state: ["new"], create: ["key"], confirm: ["done"], signin: ["done"], ...script };
  const sent = [], wrong = [], open = new Set();
  const server = createServer((socket) => {
    open.add(socket);
    socket.on("close", () => open.delete(socket));
    socket.on("error", () => {});
    socket.write(`${SAID.ready}\n`);
    let bytes = Buffer.alloc(0);
    const take = (request) => {
      const { op } = request;
      if (String(Object.keys(request)) !== String(ASKED[op])) wrong.push(`${op}: other fields`);
      if ("length" in request && bytes.toString() !== PASSWORD) wrong.push(`${op}: other bytes than the password's`);
      if ("length" in request && request.length !== Buffer.byteLength(PASSWORD)) wrong.push(`${op}: another length`);
      // Nothing is sent before the answer, so what is left would be a wrong length's.
      bytes = Buffer.alloc(0);
      sent.push(op);
      const word = words[op][Math.min(sent.filter((one) => one === op).length, words[op].length) - 1];
      if (word === "never") return;
      if (word === "closed") return socket.destroy();
      const lines = op === "signin" ? [...STEPS_BEFORE[word], word] : [word];
      socket.write(lines.map((line) => `${SAID[op][line]}\n`).join(""));
      if (op === "create" && word === "key" && script.held === "closed") socket.end();
    };
    socket.on("data", (data) => {
      bytes = Buffer.concat([bytes, data]);
      const end = bytes.indexOf("\n");
      if (end < 0) return;
      const request = JSON.parse(bytes.subarray(0, end).toString());
      if (bytes.length - end - 1 < (request.length ?? 0)) return;
      bytes = bytes.subarray(end + 1);
      take(request);
    });
  });
  server.listen(path);
  await once(server, "listening");
  t.after(async () => {
    for (const socket of open) socket.destroy();
    await new Promise((resolve) => server.close(resolve));
    await rm(folder, { recursive: true, force: true });
  });
  return { path, sent, wrong };
}

/** A moment in which what is not meant to come would. */
const settled = () => new Promise((resolve) => setTimeout(resolve, 20));

test("every_row_of_the_table: over a socket", async (t) => {
  for (const [name, [script, presses, states, sent]] of Object.entries(ROWS)) {
    await t.test(name, { timeout: 20_000 }, async (t) => {
      const service = await startService(t, script);
      const isSilent = Object.values(script).some((words) => words.includes("never"));
      // As the stand-in has it: silence is waited for until the person is to ask again.
      const askForMs = isSilent ? 1000 : 60_000;
      const operation = firstAccountOver(connectTo(service.path), { note: () => {}, pauseMs: 1, questionMs: askForMs, askForMs });
      const { seen, look } = follower(presses, operation.current);
      await new Promise((resolve) => {
        const watch = () => {
          look();
          // Done, or on another way than the row's.
          if (seen.length >= states.length || seen.at(-1) !== states[seen.length - 1]) resolve();
        };
        operation.subscribe(watch);
        watch();
      });
      await settled();
      assert.deepEqual(seen, states);
      // What is asked after the last state (`over`, until it is answered) may still be on its way.
      while (sent && service.sent.length < sent.length) await settled();
      if (sent) assert.deepEqual(service.sent, sent);
      assert.deepEqual(service.wrong, []);
    });
  }
});

/** A stand-in's hook, rendered with no native host. */
function shownOf(t, setup) {
  let state, shown;
  const Shown = () => {
    state = setup.useFirstAccount();
    return null;
  };
  act(() => { shown = render(React.createElement(Shown)); });
  t.after(() => act(() => shown.unmount()));
  return {
    state: () => state,
    // In steps: a timer that is set by another counts from the end of a step.
    tick: (ms) => {
      for (let i = 0; i < ms / 10; i++) act(() => t.mock.timers.tick(10));
    },
  };
}

test("the socket that comes after the program is found", { timeout: 20_000 }, async (t) => {
  const service = await startService(t, {});
  renameSync(service.path, `${service.path}-away`);
  let tries = 0;
  const connect = (onText, onClose) => connectTo(service.path)(onText, () => {
    if (++tries === 1) renameSync(`${service.path}-away`, service.path);
    onClose();
  });
  const operation = firstAccountOver(connect, { note: () => {}, pauseMs: 1 });
  await new Promise((resolve) => operation.subscribe(() => operation.current().kind === "ready" && resolve()));
  assert.deepEqual(service.sent, ["state"]);
});

test("every_row_of_the_table: the stand-in, in the service's own lines", async (t) => {
  assert.equal(sampleRecoveryKey, KEY);
  const parse = t.mock.method(JSON, "parse");
  t.mock.timers.enable({ apis: ["setTimeout"] });
  for (const [name, [script, presses, states, sent]] of Object.entries(ROWS)) {
    // Each line in a tick of its own, so that no state is passed over before it is rendered.
    const setup = fakeFirstAccount({ ...script, delayMs: 1 });
    const { state } = shownOf(t, setup);
    const { seen, look } = follower(presses, state);
    for (let i = 0; i < 1000; i++) {
      look();
      await new Promise(setImmediate);
      look();
      act(() => t.mock.timers.tick(1));
    }
    assert.deepEqual(seen, states, name);
    if (sent) assert.deepEqual(setup.sent, sent, name);
  }
  // Every line that the operation read, but for the key and the seconds, which are any.
  const formOf = (line) => JSON.stringify({ ...line, ...("recovery_key" in line && { recovery_key: "" }), ...("seconds" in line && { seconds: 0 }) });
  const known = new Set(Object.values(ANSWERS_BY_NAME).map(formOf));
  const read = parse.mock.calls.map((call) => call.result).filter((line) => !("op" in line)).map(formOf);
  assert.ok(new Set(read).size > 15, "the stand-in said too little to show anything");
  assert.deepEqual([...new Set(read)].filter((line) => !known.has(line)), []);
});

test("the stand-in: a stage that stays, a slow one, a second key, and the time before an answer", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { state, tick } = shownOf(t, fakeFirstAccount({ signin: ["starting"], delayMs: 800, slowMs: 5000 }));
  tick(700);
  assert.equal(labelOf(state()), "asking");
  tick(200);
  const keys = [];
  for (const move of ["leave", "confirm"]) {
    act(() => press(state(), "create"));
    tick(900);
    keys.push(state().recoveryKey);
    act(() => press(state(), move));
  }
  // None could be a real one, whose letters are these.
  for (const key of keys) assert.doesNotMatch(key, /^[bcdefghijklnrtuv-]*$/);
  assert.equal(new Set(keys).size, 2);
  tick(4000);
  assert.equal(labelOf(state()), "signingIn starting");
  tick(80_000);
  assert.equal(labelOf(state()), "signingIn starting, slow");
});

test("the stand-in: a creation of a form that the service refuses", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { state, tick } = shownOf(t, fakeFirstAccount());
  tick(10);
  const endOf = (answers, password) => {
    act(() => state().create({ ...ANSWERS, ...answers }, password));
    tick(10);
    const label = labelOf(state());
    if (state().kind === "key") act(() => state().leave());
    return label;
  };
  const refused = [
    ...["user", "name", "language", "layout", "variant"].flatMap((field) => [undefined, 5].map((value) => [{ [field]: value }, "request"])),
    ...["fr-CH", "", "fr_CH.UTF-8 ", "fr\nX=1"].map((language) => [{ language }, "request"]),
    ...["", "-ch", "ch,"].map((layout) => [{ layout }, "request"]),
    ...["-fr", "f r"].map((variant) => [{ variant }, "request"]),
    ...["", "Ann", "1a", "a b", "a".repeat(32)].map((user) => [{ user }, "user"]),
    ...["a:b", "a\nb", "a".repeat(257)].map((name) => [{ name }, "name"]),
  ];
  for (const [answers, reason] of refused) assert.equal(endOf(answers, PASSWORD), `ready refused ${reason}`, JSON.stringify(answers));
  assert.equal(endOf({}, ""), "ready refused password");
  for (const answers of [{}, { language: "C.UTF-8" }, { language: "sr_RS.UTF-8@latin" }, { layout: "us,ch", variant: ",fr" }, { variant: "" }, { user: "_a-1" }, { name: "雪" }]) {
    assert.equal(endOf(answers, PASSWORD), "key", JSON.stringify(answers));
  }
});

test("the stand-in: the time to hold a key ends with the word on it", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const setup = fakeFirstAccount({ held: "closed", delayMs: 800 });
  const { state, tick } = shownOf(t, setup);
  tick(900);
  act(() => press(state(), "create"));
  tick(900);
  act(() => press(state(), "confirm"));
  tick(8000);
  assert.deepEqual([labelOf(state()), setup.sent], ["over", ["state", "create", "confirm", "signin"]]);
});

//
// Connections that the test holds: what comes on them, and when, is its own to say.
//

function byHand(keyMark) {
  const connections = [];
  const notes = [];
  const connect = (onText, onClose) => {
    const own = { sent: [], isClosed: false, say: (line) => onText(`${line}\n`), type: onText, end: onClose };
    connections.push(own);
    return {
      send: (bytes) => own.sent.push(Buffer.from(bytes).toString()),
      close: () => { own.isClosed = true; },
    };
  };
  const operation = firstAccountOver(connect, { note: (line) => notes.push(line), keyMark });
  operation.subscribe(() => {});
  /** The newest connection, ready. */
  const next = () => {
    const own = connections.at(-1);
    own.say(SAID.ready);
    return own;
  };
  const label = () => labelOf(operation.current());
  /** As far as the key, and its connection. */
  const toKey = () => {
    if (label() === "asking") next().say(SAID.state.new);
    press(operation.current(), "create");
    const creation = next();
    creation.say(SAID.create.key);
    return creation;
  };
  return { connections, notes, operation, next, label, toKey, current: operation.current };
}

test("a_move_counts_once", () => {
  const { connections, current, label, toKey } = byHand();
  const creation = toKey();
  const key = current();
  key.confirm();
  key.confirm();
  key.leave();
  assert.deepEqual([label(), creation.sent.length, creation.isClosed], ["confirming", 2, false]);
  creation.say(SAID.confirm.again);
  const ready = current();
  press(ready, "create");
  press(ready, "create");
  assert.equal(connections.length, 3);
  const making = current();
  making.leave();
  press(current(), "create");
  making.leave();
  assert.deepEqual([label(), connections.at(-1).isClosed], ["making", false]);
});

test("a_minute_of_silence_is_told", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { connections, current, label, toKey } = byHand();
  const creation = toKey();
  current().confirm();
  const isSlowAfterAMinute = (state) => {
    t.mock.timers.tick(59_999);
    assert.equal(label(), state);
    t.mock.timers.tick(1);
    assert.equal(label(), `${state}, slow`);
  };
  isSlowAfterAMinute("confirming");
  creation.say(SAID.confirm.done);
  isSlowAfterAMinute("signingIn checking");
  // A step does not make up for it.
  creation.say(SAID.signin.starting);
  assert.equal(label(), "signingIn starting, slow");
  assert.deepEqual([creation.isClosed, creation.sent.length, connections.length], [false, 3, 2]);
  creation.say(SAID.signin.done);
  t.mock.timers.tick(24 * 60 * 60 * 1000);
  assert.equal(label(), "over");
});

test("nothing_is_cut_after_confirm", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { connections, next, current, label } = byHand();
  next().say(SAID.state.new);
  press(current(), "create");
  const making = current();
  const creation = next();
  creation.say(SAID.create.key);
  const key = current();
  key.confirm();
  const isUntouched = (state) => {
    making.leave();
    key.leave();
    t.mock.timers.tick(24 * 60 * 60 * 1000);
    assert.deepEqual([label(), creation.isClosed, connections.length], [`${state}, slow`, false, 2]);
  };
  isUntouched("confirming");
  creation.say(SAID.confirm.done);
  isUntouched("signingIn checking");
  // What cannot be read says nothing about a sign-in, and does not end it.
  creation.say("not a line of the service's");
  creation.say('{"step":"not known"}');
  isUntouched("signingIn checking");
  creation.say(SAID.signin.starting);
  isUntouched("signingIn starting");
});

test("a_lost_confirm_only_asks", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  for (const lose of [(c) => c.end(), (c) => c.say(SAID.confirm.unavailable), (c) => c.say("not json"), (c) => c.say("[]"), (c) => c.say('{"answer":"not known"}')]) {
    const { connections, current, label, toKey } = byHand();
    const creation = toKey();
    current().confirm();
    lose(creation);
    for (let i = 0; i < 5; i++) {
      const asking = connections.at(-1);
      asking.say(SAID.ready);
      assert.deepEqual([label(), asking.sent], ["confirming", ['{"op":"state"}\n']]);
      asking.end();
      t.mock.timers.tick(1000);
    }
    assert.deepEqual(creation.sent.slice(1), ['{"op":"confirm"}\n']);
    connections.at(-1).say(SAID.ready);
    connections.at(-1).say(SAID.state["not-new"]);
    t.mock.timers.tick(60_000);
    assert.deepEqual([label(), connections.length], ["over", 8]);
  }
});

test("a_state_that_is_not_answered_is_asked_again", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { connections, next, current, label, toKey } = byHand();
  /** The newest question, left with half an answer, is given up after 10 s, and the next one comes a second later. */
  const isAskedAgain = () => {
    const asking = connections.at(-1);
    const { length } = connections;
    asking.say(SAID.ready);
    asking.type('{"answer":');
    t.mock.timers.tick(9999);
    assert.deepEqual([asking.isClosed, connections.length], [false, length]);
    t.mock.timers.tick(1);
    assert.deepEqual([asking.isClosed, connections.length], [true, length]);
    t.mock.timers.tick(1000);
    assert.equal(connections.length, length + 1);
  };
  isAskedAgain();
  isAskedAgain();
  t.mock.timers.tick(8000);
  assert.deepEqual([label(), connections.at(-1).isClosed], ["notKnown", true]);
  current().askAgain();
  const creation = toKey();
  current().confirm();
  creation.say(SAID.confirm.done);
  creation.end();
  for (let i = 0; i < 10; i++) isAskedAgain();
  assert.equal(label(), "over");
  next().say(SAID.state["not-new"]);
  const { length } = connections;
  t.mock.timers.tick(60_000);
  assert.deepEqual([label(), connections.length], ["over", length]);
});

test("what_came_before_a_request_is_no_answer", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  // With a watcher that confirms while it is being told of the key, and without one.
  for (const isPressed of [true, false]) {
    for (const behind of [`${SAID.confirm.done}\n`, `${SAID.confirm.again}\n`, `${SAID.confirm.done}`, "x".repeat(5000)]) {
      const { connections, next, operation, label } = byHand();
      if (isPressed) operation.subscribe(() => operation.current().confirm?.());
      next().say(SAID.state.new);
      press(operation.current(), "create");
      const creation = next();
      creation.type(`${SAID.create.key}\n${behind}`);
      assert.deepEqual([label(), creation.sent.length, creation.isClosed, connections.length], ["ready refused noAnswer", 1, true, 2], behind.slice(0, 20));
    }
  }
  // Half a line that comes while the key is read: nothing is asked behind it.
  const reading = byHand();
  const held = reading.toKey();
  held.type('{"answer":"do');
  reading.current().confirm();
  assert.deepEqual([reading.label(), held.sent.length, held.isClosed], ["ready undone", 1, true]);
  // Behind `done` the account is there: the password is not sent, and the state is asked.
  const done = byHand();
  const confirmed = done.toKey();
  done.current().confirm();
  confirmed.type(`${SAID.confirm.done}\n${SAID.signin.done}\n`);
  assert.deepEqual([done.label(), confirmed.sent.length, confirmed.isClosed, done.connections.length], ["over", 2, true, 3]);
  // Behind the first line: this is not the service.
  const first = byHand();
  first.connections[0].type(`${SAID.ready}\n${SAID.state["not-new"]}\n`);
  assert.deepEqual([first.label(), first.connections[0].sent.length, first.connections[0].isClosed], ["asking", 0, true]);
});

test("only_a_known_end_ends_the_sign_in", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  for (const line of ['{"answer":"not known"}', '{"answer":"again"}', '{"answer":5}', '{"answer":null}']) {
    const { connections, next, current, label, toKey } = byHand();
    const creation = toKey();
    current().confirm();
    creation.say(SAID.confirm.done);
    creation.say(line);
    // The state is asked, and the sign-in's own connection is not cut.
    assert.deepEqual([label(), connections.length, creation.isClosed], ["over", 3, false], line);
    next().say(SAID.state.new);
    assert.deepEqual([label(), creation.isClosed], ["ready undone", true], line);
    press(current(), "create");
    creation.say(SAID.create.key);
    creation.end();
    assert.equal(label(), "making", line);
  }
});

test("a_watcher_that_throws_leaves_nothing_undone", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { connections, operation, current, label, toKey } = byHand();
  const creation = toKey();
  operation.subscribe(() => { throw new Error("the watcher's own"); });
  const own = { message: "the watcher's own" };
  assert.throws(() => current().confirm(), own);
  assert.deepEqual([label(), creation.sent.slice(1)], ["confirming", ['{"op":"confirm"}\n']]);
  assert.throws(() => creation.say(SAID.confirm.done), own);
  assert.deepEqual([label(), creation.sent.length], ["signingIn checking", 3]);
  assert.throws(() => creation.end(), own);
  assert.deepEqual([label(), connections.length], ["over", 3]);
});

test("a_late_answer_changes_nothing", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { next, current, label } = byHand();
  next().say(SAID.state.new);
  press(current(), "create");
  const first = next();
  current().leave();
  const isUnheard = (state) => {
    for (const line of [SAID.create.key, SAID.confirm.done, SAID.confirm.again, SAID.signin.showing, SAID.state["not-new"]]) first.say(line);
    first.end();
    assert.equal(label(), state);
  };
  isUnheard("ready");
  press(current(), "create");
  isUnheard("making");
  const second = next();
  second.say(SAID.create.key);
  isUnheard("key");
  current().confirm();
  isUnheard("confirming");
  second.say(SAID.confirm.done);
  isUnheard("signingIn checking");
  assert.equal(first.sent.length, 1);
});

test("the_sign_in_follows_on_the_same_connection", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { connections, current, toKey } = byHand();
  const creation = toKey();
  current().confirm();
  assert.equal(creation.sent.length, 2);
  creation.say(SAID.confirm.done);
  assert.deepEqual(creation.sent.slice(1), ['{"op":"confirm"}\n', `{"op":"signin","length":${Buffer.byteLength(PASSWORD)}}\n${PASSWORD}`]);
  assert.equal(connections.length, 2);
});

test("every answer to a sign-in that the service knows ends it", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const last = Object.entries(ANSWERS_BY_NAME).filter(([name, line]) => name.startsWith("signin-") && !("step" in line));
  assert.equal(last.length, 15);
  for (const [name, line] of last) {
    const { connections, notes, current, label, toKey } = byHand();
    const creation = toKey();
    current().confirm();
    creation.say(SAID.confirm.done);
    creation.say(JSON.stringify(line));
    // Its connection is the service's to close, and nothing more is asked.
    creation.end();
    assert.deepEqual([label(), connections.length, creation.isClosed], ["over", 2, false], name);
    assert.deepEqual(notes, [`the sign-in's answer: ${[line.answer, line.reason ?? line.at].filter(Boolean).join(" ")}`]);
  }
});

test("a_password_over_what_the_service_reads is refused here", () => {
  const { connections, next, current, label } = byHand();
  next().say(SAID.state.new);
  current().create(ANSWERS, "é".repeat(513));
  assert.deepEqual([label(), connections.length], ["ready refused password", 1]);
  current().create(ANSWERS, "é".repeat(512));
  assert.equal(label(), "making");
});

test("lines_cut_anywhere", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  for (const [line, before] of [[SAID.ready, undefined], [SAID.create.key, SAID.ready]]) {
    const whole = `${line}\n`;
    for (let at = 0; at <= whole.length; at++) {
      const { connections, next, current, label } = byHand();
      next().say(SAID.state.new);
      press(current(), "create");
      const creation = connections.at(-1);
      if (before) creation.say(before);
      creation.type(whole.slice(0, at));
      creation.type(whole.slice(at));
      assert.deepEqual([label(), creation.sent.length], [before ? "key" : "making", 1], `${line.slice(0, 20)} cut at ${at}`);
      if (before) assert.equal(current().recoveryKey, KEY);
    }
  }
  // Two in one piece, the second of which ends it.
  const { current, label, toKey } = byHand();
  const creation = toKey();
  current().confirm();
  creation.say(SAID.confirm.done);
  creation.type(`${SAID.signin.starting}\n${SAID.signin.showing}\n`);
  assert.equal(label(), "signingIn showing");
  creation.type(`${SAID.signin.showing}\n${SAID.signin.done}\n`);
  assert.equal(label(), "over");
  // No answer: a line that is too long, with its end or without, one of another form, and a first line that is not the service's.
  for (const bad of [`${"x".repeat(5000)}`, `{"answer":"key","recovery_key":"${"x".repeat(5000)}"}\n`, '{"answer":"key"}\n', "{\n", '{"answer":"done"}\n']) {
    const other = byHand();
    other.next().say(SAID.state.new);
    press(other.current(), "create");
    const bare = other.next();
    bare.type(bad);
    assert.deepEqual([other.label(), bare.isClosed], ["ready refused noAnswer", true], bad.slice(0, 20));
  }
  const stranger = byHand();
  stranger.connections[0].type(`{"answer":"new"}\n${SAID.ready}\n`);
  assert.deepEqual([stranger.label(), stranger.connections[0].isClosed, stranger.connections[0].sent.length], ["asking", true, 0]);
});

test("a_line_too_long_is_one_line", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const long = `${"x".repeat(9000)}${SAID.signin.done}\n`;
  for (let at = 0; at <= long.length; at += 100) {
    const { current, label, toKey } = byHand();
    const creation = toKey();
    current().confirm();
    creation.say(SAID.confirm.done);
    for (const piece of [long.slice(0, at), long.slice(at, at + 5000), long.slice(at + 5000)]) creation.type(piece);
    assert.equal(label(), "signingIn checking", `cut at ${at}`);
    creation.say(SAID.signin.starting);
    assert.equal(label(), "signingIn starting", `cut at ${at}`);
  }
  // Cut right at the answer that is its tail.
  const { current, label, toKey } = byHand();
  const creation = toKey();
  current().confirm();
  creation.say(SAID.confirm.done);
  creation.type("x".repeat(9000));
  creation.type(`${SAID.signin.done}\n`);
  assert.equal(label(), "signingIn checking");
});

test("a_refusal_before_a_reset_is_read", { timeout: 20_000 }, async (t) => {
  // As the service does for a name it does not take: the password's bytes are still unread when it
  // answers and closes. Node would have read them, so this server is Python's.
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const path = join(folder, "first-account");
  const server = spawn("python3", ["-I", "-c", `
import socket, sys
s = socket.socket(socket.AF_UNIX); s.bind(sys.argv[1]); s.listen(8); print("listening", flush=True)
while True:
    c, _ = s.accept(); c.sendall(b'${SAID.ready}\\n'); line = b""
    while not line.endswith(b"\\n"): line += c.recv(1)
    c.sendall(b'${SAID.state.new}\\n' if b'"state"' in line else b'${SAID.create.user}\\n'); c.close()
`, path], { stdio: ["ignore", "pipe", "inherit"] });
  t.after(async () => {
    server.kill();
    await rm(folder, { recursive: true, force: true });
  });
  await once(server.stdout, "data");
  const operation = firstAccountOver(connectTo(path), { note: () => {} });
  for (let i = 0; i < 50; i++) {
    const ended = new Promise((resolve) => {
      const stop = operation.subscribe(() => {
        const state = operation.current();
        if (state.kind === "ready" && (state.before || i === 0)) { stop(); resolve(state); }
      });
    });
    if (i > 0) press(operation.current(), "create");
    assert.equal(labelOf(await ended), i === 0 ? "ready" : "ready refused user");
  }
});

test("a_key_shown_before_is_named", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const synced = t.mock.method(fs, "fsyncSync");
  /** The program, started again. */
  const start = (where = folder) => byHand(keyMarkIn(where));
  const isNew = (one) => {
    one.next().say(SAID.state.new);
    return one.label();
  };

  // No key was shown: a refusal, a visit that was left, and one whose connection closed.
  const first = start();
  assert.equal(isNew(first), "ready");
  for (const end of [(c) => c.say(SAID.create.space), () => first.current().leave(), (c) => c.end()]) {
    press(first.current(), "create");
    end(first.next());
  }
  assert.deepEqual([readdirSync(folder), isNew(start())], [[], "ready"]);

  // One was: the mark is on the disk before anybody is told of the key, and has nothing in it.
  let there;
  first.operation.subscribe(() => {
    if (first.label() === "key") there = [readdirSync(folder), statSync(join(folder, "key-shown")).size, synced.mock.callCount()];
  });
  first.toKey();
  assert.deepEqual(there, [["key-shown"], 0, 2]);

  // Each start after it says so, until there is an account.
  assert.equal(isNew(start()), "ready undone");
  const again = start();
  t.mock.timers.tick(30_000);
  assert.equal(again.label(), "notKnown");
  again.current().askAgain();
  assert.equal(isNew(again), "ready undone");
  const over = start();
  over.next().say(SAID.state["not-new"]);
  assert.equal(over.label(), "over");

  // A folder that takes no mark: the key is shown all the same, and the log names no path.
  const nowhere = start(join(folder, "none"));
  nowhere.toKey();
  assert.deepEqual([nowhere.label(), nowhere.current().recoveryKey, nowhere.notes], ["key", KEY, ["that a key is shown could not be kept"]]);
  assert.equal(isNew(start(join(folder, "none"))), "ready");
});

test("the stand-in: a key that was shown before", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { state, tick } = shownOf(t, fakeFirstAccount({ isKeyShownBefore: true }));
  tick(10);
  assert.equal(labelOf(state()), "ready undone");
});

test("no_secret_is_told", async (t) => {
  const told = [];
  for (const name of ["log", "info", "warn", "error", "debug"]) t.mock.method(console, name, (...all) => told.push(all.join(" ")));
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const passwords = [PASSWORD, PLAIN_PASSWORD];
  const echoes = passwords.flatMap((password) => [
    { answer: password }, { answer: "unavailable", reason: password }, { answer: "failed", at: password }, { answer: KEY, reason: password }, { step: password },
  ]).map((line) => JSON.stringify(line));
  const lines = [undefined, "not json", SAID.create.key, ...echoes, ...["state", "create", "confirm", "signin"].flatMap((op) => Object.values(SAID[op]))];
  let count = 0;
  // Each line at each stage, and what follows it.
  for (const [stage, password] of ["making", "key", "confirming", "signingIn"].flatMap((stage) => passwords.map((password) => [stage, password]))) {
    for (const line of lines) {
      const { notes, connections, next, current } = byHand();
      const give = (connection, what) => (what === undefined ? connection.end() : connection.say(what));
      next().say(SAID.state.new);
      current().create(ANSWERS, password);
      const creation = next();
      if (stage !== "making") creation.say(SAID.create.key);
      if (stage === "confirming" || stage === "signingIn") current().confirm();
      if (stage === "signingIn") creation.say(SAID.confirm.done);
      give(creation, line);
      t.mock.timers.tick(60_000);
      if (connections.length > 2) assert.ok(connections.slice(2).every((one) => one.sent.every((text) => text === '{"op":"state"}\n')));
      told.push(...notes);
      count += notes.length;
    }
  }
  assert.ok(count > 20, `only ${count} lines were logged, so this shows little`);
  for (const line of told) {
    assert.ok(!passwords.some((password) => line.includes(password)) && !line.includes("example"), line);
  }
});

test("no_secret_is_kept", { timeout: 60_000 }, async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  // One for each creation, made here so that no string of this file is one.
  const passwordOf = (n) => Buffer.from(`${n}-tpek-${n}`).reverse().toString();
  const ready = (c) => c.say(SAID.ready);
  const toKey = (c) => { ready(c); c.say(SAID.create.key); };
  const toConfirm = (c, operation) => { toKey(c); operation.current().confirm(); };
  const WAYS = {
    "still being made": ready,
    "still waiting for the service to be ready": () => {},
    "left before the service was ready": (c, operation) => operation.current().leave(),
    "closed before the service was ready": (c) => c.end(),
    "refused": (c) => { ready(c); c.say(SAID.create.user); },
    "not new": (c) => { ready(c); c.say(SAID.create["not-new"]); },
    "left with the key": (c, operation) => { toKey(c); operation.current().leave(); },
    "closed with the key": (c) => { toKey(c); c.end(); },
    "confirm: again": (c, operation) => { toConfirm(c, operation); c.say(SAID.confirm.again); },
    "confirm: lost": (c, operation) => { toConfirm(c, operation); c.end(); },
    "signin is sent": (c, operation) => { toConfirm(c, operation); c.say(SAID.confirm.done); },
    "signin is sent, and a watcher throws": (c, operation) => {
      toConfirm(c, operation);
      operation.subscribe(() => { throw new Error("the watcher's own"); });
      assert.throws(() => c.say(SAID.confirm.done));
    },
  };
  // All of it stays reachable: the operations, and what the connections' ends would call.
  const reachable = Object.values(WAYS).map((go, n) => {
    const connections = [];
    const operation = firstAccountOver((onText, onEnd) => {
      connections.push({ say: (line) => onText(`${line}\n`), end: onEnd });
      return { send: () => {}, close: () => {} };
    }, { note: () => {} });
    operation.subscribe(() => {});
    connections[0].say(SAID.ready);
    connections[0].say(SAID.state.new);
    operation.current().create(ANSWERS, passwordOf(n));
    go(connections.at(-1), operation);
    return { operation, connections };
  });
  setFlagsFromString("--expose-gc");
  runInNewContext("gc")();
  let snapshot = "";
  for await (const piece of getHeapSnapshot()) snapshot += piece;
  const { strings } = JSON.parse(snapshot);
  const kept = Object.keys(WAYS).filter((name, n) => strings.some((one) => one.includes(passwordOf(n))));
  // Those that are needed still, which also shows that this finds one.
  assert.deepEqual(kept, ["still being made", "still waiting for the service to be ready"]);
  assert.equal(reachable.length, Object.keys(WAYS).length);
});

test("the_bytes_are_overwritten", { timeout: 20_000 }, async (t) => {
  const service = await startService(t, {});
  const written = [];
  const connect = (onText, onClose) => {
    const own = connectTo(service.path)(onText, onClose);
    return { ...own, send: (bytes) => { written.push(bytes); own.send(bytes); } };
  };
  const operation = firstAccountOver(connect, { note: () => {} });
  const { look } = follower(CONFIRMED, operation.current);
  await new Promise((resolve) => operation.subscribe(() => (operation.current().kind === "over" ? resolve() : look())));
  // One that cannot be written any more.
  const closed = connect(() => {}, () => {});
  closed.close();
  closed.send(Buffer.from(PASSWORD));
  await settled();
  assert.deepEqual([service.sent, service.wrong], [["state", "create", "confirm", "signin"], []]);
  assert.deepEqual(written.map((bytes) => bytes.every((byte) => byte === 0)), [true, true, true, true, true]);
  // In memory of their own: what is shared with others is not ours to overwrite.
  assert.ok(written.slice(0, 4).every((bytes) => bytes.buffer.byteLength === bytes.byteLength));
});

//
// The example of the page, as it is written there, over connections that the test holds.
//

test("the page's example: Back while it is made, and empty fields after an undone creation", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const page = readFileSync(new URL("../../../docs/proposals/first-account.md", import.meta.url), "utf8");
  const example = page.slice(page.indexOf("### A page of the setup")).match(/```tsx\n([\s\S]*?)\n```/)[1];
  const { connections, next, operation } = byHand();
  /** A field that keeps its own text, as the library's does. */
  const TextInput = ({ label, isDisabled, onChange }) => {
    const [text, setText] = React.useState("");
    return React.createElement("input", { label, text, isDisabled, onType: (typed) => { setText(typed); onChange(typed); } });
  };
  const known = {
    React, useRef: React.useRef, useState: React.useState, controller: (hook) => hook, t: ([text]) => text, TextInput, Tr: "text", Button: "button",
    useFirstAccount: () => React.useSyncExternalStore(operation.subscribe, operation.current),
    ...Object.fromEntries(["Waiting", "Layout", "Before", "KeyPage", "SigningIn", "NotKnown"].map((name) => [name, name.toLowerCase()])),
  };
  const exports = {};
  const { code } = transformSync(example, { loader: "tsx", format: "cjs", jsx: "transform" });
  const module = { exports };
  new Function("module", "exports", ...Object.keys(known), code)(module, exports, ...Object.values(known));
  const { AccountStep } = module.exports;
  let shown;
  const backs = [];
  act(() => { shown = render(React.createElement(AccountStep, { answers: ANSWERS, onBack: () => backs.push("back") })); });
  t.after(() => act(() => shown.unmount()));
  const fields = () => shown.root.findAllByType("input").map((field) => field.props.text);
  const button = (text) => shown.root.findAllByType("button").find((one) => one.findByType("text").props.children === text).props;
  const type = () => act(() => shown.root.findAllByType("input").forEach((field) => field.props.onType(PASSWORD)));

  act(() => next().say(SAID.state.new));
  assert.ok(button("Continue").isDisabled);
  act(() => button("Back").onPress());
  type();
  act(() => button("Continue").onPress());
  // Back ends the creation, and the page keeps what was typed.
  act(() => button("Back").onPress());
  assert.deepEqual([labelOf(operation.current()), connections.at(-1).isClosed, backs], ["ready", true, ["back"]]);
  assert.deepEqual([fields(), button("Continue").isDisabled], [[PASSWORD, PASSWORD], false]);
  // A refusal too.
  act(() => button("Continue").onPress());
  act(() => next().say(SAID.create.user));
  assert.deepEqual([fields(), button("Continue").isDisabled], [[PASSWORD, PASSWORD], false]);
  // The key and the end in one turn: the key is never drawn, and the fields are empty all the same. Twice.
  for (let i = 0; i < 2; i++) {
    act(() => button("Continue").onPress());
    act(() => {
      const creation = next();
      creation.say(SAID.create.key);
      creation.end();
    });
    assert.equal(labelOf(operation.current()), "ready undone");
    assert.deepEqual([fields(), button("Continue").isDisabled], [["", ""], true]);
    type();
  }
  act(() => button("Continue").onPress());
  act(() => next().say(SAID.create.key));
  act(() => shown.root.findByType("keypage").props.onConfirm());
  assert.equal(shown.root.findByType("signingin").props.isSlow, false);
  act(() => t.mock.timers.tick(60_000));
  assert.equal(shown.root.findByType("signingin").props.isSlow, true);
});
