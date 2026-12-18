// Strokes and the shortcut table (src/stroke.ts, src/shortcuts.ts): how a table is read and how a
// stroke is matched against the window's key events on each platform.
import { test } from "node:test";
import assert from "node:assert/strict";
import { matches, notation, parseStroke } from "../src/stroke.ts";
import { defineShortcuts } from "../src/shortcuts.ts";
import { command } from "../src/command.ts";
import { STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS } from "../src/standard.ts";

// A key event as the window sends it (docs/protocol.md, `key`): `cmd` is the platform's shortcut
// modifier, and elsewhere than macOS Control sets `ctrl` too.
const ev = (key, mods = {}) => ({ key, shift: false, cmd: false, alt: false, ctrl: false, ...mods });
const primary = (platform) => (platform === "mac" ? { cmd: true } : { cmd: true, ctrl: true });

test("a stroke is read from its text: modifiers by any of their names, keys by ours", () => {
  assert.deepEqual(parseStroke("Primary+Shift+N"), { key: "n", modifiers: ["primary", "shift"] });
  assert.deepEqual(parseStroke("Mod+Up"), { key: "ArrowUp", modifiers: ["primary"] });
  assert.deepEqual(parseStroke("Option+Return"), { key: "Enter", modifiers: ["alt"] });
  assert.deepEqual(parseStroke("Primary++"), { key: "+", modifiers: ["primary"] });
  assert.deepEqual(parseStroke("Space"), { key: " ", modifiers: [] });
  assert.deepEqual(parseStroke({ key: "Backspace", modifiers: ["primary", "primary"] }), { key: "Backspace", modifiers: ["primary"] });
  assert.throws(() => parseStroke("Hyper+N"), /not a modifier/);
  assert.throws(() => parseStroke("Primary+Banana"), /not a key/);
  assert.throws(() => parseStroke("Mod+K Mod+S"), /not one stroke/);
});

test("a stroke is shown in the components' notation", () => {
  assert.equal(notation(parseStroke("Shift+Primary+n")), "Shift+Mod+N");
  assert.equal(notation(parseStroke("Primary+[")), "Mod+[");
  assert.equal(notation(parseStroke("Primary+Up")), "Mod+Up");
  assert.equal(notation(parseStroke("Ctrl+Alt+Delete")), "Ctrl+Alt+Delete");
});

test("Primary is Command on macOS and Control elsewhere", () => {
  const s = parseStroke("Primary+N");
  assert.ok(matches(s, ev("n", { cmd: true }), "mac"));
  assert.ok(!matches(s, ev("n", { ctrl: true }), "mac"), "Control-N is not Command-N on macOS");
  assert.ok(matches(s, ev("n", { cmd: true, ctrl: true }), "other"));
  assert.ok(!matches(s, ev("n"), "other"));
  // Ctrl is Control on both; on macOS a different key from Primary.
  const c = parseStroke("Ctrl+Tab");
  assert.ok(matches(c, ev("Tab", { ctrl: true }), "mac"));
  assert.ok(!matches(c, ev("Tab", { cmd: true }), "mac"));
  assert.ok(matches(c, ev("Tab", primary("other")), "other"));
});

test("modifiers match exactly: Shift, Alt and Primary are each required or excluded", () => {
  for (const p of ["mac", "other"]) {
    const s = parseStroke("Primary+Shift+N");
    assert.ok(matches(s, ev("n", { ...primary(p), shift: true }), p));
    assert.ok(!matches(s, ev("n", primary(p)), p), "without Shift");
    assert.ok(!matches(s, ev("n", { ...primary(p), shift: true, alt: true }), p), "with Alt as well");
    assert.ok(!matches(parseStroke("Primary+N"), ev("n", { ...primary(p), shift: true }), p), "Shift held is another stroke");
  }
});

test("a character typed with Shift matches its stroke with or without Shift written", () => {
  // Primary+Shift+[ arrives as "{" on a US layout; "?" needs Shift there and is written bare.
  assert.ok(matches(parseStroke("Primary+Shift+["), ev("{", { cmd: true, shift: true }), "mac"));
  assert.ok(matches(parseStroke("Primary+Shift+["), ev("[", { cmd: true, shift: true }), "mac"));
  assert.ok(matches(parseStroke("Primary+?"), ev("?", { cmd: true, shift: true }), "mac"));
  assert.ok(!matches(parseStroke("Primary+["), ev("{", { cmd: true, shift: true }), "mac"));
  // A letter's case says nothing: the event's Shift does.
  assert.ok(matches(parseStroke("Primary+N"), ev("N", { cmd: true }), "mac"));
});

test("what our key events do not carry yet: key up never matches; repetition is honored when known", () => {
  assert.ok(!matches({ key: "n", modifiers: [], on: "up" }, ev("n"), "mac"));
  assert.ok(!matches(parseStroke("Primary+N"), { ...ev("n", { cmd: true }), repeat: true }, "mac"), "a chord does not repeat by default");
  assert.ok(matches(parseStroke("Down"), { ...ev("ArrowDown"), repeat: true }, "mac"), "an arrow repeats by default");
  assert.ok(!matches({ key: "ArrowDown", modifiers: [], doesRepeat: false }, { ...ev("ArrowDown"), repeat: true }, "mac"));
  // Meta is Command on macOS; elsewhere no event names the Super key yet.
  assert.ok(matches(parseStroke("Meta+K"), ev("k", { cmd: true }), "mac"));
  assert.ok(!matches(parseStroke("Meta+K"), ev("k", { cmd: true, ctrl: true }), "other"));
});

test("the table: an entry for every command, a macOS variant, alternates, the first stroke shown", () => {
  const a = command("file.new", { title: "New" });
  const b = command("file.print", { title: "Print" });
  const c = command("view.zoom-in", { title: "Zoom In" });
  const km = defineShortcuts([a, b, c], {
    "file.new": "Primary+N",
    "file.print": { default: "Primary+P", mac: ["Primary+P", "Primary+Alt+P"] },
    "view.zoom-in": "none",
  }, { "file.new": "Ctrl+Alt+N" });
  assert.equal(km.shortcut("file.new", "mac"), "Mod+N");
  assert.deepEqual(km.strokes("file.new", "other").map(notation), ["Mod+N", "Ctrl+Alt+N"]);
  assert.deepEqual(km.strokes("file.print", "mac").map(notation), ["Mod+P", "Alt+Mod+P"]);
  assert.equal(km.shortcut("view.zoom-in", "mac"), undefined);
  // A command missing from the table, a table naming another, a bad stroke: each fails at once.
  assert.throws(() => defineShortcuts([a, b], { "file.new": "Primary+N" }), /file\.print has no entry/);
  assert.throws(() => defineShortcuts([a], { "file.new": "Primary+N", "file.other": "none" }), /names file\.other/);
  assert.throws(() => defineShortcuts([a], { "file.new": "Primary+Nope" }), /the shortcut of file\.new/);
});

test("the standard commands follow each platform", () => {
  const km = defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS, STANDARD_ALTERNATES);
  assert.equal(km.shortcut("edit.copy", "mac"), "Mod+C");
  assert.deepEqual(km.strokes("edit.redo", "other").map(notation), ["Shift+Mod+Z", "Mod+Y"]);
  assert.deepEqual(km.strokes("edit.redo", "mac").map(notation), ["Shift+Mod+Z"]);
  assert.equal(km.shortcut("window.minimize", "other"), undefined);
  assert.equal(km.shortcut("app.settings", "mac"), "Mod+,");
});

test("a command id is dotted lower-case words", () => {
  assert.throws(() => command("NewFile", { title: "New" }), /not a command id/);
  assert.throws(() => command("file", { title: "New" }), /not a command id/);
  assert.throws(() => command("file.new", { title: " " }), /no title/);
  assert.equal(command("file.new-folder", { title: "New Folder" }).id, "file.new-folder");
});
