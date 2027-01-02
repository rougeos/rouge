// The registry's rules (src/registry.ts, docs/commands.md "Scopes and dispatch"), one test each.
import { test } from "node:test";
import assert from "node:assert/strict";
import { command, input } from "../src/command.ts";
import { defineShortcuts } from "../src/shortcuts.ts";
import { CommandRegistry } from "../src/registry.ts";
import { item, role, separator, submenu } from "../src/menu.ts";
import { Back, CloseWindow, Copy, Forward, Hide, Minimize, Quit, Reload, SelectAll, Settings, Zoom, STANDARD_COMMANDS, STANDARD_SHORTCUTS, Undo } from "../src/standard.ts";

const NewFile = command("file.new", { title: "New" });
const OpenTab = command("view.openTab", { title: "Open Tab", input: input() });
const Rename = command("file.rename", { title: "Rename" });
const Unlisted = command("file.unlisted", { title: "Unlisted" });

const KEYMAP = defineShortcuts([...STANDARD_COMMANDS, NewFile, OpenTab, Rename], {
  ...STANDARD_SHORTCUTS,
  "file.new": "Mod+N",
  "view.openTab": "none",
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

/** A registry with a dialog's modal scope over its window, whose menu has the roles and which can close and quit. */
function behindDialog(platform = "mac") {
  const errors = [];
  const ran = [];
  const menus = [{ title: "File", items: [item(NewFile), role("close"), role("quit")] }];
  const r = new CommandRegistry({ keymap: KEYMAP, menus, platform, onError: (e) => errors.push(e) });
  r.setWindowActions({ quit: () => ran.push("quit"), close: () => ran.push("close"), isQuitByClose: false, isQuitByKey: true });
  const dialog = r.createScope(r.root, "dialog");
  const open = () => r.updateScope(dialog, { isDisabled: false, isModal: true });
  return { r, ran, dialog, open };
}

test("behind a modal scope the window is not closed, by its key or its menu", () => {
  const { r, ran, dialog, open } = behindDialog();
  open();
  assert.equal(r.key(cmd("w")), false);
  assert.equal(r.stateOf(CloseWindow, undefined, true).isEnabled, false, "its item is off");
  assert.equal(r.stateOf(CloseWindow, dialog, true).isEnabled, false);
  assert.deepEqual(ran, []);
  r.detach(dialog);
  assert.equal(r.key(cmd("w")), true);
  assert.deepEqual(ran, ["close"]);
});

test("quitting, hiding, minimizing and zooming are not the window's: a modal scope leaves them", () => {
  for (const c of [Quit, Hide, Minimize, Zoom]) {
    const { r, ran, dialog, open } = behindDialog();
    r.register(r.root, c, () => ran.push(c.id), on);
    open();
    assert.equal(r.stateOf(c).isEnabled, true, c.id);
    assert.equal(r.invoke(c), true, c.id);
    assert.equal(r.invoke(c, undefined, dialog), true, `${c.id} from a control in the dialog`);
    assert.deepEqual(ran, [c.id, c.id]);
  }
  // Command-Q: by the app's own Quit, by the menu's role, and with neither.
  const own = behindDialog();
  own.r.register(own.r.root, Quit, () => own.ran.push("own"), on);
  own.open();
  assert.equal(own.r.key(cmd("q")), true);
  assert.deepEqual(own.ran, ["own"]);
  const menu = behindDialog();
  menu.open();
  assert.equal(menu.r.key(cmd("q")), true);
  assert.deepEqual(menu.ran, ["quit"]);
  const bare = make();
  let quits = 0;
  bare.r.setWindowActions({ quit: () => quits++, close: () => {}, isQuitByClose: false, isQuitByKey: true });
  const over = bare.r.createScope(bare.r.root, "dialog");
  bare.r.updateScope(over, { isDisabled: false, isModal: true });
  assert.equal(bare.r.key(cmd("q")), true);
  assert.equal(quits, 1);
});

test("an app's own Quit runs behind a modal scope by its key and its menu item, and its own Close Window by neither", () => {
  const { r, ran, open } = behindDialog();
  r.register(r.root, Quit, () => ran.push("own quit"), on);
  r.register(r.root, CloseWindow, () => ran.push("own close"), on);
  open();
  // The menu bar's numbers, as the desktop's bar sends them back.
  const number = (id) => r.snapshot().menus[0].items.find((i) => i.id === id).number;
  assert.equal(r.key(cmd("q")), true);
  assert.equal(r.runMenuItem(number("app.quit")), true);
  assert.equal(r.key(cmd("w")), false);
  assert.equal(r.runMenuItem(number("window.close")), false);
  assert.deepEqual(ran, ["own quit", "own quit"], "the platform's quit and close never ran");
});

test("from a control inside a modal scope the walk up stops at it", () => {
  const { r, ran, dialog, open } = behindDialog();
  r.register(r.root, NewFile, () => ran.push("window"), on);
  open();
  const part = r.createScope(dialog, "part");
  assert.equal(r.stateOf(NewFile, part).isEnabled, false);
  assert.equal(r.invoke(NewFile, undefined, part), false);
  assert.equal(r.invoke(NewFile, undefined, dialog, true), false, "from a menu too");
  assert.deepEqual(ran, []);
  r.register(dialog, NewFile, () => ran.push("dialog"), on);
  assert.equal(r.invoke(NewFile, undefined, part), true);
  assert.deepEqual(ran, ["dialog"]);
});

test("the field with the focus in a modal scope does its edits, from the menu bar and a menu in it", () => {
  const { r, ran, dialog, open } = behindDialog();
  r.register(r.root, SelectAll, () => ran.push("list"), on);
  open();
  r.setField({ can: ["selectAll"], edit: (e) => ran.push(e) });
  assert.equal(r.invoke(SelectAll), true);
  assert.equal(r.invoke(SelectAll, undefined, dialog, true), true);
  assert.deepEqual(ran, ["selectAll", "selectAll"]);
  r.setField(undefined);
  assert.equal(r.invoke(SelectAll), false, "with no field the window's own is out of reach");
});

test("a modal scope in a panel that is not the current one is in play all the same", () => {
  const { r } = make();
  const { left, right } = panels(r);
  r.focusWithin(left, true);
  const dialog = r.createScope(right, "dialog");
  r.updateScope(dialog, { isDisabled: false, isModal: true });
  const ran = [];
  r.register(dialog, Back, () => ran.push("dialog"), on);
  assert.equal(r.key(cmd("[")), true);
  assert.deepEqual(ran, ["dialog"]);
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
  assert.throws(() => defineShortcuts([OpenTab], { "view.openTab": "Mod+T" }), /view\.openTab takes an input, so a key cannot run it/);
  assert.throws(() => defineShortcuts([OpenTab], { "view.openTab": "none" }, { "view.openTab": "Mod+T" }), /takes an input/);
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
  assert.deepEqual([m[1].value, m[1].items[1].value, m[3].value], ["menu:go", "view.openTab:second-tab", "edit.copy"]);
  assert.equal(r.invokeMenuItem(tree, "edit.copy"), true);
  assert.equal(r.invokeMenuItem(tree, "view.openTab:second-tab"), true);
  assert.equal(r.invokeMenuItem(tree, "menu:go"), false, "a submenu runs nothing");
  assert.deepEqual(ran, ["copy", { tab: 2 }]);
});

test("menus: each item runs its own, also where two of one command come to the same value", () => {
  const pairs = [["보고서", "사진"], ["Плани", "Фото"], ["a.txt", "a.txt"], ["Q1 / 2026", "Q1-2026"]];
  for (const titles of pairs) {
    const { r } = make();
    const ran = [];
    r.register(r.root, OpenTab, (i) => ran.push(i), on);
    // The second is in a submenu: a value is looked for in the whole tree.
    const tree = [item(OpenTab, { input: 1, title: titles[0] }), submenu("More", [item(OpenTab, { input: 2, title: titles[1] })])];
    const [first, more] = r.resolveMenu(tree);
    for (const it of [first, more.items[0]]) {
      assert.equal(r.invokeMenuItem(tree, it.value), true);
    }
    assert.deepEqual(ran, [1, 2], titles.join(" and "));
  }
});

test("menus: two submenus with one title have a value each, and items that run the same share theirs", () => {
  const { r } = make();
  const tree = [submenu("Go", [item(Back)]), submenu("Go", [item(Forward), item(Back)])];
  const [one, two] = r.resolveMenu(tree);
  assert.deepEqual([one.value, two.value], ["menu:go", "menu:go~2"]);
  assert.deepEqual([one.items[0].value, two.items[1].value], ["go.back", "go.back"]);
});

test("menus: the bar's items are told apart over all its menus", () => {
  const menus = [
    { title: "Left", items: [item(OpenTab, { input: "left", title: "First" })] },
    { title: "Right", items: [item(OpenTab, { input: "right", title: "First" })] },
  ];
  const r = new CommandRegistry({ keymap: KEYMAP, menus, platform: "mac", onError: () => {} });
  const ran = [];
  r.register(r.root, OpenTab, (i) => ran.push(i), on);
  for (const menu of r.resolveMenuBar()) {
    r.invokeMenuItem(menus.flatMap((m) => m.items), menu.items[0].value);
  }
  assert.deepEqual(ran, ["left", "right"]);
});

/** A window with a menu bar: two menus, a submenu, a separator, a role and two items of one command. */
function withBar(ran) {
  const menus = [
    { title: "File", items: [item(NewFile), separator, submenu("Open", [item(OpenTab, { input: 1, title: "a.txt" }), item(OpenTab, { input: 2, title: "a.txt" })])] },
    { title: "Edit", items: [role("copy")] },
  ];
  const r = new CommandRegistry({ keymap: KEYMAP, menus, platform: "mac", onError: () => {} });
  r.register(r.root, OpenTab, (i) => ran.push(i), on);
  return r;
}

/** Every menu, submenu, separator and item that a window publishes, each before what is in it. */
const published = (r) => {
  const flat = (its) => its.flatMap((it) => [it, ...flat(it.items ?? [])]);
  return flat(JSON.parse(JSON.stringify(r.snapshot())).menus);
};

test("menu items by number: each thing in the bar has its own, in no other window, and it stays", () => {
  const ran = [];
  const [one, two] = [withBar(ran), withBar(ran)];
  const numbers = (r) => published(r).map((it) => it.number);
  const before = numbers(one);
  assert.equal(before.length, 8);
  assert.equal(new Set([0, ...before, ...numbers(two)]).size, 17, "none twice, and none is 0, which is the bar's own");
  const reg = one.register(one.root, NewFile, () => ran.push("new"), { isEnabled: true, isChecked: true });
  one.register(one.root, Copy, () => {}, { isEnabled: false });
  assert.deepEqual(numbers(one), before);
  reg.remove();
  assert.deepEqual(numbers(one), before);
});

test("menu items by number: a press runs that item, by the rules of its key", () => {
  const ran = [];
  const [r, other] = [withBar(ran), withBar([])];
  const all = published(r);
  const at = (test) => all.filter(test).map((it) => it.number);
  assert.deepEqual(at((it) => it.title === "a.txt").map((n) => r.runMenuItem(n)), [true, true]);
  assert.deepEqual(ran.splice(0), [1, 2]);
  // Not a menu, a submenu or a separator; not what cannot run now; not another window's, nor none's.
  const [fresh] = at((it) => it.id === "file.new");
  for (const n of [...at((it) => it.kind !== "command"), fresh, 0, -1, 1.5, all.at(-1).number + 1, published(other)[4].number]) {
    assert.equal(r.runMenuItem(n), false, `${n}`);
  }
  const reg = r.register(r.root, NewFile, () => ran.push("new"), { isEnabled: false });
  assert.equal(r.runMenuItem(fresh), false, "disabled");
  reg.update(() => ran.push("new"), on);
  assert.equal(r.runMenuItem(fresh), true);
  // A dialog over the window takes the command out of reach, as it does its key.
  const dialog = r.createScope(r.root, "dialog");
  r.updateScope(dialog, { isDisabled: false, isModal: true });
  assert.equal(r.runMenuItem(fresh), false, "behind a dialog");
  assert.deepEqual(ran, ["new"]);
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

/** Runs `fn` as in a release build (`process.env.NODE_ENV` "production", as kit-react build
 *  defines it), then puts the variable back. */
function inRelease(fn) {
  const was = process.env.NODE_ENV;
  process.env.NODE_ENV = "production";
  try {
    return fn();
  } finally {
    if (was === undefined) {
      delete process.env.NODE_ENV;
    } else {
      process.env.NODE_ENV = was;
    }
  }
}

/** Two panels side by side, each a focus scope (CommandScope isFocusScope). */
function panels(r) {
  const left = r.createScope(r.root, "left");
  const right = r.createScope(r.root, "right");
  r.updateScope(left, { isDisabled: false, isModal: false, isFocusScope: true });
  r.updateScope(right, { isDisabled: false, isModal: false, isFocusScope: true });
  return { left, right };
}

test("a conflict found once a commit is done throws in a development build", () => {
  const { r, errors } = make();
  const a = r.createScope(r.root, "a");
  const b = r.createScope(r.root, "b");
  r.register(a, Back, () => {}, on);
  r.register(b, Back, () => {}, on);
  assert.throws(() => r.verify(), /kit: commands: go\.back has 2 enabled handlers at the same depth: a \(depth 1\), b \(depth 1\).*thrown in a development build/);
  // It is in the inspect document's errors too, before the throw.
  assert.equal(errors.length, 1);
  assert.equal(r.snapshot().errors[0].kind, "conflict");
  // Two in one scope, which a control in it would find, while from outside a deeper handler
  // elsewhere wins (so a key alone would never show it).
  const { r: r2 } = make();
  const c = r2.createScope(r2.root, "c");
  const deeper = r2.createScope(r2.createScope(r2.root, "d"), "deeper");
  r2.register(c, NewFile, () => {}, on);
  r2.register(c, NewFile, () => {}, on);
  r2.register(deeper, NewFile, () => {}, on);
  assert.throws(() => r2.verify(), /file\.new has 2 enabled handlers in one scope: c \(depth 1\), c \(depth 1\)/);
});

test("in a release build the same conflict is logged once while it lasts, runs nothing and is drawn disabled", () => {
  inRelease(() => {
    const { r, errors } = make();
    const a = r.createScope(r.root, "a");
    const b = r.createScope(r.root, "b");
    const ran = [];
    r.register(a, Back, () => ran.push("a"), on);
    const inB = r.register(b, Back, () => ran.push("b"), on);
    r.verify();
    r.verify();
    assert.equal(errors.length, 1, "reported once, not at every commit");
    assert.equal(errors[0].kind, "conflict");
    assert.equal(r.stateOf(Back).isEnabled, false);
    assert.equal(r.resolveMenu([item(Back)])[0].isEnabled, false);
    assert.equal(r.key(cmd("[")), false);
    assert.deepEqual(ran, []);
    assert.equal(r.snapshot().errors.some((e) => e.kind === "conflict" && e.command === "go.back"), true);
    // Gone, then back: reported again.
    inB.update(() => ran.push("b"), off);
    r.verify();
    inB.update(() => ran.push("b"), on);
    r.verify();
    assert.equal(errors.filter((e) => e.kind === "conflict").length, 3, "once more when it came back (and once more for the key)");
  });
});

test("a settled registry with one handler a command does not throw in development", () => {
  const { r } = make();
  r.register(r.root, Back, () => {}, on);
  const pane = r.createScope(r.root, "pane");
  r.register(pane, Back, () => {}, on);
  assert.doesNotThrow(() => r.verify(), "different depths: the deeper wins, no conflict");
});

test("focus scopes: two panels each handle the same command; the one the focus is in runs from outside", () => {
  const { r, errors } = make();
  const { left, right } = panels(r);
  const ran = [];
  r.register(left, Copy, () => ran.push("left"), on);
  r.register(right, Copy, () => ran.push("right"), on);
  // No panel has had the focus: none is in play from outside.
  assert.equal(r.stateOf(Copy).isEnabled, false);
  assert.equal(r.key(cmd("c")), false);
  assert.deepEqual(r.snapshot().focus, []);
  r.focusWithin(right, true);
  assert.doesNotThrow(() => r.verify(), "two panels are not a conflict");
  assert.equal(r.key(cmd("c")), true);
  assert.equal(r.invokeMenuItem([role("copy")], "edit.copy"), true);
  assert.deepEqual(ran, ["right", "right"]);
  assert.deepEqual(r.snapshot().focus, ["right"]);
  r.focusWithin(right, false);
  r.focusWithin(left, true);
  r.key(cmd("c"));
  assert.deepEqual(ran, ["right", "right", "left"]);
  // The focus leaves for something in no panel (the toolbar, the menu bar): the last stays current.
  r.focusWithin(left, false);
  r.key(cmd("c"));
  assert.deepEqual(ran, ["right", "right", "left", "left"]);
  assert.deepEqual(r.snapshot().focus, ["left"]);
  // From a control in a panel, the focus does not matter: a button in the right panel runs the right's.
  assert.equal(r.invoke(Copy, undefined, right), true);
  assert.deepEqual(ran.at(-1), "right");
  assert.equal(errors.length, 0);
});

test("focus scopes: two handlers in one focus scope are still a conflict", () => {
  const { r } = make();
  const { left } = panels(r);
  r.register(left, Copy, () => {}, on);
  r.register(left, Copy, () => {}, on);
  r.focusWithin(left, true);
  assert.throws(() => r.verify(), /edit\.copy has 2 enabled handlers/);
});

test("focus scopes: the menu bar follows the panel that is current", () => {
  const { r } = make();
  const { left, right } = panels(r);
  r.register(left, Copy, () => {}, off);
  r.register(right, Copy, () => {}, { isEnabled: true, isChecked: true });
  const menu = [role("copy")];
  r.focusWithin(left, true);
  let m = r.resolveMenu(menu);
  assert.deepEqual([m[0].isEnabled, m[0].isChecked, m[0].isRole], [false, undefined, false], "the left claims Copy, disabled");
  let heard = 0;
  r.subscribe(() => heard++);
  r.focusWithin(left, false);
  assert.equal(heard, 0, "leaving changes nothing that runs");
  r.focusWithin(right, true);
  assert.equal(heard, 1, "another panel current: a change, so the bar draws again");
  m = r.resolveMenu(menu);
  assert.deepEqual([m[0].isEnabled, m[0].isChecked], [true, true]);
  r.focusWithin(right, true);
  assert.equal(heard, 1, "the same panel again: no change");
});

test("focus scopes with disabled and modal scopes, nested panels, and a panel that goes away", () => {
  const { r } = make();
  const { left, right } = panels(r);
  const ran = [];
  r.register(r.root, Copy, () => ran.push("window"), on);
  r.register(left, Copy, () => ran.push("left"), on);
  r.register(right, Copy, () => ran.push("right"), on);
  r.focusWithin(right, true);
  // The current panel disabled: its sibling is not chosen instead; the window's handler runs.
  r.updateScope(right, { isDisabled: true, isModal: false, isFocusScope: true });
  r.key(cmd("c"));
  assert.deepEqual(ran, ["window"]);
  r.updateScope(right, { isDisabled: false, isModal: false, isFocusScope: true });
  // A dialog: only what is inside it, whatever the panels.
  const dialog = r.createScope(r.root, "dialog");
  r.updateScope(dialog, { isDisabled: false, isModal: true });
  assert.equal(r.key(cmd("c")), false);
  r.detach(dialog);
  // Panels inside a panel make a group of their own, current inside the current outer one.
  const inner1 = r.createScope(right, "inner1");
  const inner2 = r.createScope(right, "inner2");
  r.updateScope(inner1, { isDisabled: false, isModal: false, isFocusScope: true });
  r.updateScope(inner2, { isDisabled: false, isModal: false, isFocusScope: true });
  r.register(inner1, Copy, () => ran.push("inner1"), on);
  r.register(inner2, Copy, () => ran.push("inner2"), on);
  r.focusWithin(inner2, true);
  r.key(cmd("c"));
  assert.deepEqual(r.snapshot().focus, ["right", "inner2"]);
  r.focusWithin(left, true);
  r.key(cmd("c"));
  assert.deepEqual(ran, ["window", "inner2", "left"], "the outer group's current panel decides first");
  // The current panel goes away: the one current before it is current again.
  r.detach(left);
  r.key(cmd("c"));
  assert.deepEqual(ran.at(-1), "inner2");
});

test("Quit and Close Window: the platform's own action where the app has no handler", () => {
  const ran = [];
  const menus = [{ title: "File", items: [submenu("More", [role("close")])] }];
  const r = new CommandRegistry({ keymap: KEYMAP, platform: "mac", menus, onError: (e) => assert.fail(e.message) });
  const quit = { key: "q", cmd: true, shift: false, alt: false, ctrl: false };
  const close = { ...quit, key: "w" };
  assert.equal(r.stateOf(CloseWindow).isEnabled, false, "none until the window gives them");
  r.setWindowActions({ quit: () => ran.push("quit"), close: () => ran.push("close") });
  // From outside, only what the menu bar has: an app with no Quit has no key for it either.
  assert.deepEqual([r.key(close), r.key(quit)], [true, false]);
  assert.deepEqual([r.stateOf(CloseWindow).isEnabled, r.stateOf(Quit).isEnabled], [true, false]);
  assert.equal(r.resolveMenu(menus[0].items)[0].items[0].isEnabled, true);
  // From a control, which names what it draws.
  assert.equal(r.invokeMenuItem([role("quit")], "app.quit", r.root), true);
  assert.deepEqual(ran, ["close", "quit"]);
  // The app's own handler, a disabled one included, or one behind a modal scope.
  const own = r.register(r.root, CloseWindow, () => ran.push("own"), { isEnabled: false });
  assert.equal(r.key(close), false);
  own.update(() => ran.push("own"), { isEnabled: true });
  assert.equal(r.key(close), true);
  const dialog = r.createScope(r.root, "dialog");
  r.updateScope(dialog, { isDisabled: false, isModal: true });
  assert.equal(r.key(close), false);
  assert.deepEqual(ran, ["close", "quit", "own"]);
  own.remove();
  r.setWindowActions(undefined);
  assert.equal(r.stateOf(CloseWindow, r.root).isEnabled, false);
});

test("Command-Q in an app that runs without a window: its Quit, though the table names none (T2754)", () => {
  const ran = [];
  const quit = { key: "q", cmd: true, shift: false, alt: false, ctrl: false };
  const actions = { quit: () => ran.push("quit"), close: () => ran.push("close"), isQuitByClose: true };
  const r = new CommandRegistry({ keymap: defineShortcuts([NewFile], { "file.new": "Mod+N" }), platform: "mac", onError: (e) => assert.fail(e.message) });
  assert.equal(r.key(quit), false, "no window's actions yet");
  r.setWindowActions({ ...actions, isQuitByClose: false });
  assert.equal(r.key(quit), false, "an app that ends with its window keeps to its table");
  r.setWindowActions(actions);
  assert.equal(r.key(quit), true);
  assert.equal(r.key({ ...quit, shift: true }), false);
  assert.equal(r.key({ ...quit, key: "w" }), false, "no other key is given");
  // An app that names Quit, with no key on purpose, has none.
  const silent = new CommandRegistry({ keymap: defineShortcuts([Quit], { "app.quit": "none" }), platform: "mac", onError: (e) => assert.fail(e.message) });
  silent.setWindowActions(actions);
  assert.equal(silent.key(quit), false);
  // And the app's own use of the key goes first.
  const Queue = command("file.queue", { title: "Queue" });
  const used = new CommandRegistry({ keymap: defineShortcuts([Queue], { "file.queue": "Mod+Q" }), platform: "mac", onError: (e) => assert.fail(e.message) });
  used.setWindowActions(actions);
  used.register(used.root, Queue, () => ran.push("queue"), on);
  assert.equal(used.key(quit), true);
  assert.deepEqual(ran, ["quit", "queue"]);
});

test("in an ordinary window on our desktop Command-Q quits though no menu has the role (T3030)", () => {
  const ran = [];
  const press = { key: "q", cmd: true, shift: false, alt: false, ctrl: false };
  const actions = { quit: () => ran.push("quit"), close: () => {}, isQuitByClose: false, isQuitByKey: true };
  const make = (commands, keys, platform = "mac") => {
    const r = new CommandRegistry({ keymap: defineShortcuts(commands, keys), platform, onError: (e) => assert.fail(e.message) });
    r.setWindowActions(actions);
    return r;
  };
  const without = make([NewFile], { "file.new": "Mod+N" });
  assert.equal(without.key(press), true, "no Quit anywhere");
  assert.deepEqual(without.snapshot().kept, [{ keys: ["q"], modifiers: ["mod"] }], "an element that takes every key leaves it");
  assert.equal(without.key({ ...press, repeat: true }), false, "a key held down does not go on to quit the next app");
  assert.equal(make([Quit], { "app.quit": "Mod+Q" }).key(press), true, "the table names it, no menu has the role");
  assert.equal(ran.length, 2);
  // Not where the app has said something else about the key, or about Quit.
  assert.equal(make([Quit], { "app.quit": "none" }).key(press), false);
  const elsewhere = make([Quit], { "app.quit": { default: "Mod+Shift+Q", mac: "Mod+Q" } }, "other");
  assert.equal(elsewhere.key({ ...press, ctrl: true }), false, "Terminal's Control-Q is the shell's");
  assert.equal(elsewhere.snapshot().kept, undefined);
  const Queue = command("file.queue", { title: "Queue" });
  assert.equal(make([Queue], { "file.queue": "Mod+Q" }).key(press), false, "bound to a command that cannot run now");
  // The app's own Quit runs; one that cannot run now keeps the key.
  const own = make([Quit], { "app.quit": "Mod+Q" });
  const handler = own.register(own.root, Quit, () => ran.push("own"), on);
  assert.equal(own.key(press), true);
  handler.update(() => ran.push("own"), { isEnabled: false });
  assert.equal(own.key(press), false);
  assert.deepEqual(ran, ["quit", "quit", "own"]);
  // Nowhere else: a piece of the desktop, or another system.
  without.setWindowActions({ ...actions, isQuitByKey: false });
  assert.equal(without.key(press), false);
  assert.equal(without.snapshot().kept, undefined);
});

/** The text field with the focus, as the window tells it: what is done in it goes to `ran`. */
const fieldWith = (ran, ...can) => ({ can, edit: (edit) => ran.push(`field ${edit}`) });

test("the text field with the focus does its own edits, from the menu bar and by a key, before any handler", () => {
  const { r, errors } = make();
  const ran = [];
  const edit = [role("undo"), role("copy"), role("selectAll"), item(NewFile)];
  const enabled = () => r.resolveMenu(edit).map((it) => it.isEnabled);
  assert.deepEqual(enabled(), [false, false, false, false], "no field has the focus, and nothing handles them");

  const list = r.createScope(r.root, "list");
  r.register(list, Copy, () => ran.push("list copy"), on);
  r.register(r.root, NewFile, () => ran.push("new"), on);
  r.setField(fieldWith(ran, "undo", "copy"));
  assert.deepEqual(enabled(), [true, true, false, true], "what the field can do, and the app's other commands");
  for (const id of ["edit.undo", "edit.copy", "file.new"]) {
    assert.equal(r.invokeMenuItem(edit, id), true);
  }
  assert.equal(r.invokeMenuItem(edit, "edit.selectAll"), false);
  assert.equal(r.key(cmd("c")), true);
  assert.deepEqual(ran, ["field undo", "field copy", "new", "field copy"]);

  // Nothing is selected: the field's Copy does nothing, and the list's is not run in its place.
  r.setField(fieldWith(ran, "undo"));
  assert.deepEqual(enabled(), [true, false, false, true]);
  assert.equal(r.invokeMenuItem(edit, "edit.copy"), false);

  // The focus left the field: the list's Copy again.
  r.setField(undefined);
  assert.deepEqual(enabled(), [false, true, false, true]);
  assert.equal(r.invokeMenuItem(edit, "edit.copy"), true);
  assert.deepEqual(ran.slice(4), ["list copy"]);
  assert.deepEqual(errors, []);
});

test("a menu inside the interface: the part it is in, then the field, then the window; a button has no field", () => {
  const { r } = make();
  const ran = [];
  const list = r.createScope(r.root, "list");
  r.register(list, Copy, () => ran.push("list"), on);
  r.register(r.root, Copy, () => ran.push("window"), on);
  r.register(r.root, Undo, () => ran.push("window undo"), on);
  r.setField(fieldWith(ran, "copy"));
  const menu = [role("copy"), role("undo")];
  r.invokeMenuItem(menu, "edit.copy", list);
  r.invokeMenuItem(menu, "edit.copy", r.root);
  assert.deepEqual(ran, ["list", "field copy"]);
  assert.deepEqual([list, r.root].map((s) => r.resolveMenu(menu, s)[1].isEnabled), [false, false], "the field has nothing to undo");
  // A press on a button takes the focus from the field, so what the button says is the window's.
  assert.equal(r.stateOf(Undo, r.root).isEnabled, true);
  r.invoke(Copy, undefined, r.root);
  assert.equal(ran.at(-1), "window");
});

test("a conflict is one while a field has the focus too", () => {
  const { r } = make();
  r.register(r.createScope(r.root, "a"), Copy, () => {}, on);
  r.register(r.createScope(r.root, "b"), Copy, () => {}, on);
  assert.equal(r.conflicts().length, 1);
  r.setField(fieldWith([], "copy"));
  assert.equal(r.conflicts().length, 1);
});

test("the mouse's back and forward buttons run Back and Forward, from outside, as their keys do", () => {
  const { r, errors } = make();
  const ran = [];
  const back = r.register(r.root, Back, () => ran.push("back"), on);
  r.register(r.root, Forward, () => ran.push("forward"), on);
  assert.equal(r.navigate("back"), true);
  assert.equal(r.navigate("forward"), true);
  assert.deepEqual(ran, ["back", "forward"]);
  back.update(() => ran.push("back"), off);
  assert.equal(r.navigate("back"), false, "nowhere to go back to");
  const dialog = r.createScope(r.root, "dialog");
  r.updateScope(dialog, { isDisabled: false, isModal: true });
  assert.equal(r.navigate("forward"), false, "a dialog with no Forward of its own");
  r.register(dialog, Back, () => ran.push("dialog"), on);
  assert.equal(r.navigate("back"), true);
  assert.deepEqual(ran, ["back", "forward", "dialog"]);
  assert.deepEqual(errors, []);
});

test("in a window without Back, the back button does nothing and is no error", () => {
  const errors = [];
  const r = new CommandRegistry({ keymap: defineShortcuts([NewFile], { "file.new": "Mod+N" }), platform: "mac", onError: (e) => errors.push(e) });
  assert.equal(r.navigate("back"), false);
  assert.deepEqual(errors, []);
});

test("a destructive item says so in the drawn menu and in the publication, and no other item does", () => {
  const tree = [item(NewFile), item(Rename, { isDestructive: true })];
  const r = new CommandRegistry({ keymap: KEYMAP, platform: "mac", menus: [{ title: "File", items: tree }] });
  assert.deepEqual(r.resolveMenu(tree).map((i) => i.isDestructive), [undefined, true]);
  assert.deepEqual(r.snapshot().menus[0].items.map((i) => i.isDestructive), [undefined, true]);
});


test("the publication names the strokes of Quit only while Quit can run", () => {
  const { r } = make("other");
  assert.equal(r.snapshot().kept, undefined);
  const off_ = r.register(r.root, Quit, () => {}, off);
  assert.equal(r.snapshot().kept, undefined);
  off_.remove();
  r.register(r.root, Quit, () => {}, on);
  assert.deepEqual(r.snapshot().kept, [{ keys: ["q"], modifiers: ["mod"] }]);
});

test("a handler names its command and leaves its rows out of menus, keys and numbers kept", () => {
  const errors = [];
  const r = new CommandRegistry({ keymap: KEYMAP, platform: "mac", onError: (e) => errors.push(e), menus: [{ title: "File", items: [item(NewFile), role("close")] }] });
  const rows = () => r.snapshot().menus[0].items.map((row) => [row.number, row.title, row.isEnabled]);
  const [first, second] = rows();
  let ran = 0;
  let closed = 0;
  const named = r.register(r.root, NewFile, () => ran++, { isEnabled: true, title: "New Tab" });
  r.register(r.root, CloseWindow, () => closed++, on);
  assert.deepEqual(rows(), [[first[0], "New Tab", true], [second[0], "Close Window", true]]);
  assert.equal(r.stateOf(NewFile).title, "New Tab");
  const version = r.version;
  named.update(() => ran++, { isEnabled: true, title: "New Tab" });
  assert.equal(r.version, version);
  // A message made anew at each draw says the same: nothing has changed.
  named.update(() => ran++, { isEnabled: true, title: { toString: () => "New Tab" } });
  assert.equal(r.version, version);
  named.update(() => ran++, { isEnabled: true, isHidden: true });
  assert.deepEqual(rows(), [[second[0], "Close Window", true]]);
  assert.equal(r.key(cmd("n")), true);
  assert.equal(ran, 1);
  assert.deepEqual(r.resolveMenu(r.menus[0].items).map((row) => !!row.isHidden), [true, false]);
  // Under a dialog nothing of it can run, and no row comes back for that.
  r.updateScope(r.createScope(r.root, "dialog"), { isDisabled: false, isModal: true });
  assert.deepEqual(rows(), [[second[0], "Close Window", false]]);
  assert.deepEqual(errors, []);
});

test("an app that has settings: its Settings command and Command-comma open them where it handles neither (D578)", () => {
  const comma = cmd(",");
  const actions = (opened) => ({ quit: () => {}, close: () => {}, isQuitByClose: false, isQuitByKey: true, settings: () => opened.push("desktop") });
  const NAMED = defineShortcuts([Settings], { "app.settings": STANDARD_SHORTCUTS["app.settings"] });
  const NONE = defineShortcuts([NewFile], { "file.new": "Mod+N" });
  for (const [keymap, menus] of [[NAMED, [{ title: "App", items: [role("settings")] }]], [NAMED, []], [NONE, []]]) {
    const opened = [];
    const r = new CommandRegistry({ keymap, menus, platform: "mac" });
    assert.equal(r.key(comma), false, "nothing without settings");
    r.setWindowActions(actions(opened));
    assert.equal(r.key(comma), true);
    assert.equal(r.key({ ...comma, repeat: true }), true, "a key held down is taken too");
    assert.deepEqual(opened, ["desktop"]);
    if (menus.length) {
      assert.equal(r.stateOf(Settings, undefined, true).isEnabled, true);
      r.invoke(Settings);
      assert.deepEqual(opened, ["desktop", "desktop"]);
    }
  }
  // The app's own handler goes first, a disabled one included.
  const opened = [];
  const r = new CommandRegistry({ keymap: NAMED, platform: "mac" });
  r.setWindowActions(actions(opened));
  const own = r.register(r.root, Settings, () => opened.push("own"), on);
  assert.equal(r.key(comma), true);
  own.update(() => {}, off);
  assert.equal(r.key(comma), false);
  assert.deepEqual(opened, ["own"]);
});

test("a table that gives Command-comma to another command, or Settings another key, keeps it", () => {
  for (const keymap of [
    defineShortcuts([NewFile], { "file.new": "Mod+," }),
    defineShortcuts([Settings], { "app.settings": "none" }),
    defineShortcuts([Settings], { "app.settings": "Mod+." }),
  ]) {
    const opened = [];
    const r = new CommandRegistry({ keymap, platform: "mac" });
    r.setWindowActions({ quit: () => {}, close: () => {}, isQuitByClose: false, isQuitByKey: true, settings: () => opened.push("desktop") });
    assert.equal(r.key(cmd(",")), false);
    assert.deepEqual(opened, []);
  }
});

test("where Control is the shortcut key, no key opens an app's settings, and the menu's command does", () => {
  const NAMED = defineShortcuts([Settings], { "app.settings": STANDARD_SHORTCUTS["app.settings"] });
  const opened = [];
  const r = new CommandRegistry({ keymap: NAMED, menus: [{ title: "App", items: [role("settings")] }], platform: "other" });
  r.setWindowActions({ quit: () => {}, close: () => {}, isQuitByClose: false, isQuitByKey: true, settings: () => opened.push("desktop") });
  assert.equal(r.shortcutOf(Settings), undefined);
  assert.equal(r.key({ ...cmd(","), ctrl: true }), false);
  assert.deepEqual(opened, []);
  assert.equal(r.invoke(Settings, undefined, undefined, true), true);
  assert.deepEqual(opened, ["desktop"]);
});

test("with a modal scope open, the desktop's Settings waits as an app's own would", () => {
  const NAMED = defineShortcuts([Settings], { "app.settings": STANDARD_SHORTCUTS["app.settings"] });
  for (const [keymap, menus] of [[NAMED, [{ title: "App", items: [role("settings")] }]], [defineShortcuts([NewFile], { "file.new": "Mod+N" }), []]]) {
    const opened = [];
    const r = new CommandRegistry({ keymap, menus, platform: "mac" });
    r.setWindowActions({ quit: () => {}, close: () => {}, isQuitByClose: false, isQuitByKey: true, settings: () => opened.push("desktop") });
    const dialog = r.createScope(r.root, "dialog");
    dialog.attach?.();
    r.updateScope(dialog, { isDisabled: false, isModal: true });
    assert.equal(r.key(cmd(",")), false);
    assert.equal(r.invoke(Settings, undefined, undefined, true), false);
    assert.deepEqual(opened, []);
    r.updateScope(dialog, { isDisabled: false, isModal: false });
    assert.equal(r.key(cmd(",")), true);
    assert.deepEqual(opened, ["desktop"]);
  }
});

test("the strokes a web page leaves to the window: the kept commands', and more while it does not answer, each while it can run", () => {
  const Own = command("app.openLocation", { title: "Open Location" });
  const Stop = command("view.stop", { title: "Stop" });
  const keymap = defineShortcuts([Own, Stop, CloseWindow, Quit, Back, Reload], {
    "app.openLocation": "Mod+L", "view.stop": "Mod+.", "window.close": "Mod+W", "app.quit": "Mod+Q", "go.back": "Mod+[", "view.reload": "Mod+R",
  });
  const r = new CommandRegistry({ keymap, platform: "other", onError: (e) => assert.fail(e.message) });
  const keys = (list) => (list ?? []).map((s) => s.keys[0]).sort().join("");
  assert.equal(r.snapshot().kept, undefined, "nothing can run");
  for (const c of [Own, Stop, CloseWindow, Quit, Back, Reload]) {
    r.register(r.root, c, () => {}, { isEnabled: true });
  }
  assert.equal(keys(r.snapshot().kept), "qw");
  assert.equal(keys(r.snapshot().silent), ".[r");
  r.setKeptFromPages([Own]);
  assert.equal(keys(r.snapshot().kept), "lqw");
});
