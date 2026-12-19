// The shortcut notation (src/notation.ts): what the Shortcut component, menus and the shortcut
// table read and show, run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { formatShortcut, parseStroke, shortcutKeys, strokeText } from "../src/notation.ts";

test("macOS notation: modifiers in the platform's order, as symbols", () => {
  assert.equal(formatShortcut("Shift+Mod+K", "mac"), "⇧⌘K");
  assert.equal(formatShortcut("Mod+Alt+Ctrl+Shift+P", "mac"), "⌃⌥⇧⌘P");
  assert.equal(formatShortcut("Alt+Enter", "mac"), "⌥↩");
});

test("other platforms: words joined with +; Mod is Ctrl", () => {
  assert.equal(formatShortcut("Mod+Shift+P", "other"), "Ctrl+Shift+P");
  assert.equal(formatShortcut("Mod+Ctrl+K", "other"), "Ctrl+K");
});

test("strokes", () => {
  assert.deepEqual(shortcutKeys("Mod+K Mod+S", "mac"), [["⌘", "K"], ["⌘", "S"]]);
  assert.equal(formatShortcut("Mod+K Mod+S", "other"), "Ctrl+K Ctrl+S");
});

test("one parser: a stroke read from its text, keys named as our key events name them", () => {
  assert.deepEqual(parseStroke("Mod+Shift+N"), { key: "n", modifiers: ["shift", "mod"] });
  assert.deepEqual(parseStroke("Mod+Up"), { key: "ArrowUp", modifiers: ["mod"] });
  assert.deepEqual(parseStroke("Alt+Return"), { key: "Enter", modifiers: ["alt"] });
  assert.deepEqual(parseStroke("Mod++"), { key: "+", modifiers: ["mod"] });
  assert.deepEqual(parseStroke("Space"), { key: " ", modifiers: [] });
  assert.deepEqual(parseStroke("F5"), { key: "F5", modifiers: [] });
  assert.throws(() => parseStroke("Primary+N"), /not a modifier/);
  assert.throws(() => parseStroke("Mod+Banana"), /not a key/);
  assert.throws(() => parseStroke("Mod+K Mod+S"), /not one stroke/);
});

test("a stroke written back in the notation, in the platform's order of modifiers", () => {
  assert.equal(strokeText(parseStroke("Mod+Shift+n")), "Shift+Mod+N");
  assert.equal(strokeText(parseStroke("Mod+[")), "Mod+[");
  assert.equal(strokeText(parseStroke("Mod+Up")), "Mod+Up");
  assert.equal(strokeText(parseStroke("Alt+Ctrl+Delete")), "Ctrl+Alt+Delete");
  assert.equal(formatShortcut(strokeText(parseStroke("Mod+Shift+n")), "mac"), "⇧⌘N");
});
