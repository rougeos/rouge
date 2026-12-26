// The first account of a new computer (src/firstAccountOperation.ts): the checks that
// docs/proposals/first-account.md names, over a socket of the test's own, over the stand-in, and over
// connections that the test holds by hand. The lines are the service's own (firstAccountLines.mjs). Run
// with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { renameSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createElement } from "react";
import { act, create as render } from "react-test-renderer";
import { connectTo, firstAccountOver } from "../src/firstAccountOperation.ts";
import { fakeFirstAccount, sampleRecoveryKey } from "../src/firstAccountTesting.ts";
import { ANSWERS_BY_NAME, ASKED, KEY, SAID, STEPS_BEFORE } from "./firstAccountLines.mjs";

// The hook is rendered with no native host; the renderer's notice that it is deprecated is not of ours.
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const ANSWERS = { user: "ann", name: "Ann B.", language: "fr_CH.UTF-8", layout: "ch", variant: "fr" };
// Fewer characters than bytes.
const PASSWORD = "pässwörd 雪";

/** A state in a word, with what tells it from others of its kind. */
const labelOf = (state) => {
  if (state.kind === "ready" && state.before) return ["ready", state.before.kind, state.before.reason].filter(Boolean).join(" ");
  if (state.kind === "signingIn") return `signingIn ${state.step}`;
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
      const operation = firstAccountOver(connectTo(service.path), { note: () => {}, pauseMs: 1, askForMs: isSilent ? 1000 : 60_000 });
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
    let state, shown;
    const Shown = () => {
      state = setup.useFirstAccount();
      return null;
    };
    act(() => { shown = render(createElement(Shown)); });
    const { seen, look } = follower(presses, () => state);
    for (let i = 0; i < 1000; i++) {
      look();
      await new Promise(setImmediate);
      look();
      act(() => t.mock.timers.tick(1));
    }
    act(() => shown.unmount());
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

test("the stand-in: a stage that stays, a second key, and the time before an answer", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const setup = fakeFirstAccount({ signin: ["starting"], delayMs: 800 });
  let state, shown;
  const Shown = () => {
    state = setup.useFirstAccount();
    return null;
  };
  // In steps: a timer that is set by another counts from the end of a step.
  const tick = (ms) => {
    for (let i = 0; i < ms / 10; i++) act(() => t.mock.timers.tick(10));
  };
  act(() => { shown = render(createElement(Shown)); });
  tick(700);
  assert.equal(labelOf(state), "asking");
  tick(200);
  const keys = [];
  for (const move of ["leave", "confirm"]) {
    act(() => press(state, "create"));
    tick(900);
    keys.push(state.recoveryKey);
    act(() => press(state, move));
  }
  // None could be a real one, whose letters are these.
  for (const key of keys) assert.doesNotMatch(key, /^[bcdefghijklnrtuv-]*$/);
  assert.equal(new Set(keys).size, 2);
  for (let i = 0; i < 100; i++) tick(800);
  assert.equal(labelOf(state), "signingIn starting");
  act(() => shown.unmount());
});

//
// Connections that the test holds: what comes on them, and when, is its own to say.
//

function byHand() {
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
  const operation = firstAccountOver(connect, { note: (line) => notes.push(line) });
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
    assert.deepEqual([label(), creation.isClosed, connections.length], [state, false, 2]);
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

test("a_late_answer_changes_nothing", () => {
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

test("the_sign_in_follows_on_the_same_connection", () => {
  const { connections, current, toKey } = byHand();
  const creation = toKey();
  current().confirm();
  assert.equal(creation.sent.length, 2);
  creation.say(SAID.confirm.done);
  assert.deepEqual(creation.sent.slice(1), ['{"op":"confirm"}\n', `{"op":"signin","length":${Buffer.byteLength(PASSWORD)}}\n${PASSWORD}`]);
  assert.equal(connections.length, 2);
});

test("every answer to a sign-in that the service knows ends it", () => {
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
  const whole = `${SAID.ready}\n${SAID.create.key}\n`;
  for (let at = 0; at <= whole.length; at++) {
    const { connections, next, current, label } = byHand();
    next().say(SAID.state.new);
    press(current(), "create");
    connections.at(-1).type(whole.slice(0, at));
    connections.at(-1).type(whole.slice(at));
    assert.deepEqual([label(), current().recoveryKey, connections.at(-1).sent.length], ["key", KEY, 1], `cut at ${at}`);
  }
  // Two in one piece, the second of which ends it.
  const { current, label, toKey } = byHand();
  const creation = toKey();
  current().confirm();
  creation.type(`${SAID.confirm.done}\n${SAID.signin.starting}\n`);
  assert.equal(label(), "signingIn starting");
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

test("no_secret_is_told", async (t) => {
  const told = [];
  for (const name of ["log", "info", "warn", "error", "debug"]) t.mock.method(console, name, (...all) => told.push(all.join(" ")));
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const lines = [undefined, "not json", SAID.create.key, `{"answer":"${KEY}","reason":"${PASSWORD}"}`, ...["state", "create", "confirm", "signin"].flatMap((op) => Object.values(SAID[op]))];
  let count = 0;
  // Each line at each stage, and what follows it.
  for (const stage of ["making", "key", "confirming", "signingIn"]) {
    for (const line of lines) {
      const { notes, connections, next, current } = byHand();
      const give = (connection, what) => (what === undefined ? connection.end() : connection.say(what));
      next().say(SAID.state.new);
      press(current(), "create");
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
    assert.ok(!line.includes(PASSWORD) && !line.includes(KEY) && !line.includes("example"), line);
  }
});
