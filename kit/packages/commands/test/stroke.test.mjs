// Matching strokes against key events (src/stroke.ts) and the shortcut table (src/shortcuts.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { parseStroke, strokeText } from "../src/notation.ts";
import { matches, strokeOf } from "../src/stroke.ts";
import { defineShortcuts } from "../src/shortcuts.ts";
import { command } from "../src/command.ts";
import { STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS } from "../src/standard.ts";

// A key event as the window sends it (docs/protocol.md, `key`): `cmd` is the platform's shortcut
// modifier, and elsewhere than macOS Control sets `ctrl` too.
const ev = (key, mods = {}) => ({ key, shift: false, cmd: false, alt: false, ctrl: false, ...mods });
const mod = (platform) => (platform === "mac" ? { cmd: true } : { cmd: true, ctrl: true });
const notation = strokeText;

test("a stroke object is read by the same parser", () => {
  assert.deepEqual(strokeOf({ key: "Backspace", modifiers: ["mod", "mod"], isPhysical: true }), { key: "Backspace", modifiers: ["mod"], isPhysical: true });
  assert.throws(() => strokeOf({ key: "Nope", modifiers: [] }), /not a key/);
});

test("Mod is Command on macOS and Control elsewhere", () => {
  const s = parseStroke("Mod+N");
  assert.ok(matches(s, ev("n", { cmd: true }), "mac"));
  assert.ok(!matches(s, ev("n", { ctrl: true }), "mac"), "Control-N is not Command-N on macOS");
  assert.ok(matches(s, ev("n", { cmd: true, ctrl: true }), "other"));
  assert.ok(!matches(s, ev("n"), "other"));
  // Ctrl is Control on both; on macOS a different key from Mod.
  const c = parseStroke("Ctrl+Tab");
  assert.ok(matches(c, ev("Tab", { ctrl: true }), "mac"));
  assert.ok(!matches(c, ev("Tab", { cmd: true }), "mac"));
  assert.ok(matches(c, ev("Tab", mod("other")), "other"));
});

test("modifiers match exactly: Shift, Alt and Mod are each required or excluded", () => {
  for (const p of ["mac", "other"]) {
    const s = parseStroke("Mod+Shift+N");
    assert.ok(matches(s, ev("n", { ...mod(p), shift: true }), p));
    assert.ok(!matches(s, ev("n", mod(p)), p), "without Shift");
    assert.ok(!matches(s, ev("n", { ...mod(p), shift: true, alt: true }), p), "with Alt as well");
    assert.ok(!matches(parseStroke("Mod+N"), ev("n", { ...mod(p), shift: true }), p), "Shift held is another stroke");
  }
});

test("a character typed with Shift matches its stroke with or without Shift written", () => {
  // Mod+Shift+[ arrives as "{" on a US layout; "?" needs Shift there and is written bare.
  assert.ok(matches(parseStroke("Mod+Shift+["), ev("{", { cmd: true, shift: true }), "mac"));
  assert.ok(matches(parseStroke("Mod+Shift+["), ev("[", { cmd: true, shift: true }), "mac"));
  assert.ok(matches(parseStroke("Mod+?"), ev("?", { cmd: true, shift: true }), "mac"));
  assert.ok(!matches(parseStroke("Mod+["), ev("{", { cmd: true, shift: true }), "mac"));
  // A letter's case says nothing: the event's Shift does.
  assert.ok(matches(parseStroke("Mod+N"), ev("N", { cmd: true }), "mac"));
});

test("key up never matches, which our key events do not carry yet; a repetition acts again only where the stroke says so", () => {
  assert.ok(!matches({ key: "n", modifiers: [], on: "up" }, ev("n"), "mac"));
  assert.ok(matches(parseStroke("Mod+Z"), { ...ev("z", { cmd: true }), repeat: true }, "mac"), "a chord repeats by default");
  assert.ok(matches(parseStroke("Down"), { ...ev("ArrowDown"), repeat: true }, "mac"), "an arrow repeats by default");
  assert.ok(!matches({ key: "ArrowDown", modifiers: [], doesRepeat: false }, { ...ev("ArrowDown"), repeat: true }, "mac"));
  // Meta is Command on macOS; elsewhere no event names the Super key yet.
  assert.ok(matches(parseStroke("Meta+K"), ev("k", { cmd: true }), "mac"));
  assert.ok(!matches(parseStroke("Meta+K"), ev("k", { cmd: true, ctrl: true }), "other"));
});

test("the table: an entry for every command, a macOS variant, alternates, the first stroke shown", () => {
  const a = command("file.new", { title: "New" });
  const b = command("file.print", { title: "Print" });
  const c = command("view.zoomIn", { title: "Zoom In" });
  const km = defineShortcuts([a, b, c], {
    "file.new": "Mod+N",
    "file.print": { default: "Mod+P", mac: ["Mod+P", "Mod+Alt+P"] },
    "view.zoomIn": "none",
  }, { "file.new": "Ctrl+Alt+N" });
  assert.equal(km.shortcut("file.new", "mac"), "Mod+N");
  assert.deepEqual(km.strokes("file.new", "other").map(notation), ["Mod+N", "Ctrl+Alt+N"]);
  assert.deepEqual(km.strokes("file.print", "mac").map(notation), ["Mod+P", "Alt+Mod+P"]);
  assert.equal(km.shortcut("view.zoomIn", "mac"), undefined);
  // A command missing from the table, a table naming another, a bad stroke: each fails at once.
  assert.throws(() => defineShortcuts([a, b], { "file.new": "Mod+N" }), /file\.print has no entry/);
  assert.throws(() => defineShortcuts([a], { "file.new": "Mod+N", "file.other": "none" }), /names file\.other/);
  assert.throws(() => defineShortcuts([a], { "file.new": "Mod+Nope" }), /the shortcut of file\.new/);
});

test("the standard commands follow each platform", () => {
  const km = defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS, STANDARD_ALTERNATES);
  assert.equal(km.shortcut("edit.copy", "mac"), "Mod+C");
  assert.deepEqual(km.strokes("edit.redo", "other").map(notation), ["Shift+Mod+Z", "Mod+Y"]);
  assert.deepEqual(km.strokes("edit.redo", "mac").map(notation), ["Shift+Mod+Z"]);
  assert.deepEqual(km.strokes("go.back", "other").map(notation), ["Mod+[", "Alt+Left"]);
  assert.deepEqual(km.strokes("go.forward", "other").map(notation), ["Mod+]", "Alt+Right"]);
  assert.deepEqual(km.strokes("go.back", "mac").map(notation), ["Mod+["], "macOS moves by a word with it, and has no other key");
  assert.equal(km.shortcut("window.minimize", "other"), undefined);
  assert.equal(km.shortcut("app.settings", "mac"), "Mod+,");
  assert.equal(km.shortcut("file.quickLook", "mac"), "Space");
  assert.equal(km.shortcut("file.quickLook", "other"), "Space");
  const [space] = km.strokes("file.quickLook", "other");
  assert.ok(matches(space, { ...ev(" "), repeat: false }, "other"));
  assert.ok(!matches(space, { ...ev(" "), repeat: true }, "other"), "Space held shows the panel once");
  assert.equal(km.shortcut("file.closeQuickLook", "other"), "Escape");
});

test("a command id is lower case and dotted, camelCase inside a part (D220), and a wrong one is told its spelling", () => {
  assert.equal(command("file.newFolder", { title: "New Folder" }).id, "file.newFolder");
  assert.equal(command("go.back", { title: "Back" }).id, "go.back");
  assert.equal(command("view.asColumns2.wide", { title: "Wide" }).id, "view.asColumns2.wide", "more than two parts, digits inside");
  assert.throws(() => command("file.new-folder", { title: "New Folder" }), /"file\.new-folder" is not a command id .*: write "file\.newFolder"/);
  assert.throws(() => command("go.enclosing-folder", { title: "Enclosing Folder" }), /write "go\.enclosingFolder"/);
  assert.throws(() => command("File.NewFolder", { title: "New Folder" }), /write "file\.newFolder"/);
  assert.throws(() => command("edit.select_all", { title: "Select All" }), /write "edit\.selectAll"/);
  assert.throws(() => command("NewFile", { title: "New" }), /not a command id .*such as "file\.newFolder"/, "one part: no spelling to suggest");
  assert.throws(() => command("file", { title: "New" }), /not a command id/);
  assert.throws(() => command("file..new", { title: "New" }), /not a command id .*: write "file\.new"/);
  assert.throws(() => command("file.2up", { title: "New" }), /not a command id .*such as/, "a part that starts with a digit");
  assert.throws(() => command("file.new", { title: " " }), /no title/);
});
