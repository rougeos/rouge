// The shortcut notation (src/notation.ts): what the Shortcut component, menus and the shortcut
// table read and show, run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { formatShortcut, parseStroke, shortcutKeys, shortcutOfKeys, strokeText } from "../src/notation.ts";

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

test("the keys of another program's menu, in the notation; one that has no name here is no shortcut", () => {
  const read = [
    [["Control", "Shift", "S"], "Ctrl+Shift+S"], [["Super", "w"], "Meta+W"], [["Shift", "Super", "plus"], "Shift+Meta++"], [["Alt", "minus"], "Alt+-"],
    [["Control", "Del"], "Ctrl+Delete"], [["Control", "PgDown"], "Ctrl+PageDown"], [["Escape"], "Escape"], [["F5"], "F5"],
  ];
  for (const [keys, text] of read) {
    assert.equal(shortcutOfKeys(keys), text, JSON.stringify(keys));
    formatShortcut(text, "mac");
  }
  for (const keys of [[], [""], ["Control"], ["Hyper", "S"], ["Control", "Banana"], ["Control", "K S"], ["S", "Control"], ["Control", ""], ["constructor", "S"], ["Control", "constructor"]]) {
    assert.equal(shortcutOfKeys(keys), undefined, JSON.stringify(keys));
  }
});

test("a shortcut of another program's menu can be shown, whatever its key is: one character before and after its case is changed, or none", () => {
  for (const key of ["ß", "İ", "ﬁ", "ΐ", "ŉ"]) {
    assert.equal(shortcutOfKeys(["Control", key]), undefined, key);
    assert.equal(shortcutOfKeys([key]), undefined, key);
  }
  assert.equal(shortcutOfKeys(["Control", "é"]), "Ctrl+É");
  let shown = 0;
  for (let code = 0; code <= 0x10ffff; code += 1) {
    const key = String.fromCodePoint(code);
    // (Of the many that have no case, the first ones alone.)
    if (code < 0x3100 || key.toUpperCase() !== key || key.toLowerCase() !== key) {
      const text = shortcutOfKeys(["Super", key]);
      if (text !== undefined) {
        shown += 1;
        assert.doesNotThrow(() => [formatShortcut(text, "mac"), formatShortcut(text, "other")], `U+${code.toString(16)}`);
      }
    }
  }
  assert.ok(shown > 10_000, String(shown));
});

test("our own shortcut with such a letter is written so that it can be read again", () => {
  assert.equal(strokeText(parseStroke("Mod+ß")), "Mod+ß");
});
