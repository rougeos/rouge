// The registry's rules (src/registry.ts, docs/commands.md "Scopes and dispatch"), one test each.
import { test } from "node:test";
import assert from "node:assert/strict";
import { command, input } from "../src/command.ts";
import { defineShortcuts } from "../src/shortcuts.ts";
import { CommandRegistry } from "../src/registry.ts";
import { item, role, separator, submenu } from "../src/menu.ts";
import { Copy, STANDARD_COMMANDS, STANDARD_SHORTCUTS } from "../src/standard.ts";

const NewFile = command("file.new", { title: "New" });
const Back = command("go.back", { title: "Back" });
const OpenTab = command("view.open-tab", { title: "Open Tab", input: input() });
const Rename = command("file.rename", { title: "Rename" });
const Unlisted = command("file.unlisted", { title: "Unlisted" });

const KEYMAP = defineShortcuts([...STANDARD_COMMANDS, NewFile, Back, OpenTab, Rename], {
  ...STANDARD_SHORTCUTS,
  "file.new": "Mod+N",
  "go.back": "Mod+[",
  "view.open-tab": "none",
  // The same stroke as file.new: only one of them may be able to run where the key is pressed.
  "file.rename": { default: "Mod+N", mac: "Enter" },
});

/** A registry with its errors collected instead of written out. */
function make(platform = "mac") {
  const errors = [];
  const r = new CommandRegistry({ keymap: KEYMAP, platform, onError: (e) => errors.push(e) });
  return { r, errors };
}
const cmd = (key, mods = {}) => ({ key, shift: false, cmd: true, alt: false, ctrl: false, ...mods });
const on = { isEnabled: true };
const off = { isEnabled: false };

test("a handler runs from a control in its scope, and goes away when removed", () => {
  const { r } = make();
  const ran = [];
  const reg = r.register(r.root, NewFile, () => ran.push("root"), on);
  assert.equal(r.invoke(NewFile, undefined, r.root), true);
  assert.deepEqual(ran, ["root"]);
  reg.remove();
  assert.equal(r.invoke(NewFile, undefined, r.root), false);
  assert.deepEqual(r.stateOf(NewFile), { isEnabled: false, isClaimed: false, isChecked: undefined });
});

test("from a control: up from its scope to the first scope with an enabled handler", () => {
  const { r } = make();
  const pane = r.createScope(r.root, "pane");
  const list = r.createScope(pane, "list");
  const ran = [];
  r.register(r.root, Back, () => ran.push("window"), on);
  const inPane = r.register(pane, Back, () => ran.push("pane"), off);
  r.invoke(Back, undefined, list);
  assert.deepEqual(ran, ["window"], "the pane's handler is disabled: on up to the window");
  inPane.update(() => ran.push("pane"), on);
  r.invoke(Back, undefined, list);
  assert.deepEqual(ran, ["window", "pane"]);
  // A control beside the pane (in another scope) does not see the pane's handler.
  const side = r.createScope(r.root, "side");
  r.invoke(Back, undefined, side);
  assert.deepEqual(ran, ["window", "pane", "window"]);
});

test("from outside (a key, the menu bar): the deepest reachable enabled handler wins", () => {
  const { r } = make();
  const pane = r.createScope(r.root, "pane");
  const list = r.createScope(pane, "list");
  const ran = [];
  r.register(r.root, Back, () => ran.push("window"), on);
  r.register(list, Back, () => ran.push("list"), on);
  r.invoke(Back);
  assert.deepEqual(ran, ["list"]);
  r.updateScope(pane, { isDisabled: true, isModal: false });
  r.invoke(Back);
  assert.deepEqual(ran, ["list", "window"], "a disabled scope's handlers do not count, nor those below it");
});

test("the same command handled by different parts at different times (Copy in a list, Copy in a text view)", () => {
  const { r } = make();
  const list = r.createScope(r.root, "list");
  const text = r.createScope(r.root, "text");
  const ran = [];
  r.register(list, Copy, () => ran.push("list"), on);
  r.register(text, Copy, () => ran.push("text"), on);
  // The app says which part is in charge by disabling the other's scope (it follows the focus).
  r.updateScope(text, { isDisabled: true, isModal: false });
  r.key(cmd("c"));
  r.updateScope(text, { isDisabled: false, isModal: false });
  r.updateScope(list, { isDisabled: true, isModal: false });
  r.key(cmd("c"));
  assert.deepEqual(ran, ["list", "text"]);
});

test("two enabled handlers at the same depth are an error, reported loudly and never settled by order", () => {
  const { r, errors } = make();
  const a = r.createScope(r.root, "a");
  const b = r.createScope(r.root, "b");
  const ran = [];
  r.register(a, Back, () => ran.push("a"), on);
  r.register(b, Back, () => ran.push("b"), on);
  assert.equal(r.invoke(Back), false);
  assert.equal(r.key(cmd("[")), false, "not consumed");
  assert.deepEqual(ran, []);
  assert.equal(errors.length, 2);
  assert.equal(errors[0].kind, "conflict");
  assert.match(errors[0].message, /go\.back has 2 enabled handlers at the same depth: a \(depth 1\), b \(depth 1\)/);
  assert.equal(r.snapshot().commands.find((c) => c.id === "go.back").hasConflict, true);
  // Two in one scope, from a control in it: the same.
  const c = r.createScope(r.root, "c");
  r.register(c, NewFile, () => ran.push("c1"), on);
  r.register(c, NewFile, () => ran.push("c2"), on);
  assert.equal(r.invoke(NewFile, undefined, c), false);
  assert.match(errors[2].message, /in one scope/);
  assert.deepEqual(ran, []);
});

test("a modal scope: while it is active, only handlers inside it are reachable", () => {
  const { r } = make();
  const ran = [];
  r.register(r.root, NewFile, () => ran.push("window"), on);
  const dialog = r.createScope(r.root, "dialog");
  r.updateScope(dialog, { isDisabled: false, isModal: true });
  assert.equal(r.invoke(NewFile), false, "the window's handler is out of reach");
  assert.equal(r.stateOf(NewFile).isEnabled, false);
  assert.equal(r.key(cmd("n")), false);
  const field = r.createScope(dialog, "field");
  r.register(field, NewFile, () => ran.push("dialog"), on);
  r.invoke(NewFile);
  assert.deepEqual(ran, ["dialog"]);
  // A control outside the dialog cannot reach anything while it is up.
  assert.equal(r.invoke(NewFile, undefined, r.root), false);
  r.detach(dialog);
  r.invoke(NewFile);
  assert.deepEqual(ran, ["dialog", "window"], "gone: the window's handler again");
  // The latest of two modal scopes is the one reachable.
  const one = r.createScope(r.root, "one");
  const two = r.createScope(r.root, "two");
  r.register(one, Back, () => ran.push("one"), on);
  r.register(two, Back, () => ran.push("two"), on);
  r.updateScope(one, { isDisabled: false, isModal: true });
  r.updateScope(two, { isDisabled: false, isModal: true });
  r.invoke(Back);
  assert.deepEqual(ran.at(-1), "two");
});

test("a key: the matching strokes whose command can run here are collected; one runs and the key is consumed", () => {
  const { r } = make("other");
  const ran = [];
  r.register(r.root, NewFile, () => ran.push("new"), on);
  // file.rename shares Primary+N elsewhere than macOS; with no handler it does not count.
  assert.equal(r.key(cmd("n", { ctrl: true })), true);
  assert.deepEqual(ran, ["new"]);
  assert.equal(r.key(cmd("x", { ctrl: true })), false, "no command runs: not consumed");
  assert.equal(r.commandForKey(cmd("n", { ctrl: true })), "file.new");
});

test("a key that is the stroke of two commands that can run is an error, and runs neither", () => {
  const { r, errors } = make("other");
  const ran = [];
  r.register(r.root, NewFile, () => ran.push("new"), on);
  r.register(r.root, Rename, () => ran.push("rename"), on);
  assert.equal(r.key(cmd("n", { ctrl: true })), false);
  assert.deepEqual(ran, []);
  assert.equal(errors[0].kind, "key-conflict");
  assert.match(errors[0].message, /file\.new, file\.rename/);
  // A disabled handler does not make a command able to run: the key goes to the other.
  const { r: r2 } = make("other");
  r2.register(r2.root, NewFile, () => ran.push("new"), on);
  r2.register(r2.root, Rename, () => ran.push("rename"), off);
  assert.equal(r2.key(cmd("n", { ctrl: true })), true);
  assert.deepEqual(ran, ["new"]);
});

test("a command with an input runs only with it: never without, and a key cannot be its shortcut", () => {
  const { r, errors } = make();
  const got = [];
  r.register(r.root, OpenTab, (i) => got.push(i), on);
  assert.equal(r.invoke(OpenTab, { tab: 3 }), true);
  assert.equal(r.invoke(OpenTab), false);
  assert.deepEqual(got, [{ tab: 3 }]);
  assert.equal(errors.at(-1).kind, "missing-input");
  assert.equal(OpenTab.hasInput, true);
  assert.equal(Back.hasInput, false);
  assert.throws(() => defineShortcuts([OpenTab], { "view.open-tab": "Mod+T" }), /view\.open-tab takes an input, so a key cannot run it/);
  assert.throws(() => defineShortcuts([OpenTab], { "view.open-tab": "none" }, { "view.open-tab": "Mod+T" }), /takes an input/);
});

test("every command used must be in the window's table: a command that is not is reported", () => {
  const { r, errors } = make();
  r.register(r.root, Unlisted, () => {}, on);
  assert.equal(errors[0].kind, "unknown-command");
  assert.match(errors[0].message, /file\.unlisted is not in this window's shortcut table/);
});

test("menus: items resolved from the registry; a role stands in only where nothing claims its command", () => {
  const { r } = make();
  const ran = [];
  const tree = [
    item(NewFile),
    submenu("Go", [item(Back), item(OpenTab, { input: { tab: 2 }, title: "Second Tab" })]),
    separator,
    role("copy"),
  ];
  let m = r.resolveMenu(tree);
  assert.deepEqual({ ...m[0], title: String(m[0].title) }, { kind: "command", value: "file.new", id: "file.new", title: "New", shortcut: "Mod+N", isEnabled: false, isChecked: undefined, isRole: false });
  assert.equal(String(m[1].items[1].title), "Second Tab");
  assert.equal(m[1].items[1].shortcut, undefined, "an item with its own input does not show the command's stroke");
  assert.deepEqual([m[3].isRole, m[3].isEnabled, String(m[3].title), m[3].shortcut], [true, false, "Copy", "Mod+C"]);
  // A disabled handler still claims its command: the role no longer stands in.
  const reg = r.register(r.root, Copy, () => ran.push("copy"), { isEnabled: false, isChecked: true });
  m = r.resolveMenu(tree);
  assert.deepEqual([m[3].isRole, m[3].isEnabled, m[3].isChecked], [false, false, true]);
  reg.update(() => ran.push("copy"), on);
  r.register(r.root, OpenTab, (i) => ran.push(i), on);
  assert.deepEqual([m[1].value, m[1].items[1].value, m[3].value], ["menu:go", "view.open-tab:second-tab", "edit.copy"]);
  assert.equal(r.invokeMenuItem(tree, "edit.copy"), true);
  assert.equal(r.invokeMenuItem(tree, "view.open-tab:second-tab"), true);
  assert.equal(r.invokeMenuItem(tree, "menu:go"), false, "a submenu runs nothing");
  assert.deepEqual(ran, ["copy", { tab: 2 }]);
});

test("subscribers hear every change, and the snapshot is what the inspect interface reports", () => {
  const { r } = make();
  let heard = 0;
  r.subscribe(() => heard++);
  const reg = r.register(r.root, NewFile, () => {}, on);
  reg.update(() => {}, on);
  assert.equal(heard, 1, "an update that changes nothing is not a change");
  reg.update(() => {}, { isEnabled: true, isChecked: true });
  reg.remove();
  assert.equal(heard, 3);
  r.register(r.root, Back, () => {}, on);
  const doc = r.snapshot();
  assert.equal(doc.platform, "mac");
  assert.deepEqual(doc.commands.find((c) => c.id === "go.back"), {
    id: "go.back", title: "Back", shortcuts: ["Mod+["], isEnabled: true, isClaimed: true, isChecked: undefined, handlers: 1, hasConflict: false,
  });
  assert.equal(JSON.parse(JSON.stringify(doc)).commands.length, KEYMAP.commands.size);
});
