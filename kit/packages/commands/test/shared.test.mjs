// The shared commands (src/standard.ts): their keys under both choices of shortcut key, that an app
// which takes the standard table gets none of them, and a title that follows its handler.
import { test } from "node:test";
import assert from "node:assert/strict";
import { command } from "../src/command.ts";
import { item } from "../src/menu.ts";
import { CommandRegistry } from "../src/registry.ts";
import { defineShortcuts } from "../src/shortcuts.ts";
import {
  ActualSize, Find, Reload, SHARED_ALTERNATES, SHARED_SHORTCUTS, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS,
  ToggleSidebar, ZoomIn, ZoomOut, ZoomToFit,
} from "../src/standard.ts";

const SHARED = [Find, Reload, ZoomIn, ZoomOut, ActualSize, ToggleSidebar];
// `cmd` is the platform's shortcut modifier; with Control chosen, Control sets `ctrl` too.
const press = (platform, key, more = {}) => ({ key, shift: false, cmd: true, alt: false, ctrl: platform === "other", ...more });
const PRESSES = [
  ["edit.find", "f"], ["view.reload", "r"], ["view.zoomIn", "+"], ["view.zoomIn", "="], ["view.zoomOut", "-"],
  ["view.actualSize", "0"],
];
// Control-Command-S with Command chosen, and Control-Option-S with Control: Command-Option-S is the
// screen reader's.
const SIDEBAR = { mac: ["view.toggleSidebar", "s", { ctrl: true }], other: ["view.toggleSidebar", "s", { alt: true }] };
const everything = (registry, commands) => {
  const ran = [];
  for (const c of commands) {
    registry.register(registry.root, c, () => ran.push(c.id), { isEnabled: true });
  }
  return ran;
};

test("each shared command has its key with Command and with Control", () => {
  for (const platform of ["mac", "other"]) {
    const registry = new CommandRegistry({ keymap: defineShortcuts(SHARED, SHARED_SHORTCUTS, SHARED_ALTERNATES), platform });
    const ran = everything(registry, SHARED);
    for (const [id, key, more] of [...PRESSES, SIDEBAR[platform]]) {
      assert.ok(registry.key(press(platform, key, more)), `${platform} ${id}`);
      assert.equal(ran.at(-1), id, platform);
    }
  }
});

test("an app that takes the standard table gets none of their keys", () => {
  for (const platform of ["mac", "other"]) {
    const registry = new CommandRegistry({ keymap: defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS, STANDARD_ALTERNATES), platform });
    const ran = everything(registry, STANDARD_COMMANDS);
    for (const [id, key, more] of [...PRESSES, SIDEBAR[platform], ["view.zoomToFit", "9"]]) {
      assert.ok(!registry.key(press(platform, key, more)), `${platform} ${id}`);
    }
    assert.deepEqual(ran, []);
  }
});

test("Command-Option-S is no app's: the sidebar's key leaves it to the screen reader", () => {
  const registry = new CommandRegistry({ keymap: defineShortcuts(SHARED, SHARED_SHORTCUTS, SHARED_ALTERNATES), platform: "mac" });
  everything(registry, SHARED);
  assert.ok(!registry.key(press("mac", "s", { alt: true })));
});

test("the shared table is taken entry by entry, and Zoom to Fit's key is the app's", () => {
  const Other = command("app.other", { title: "Other" });
  assert.throws(() => defineShortcuts([Other], { ...SHARED_SHORTCUTS, "app.other": "none" }), /not one of its commands/);
  assert.ok(!("view.zoomToFit" in SHARED_SHORTCUTS));
  assert.equal(defineShortcuts([ZoomToFit], { "view.zoomToFit": "Mod+9" }).shortcut("view.zoomToFit", "mac"), "Mod+9");
});

test("a handler's title is the command's in the menu bar, and follows the state", () => {
  const keymap = defineShortcuts([ToggleSidebar], { "view.toggleSidebar": SHARED_SHORTCUTS["view.toggleSidebar"] });
  const registry = new CommandRegistry({ keymap, menus: [{ title: "View", items: [item(ToggleSidebar)] }], platform: "mac" });
  const shown = () => [registry.snapshot().menus[0].items[0].title, registry.snapshot().commands[0].title];
  assert.deepEqual(shown(), ["Show Sidebar", "Show Sidebar"]);
  const registration = registry.register(registry.root, ToggleSidebar, () => {}, { isEnabled: true, title: "Hide Sidebar" });
  assert.deepEqual(shown(), ["Hide Sidebar", "Hide Sidebar"]);
  const before = registry.version;
  registration.update(() => {}, { isEnabled: true, title: "Hide Sidebar" });
  assert.equal(registry.version, before, "the same title changes nothing");
  registration.update(() => {}, { isEnabled: false, title: "Show Sidebar" });
  assert.deepEqual(shown(), ["Show Sidebar", "Show Sidebar"]);
});
