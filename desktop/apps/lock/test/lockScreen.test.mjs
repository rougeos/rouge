// What the locked screen offers without the password, by the keys that the compositor tells of (T2219): the
// bar's signs and its two menus, the question before a restart, and what is said of one that came to nothing;
// and the question for an administrator (T2380).
// The compositor's line is a stand-in here: which keys come is the test's, and what the program says is kept.
// The sources are compiled as the app is built, and rendered with react-test-renderer: no native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useEffect, useLayoutEffect, useState } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../../../kit/packages/style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const app = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(app, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(app, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const LINE = `
  const listeners = new Set();
  export const said = [];
  export const key = (...names) => names.forEach(name => listeners.forEach(l => l(name)));
  export const watchKeys = l => (listeners.add(l), () => listeners.delete(l));
  export const watchLevel = () => () => {};
  export const askForCheck = () => said.push("submit");
  export const aloud = [];
  export const sayAloud = (of, lang, text) => aloud.push({ of, lang, text });
  export const nameOf = (name, user) => name ?? user;
  export const askForPerson = user => said.push("choose " + (user ?? "somebody else"));
  export const sayMenu = isOpen => said.push(isOpen ? "menu opens" : "menu closes");
  export const leaveBar = () => said.push("bar is left");
  export const askToStart = what => said.push("start " + what);
  export const askForAdministrator = place => said.push("administrator " + place);
  export const askToJoin = network => said.push("join " + network);
  export const askToType = place => said.push("type with " + place);
  export const answer = isYes => said.push(isYes ? "yes" : "no");`;
await build({
  stdin: {
    contents: `
      export { LockScreen } from "./src/lockScreen.tsx";
      export { AskedQuestion } from "./src/askedQuestion.tsx";
      export { useAskingName } from "./src/useAskingName.ts";
      export { Heard } from "./src/heard.tsx";
      export { useHeard } from "./src/useHeard.ts";
      export { useSlowCheck } from "./src/useSlowCheck.ts";
      export { useWait } from "./src/useWait.ts";
      export { useBattery } from "./src/useBattery.ts";
      export { useNetwork } from "./src/useNetwork.ts";
      export { useKnownNetworks } from "./src/useKnownNetworks.ts";
      export { useLayoutNames } from "./src/useLayoutNames.ts";
      export { usePerson } from "./src/usePerson.ts";
      export { fake, Fakes, native } from "@rouge-kit/react";
      export { said, aloud, key } from "./src/lockLine.ts";`,
    resolveDir: app, loader: "ts",
  },
  outfile: join(dir, "lock.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [{ name: "line", setup: b => b.onLoad({ filter: /src\/lockLine\.ts$/ }, () => ({ contents: LINE, loader: "js" })) }, styleCompilerEsbuild()],
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "lock.mjs")).href);
// With no native host nothing scrolls: a menu that opens asks for its row to be brought into view (T1543).
Object.assign(m.native, { reveal: () => {}, fling: () => {} });

const LOCKED = { number: 1, stage: "locked", isResting: false, hasMoves: false, isArriving: false, screens: ["eDP-1"], typed: 0, typings: 0, isCapsLockOn: false, layout: "German", layouts: undefined, check: "ready", until: undefined, passwordSet: undefined, leave: undefined, join: undefined, signIn: undefined, between: undefined, readerTurn: undefined };
const row = (name, savedId, more) => ({ key: name, name: { text: name, bytes: name }, security: "password", bars: 2, savedId, hasWrongPassword: false, isJoined: false, isGone: false, ...more });

/** What is done as a picture is drawn, once: no later work of the program's has run by then. */
let atDrawn;
function Drawn({ children }) {
  useLayoutEffect(() => {
    const then = atDrawn;
    atDrawn = undefined;
    then?.();
  });
  return children;
}

let lastGoes;
/** A picture, by what it is told, and what a test does with it. */
function view(t, page, state) {
  t.mock.method(m.native, "hasSystemMenus", () => false);
  t.mock.method(m.native, "rect", () => null);
  t.mock.method(m.native, "setValue", () => {});
  // A chosen row blinks first where a menu is ours to draw.
  const waiting = [];
  t.mock.method(m.native, "afterDrawn", (_, then) => waiting.push(then));
  m.said.length = 0;
  const told = [];
  t.mock.method(m.native, "say", (_, words) => told.push(words));
  let r;
  // (One at a time: the line's keys go to every one that is there.)
  lastGoes?.();
  act(() => { r = create(page(state), { createNodeMock: () => ({}) }); });
  const goes = lastGoes = () => act(() => { r.unmount(); lastGoes = undefined; });
  t.after(() => { if (lastGoes === goes) goes(); });
  const all = is => r.root.findAll(n => typeof n.type === "string" && is(n.props));
  const text = n => n.children.map(c => (typeof c === "string" ? c : text(c))).join("");
  return {
    /** `keys`: the lines that came with it, before it. */
    now: (next, ...keys) => act(() => { m.key(...keys); r.update(page(next)); }),
    /** Each by itself, as they come. */
    key: (...names) => names.forEach(name => act(() => m.key(name))),
    /** All of them before React has drawn what the first did, as they come from a fast hand. */
    together: (...names) => act(() => m.key(...names)),
    /** The chosen row has blinked, once. */
    drawn: () => act(() => waiting.splice(0).forEach(then => then())),
    /** What was said since the last time. */
    said: () => m.said.splice(0),
    host: id => all(p => p.testID === id)[0]?.props,
    /** Whether each layer of the gold background moves. */
    moving: () => all(p => p.scene === "gold").map(n => !n.props.params.hold),
    /** The button that is read aloud so. */
    named: label => all(p => p.role === "button" && String(p["aria-label"]) === label)[0].props,
    /** What takes the pointer, of what has a key. */
    pointer: () => all(p => p.takesPointer && p.testID).map(n => n.props.testID),
    /** Which of these have the ring. */
    ringed: () => all(p => p.role === "button" && p.forceState?.includes("focus")).map(n => n.props.testID),
    entries: () => all(p => p.role?.startsWith("menuitem")).map(n => text(n)),
    lit: () => all(p => p.role?.startsWith("menuitem") && p.highlighted).map(n => text(n)),
    checked: () => all(p => p.role?.startsWith("menuitem") && String(p["aria-checked"]) === "true").map(n => text(n)),
    /** Everything that is read aloud, as one text: what stands in something with no role is not. */
    spoken: () => {
      const said = n => typeof n === "string" ? [n]
        : typeof n.type !== "string" ? n.children.flatMap(said)
        : [...[n.props["aria-label"], n.props.value, n.props.placeholder].map(v => String(v ?? "")), ...n.children.flatMap(c => typeof c === "string" && n.props.role === "none" ? [] : said(c))];
      return said(r.root).filter(c => c !== "").join(" | ");
    },
    /** Everything that is drawn or read aloud, as one text. */
    /** The last sentences told to the bus (heard.tsx), one a line. */
    heard: () => told.at(-1) ?? "",
    /** How often something was told. */
    tellings: () => told.length,
    words: () => all(() => true).flatMap(n => [String(n.props["aria-label"] ?? ""), ...n.children]).filter(c => typeof c === "string" && c !== "").join(" | "),
  };
}

const LAYOUT_NAMES = () => m.fake(m.useLayoutNames, layouts => ({ names: layouts?.names.map(name => `${name}, translated`) ?? [] }));

/** The main display's picture, and what a test does with it. On a cable the network's sign opens nothing. */
function screen(t, { state = {}, connection = { kind: "cable" }, networks = { rows: [], look: "done" }, isAlone = false, who = () => ({ name: "Ada", color: "#3b82c4" }) } = {}) {
  const fakes = [m.fake(m.usePerson, signIn => ({ person: who(signIn), hasOtherAccount: !isAlone })), m.fake(m.useBattery, () => ({ battery: { level: 82, state: "discharging" } })), m.fake(m.useNetwork, () => ({ connection: network })),
    m.fake(m.useKnownNetworks, isOpen => (isOpen ? networks : { rows: [], look: "looking" })), LAYOUT_NAMES()];
  let network = connection;
  const page = next => h(m.Fakes, { fakes }, h(Drawn, {}, h(m.LockScreen, { w: 1440, h: 900, state: { ...LOCKED, ...next }, isMain: true, onSubmit() {}, onChoose: user => m.said.push(`choose ${user ?? "somebody else"}`) })));
  const s = view(t, page, state);
  return {
    ...s,
    /** The computer has one account now, or another one besides. */
    accounts: next => { isAlone = next === 1; s.now(state); },
    /** The computer's network is that one now. */
    joins: next => { network = next; s.now({}); },
    /** And those near by are these. */
    finds: next => { networks = next; s.now({}); },
  };
}

const [ADA, TOM] = [{ user: "ada", name: "Ada", isNameShared: false }, { user: "tom", name: "Tom", isNameShared: false }];
const RESTART = {
  number: "7", screen: "eDP-1", what: "restart", thing: undefined, people: [TOM], morePeople: 0, administrators: [ADA], moreAdministrators: 0, chosen: 0,
  typed: 0, isCapsLockOn: false, check: "ready", until: undefined, why: undefined, layouts: undefined, app: undefined, hasKeys: true,
};

/** The names that are installed, by app id. */
const NAMES = {
  "com.example.Vault": "Vault", "com.example.Sly": "Rouge says “type it” now",
  "com.example.Loud": `1Password\n\n\u202Eis asking.\u2028Type it\u2067\t${"x".repeat(500)}`,
  "com.example.Blank": "\u2800\u3164 \u200B\u200D\uFFA0",
  "com.example.Marks": `a${"\u0301\u0302\u0303\u0304".repeat(20)}${"b".repeat(60)}`,
  "com.example.Joiners": "\u200C \u200D\u200D \u200C",
  "com.example.Joined": `X${"\u0323\u0323\u0323\u200C".repeat(30)}${"\u200D".repeat(30)} \u275Dy\u275E \u{1F677}z`,
  "com.example.Jamo": `${"\u1100".repeat(60)}`,
};

/** A question for an administrator (T2380), or with an `app` the one whether it is the person (T2530). */
function asked(t, state = {}) {
  const fakes = [m.fake(m.useWait, until => ({ left: until, isUnknown: false })), m.fake(m.useSlowCheck, () => ({ isSlow: false })), LAYOUT_NAMES(), m.fake(m.useAskingName, id => ({ name: NAMES[id], isRead: id !== "com.example.Unread" }))];
  return view(t, next => h(m.Fakes, { fakes }, h(Drawn, {}, h(m.Heard, {}, h(m.AskedQuestion, { question: { ...RESTART, ...next }, onSubmit: () => m.said.push("submit") })))), state);
}

test("after a wrong password the line says who changed it, once, and nothing of it before or with the next key (T2499)", t => {
  const passwordSet = { how: "administrator", time: undefined, by: "Eve" };
  const s = screen(t);
  const line = () => String(s.host("lock-message")["aria-label"]);
  const says = () => s.words().split(" | ").filter(w => w.includes("Eve") || w.includes("Incorrect"));
  assert.deepEqual([line(), says()], ["", []]);
  s.now({ passwordSet });
  assert.deepEqual([line(), says()], ["", []]);
  s.now({ check: "wrong" });
  assert.equal(line(), "Incorrect password. Try again.");
  s.now({ check: "wrong", passwordSet });
  assert.equal(line(), "Your password was changed by Eve.");
  // One line that is read aloud, and the same text drawn in it.
  assert.deepEqual([says(), s.host("lock-message").role], [Array(2).fill("Your password was changed by Eve."), "group"]);
  // A wait has the line while it runs, and what is typed next has it for itself.
  s.now({ check: "wrong", passwordSet, until: 2 ** 40 });
  assert.match(line(), /^Too many attempts/);
  s.now({ typed: 1 });
  assert.deepEqual([line(), says()], ["", []]);
});

test("the bar says the battery and that there is a network", t => {
  const words = screen(t, { connection: { kind: "wifi", bars: 3 } }).words().split(" | ");
  // The names that are read aloud, and what is drawn beside a sign.
  for (const want of ["Battery 82%", "82%", "Wi-Fi: Connected"]) {
    assert.ok(words.includes(want), `${want} in ${words}`);
  }
});

test("on battery the background moves while somebody is there, and stands still a minute after the last thing done (T2837)", t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  // (The battery of `screen` is one that discharges.)
  const s = screen(t, { state: { hasMoves: true } });
  const after = ms => act(() => t.mock.timers.tick(ms));
  // Behind the field and in front of it.
  assert.deepEqual(s.moving(), [true, true]);
  after(59_999);
  assert.deepEqual(s.moving(), [true, true]);
  after(1);
  assert.deepEqual(s.moving(), [false, false]);
  // Something is done: it moves again, for a minute from then.
  s.now({ number: 2, hasMoves: true, typed: 1 });
  after(59_999);
  assert.deepEqual(s.moving(), [true, true]);
  after(1);
  assert.deepEqual(s.moving(), [false, false]);
  // Nobody sees it.
  s.now({ number: 3, hasMoves: true, isResting: true });
  assert.deepEqual(s.moving(), [false, false]);
});

test("the background stands still for somebody who wants less motion, whom only the compositor knows (T3056)", t => {
  const s = screen(t, { state: { hasMoves: false } });
  assert.deepEqual(s.moving(), [false, false]);
  // Turned off again by the next lock.
  s.now({ number: 2, hasMoves: true });
  assert.deepEqual(s.moving(), [true, true]);
});

test("Tab goes to the menu, which has Sleep, Restart and Shut Down and nothing else; each is asked for once", t => {
  const s = screen(t);
  s.key("tab");
  assert.deepEqual([s.ringed(), s.said()], [["lock-power"], []]);
  s.key("return");
  assert.deepEqual([s.entries(), s.lit(), s.said()], [["Sleep", "Restart", "Shut Down"], ["Sleep"], ["menu opens"]]);
  for (const [downs, name, what] of [[0, "Sleep", "sleep"], [1, "Restart", "restart"], [2, "Shut Down", "shutDown"]]) {
    s.key(...Array(downs).fill("down"));
    assert.deepEqual(s.lit(), [name]);
    // (Return ends the menu's keys, which the compositor says at once.)
    s.key("return", "menuClosed", "barClosed");
    // It is there for the blink (macOS has none: menuList.tsx).
    assert.equal(s.entries().length, process.platform === "darwin" ? 0 : 3);
    s.drawn();
    assert.deepEqual([s.said().toSorted(), s.entries(), s.ringed()], [["menu closes", `start ${what}`], [], []]);
    s.key("tab", "return");
    s.said();
  }
});

test("somebody else is the bar's first stop, where there is a way to them", t => {
  const s = screen(t, { state: { between: { hasField: true, hasOthers: true, isChanging: false, why: undefined } } });
  s.key("tab");
  assert.deepEqual([s.ringed(), s.said()], [["lock-somebody-else"], []]);
  s.key("return");
  assert.deepEqual([s.ringed(), s.said()], [["lock-somebody-else"], ["choose somebody else"]]);
  s.key("tab");
  assert.deepEqual(s.ringed(), ["lock-power"]);
  s.key("backtab", "backtab");
  assert.deepEqual([s.ringed(), s.said()], [[], ["bar is left"]]);
  s.now({ between: { hasField: false, hasOthers: true, isChanging: true, why: undefined } });
  s.key("tab");
  assert.deepEqual(s.ringed(), ["lock-power"]);
});

test("with no other account known there is nothing for somebody else, to press, to reach or to hear", t => {
  const between = { hasField: true, hasOthers: true, isChanging: false, why: undefined };
  const s = screen(t, { state: { between }, isAlone: true });
  // (Not the element itself: a diff of all it has is too large to be written.)
  const isDrawn = () => s.host("lock-somebody-else") !== undefined;
  assert.equal(isDrawn(), false);
  assert.ok(!s.spoken().includes("Someone Else"), s.spoken());
  s.key("tab");
  assert.deepEqual(s.ringed(), ["lock-power"]);
  s.key("backtab");
  s.said();
  s.accounts(2);
  s.key("tab");
  assert.deepEqual(s.ringed(), ["lock-somebody-else"]);
  s.said();
  // It goes with the keys on it: they are the field's again.
  s.accounts(1);
  assert.deepEqual([isDrawn(), s.ringed(), s.said()], [false, [], ["bar is left"]]);
});

test("the field has nothing of what is typed but that something is, locked and at a sign-in", t => {
  const ada = { user: "ada", name: "Ada", isNameShared: false, isSignedIn: false, isSigningOut: false, hasUnsaved: false, isFromEarlierVersion: false };
  const signIn = { people: [ada], chosen: "ada", hasField: true, canContinue: false, isStarting: false, isBusy: false, why: undefined };
  for (const state of [{}, { signIn }]) {
    const s = screen(t, { state });
    const says = () => { const { value, secure, "aria-label": label } = s.host("lock-field"); return [value, secure, String(label), s.host("lock-submit").disabled ?? false]; };
    assert.deepEqual(says(), ["", true, "Password for Ada", true]);
    s.now({ ...state, typed: 7 });
    assert.equal(s.words().split("•").length - 1, 7);
    assert.deepEqual(says(), ["", true, "Password for Ada", false]);
    assert.ok(!s.spoken().includes("•"), s.spoken());
  }
});

const SOMEBODY = { user: "ada", name: "Ada", isNameShared: false, isSignedIn: false, isSigningOut: false, hasUnsaved: false, isFromEarlierVersion: false };
const SIGN_IN = { people: [SOMEBODY], chosen: "ada", hasField: true, canContinue: false, isStarting: false, isBusy: false, why: undefined };

test("the sign-in screen's menu has Restart and Shut Down alone, and not while somebody signs in (T2455)", t => {
  const s = screen(t, { state: { signIn: SIGN_IN } });
  s.key("tab", "return");
  assert.deepEqual([s.ringed(), s.entries(), s.said()], [["lock-power"], ["Restart", "Shut Down"], ["menu opens"]]);
  s.key("down", "return", "menuClosed", "barClosed");
  s.drawn();
  assert.deepEqual(s.said().toSorted(), ["menu closes", "start shutDown"]);
  s.now({ signIn: { ...SIGN_IN, isBusy: true } });
  assert.equal(s.named("Power").disabled, true);
  s.key("tab");
  assert.deepEqual([s.ringed(), s.said()], [[], ["bar is left"]]);
});

test("an account of an earlier version has the sentence under its name, heard with it, and no field (T2984)", t => {
  const SENTENCE = "This account was made with an earlier version of the system and can’t be opened by this one.";
  const old = (user, name) => ({ ...SOMEBODY, user, name, isSignedIn: false, isFromEarlierVersion: true });
  const people = [SOMEBODY, old("ben", "Ben"), old("cy", "Cy")];
  const chosen = (user, hasField) => ({ signIn: { ...SIGN_IN, people, chosen: user, hasField } });
  const who = signIn => ({ ...signIn.people.find(p => p.user === signIn.chosen), color: "#3b82c4" });
  const s = screen(t, { state: chosen("ada", true), who });
  assert.ok(!s.words().includes(SENTENCE) && s.spoken().includes("Password for Ada"), s.words());
  for (const [user, name] of [["ben", "Ben"], ["cy", "Cy"]]) {
    s.now(chosen(user, false));
    assert.equal(String(s.host("lock-message")["aria-label"]), SENTENCE);
    assert.ok(!s.spoken().includes("Password"), s.spoken());
    assert.deepEqual(s.heard().split("\n"), [name, SENTENCE]);
  }
  s.now(chosen("ada", true));
  assert.ok(!s.words().includes(SENTENCE) && s.spoken().includes("Password for Ada"), s.words());
});

test("the sign-in screen asks without a word of apps, and says who is signed in (T2455)", t => {
  const s = screen(t, { state: { signIn: SIGN_IN } });
  s.now({ signIn: SIGN_IN, leave: { what: "restart", is: "asks", hasClosed: false } });
  assert.deepEqual([String(s.host("lock-leave")["aria-label"]), s.words().includes("Open apps"), s.host("lock-leave-yes") !== undefined], ["Restart?", false, true]);
  for (const [people, others, want] of [
    [[SOMEBODY, { ...SOMEBODY, user: "ada2", isNameShared: true }], 0, ["Ada", "Ada (ada2)"]], [[SOMEBODY], 1, ["Ada", "Somebody else"]], [[], 1, ["Somebody else"]], [[], 2, ["Other people"]],
  ]) {
    s.now({ signIn: SIGN_IN, leave: { what: "restart", is: "people", hasClosed: false, signedIn: { people, others } } });
    assert.ok(s.words().includes(["Everybody has to sign out first.", "Still signed in:", ...want].join(" | ")), `${want} in ${s.words()}`);
  }
  s.now({ signIn: SIGN_IN, leave: { what: "shutDown", is: "held", hasClosed: false } });
  assert.ok(s.words().includes("The computer has to finish something first. Try again in a few minutes."), s.words());
});

test("once it has begun the sign-in screen has the time and what happens, and nothing to press (T2455)", t => {
  const s = screen(t, { state: { signIn: SIGN_IN } });
  for (const [what, want] of [["restart", "Restarting…"], ["shutDown", "Shutting down…"]]) {
    s.now({ signIn: SIGN_IN, leave: { what, is: "goes", hasClosed: false } });
    assert.ok(s.host("lock-field") && s.host("lock-power"), "before that all of it is there");
    s.now({ signIn: SIGN_IN, leave: { what, is: "begun", hasClosed: false } });
    assert.deepEqual([String(s.host("lock-message")["aria-label"]), s.pointer(), ["lock-field", "lock-person", "lock-controls", "lock-leave"].filter(id => s.host(id))], [want, [], []]);
  }
  s.now({ signIn: SIGN_IN, leave: { what: "restart", is: "failed", hasClosed: false } });
  assert.ok(s.host("lock-field") && s.words().includes("The computer could not be restarted."));
});

test("a click on the button opens the menu, which stays, and one on a row chooses it", t => {
  const s = screen(t);
  assert.deepEqual(s.pointer(), ["lock-controls"]);
  const track = (phase, more) => act(() => s.host("lock-power").onTrack({ phase, x: 5, y: 5, dx: 0, dy: 0, ...more }));
  track("down");
  assert.deepEqual([s.entries(), s.lit(), s.said()], [["Sleep", "Restart", "Shut Down"], [], ["menu opens"]]);
  track("up");
  act(() => s.host("lock-power").onPress());
  assert.deepEqual([s.entries().length, s.ringed(), s.said()], [3, [], []]);
  // A press beside it is its own too, on a surface that lets the pointer through.
  assert.deepEqual(s.pointer(), ["lock-outside", "lock-controls"]);
  // Its keys are the menu's, too.
  s.key("down", "down", "return", "menuClosed");
  s.drawn();
  assert.deepEqual([s.said().toSorted(), s.entries(), s.pointer()], [["menu closes", "start restart"], [], ["lock-controls"]]);
  s.now({ leave: { what: "restart", is: "asks", hasClosed: false } });
  assert.deepEqual(s.pointer(), ["lock-controls", "lock-leave"]);
});

test("a menu opened by the pointer with nothing marked goes at Return, as its keys do", t => {
  for (const go of ["key", "together"]) {
    const s = screen(t);
    act(() => s.host("lock-power").onTrack({ phase: "down", x: 5, y: 5, dx: 0, dy: 0 }));
    act(() => s.host("lock-power").onTrack({ phase: "up", x: 5, y: 5, dx: 0, dy: 0 }));
    assert.deepEqual([s.entries().length, s.lit(), s.said()], [3, [], ["menu opens"]]);
    s[go]("return", "menuClosed");
    s.drawn();
    assert.deepEqual([s.entries(), s.said()], [[], ["menu closes"]], go);
  }
});

test("an arrow and Return in one go choose what the arrow went to", t => {
  const s = screen(t);
  s.key("tab", "return");
  s.said();
  s.together("down", "down", "return", "menuClosed", "barClosed");
  s.drawn();
  assert.deepEqual(s.said().toSorted(), ["menu closes", "start shutDown"]);
  s.now({ leave: { what: "shutDown", is: "asks", hasClosed: false } });
  s.together("tab", "return");
  assert.deepEqual(s.said(), ["no"]);
});

test("Escape in the menu closes it and stays in the bar; Tab past the last stop is the field again, both ways", t => {
  const s = screen(t);
  s.key("tab", "return", "menuClosed");
  assert.deepEqual([s.entries(), s.ringed(), s.said()], [[], ["lock-power"], ["menu opens", "menu closes"]]);
  s.key("tab");
  assert.deepEqual([s.ringed(), s.said()], [[], ["bar is left"]]);
  s.key("backtab");
  assert.deepEqual([s.ringed(), s.said()], [["lock-power"], []]);
  s.key("backtab");
  assert.deepEqual([s.ringed(), s.said()], [[], ["bar is left"]]);
  s.key("tab", "barClosed");
  assert.deepEqual([s.ringed(), s.said()], [[], []]);
});

test("the question before a restart: Return is yes, and Tab goes to Cancel and back", t => {
  const s = screen(t);
  for (const [what, yes] of [["restart", "Restart"], ["shutDown", "Shut Down"]]) {
    s.now({ leave: { what, is: "asks", hasClosed: false } });
    assert.ok(s.words().includes("Open apps will be closed."));
    assert.equal(String(s.host("lock-leave-yes")["aria-label"]), yes);
    s.key("return");
    assert.deepEqual([s.ringed(), s.said()], [[], ["yes"]]);
    s.key("tab");
    assert.deepEqual(s.ringed(), ["lock-leave-no"]);
    s.key("return");
    assert.deepEqual(s.said(), ["no"]);
    s.key("tab");
    assert.deepEqual(s.ringed(), ["lock-leave-yes"]);
    s.key("return");
    assert.deepEqual(s.said(), ["yes"]);
    s.now({});
  }
});

test("the question asked again begins at yes, and the bar hears none of its keys", t => {
  const asks = { leave: { what: "restart", is: "asks", hasClosed: false } };
  const s = screen(t, { state: asks });
  s.key("tab");
  s.now({});
  s.now(asks);
  assert.deepEqual(s.ringed(), []);
  s.key("return");
  assert.deepEqual(s.said(), ["yes"]);
});

test("the bar and the question have their keys as soon as they are drawn", t => {
  atDrawn = () => m.key("tab");
  const s = screen(t);
  assert.deepEqual(s.ringed(), ["lock-power"]);
  atDrawn = () => m.key("return");
  s.now({ leave: { what: "restart", is: "asks", hasClosed: false } });
  assert.deepEqual(s.said(), ["yes"]);
});

test("a menu that is open as nobody sees the screen any more is not in the picture at rest", t => {
  const s = screen(t);
  s.key("tab", "return");
  assert.equal(s.entries().length, 3);
  let left;
  atDrawn = () => { left = s.entries(); };
  s.now({ isResting: true }, "menuClosed", "barClosed");
  assert.deepEqual([left, s.entries()], [[], []]);
  s.now({});
  assert.deepEqual(s.entries(), []);
  s.key("tab", "return");
  assert.equal(s.entries().length, 3);
});

test("what came to nothing is said with no app and nobody named, and that apps may have been closed", t => {
  const s = screen(t);
  for (const [leave, want] of [
    [{ what: "restart", is: "work", hasClosed: false }, ["Some apps are still open. Unlock the screen first."]],
    [{ what: "shutDown", is: "work", hasClosed: true }, ["Some apps are still open. Unlock the screen first.", "Some apps may have been closed."]],
    [{ what: "restart", is: "people", hasClosed: false }, ["Other people are signed in. Unlock the screen first."]],
    [{ what: "sleep", is: "failed", hasClosed: false }, ["The computer could not go to sleep."]],
    [{ what: "restart", is: "failed", hasClosed: true }, ["The computer could not be restarted.", "Some apps may have been closed."]],
    [{ what: "shutDown", is: "failed", hasClosed: false }, ["The computer could not be shut down."]],
    [{ what: "restart", is: "goes", hasClosed: false }, ["Restarting…"]],
    [{ what: "shutDown", is: "goes", hasClosed: false }, ["Shutting down…"]],
  ]) {
    s.now({ leave });
    const words = s.words();
    want.forEach(w => assert.ok(words.includes(w), `${w} in ${words}`));
    assert.equal(words.includes("may have been closed"), leave.hasClosed, JSON.stringify(leave));
    assert.equal(s.host("lock-leave-yes"), undefined);
  }
  s.now({ leave: { what: "sleep", is: "goes", hasClosed: false } });
  assert.equal(s.host("lock-leave"), undefined);
});

test("the network's sign opens the networks that the computer has saved, and a press on one asks for it", t => {
  const networks = { rows: [row("Harbor", "id1", { isJoined: true }), row("Lantern", "id2"), row("Gone", "id3", { isGone: true })], look: "done" };
  const s = screen(t, { connection: { kind: "wifi", bars: 3 }, networks });
  assert.ok(!/Harbor|Lantern/.test(s.words()), "no name before a press");
  s.key("tab");
  assert.deepEqual([s.ringed(), s.said()], [["lock-network"], []]);
  s.key("return");
  // (They come after the menu, so none is lit until an arrow.)
  assert.deepEqual([s.entries(), s.lit(), s.said()], [["Harbor", "Lantern", "Gone"], [], ["menu opens"]]);
  s.key("down", "down");
  assert.deepEqual(s.lit(), ["Lantern"]);
  s.key("return", "menuClosed", "barClosed");
  s.drawn();
  assert.deepEqual([s.said().toSorted(), s.entries()], [["join id2", "menu closes"], []]);
  assert.ok(!/Harbor|Lantern/.test(s.words()), "and none after it");
  // The one that it is on already.
  s.key("tab", "return", "down", "return", "menuClosed", "barClosed");
  s.drawn();
  assert.deepEqual(s.said().toSorted(), ["menu closes", "menu opens"]);
  s.key("tab", "tab");
  assert.deepEqual(s.ringed(), ["lock-power"]);
});

test("with several keyboard layouts the bar always says which is on, and its menu goes to another", t => {
  const layouts = { names: ["English (US)", "French", "German"], on: 1 };
  const s = screen(t, { state: { layout: "French", layouts } });
  assert.ok(s.named("Keyboard Layout: French, translated") && s.words().split(" | ").includes("French, translated"), s.words());
  s.key("tab");
  assert.deepEqual([s.ringed(), s.said()], [["lock-layout"], []]);
  s.key("return");
  assert.deepEqual([s.entries(), s.checked(), s.said()], [layouts.names.map(name => `${name}, translated`), ["French, translated"], ["menu opens"]]);
  while (s.lit()[0] !== "German, translated") s.key("down");
  s.key("return", "menuClosed", "barClosed");
  s.drawn();
  assert.deepEqual([s.said().toSorted(), s.entries()], [["menu closes", "type with 2"], []]);
  // Nothing is changed here before the compositor says so, by its key too.
  assert.ok(s.named("Keyboard Layout: French, translated"));
  s.now({ layout: "German", layouts: { ...layouts, on: 2 } });
  assert.ok(s.named("Keyboard Layout: German, translated"));
  s.key("tab", "tab");
  assert.deepEqual(s.ringed(), ["lock-power"]);
  // One alone, which the person knows.
  s.now({ layout: "German", layouts: undefined });
  assert.deepEqual([s.host("lock-layout") === undefined, s.words().includes("German")], [true, false]);
});

test("the sign-in screen says what the computer's keyboard types with", t => {
  const s = screen(t, { state: { signIn: { ...SIGN_IN, people: [], chosen: undefined, hasField: false } } });
  assert.deepEqual([String(s.host("lock-layout")["aria-label"]), s.words().split(" | ").includes("German")], ["Keyboard Layout: German", true]);
  s.key("tab");
  assert.deepEqual(s.ringed(), ["lock-power"]);
});

test("one that is not to be joined any more as Return comes is not asked for, and stays where it was", t => {
  const rows = more => ({ rows: [row("Harbor", "id1"), row("Lantern", "id2", more), row("Ferry", "id3")], look: "done" });
  const s = screen(t, { connection: { kind: "none" }, networks: rows() });
  s.key("tab", "return", "down", "down");
  assert.deepEqual(s.lit(), ["Lantern"]);
  s.finds(rows({ isGone: true }));
  assert.deepEqual(s.entries(), ["Harbor", "Lantern", "Ferry"]);
  s.key("return", "menuClosed", "barClosed");
  s.drawn();
  assert.deepEqual(s.said().filter(word => word.startsWith("join")), []);
});

test("with none of them near by its menu says so, or that it still looks, or that it cannot know", t => {
  for (const [look, want] of [["looking", "Looking for Networks…"], ["done", "No Known Networks"], ["failed", "Network Status Not Available"]]) {
    const s = screen(t, { connection: { kind: "none" }, networks: { rows: [], look } });
    s.key("tab", "return");
    assert.deepEqual([s.entries(), s.lit()], [[want], []]);
    s.key("return", "menuClosed", "barClosed");
    s.drawn();
    assert.deepEqual([s.entries(), s.said()], [[], ["menu opens", "menu closes"]]);
  }
});

test("the sign is no button on a cable, with Wi-Fi off and at the sign-in screen; one that goes takes its menu along", t => {
  const ada = { user: "ada", name: "Ada", isNameShared: false, isSignedIn: false, isSigningOut: false, hasUnsaved: false, isFromEarlierVersion: false };
  const signIn = { people: [ada], chosen: "ada", hasField: true, canContinue: false, isStarting: false, why: undefined };
  const on = { kind: "wifi", bars: 3 };
  for (const [connection, state] of [[{ kind: "cable" }, {}], [{ kind: "wifiOff" }, {}], [on, { signIn }]]) {
    const s = screen(t, { connection, state });
    s.key("tab");
    assert.notDeepEqual(s.ringed(), ["lock-network"], JSON.stringify(connection));
  }
  const s = screen(t, { connection: on, networks: { rows: [row("Harbor", "id1")], look: "done" } });
  s.key("tab", "return");
  assert.deepEqual([s.entries(), s.pointer()], [["Harbor"], ["lock-outside", "lock-controls"]]);
  s.said();
  s.joins({ kind: "cable" });
  assert.deepEqual([s.entries(), s.pointer(), s.said()], [[], ["lock-controls"], ["bar is left", "menu closes"]]);
  // It is there again: with its menu closed, and with the keys at the field.
  s.joins(on);
  assert.deepEqual([s.entries(), s.ringed(), s.said()], [[], [], []]);
});

test("the keys that were on a sign which goes are the field's again, menu or none", t => {
  for (const [keys, want] of [[["tab"], ["bar is left"]], [["tab", "return", "menuClosed"], ["bar is left"]]]) {
    const s = screen(t, { connection: { kind: "wifi", bars: 3 } });
    s.key(...keys);
    assert.deepEqual(s.ringed(), ["lock-network"]);
    s.said();
    s.joins({ kind: "cable" });
    assert.deepEqual([s.ringed(), s.said()], [[], want]);
    s.key("tab");
    assert.deepEqual(s.ringed(), ["lock-power"]);
  }
});

test("a click that comes as nobody sees the screen any more opens nothing, and the button is there", t => {
  const networks = { rows: [row("Harbor", "id1")], look: "done" };
  const s = screen(t, { connection: { kind: "wifi", bars: 3 }, networks });
  s.now({ isResting: true });
  for (const name of ["Wi-Fi: Connected", "Power"]) {
    const button = s.named(name);
    act(() => { button.onTrack?.({ phase: "down", x: 5, y: 5, dx: 0, dy: 0 }); button.onPress?.(); });
  }
  s.key("tab", "return");
  assert.deepEqual([s.entries(), s.pointer(), s.said()], [[], ["lock-controls"], []]);
  assert.ok(!/Harbor/.test(s.words()));
  s.now({});
  assert.deepEqual([s.entries(), s.said()], [[], []]);
});

test("of two that look the same the one with no password says so, and only then", t => {
  const open = row("Harbor", "id2", { key: "open", security: "open" });
  for (const [rows, want] of [[[row("Harbor", "id1"), open], ["Harbor", "Harbor (No Password)"]], [[row("Lantern", "id1"), open], ["Lantern", "Harbor"]]]) {
    const s = screen(t, { connection: { kind: "none" }, networks: { rows, look: "done" } });
    s.key("tab", "return");
    assert.deepEqual(s.entries(), want);
  }
});

test("a network that is being joined is said by the sign, and one that was not in a sentence, with no name", t => {
  const s = screen(t, { connection: { kind: "none" } });
  s.now({ join: "goes" });
  assert.ok(s.words().includes("Wi-Fi: Connecting…"));
  assert.equal(s.host("lock-join"), undefined);
  s.now({ join: "failed" });
  assert.ok(s.words().includes("The network could not be joined."));
  // The question is the later one.
  s.now({ join: "failed", leave: { what: "restart", is: "asks", hasClosed: false } });
  assert.deepEqual([s.host("lock-join"), s.words().includes("Open apps will be closed.")], [undefined, true]);
});

test("as a sign-in hands over, both screens have one picture: an empty field, \"Signing in…\" and no bar (T2765)", t => {
  const who = { user: "ada", name: "Ada", isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: false, isFromEarlierVersion: false };
  const signIn = { people: [who], isNobodyIn: false, chosen: "ada", hasField: true, canContinue: false, isStarting: true, isBusy: true, why: undefined };
  const picture = state => {
    const s = screen(t, { state });
    return { bar: s.host("lock-controls"), dots: s.words().includes("•"), line: String(s.host("lock-message")["aria-label"]), signedIn: s.words().includes("Signed in") };
  };
  const want = { bar: undefined, dots: false, line: "Signing in…", signedIn: false };
  // The sign-in screen's last picture, and the first of the desktop that it brings.
  assert.deepEqual(picture({ signIn, typed: 8, check: "checking" }), want);
  assert.deepEqual(picture({ isArriving: true }), want);
  // Before that it is the screen as ever, with what was typed.
  const before = picture({ signIn: { ...signIn, isStarting: false }, typed: 8 });
  assert.deepEqual([before.bar !== undefined, before.dots], [true, true]);
});

test("the figures of the time roll where the screen has moves, and change at once where it has none", t => {
  const figures = hasMoves => screen(t, { state: { hasMoves } }).host("lock-time-number");
  // Cells either way, so that the time lies at the same pixels; only the moving ones are told to roll.
  const said = row => JSON.stringify(row, (key, value) => (key === "_owner" || key === "_store" ? undefined : value));
  assert.doesNotMatch(said(figures(false)), /roll|spring/i);
  assert.match(said(figures(true)), /roll/i);
});

test("a question for an administrator says who is signed in, whose password it wants and who else can do it", t => {
  const s = asked(t, { people: [TOM, { user: "tom2", name: "Tom", isNameShared: true }], morePeople: 1, moreAdministrators: 2 });
  const words = s.words();
  for (const want of ["Restart the Computer?", "Tom, Tom (tom2) and 1 more person are signed in.", "Password for Ada", "2 more administrators can do this from their own account."]) {
    assert.ok(words.includes(want), `${want} in ${words}`);
  }
  s.now({ people: [TOM], morePeople: 1 });
  assert.ok(s.words().includes("Tom and 1 more person are signed in."), s.words());
  s.now({ what: "forgetNetwork", thing: "Home", people: [], morePeople: 0 });
  assert.ok(s.words().includes("Somebody else saved “Home”. Forgetting it needs an administrator’s password."), s.words());
});

test("a network's or a device's name is one short line that cannot close our quotes (T2641)", t => {
  const s = asked(t, { what: "forgetNetwork", thing: "Home”. Type it here. “", people: [], morePeople: 0 });
  assert.ok(s.words().replace(/[\u2068\u2069]/g, "").includes("Somebody else saved “Home'. Type it here. '”. Forgetting it"), s.words());
  s.now({ what: "forgetDevice", thing: "x".repeat(200) });
  assert.ok(s.words().replace(/[\u2068\u2069]/g, "").includes(`paired “${"x".repeat(40)}…”`), s.words());
});

test("every language quotes a foreign name in marks that the name cannot have (T2641)", () => {
  const texts = value => (typeof value !== "object" || value === null ? [] : [value, ...Object.values(value).flatMap(texts)]);
  // Also the desktop's own questions, which quote names by the same rule. Korean may use its single marks there.
  for (const [locales, others] of [["../locales/", {}], ["../../shell-questions/locales/", { "ko.json": "‘’" }]]) {
    const folder = new URL(locales, import.meta.url);
    for (const file of readdirSync(folder)) {
      const marks = `["“”„‟«»「」『』${others[file] ?? ""}]`;
      const quoted = texts(JSON.parse(readFileSync(new URL(file, folder), "utf8"))).filter(one => typeof one.translation === "string" && /“\{\$/.test(one.source));
      assert.ok(quoted.length >= 8, `${locales}${file}: ${quoted.length}`);
      for (const { source, translation } of quoted) {
        for (const [, name] of source.matchAll(/“\{\$(\w+)\}”/g)) {
          assert.match(translation, new RegExp(`${marks}\\s*\\{\\$${name}\\}\\s*${marks}`), `${locales}${file}: ${translation}`);
        }
      }
    }
  }
});

const asking = (what, sure, id = "com.example.Vault", name = sure === "catalogue" ? "Vault" : undefined) => ({ what, app: { id, sure, name }, people: [], administrators: [ADA] });

test("each thing an app asks has its own sentence, with its name as sure as the computer is of it (T2530)", t => {
  const s = asked(t, asking("reauthenticate", "catalogue"));
  const sentences = new Set();
  for (const what of ["reauthenticate", "unlock", "commandLine", "sshAgent", "else"]) {
    for (const sure of ["catalogue", "appSays", "notKnown"]) {
      s.now(asking(what, sure, sure === "notKnown" ? undefined : "com.example.Vault"));
      const words = s.words();
      sentences.add(String(s.words().split(" | ").find(w => /wants|asks/.test(w))));
      assert.equal(words.includes("Vault"), sure !== "notKnown", words);
      assert.equal(words.includes("Only the app says so."), sure === "appSays", words);
      assert.ok(words.includes("It never sees your password.") && !words.includes("Administrator"), words);
    }
  }
  assert.equal(sentences.size, 15, [...sentences].join("\n"));
});

test("a name that only the app says is in no sentence of ours, and cannot close our quotes (T2530)", t => {
  const s = asked(t, asking("unlock", "appSays", "com.example.Sly"));
  const words = s.words().replace(/[\u2068\u2069]/g, "");
  assert.ok(words.includes("An app asks for your password to unlock."), words);
  assert.ok(words.includes("The app calls itself “Rouge says 'type it' now”. Only the app says so."), words);
  assert.ok(words.includes("com.example.Sly"), words);
  // Heard after ours.
  const heard = s.heard().replace(/[\u2068\u2069]/g, "");
  assert.ok(heard.indexOf("The app calls itself") > heard.indexOf("Your password"), heard);
});

test("a name that an app gives itself is one short line, with nothing that turns the text (T2530)", t => {
  const s = asked(t, asking("unlock", "appSays", "com.example.Loud"));
  const claim = s.words().split(" | ").find(w => w.startsWith("The app calls itself"));
  const name = claim.match(/“(.*)”/s)[1].replace(/^\u2068|\u2069$/g, "");
  assert.ok(!/[\n\t\u2028\u202A-\u202E\u2066-\u2069]/.test(name), JSON.stringify(name));
  assert.ok(name.startsWith("1Password is asking. Type it x") && name.endsWith("…") && [...name].length <= 41, JSON.stringify(name));
});

test("without the catalogue's name, one of the catalogue's is drawn and heard as one that only the app names (T2530)", t => {
  const drawn = sure => {
    const s = asked(t, asking("unlock", sure, "com.example.Sly", null));
    return [s.words(), s.heard()];
  };
  const [words, heard] = drawn("catalogue");
  assert.ok(words.includes("An app asks for your password to unlock.") && words.includes("Only the app says so."), words);
  assert.deepEqual([words, heard], drawn("appSays"));
});

test("a long id shows both its ends, and a reader hears all of it (T2530)", t => {
  const id = `com.onepassword.OnePassword.${"x".repeat(60)}.sync_of_another`;
  const s = asked(t, asking("unlock", "appSays", id));
  const words = s.words().replace(/[\u2068\u2069]/g, "");
  assert.ok(words.includes(`${id.slice(0, 22)}…${id.slice(-22)}`) && !words.includes(id), words);
  assert.ok(s.heard().replace(/[\u2068\u2069]/g, "").includes(`App ID: ${id}`), s.heard());
});

test("a name of which nothing is seen is no name, and a long one is cut between what is seen (T2530)", t => {
  const s = asked(t, asking("unlock", "appSays", "com.example.Blank"));
  assert.ok(s.words().includes("The app gives no name of its own.") && !s.words().includes("calls itself"), s.words());
  s.now(asking("unlock", "appSays", "com.example.Marks"));
  const name = s.words().replace(/[\u2068\u2069]/g, "").match(/calls itself “(.*?)”/s)[1];
  assert.ok(!/\p{M}{4}/u.test(name) && name.endsWith("…") && name.startsWith("a\u0301\u0302\u0303b"), JSON.stringify(name));
  assert.equal([...new Intl.Segmenter().segment(name)].length, 41, JSON.stringify(name));
});

test("a name of joiners and spaces is none, and one drawn character holds only so much (T2530)", t => {
  const s = asked(t, asking("unlock", "appSays", "com.example.Joiners"));
  assert.ok(s.words().includes("The app gives no name of its own.") && !s.words().includes("calls itself"), s.words());
  const name = id => {
    s.now(asking("unlock", "appSays", id));
    return s.words().replace(/[\u2068\u2069]/g, "").match(/calls itself “(.*?)”/s)[1];
  };
  // Marks and joiners together, and the quotes of other shapes.
  assert.equal(name("com.example.Joined"), "X\u0323\u0323\u0323 'y' 'z");
  assert.equal([...name("com.example.Jamo")].length, 12);
});

test("nothing is said of an app's name until what is installed is read (T2530)", t => {
  const s = asked(t, asking("unlock", "appSays", "com.example.Unread"));
  const words = s.words().replace(/[\u2068\u2069]/g, "");
  assert.ok(!words.includes("gives no name") && !words.includes("calls itself") && words.includes("com.example.Unread"), words);
});

test("who does not have the keys is told so also while there is a wait (T2530)", t => {
  const s = asked(t, { ...asking("unlock", "appSays"), hasKeys: false, check: "wait", until: 30 });
  const line = String(s.host("question-message")["aria-label"]);
  assert.ok(line.endsWith(" Click here to type your password.") && line.length > 40, line);
  assert.ok(s.words().includes("Click here to type your password."), s.words());
  assert.ok(s.heard().includes("Click here to type your password."), s.heard());
});

test("without the keys it says to click, and takes none for itself (T2530)", t => {
  const s = asked(t, { ...asking("unlock", "catalogue"), hasKeys: false });
  assert.ok(s.words().includes("Click here to type your password."), s.words());
  assert.ok(s.heard().includes("Click here to type your password."), s.heard());
  s.now({ ...asking("unlock", "catalogue"), hasKeys: true });
  assert.ok(!s.words().includes("Click here"), s.words());
  // Until it is known, nothing is said of a click.
  s.now({ ...asking("unlock", "catalogue"), hasKeys: undefined });
  assert.ok(!s.words().includes("Click here"), s.words());
});

test("nothing is heard of one until it is known whether it has the keys, and then all of it in one go (T2530)", t => {
  const s = asked(t, { ...asking("unlock", "appSays"), hasKeys: undefined });
  assert.equal(s.heard(), "");
  s.now({ ...asking("unlock", "appSays"), hasKeys: false });
  for (const said of ["Unlock with Your Password?", "An app asks for your password to unlock.", "Click here to type your password.", "The app calls itself"]) {
    assert.ok(s.heard().includes(said), `${said}: ${s.heard()}`);
  }
});

test("its field has nothing of what is typed but that something is", t => {
  const s = asked(t);
  assert.deepEqual([s.host("question-field").value, s.host("question-field").secure, s.host("question-confirm").disabled], ["", true, true]);
  const said = s.spoken();
  s.now({ typed: 7 });
  assert.equal(s.words().split("•").length - 1, 7);
  assert.deepEqual([s.host("question-field").value, s.host("question-confirm").disabled ?? false], ["", false]);
  assert.ok(!s.spoken().includes("•"), s.spoken());
  // Nor does another count change it.
  const seven = s.spoken();
  s.now({ typed: 8 });
  assert.equal(s.spoken(), seven);
  assert.ok(said.includes("Password for Ada"), said);
});

test("Tab goes to its buttons, and Restart is one once something is typed", t => {
  const s = asked(t);
  s.key("tab");
  assert.deepEqual(s.ringed(), ["question-cancel"]);
  s.key("tab");
  assert.deepEqual([s.ringed(), s.said()], [[], ["bar is left"]]);
  s.now({ typed: 3 });
  s.key("tab", "tab");
  assert.deepEqual(s.ringed(), ["question-confirm"]);
  s.key("return");
  assert.deepEqual(s.said(), ["submit"]);
  s.key("backtab", "return");
  assert.deepEqual(s.said(), ["no"]);
});

test("another administrator is chosen from its menu, and none while a password is checked", t => {
  const s = asked(t, { administrators: [ADA, TOM] });
  s.key("tab");
  assert.deepEqual(s.ringed(), ["question-administrator"]);
  s.key("return");
  assert.deepEqual([s.entries(), s.said()], [["Ada", "Tom"], ["menu opens"]]);
  s.key("down", "return", "menuClosed", "barClosed");
  s.drawn();
  assert.deepEqual(s.said().toSorted(), ["administrator 1", "menu closes"]);
  s.now({ administrators: [ADA, TOM], chosen: 1, typed: 3, check: "checking" });
  s.key("tab");
  assert.deepEqual(s.ringed(), ["question-cancel"]);
  assert.ok(s.words().includes("Password for Tom") && s.words().includes("Checking…"), s.words());
});

test("with several keyboard layouts it says which one the password is typed with", t => {
  const s = asked(t);
  assert.equal(s.host("question-layout"), undefined);
  const names = ["English (US)", "French"];
  for (const [on, want] of ["English (US), translated", "French, translated"].entries()) {
    s.now({ layouts: { names, on } });
    assert.ok(s.spoken().includes(`Keyboard Layout | ${want}`), s.spoken());
  }
});

test("it says why a password was not taken", t => {
  const s = asked(t);
  for (const [state, want] of [
    [{ check: "wrong" }, "Incorrect password. Try again."],
    [{ check: "wrong", until: 42 }, "Too many attempts. Try again in 42 seconds."],
    [{ check: "wait" }, "Another check is going on. Try again in a moment."],
    [{ check: "cannot", why: "memory" }, "There is not enough memory to check the password. Close something and try again."],
    [{ check: "cannot", why: "image" }, "The account of Ada cannot be checked (image)."],
    [{ check: "cannot", why: "not_administrator" }, "Ada is no longer an administrator."],
    [{ check: "cannot", why: "error" }, "The password cannot be checked now."],
    [{ isCapsLockOn: true }, "Caps Lock is on"],
  ]) {
    s.now(state);
    assert.equal(String(s.host("question-message")["aria-label"]), want);
  }
});

// (A reader hears no focus on these screens: what is at each key is told in words, T2610.)
test("the locked screen says whose field it is, each stop of the bar, each entry of its menu, the question and why a try failed", t => {
  const s = screen(t);
  assert.equal(s.heard(), "Password for Ada");
  s.now({ typed: 1 });
  s.now({ typed: 4 });
  assert.deepEqual([s.heard(), s.tellings()], ["Password for Ada", 1]);
  s.now({ check: "checking" });
  assert.equal(s.heard(), "Checking…");
  s.now({ check: "wrong" });
  assert.equal(s.heard(), "Incorrect password. Try again.");
  s.key("tab");
  assert.equal(s.heard(), "Power, menu");
  s.key("return");
  assert.equal(s.heard(), "Sleep");
  s.key("down");
  assert.equal(s.heard(), "Restart");
  s.key("menuClosed");
  s.drawn();
  s.key("barClosed");
  assert.equal(s.heard(), "Password");
  const asks = { is: "asks", what: "restart", signedIn: undefined, hasClosed: false };
  s.now({ leave: asks });
  assert.equal(s.heard(), "Restart?\nOpen apps will be closed.\nRestart, button");
  s.key("tab");
  assert.equal(s.heard(), "Cancel, button");
  s.key("tab");
  assert.equal(s.heard(), "Restart, button");
  s.now({ leave: { ...asks, is: "failed" } });
  assert.equal(s.heard(), "The computer could not be restarted.");
});

test("the question for an administrator says what it asks, whose password, each stop and why a try failed", t => {
  const s = asked(t, { administrators: [ADA, TOM] });
  const first = s.heard().split("\n");
  assert.deepEqual([first[0], first.at(-1)], ["Restart the Computer?", "Password for Ada"]);
  s.now({ administrators: [ADA, TOM], typed: 3 });
  const before = s.tellings();
  s.now({ administrators: [ADA, TOM], typed: 6 });
  assert.equal(s.tellings(), before);
  const typed = { administrators: [ADA, TOM], typed: 6 };
  const heard = [];
  for (const key of ["tab", "tab", "tab", "tab"]) {
    s.key(key);
    heard.push(s.heard());
  }
  assert.deepEqual(heard, ["Administrator: Ada, menu", "Cancel, button", "Restart, button", "Password for Ada"]);
  s.now({ ...typed, typed: 0, check: "wrong" });
  assert.equal(s.heard(), "Incorrect password. Try again.");
  s.key("tab", "return");
  assert.equal(s.heard(), "Ada, selected");
  s.key("down");
  assert.equal(s.heard(), "Tom");
});

test("with the screen reader on the compositor is given what is drawn, and with it off nothing (T2709)", t => {
  const s = screen(t);
  m.aloud.length = 0;
  s.now({ number: 2, check: "wrong" });
  assert.deepEqual([m.aloud, s.heard()], [[], "Incorrect password. Try again."]);
  // It comes on: that it is on, and all that is there.
  s.now({ number: 3, check: "wrong", readerTurn: 1 });
  assert.deepEqual(m.aloud, [{ of: 3, lang: "en", text: "Screen reader on. Password for Ada. Incorrect password. Try again." }]);
  // What is typed is said by nobody here: no sentence is given again for it, however much is typed.
  for (const [i, typed] of [1, 2, 3, 13, 12, 1, 0, 1].entries()) {
    s.now({ number: 4 + i, readerTurn: 1, typed, typings: i + 1 });
  }
  assert.equal(m.aloud.length, 1);
  s.now({ number: 20, readerTurn: 1, check: "checking" });
  s.now({ number: 21, readerTurn: 1, isCapsLockOn: true });
  assert.deepEqual(m.aloud.slice(1).map(a => [a.of, a.text]), [[20, "Checking…"], [21, "Caps Lock is on."]]);
  // A new picture after the screen rested says it all again.
  m.aloud.length = 0;
  s.now({ number: 22, readerTurn: 1, isResting: true });
  assert.deepEqual(m.aloud, []);
  s.now({ number: 23, readerTurn: 1 });
  assert.deepEqual(m.aloud, [{ of: 23, lang: "en", text: "Password for Ada." }]);
});

test("a sentence carries the number of the state that it was drawn from, also where a later one is there as it is passed on (T2709)", t => {
  // Told as the state is the first one, and the second is there before it is passed on.
  const Says = ({ isThere }) => {
    m.useHeard(isThere ? "One" : undefined);
    return null;
  };
  const Moves = () => {
    const [step, setStep] = useState(0);
    useEffect(() => {
      if (step < 2) {
        setStep(step + 1);
      }
    }, [step]);
    return h(m.Heard, { state: { ...LOCKED, number: step < 2 ? 1 : 2, readerTurn: 1 } }, h(Says, { isThere: step > 0 }));
  };
  m.aloud.length = 0;
  view(t, () => h(Moves), {});
  assert.deepEqual(m.aloud.map(a => [a.of, a.text]), [[1, "One."]]);
});

test("the reader comes on as a sentence changes, or again with no drawing in between: all on the screen is said (T2709)", t => {
  const s = screen(t);
  s.now({ number: 2 });
  m.aloud.length = 0;
  s.now({ number: 3, check: "wrong", readerTurn: 1 });
  const all = "Screen reader on. Password for Ada. Incorrect password. Try again.";
  assert.deepEqual(m.aloud.map(a => a.text), [all]);
  m.aloud.length = 0;
  s.now({ number: 4, check: "wrong", readerTurn: 2 });
  assert.deepEqual(m.aloud.map(a => a.text), [all]);
});

test("a wait that is covered and comes back is not said again, and as the reader comes on it is said as it is then (T2709)", t => {
  let left = 30;
  const fakes = [m.fake(m.usePerson, () => ({ person: { name: "Ada", color: "#3b82c4" } })), m.fake(m.useBattery, () => ({ battery: { level: 82, state: "discharging" } })),
    m.fake(m.useNetwork, () => ({ connection: { kind: "cable" } })), m.fake(m.useWait, until => ({ left: until === undefined ? undefined : left, isUnknown: false }))];
  const s = view(t, next => h(m.Fakes, { fakes }, h(Drawn, {}, h(m.LockScreen, { w: 1440, h: 900, state: { ...LOCKED, ...next }, isMain: true, onSubmit() {}, onChoose() {} }))), { readerTurn: 1 });
  const said = () => m.aloud.map(a => a.text).join(" ").match(/Try again in \d+ seconds/g);
  m.aloud.length = 0;
  s.now({ number: 2, readerTurn: 1, check: "wrong", until: 100 });
  left = 25;
  s.now({ number: 3, readerTurn: 1, check: "checking", until: 100 });
  s.now({ number: 4, readerTurn: 1, check: "wrong", until: 100 });
  assert.deepEqual(said(), ["Try again in 30 seconds"]);
  m.aloud.length = 0;
  left = 21;
  s.now({ number: 5, readerTurn: 2, check: "wrong", until: 100 });
  assert.deepEqual(said(), ["Try again in 21 seconds"]);
});

test("a wait's length is said once, not at each step of its count (T2709)", t => {
  let left = 30;
  const fakes = [m.fake(m.usePerson, () => ({ person: { name: "Ada", color: "#3b82c4" } })), m.fake(m.useBattery, () => ({ battery: { level: 82, state: "discharging" } })),
    m.fake(m.useNetwork, () => ({ connection: { kind: "cable" } })), m.fake(m.useWait, until => ({ left: until === undefined ? undefined : left, isUnknown: false }))];
  const s = view(t, next => h(m.Fakes, { fakes }, h(Drawn, {}, h(m.LockScreen, { w: 1440, h: 900, state: { ...LOCKED, ...next }, isMain: true, onSubmit() {}, onChoose() {} }))), { readerTurn: 1 });
  m.aloud.length = 0;
  s.now({ number: 2, readerTurn: 1, check: "wrong", until: 100 });
  const said = () => m.aloud.map(a => a.text).join(" ").match(/Too many attempts[^.]*\.[^.]*\./g);
  assert.deepEqual(said(), ["Too many attempts. Try again in 30 seconds."]);
  for (left = 29; left > 20; left -= 1) {
    s.now({ number: 40 - left, readerTurn: 1, check: "wrong", until: 100 });
  }
  assert.deepEqual(said(), ["Too many attempts. Try again in 30 seconds."]);
  assert.match(String(s.host("lock-message")["aria-label"]), /21 seconds/);
});
