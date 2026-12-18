// Shortcut notation (shortcut.tsx), run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { formatShortcut, shortcutKeys } from "../src/shortcut-notation.ts";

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
