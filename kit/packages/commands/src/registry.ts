// The registry: one a window. It holds the scopes (a tree, by React context), the handlers each
// part of the interface registered in them, and the window's shortcut table, and it answers what
// a command does here, from where, and whether it can (docs/commands.md, "Scopes and dispatch").
//
// The rules, each with its test in test/registry.test.mjs:
// - A scope is active when neither it nor a scope above it is disabled. While a modal scope is
//   active, only handlers inside the latest modal scope are reachable, from outside and from a
//   control alike. Quit, Hide, Minimize and Zoom are not the window's, and pass it; Close Window's
//   platform action does not.
// - A focus scope (a panel) is in play from outside only while it is the current one of its
//   group: the focus scopes whose nearest enclosing focus scope (or the window) is the same. The
//   current one is the one the focus is in, or was last in; none before the focus enters one.
// - From a control (a button, a menu item inside the interface): start at the control's scope
//   and walk up to the first scope with an enabled handler.
// - From outside any scope (a key, the menu bar): the enabled handler in the deepest scope in
//   play wins (reachable, and every focus scope above it current).
// - Two enabled handlers for one command where one is chosen (one scope from a control, one
//   depth from outside) is an error, never settled by order: `verify` finds it once a commit is
//   done; it throws in a development build, and in a release it is reported once and the command
//   runs nothing and is drawn disabled (D220).
// - A key: every stroke that matches the event and whose command has an enabled handler is
//   collected first; more than one command is an error; otherwise the command runs, and the
//   key is consumed only if it did.
// - The mouse's back and forward buttons run Back and Forward as a key does, from outside.
// - A handler that is there but disabled still claims its command: a role does not stand in.
// - The text field with the focus does its own edits (Undo, Redo, Cut, Copy, Paste, Select All).
//   From outside it goes before every handler, as it does for their keys. From a menu inside the
//   interface it goes before the window's own handlers, and after those of the part the menu is in.
//   A button is not a menu: a press on it takes the focus, so the field has it no more.
// - Quit and Close Window have the platform's own action where the app has no handler at all: from a
//   control, and from outside where the window's menu bar has the role.
// - In an ordinary window on our desktop, Command-Q is Quit though no menu has the role, as on a Mac
//   (T3030); so too in an app that runs without a window (T2754), where it closes the app's windows and
//   ends nothing. An app's own Quit, and its own use of the key, go first: a table that binds the key
//   to another command, or Quit to other keys or to "none", keeps it.
// - In an app that has settings, on our desktop, the Settings command and Command-comma open them where
//   the app handles neither, by the same rule, and no modal scope is open (D578). An app without
//   settings has no such stand-in.
import type { Text } from "@rouge-kit/intl";
import type { FieldEdit, FocusedField, KeyPress, NavigateTo, WindowActions } from "@rouge-kit/react";
import { titleOf, type Command, type InputOf } from "./command.ts";
import { inOrder, itemAt, itemNamer, ROLE_COMMANDS, submenu, type MenuBarMenu, type MenuItem, type PublishedMenuItem, type ResolvedMenuItem } from "./menu.ts";
import { defineShortcuts, type Keymap } from "./shortcuts.ts";
import { Back, CloseWindow, Copy, Cut, Forward, Hide, Minimize, Paste, Quit, Redo, Reload, SelectAll, Settings, STANDARD_SHORTCUTS, Undo, Zoom } from "./standard.ts";
import { currentPlatform, strokeText, type Platform, type Modifier } from "./notation.ts";
import { matches, keysOf } from "./stroke.ts";

//
// Types.
//

/** A handler's state: whether it can run now, whether its item shows a check, and how its items are
 *  written now. */
export interface HandlerState {
  readonly isEnabled: boolean;
  readonly isChecked?: boolean;
  /** What its items are called now, where that follows a state ("Close Pane", "Close Tab"; Show
   *  Sidebar, Hide Sidebar): in place of the command's title. */
  readonly title?: Text;
  /** Its items are left out of every menu, its keys still act: where another item says the same here.
   *  An item that cannot run is disabled and stays (D63). */
  readonly isHidden?: boolean;
}

/** What a command is from somewhere: whether it can run, whether something claims it, its check. */
export interface CommandState {
  readonly isEnabled: boolean;
  readonly isClaimed: boolean;
  readonly isChecked: boolean | undefined;
  /** Left out where its handler names nothing of its own. */
  readonly title?: Text;
  readonly isHidden?: true;
}

export type CommandErrorKind = "conflict" | "key-conflict" | "unknown-command" | "missing-input";

/** Two enabled handlers or more where one is chosen: from outside, at the deepest depth in play;
 *  from a control, in one scope. */
export interface CommandConflict {
  readonly command: string;
  readonly message: string;
}

export interface CommandErrorRecord {
  readonly kind: CommandErrorKind;
  readonly command: string | undefined;
  readonly message: string;
}

/** A registered handler; `update` changes it in place, `remove` takes it away. */
export interface Registration {
  readonly update: (run: (input: any) => void, state: HandlerState) => void;
  readonly remove: () => void;
}

export interface RegistryOptions {
  readonly keymap: Keymap;
  /** The window's menu bar: published with the rest, drawn by the shell or by CommandMenuBar. */
  readonly menus?: readonly MenuBarMenu[];
  /** Whose shortcuts and notation (default: the platform the app runs on). */
  readonly platform?: Platform;
  /** Where errors go. Default: written as `kit: commands: …` to the app's error output. */
  readonly onError?: (e: CommandErrorRecord) => void;
}

interface Handler {
  /** Names it in a conflict's key, so that one conflict is reported once while it lasts. */
  readonly serial: number;
  readonly scope: CommandScopeNode;
  readonly command: string;
  run: (input: any) => void;
  state: HandlerState;
}

/** What one command resolves to from somewhere: the handler to run, or a conflict. */
interface Resolution {
  readonly handler: Handler | undefined;
  readonly conflict: readonly Handler[] | undefined;
  readonly isClaimed: boolean;
}

//
// Constants.
//

/** Command-Q, where the table names no Quit. */
const QUIT_KEYMAP = defineShortcuts([Quit], { "app.quit": STANDARD_SHORTCUTS["app.quit"] });
const SETTINGS_KEYMAP = defineShortcuts([Settings], { "app.settings": STANDARD_SHORTCUTS["app.settings"] });

/** What is the app's or the window manager's and not what the window shows: a modal scope leaves these. */
const PASSES_MODAL: ReadonlySet<string> = new Set([Quit.id, Hide.id, Minimize.id, Zoom.id]);

// What a person asks of a page that has stopped answering (docs/web-view.md, "Keys over a page"). Stop
// has no shared command: an app's own is known by its id.
const SILENT_PAGE: readonly string[] = [Reload.id, "view.stop", Back.id, Forward.id];

/** How many recent errors the registry keeps for the inspect interface. */
const KEPT_ERRORS = 20;

/** The last number given to something in a menu bar, whichever window's: none is given twice while the
 *  app runs, so that a press on a menu read long ago never runs another item. 0 is the bar itself. */
let lastNumber = 0;

/** What a text field does itself, by the command. */
const FIELD_EDITS: ReadonlyMap<string, FieldEdit> = new Map([
  [Undo.id, "undo"], [Redo.id, "redo"], [Cut.id, "cut"], [Copy.id, "copy"], [Paste.id, "paste"], [SelectAll.id, "selectAll"],
]);

/** Whether this is a development build: the one switch the framework has, which a release build
 *  sets (`kit-react build` defines `process.env.NODE_ENV` as "production"; the style package and
 *  the reconciler read the same). Read at each call, so that a test can run both. */
export function isDevelopmentBuild(): boolean {
  return typeof process !== "undefined" && process.env.NODE_ENV !== "production";
}

/** A scope: a part of the interface (a window, a pane, a dialog) that handlers are registered in. */
export class CommandScopeNode {
  readonly parent: CommandScopeNode | undefined;
  readonly depth: number;
  readonly name: string;
  isDisabled = false;
  isModal = false;
  /** A panel: in play from outside only while it is the current one of its group. */
  isFocusScope = false;
  isAttached = true;
  /** When it last became modal (the latest active modal scope is the one reachable). */
  modalSince = 0;
  /** When the focus last entered it (0: never); the latest of its group is the current one. */
  focusSince = 0;

  constructor(parent: CommandScopeNode | undefined, name: string) {
    this.parent = parent;
    this.depth = parent ? parent.depth + 1 : 0;
    this.name = name;
  }

  /** The focus scopes it is grouped with share this: its nearest enclosing focus scope, or the
   *  window's scope. */
  get focusGroup(): CommandScopeNode | undefined {
    let n = this.parent;
    while (n && n.parent && !n.isFocusScope) {
      n = n.parent;
    }
    return n;
  }

  /** Whether `this` is `s` or inside it. */
  isWithin(s: CommandScopeNode): boolean {
    for (let n: CommandScopeNode | undefined = this; n; n = n.parent) {
      if (n === s) {
        return true;
      }
    }
    return false;
  }
}

export class CommandRegistry {
  readonly keymap: Keymap;
  readonly menus: readonly MenuBarMenu[];
  readonly root: CommandScopeNode;
  private readonly onError: (e: CommandErrorRecord) => void;
  private readonly handlers = new Map<string, Set<Handler>>();
  private readonly modals = new Set<CommandScopeNode>();
  private readonly focusScopes = new Set<CommandScopeNode>();
  /** The conflicts reported, by key, while they last: a conflict is reported once. */
  private reported = new Set<string>();
  private serials = 0;
  private focusCount = 0;
  private readonly listeners = new Set<() => void>();
  private readonly errors: CommandErrorRecord[] = [];
  private modalCount = 0;
  private actions: WindowActions | undefined;
  private field: FocusedField | undefined;
  private keptFromPages: readonly string[] = [];
  /** Bumped on every change, for subscribers that compare snapshots (useSyncExternalStore). */
  version = 0;
  /** The menu bar's menus and everything in them, each before what is in it. The first has the
   *  number `firstNumber`, and each after it the next. */
  private readonly numbered: readonly MenuItem[];
  private readonly firstNumber: number;
  private readonly fixedPlatform: Platform | undefined;
  /** The platform that the listeners were last told of. */
  private shown: Platform;

  constructor(options: RegistryOptions) {
    this.keymap = options.keymap;
    this.menus = options.menus ?? [];
    this.numbered = inOrder(this.menus.map((m) => submenu(m.title, m.items)));
    this.firstNumber = lastNumber + 1;
    lastNumber += this.numbered.length;
    this.fixedPlatform = options.platform;
    this.shown = this.platform;
    this.root = new CommandScopeNode(undefined, "window");
    this.onError = options.onError ?? ((e) => console.error(`kit: commands: ${e.message}`));
  }

  // ------------------------------------------------------------------ changes

  /** Listen to every change of handlers, their state or the scopes; returns the unsubscriber. */
  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  /** Whose keys and notation, as of now: the person may change their key while the app runs. */
  get platform(): Platform {
    return this.fixedPlatform ?? currentPlatform();
  }

  /** Tells the listeners, when the platform is another than they were last told of. */
  followPlatform() {
    if (this.platform !== this.shown) {
      this.shown = this.platform;
      this.changed();
    }
  }

  private changed() {
    this.version++;
    for (const l of [...this.listeners]) {
      l();
    }
  }

  private report(kind: CommandErrorKind, command: string | undefined, message: string) {
    const e = { kind, command, message };
    this.errors.push(e);
    if (this.errors.length > KEPT_ERRORS) {
      this.errors.shift();
    }
    this.onError(e);
  }

  /** What the platform does for the window's Quit and Close Window (CommandWindow); none for a window
   *  that is not the app's own. */
  setWindowActions(actions: WindowActions | undefined) {
    if (this.actions === actions) {
      return;
    }
    this.actions = actions;
    this.changed();
  }

  /** The commands that a web page never takes, beside Close Window and Quit (CommandWindow). */
  setKeptFromPages(commands: readonly Command[]) {
    const ids = commands.map((c) => c.id);
    if (ids.join() === this.keptFromPages.join()) {
      return;
    }
    commands.forEach((c) => this.known(c));
    this.keptFromPages = ids;
    this.changed();
  }

  /** The text field of the window that has the focus, and what it can do now (CommandWindow). */
  setField(field: FocusedField | undefined) {
    if (this.field === field) {
      return;
    }
    this.field = field;
    this.changed();
  }

  /** What an edit command is while a text field has the focus: the field's, whether it can do it now
   *  or not. */
  private inField(id: string): Resolution | undefined {
    const { field } = this;
    const edit = FIELD_EDITS.get(id);
    if (!field || !edit) {
      return undefined;
    }
    const handler = { serial: 0, scope: this.root, command: id, run: () => field.edit(edit), state: { isEnabled: true } };
    return { handler: field.can.includes(edit) ? handler : undefined, conflict: undefined, isClaimed: true };
  }

  /** The platform's own action for a command nothing in the app handles. */
  private standIn(id: string): Handler | undefined {
    // A window with a dialog open is not closed from under it.
    // (Nor are the desktop's Settings opened over one: an app's own Settings command waits there too.)
    const run = id === Quit.id ? this.actions?.quit : this.topModal() ? undefined : id === Settings.id ? this.actions?.settings : id === CloseWindow.id ? this.actions?.close : undefined;
    if (!run || this.handlers.get(id)?.size) {
      return undefined;
    }
    return { serial: 0, scope: this.root, command: id, run: () => run(), state: { isEnabled: true } };
  }

  /** A scope inside `parent`. It counts at once; `detach` takes it away. */
  createScope(parent: CommandScopeNode, name = "scope"): CommandScopeNode {
    return new CommandScopeNode(parent, name);
  }

  updateScope(s: CommandScopeNode, state: { readonly isDisabled: boolean; readonly isModal: boolean; readonly isFocusScope?: boolean }) {
    const isFocusScope = state.isFocusScope ?? false;
    if (s.isDisabled === state.isDisabled && s.isModal === state.isModal && s.isFocusScope === isFocusScope) {
      return;
    }
    if (state.isModal && !s.isModal) {
      s.modalSince = ++this.modalCount;
    }
    s.isDisabled = state.isDisabled;
    s.isModal = state.isModal;
    s.isFocusScope = isFocusScope;
    this.syncModal(s);
    this.syncFocus(s);
    this.changed();
  }

  /** The focus entered a focus scope (`isWithin`), or left it. Entering makes it the current one
   *  of its group; leaving changes nothing in what runs: it stays current until the focus enters
   *  another of its group (the focus on the toolbar, in a menu, on nothing). */
  focusWithin(s: CommandScopeNode, isWithin: boolean) {
    if (!isWithin) {
      return;
    }
    const wasCurrent = this.isCurrent(s);
    s.focusSince = ++this.focusCount;
    if (!wasCurrent) {
      this.changed();
    }
  }

  attach(s: CommandScopeNode) {
    if (s.isAttached) {
      return;
    }
    s.isAttached = true;
    if (s.isModal) {
      s.modalSince = ++this.modalCount;
    }
    this.syncModal(s);
    this.syncFocus(s);
    this.changed();
  }

  detach(s: CommandScopeNode) {
    if (!s.isAttached) {
      return;
    }
    s.isAttached = false;
    this.syncModal(s);
    this.syncFocus(s);
    this.changed();
  }

  private syncModal(s: CommandScopeNode) {
    if (s.isModal && s.isAttached) {
      this.modals.add(s);
    } else {
      this.modals.delete(s);
    }
  }

  private syncFocus(s: CommandScopeNode) {
    if (s.isFocusScope && s.isAttached) {
      this.focusScopes.add(s);
    } else {
      this.focusScopes.delete(s);
    }
  }

  /** Registers a handler for a command in a scope. Its `remove` takes it away. */
  register(scope: CommandScopeNode, c: Command, run: (input: any) => void, state: HandlerState): Registration {
    this.known(c);
    const h: Handler = { serial: ++this.serials, scope, command: c.id, run, state };
    const set = this.handlers.get(c.id) ?? new Set();
    this.handlers.set(c.id, set);
    set.add(h);
    this.changed();
    return {
      update: (next, s) => {
        h.run = next;
        // A title is compared as written: a message is another object each time it is made.
        if (s.isEnabled !== h.state.isEnabled || s.isChecked !== h.state.isChecked || String(s.title) !== String(h.state.title) || s.isHidden !== h.state.isHidden) {
          h.state = s;
          this.changed();
        }
      },
      remove: () => {
        if (set.delete(h)) {
          this.changed();
        }
      },
    };
  }

  /** Reports a command the window's shortcut table does not list (every command has an entry,
   *  or is listed as having none on purpose). */
  private known(c: Command) {
    if (!this.keymap.commands.has(c.id)) {
      this.report("unknown-command", c.id, `${c.id} is not in this window's shortcut table: add it, with "none" if it has no shortcut on purpose`);
    }
  }

  // ------------------------------------------------------------------ reachability

  private isActive(s: CommandScopeNode): boolean {
    for (let n: CommandScopeNode | undefined = s; n; n = n.parent) {
      if (!n.isAttached || n.isDisabled) {
        return false;
      }
    }
    return true;
  }

  /** The latest modal scope that is active, if any. */
  private topModal(): CommandScopeNode | undefined {
    let top: CommandScopeNode | undefined;
    for (const m of this.modals) {
      if (this.isActive(m) && (!top || m.modalSince > top.modalSince)) {
        top = m;
      }
    }
    return top;
  }

  /** The modal scope that holds the command `id` back, if any. */
  private modalFor(id: string): CommandScopeNode | undefined {
    return PASSES_MODAL.has(id) ? undefined : this.topModal();
  }

  private isReachable(s: CommandScopeNode, top: CommandScopeNode | undefined): boolean {
    return this.isActive(s) && (!top || s.isWithin(top));
  }

  /** Whether a focus scope is the current one of its group: the latest the focus entered among
   *  those attached (disabled ones included: a disabled panel that has the focus leaves its
   *  siblings out of play too). */
  private isCurrent(f: CommandScopeNode): boolean {
    if (!f.focusSince) {
      return false;
    }
    const group = f.focusGroup;
    for (const g of this.focusScopes) {
      if (g !== f && g.focusSince > f.focusSince && g.focusGroup === group) {
        return false;
      }
    }
    return true;
  }

  /** Whether a scope's handlers count from outside (a key, the menu bar): reachable, and every
   *  focus scope from it up to the modal scope, or the window, is the current one of its group. */
  private isInPlay(s: CommandScopeNode, top: CommandScopeNode | undefined): boolean {
    if (!this.isReachable(s, top)) {
      return false;
    }
    for (let n: CommandScopeNode | undefined = s; n && n !== top; n = n.parent) {
      if (n.isFocusScope && !this.isCurrent(n)) {
        return false;
      }
    }
    return true;
  }

  // ------------------------------------------------------------------ resolution

  /** From outside any scope (a key, the menu bar): the text field with the focus for its own edits,
   *  and else what the handlers come to. */
  private resolveOutside(id: string): Resolution {
    return this.inField(id) ?? this.resolveHandlers(id);
  }

  /** The enabled handler in the deepest scope in play; two at that depth are a conflict. */
  private resolveHandlers(id: string): Resolution {
    const top = this.modalFor(id);
    const reachable = [...(this.handlers.get(id) ?? [])].filter((h) => this.isInPlay(h.scope, top));
    const enabled = reachable.filter((h) => h.state.isEnabled);
    if (!enabled.length) {
      const handler = this.menus.some((m) => hasRole(m.items, id)) ? this.standIn(id) : undefined;
      return { handler, conflict: undefined, isClaimed: reachable.length > 0 };
    }
    const deepest = Math.max(...enabled.map((h) => h.scope.depth));
    const at = enabled.filter((h) => h.scope.depth === deepest);
    return at.length > 1 ? { handler: undefined, conflict: at, isClaimed: true } : { handler: at[0], conflict: undefined, isClaimed: true };
  }

  /** From a control in `from`: up from its scope to the first scope with an enabled handler, no
   *  further than a modal scope; two in that scope are a conflict. A menu comes to the text field with
   *  the focus before it comes to the window's own scope, or the modal one. */
  private resolveFrom(from: CommandScopeNode, id: string, isMenu: boolean): Resolution {
    const all = [...(this.handlers.get(id) ?? [])];
    const top = this.modalFor(id);
    if (!this.isReachable(from, top)) {
      return { handler: undefined, conflict: undefined, isClaimed: all.some((h) => from.isWithin(h.scope)) };
    }
    let isClaimed = false;
    const last = top ?? this.root;
    for (let s: CommandScopeNode | undefined = from; s; s = s === last ? undefined : s.parent) {
      const field = isMenu && s === last ? this.inField(id) : undefined;
      if (field) {
        return field;
      }
      const here = all.filter((h) => h.scope === s);
      isClaimed ||= here.length > 0;
      const enabled = here.filter((h) => h.state.isEnabled);
      if (enabled.length > 1) {
        return { handler: undefined, conflict: enabled, isClaimed };
      }
      if (enabled.length === 1) {
        return { handler: enabled[0], conflict: undefined, isClaimed };
      }
    }
    return { handler: this.standIn(id), conflict: undefined, isClaimed };
  }

  private resolve(id: string, from: CommandScopeNode | undefined, isMenu: boolean): Resolution {
    return from ? this.resolveFrom(from, id, isMenu) : this.resolveOutside(id);
  }

  private conflictMessage(id: string, hs: readonly Handler[], from: CommandScopeNode | undefined): string {
    const where = hs.map((h) => `${h.scope.name} (depth ${h.scope.depth})`).join(", ");
    return `${id} has ${hs.length} enabled handlers ${from ? "in one scope" : "at the same depth"}: ${where}. Disable all but one (a scope's isDisabled, or the handler's isEnabled), or put each panel in a focus scope of its own (isFocusScope); declaration order does not choose.`;
  }

  // ------------------------------------------------------------------ queries

  /** A command's state from a control in `from`, a menu if `isMenu`, or from outside any scope. */
  stateOf(c: Command, from?: CommandScopeNode, isMenu = false): CommandState {
    const r = this.resolve(c.id, from, isMenu);
    const checkedBy = r.handler ?? r.conflict?.[0] ?? this.claimingHandler(c.id, from);
    // How its items are written stays with its one handler while that one is out of reach (behind a
    // dialog, under a disabled scope): a menu does not change its rows for that.
    const only = this.handlers.get(c.id)?.size === 1 ? [...this.handlers.get(c.id)!][0] : undefined;
    const namedBy = checkedBy ?? only;
    return {
      isEnabled: !!r.handler, isClaimed: r.isClaimed, isChecked: checkedBy?.state.isChecked,
      ...(namedBy?.state.title !== undefined ? { title: namedBy.state.title } : undefined),
      ...(namedBy?.state.isHidden ? { isHidden: true as const } : undefined),
    };
  }

  private claimingHandler(id: string, from: CommandScopeNode | undefined): Handler | undefined {
    const top = this.modalFor(id);
    return [...(this.handlers.get(id) ?? [])].find((h) => (from ? this.isReachable(h.scope, top) && from.isWithin(h.scope) : this.isInPlay(h.scope, top)));
  }

  // ------------------------------------------------------------------ conflicts

  /** Every conflict now: two enabled handlers or more for one command at the deepest depth in
   *  play from outside, or in one reachable scope (as a control there would find them). */
  conflicts(): CommandConflict[] {
    return this.conflictSets().map(({ id, hs, from }) => ({ command: id, message: this.conflictMessage(id, hs, from) }));
  }

  private conflictSets(): { readonly id: string; readonly hs: readonly Handler[]; readonly from: CommandScopeNode | undefined; readonly key: string }[] {
    const out: { id: string; hs: readonly Handler[]; from: CommandScopeNode | undefined; key: string }[] = [];
    const keyOf = (id: string, hs: readonly Handler[]) => `${id}:${hs.map((h) => h.serial).sort((a, b) => a - b).join(",")}`;
    for (const [id, set] of this.handlers) {
      if (set.size < 2) {
        continue;
      }
      const outside = this.resolveHandlers(id).conflict;
      if (outside) {
        out.push({ id, hs: outside, from: undefined, key: keyOf(id, outside) });
      }
      const top = this.modalFor(id);
      const byScope = new Map<CommandScopeNode, Handler[]>();
      for (const h of set) {
        if (h.state.isEnabled && this.isReachable(h.scope, top)) {
          byScope.set(h.scope, [...(byScope.get(h.scope) ?? []), h]);
        }
      }
      for (const [scope, hs] of byScope) {
        const key = keyOf(id, hs);
        if (hs.length > 1 && !out.some((o) => o.key === key)) {
          out.push({ id, hs, from: scope, key });
        }
      }
    }
    return out;
  }

  /**
   * Looks for conflicts in the registry as it is now, which must be a settled state: a commit's
   * effects all done (CommandWindow calls it as it draws, which React does after the commit that
   * changed the registry). A new conflict is reported (`errors`, the inspect document); in a
   * development build the first one is then thrown, so the app fails where the mistake is. In a
   * release nothing is thrown: the command runs nothing and is drawn disabled.
   */
  verify(): void {
    const found = this.conflictSets();
    const keys = new Set(found.map((f) => f.key));
    for (const f of found) {
      if (!this.reported.has(f.key)) {
        this.report("conflict", f.id, this.conflictMessage(f.id, f.hs, f.from));
      }
    }
    this.reported = keys;
    const first = found[0];
    if (first && isDevelopmentBuild()) {
      throw new Error(`kit: commands: ${this.conflictMessage(first.id, first.hs, first.from)} (thrown in a development build; a release runs nothing and draws the command disabled)`);
    }
  }

  /** The shortcut shown for a command on this window's platform, in the components' notation. */
  shortcutOf(c: Command): string | undefined {
    return this.keymap.shortcut(c.id, this.platform);
  }

  // ------------------------------------------------------------------ dispatch

  /** Runs a command: from a control in `from`, a menu if `isMenu`, or from outside any scope. Returns
   *  whether a handler ran. A conflict is reported and runs nothing. */
  invoke<C extends Command>(c: C, input?: InputOf<C>, from?: CommandScopeNode, isMenu = false): boolean {
    this.known(c);
    if (c.hasInput && input === undefined) {
      // The types make this impossible from TSX; a caller that gets around them is told.
      this.report("missing-input", c.id, `${c.id} takes an input and was run without one: nothing ran`);
      return false;
    }
    const r = this.resolve(c.id, from, isMenu);
    if (r.conflict) {
      this.report("conflict", c.id, this.conflictMessage(c.id, r.conflict, from));
      return false;
    }
    if (!r.handler) {
      return false;
    }
    r.handler.run(input);
    return true;
  }

  /** A key press from the window: returns whether a command ran (and so the key is consumed). */
  key(e: KeyPress & { readonly repeat?: boolean }): boolean {
    const ids = [...this.keymap.commands.keys()].filter((id) => this.keymap.strokes(id, this.platform).some((s) => matches(s, e, this.platform)));
    const live = ids.map((id) => [id, this.resolveOutside(id)] as const).filter(([, r]) => r.handler || r.conflict);
    if (live.length > 1) {
      const names = live.map(([id]) => id);
      this.report("key-conflict", undefined, `${describeKey(e)} is the shortcut of ${names.length} commands that can run here: ${names.join(", ")}. A key runs one command.`);
      return false;
    }
    if (!live.length) {
      return this.quitByKey(e) || this.settingsByKey(e);
    }
    const [id, r] = live[0]!;
    if (r.conflict) {
      this.report("conflict", id, this.conflictMessage(id, r.conflict, undefined));
      return false;
    }
    // (The desktop's Settings, asked for once for a key held down.)
    if (!(e.repeat && id === Settings.id && !this.handlers.get(id)?.size)) {
      r.handler!.run(undefined);
    }
    return true;
  }

  /** Command-Q that no command of the window took. */
  private quitByKey(e: KeyPress & { readonly repeat?: boolean }): boolean {
    // (Not a key held down: it would go on to whatever is in front next.)
    if (e.repeat || !QUIT_KEYMAP.strokes(Quit.id, this.platform).some((s) => matches(s, e, this.platform)) || !this.takesQuitKey()) {
      return false;
    }
    const { handler, conflict, isClaimed } = this.resolveHandlers(Quit.id);
    if (handler) {
      handler.run(undefined);
      return true;
    }
    if (conflict || isClaimed || this.handlers.get(Quit.id)?.size) {
      return false;
    }
    this.actions!.quit();
    return true;
  }

  /** Command-comma that no command of the window took, in an app that has settings: they open, though
   *  the window names no Settings command, as long as its table keeps the key for nothing else. */
  private settingsByKey(e: KeyPress & { readonly repeat?: boolean }): boolean {
    const settings = this.actions?.settings;
    const press = { key: ",", cmd: true, ctrl: this.platform === "other", shift: false, alt: false, repeat: false };
    const binds = (id: string) => this.keymap.strokes(id, this.platform).some((s) => matches(s, press, this.platform));
    if (!settings || !SETTINGS_KEYMAP.strokes(Settings.id, this.platform).some((s) => matches(s, { ...e, repeat: false }, this.platform))) {
      return false;
    }
    // A table that names Settings says which keys it has.
    if ([...this.keymap.commands.keys()].some((id) => id !== Settings.id && binds(id)) || (this.keymap.commands.has(Settings.id) && !binds(Settings.id))) {
      return false;
    }
    const { handler, conflict, isClaimed } = this.resolveHandlers(Settings.id);
    // (Once for a key held down, which is taken all the same.)
    if (handler) {
      if (!e.repeat) handler.run(undefined);
      return true;
    }
    if (conflict || isClaimed || this.handlers.get(Settings.id)?.size || this.topModal()) {
      return false;
    }
    if (!e.repeat) settings();
    return true;
  }

  /** Whether Command-Q is left to Quit here, whatever the menus say: the window is one to quit from,
   *  and the table keeps the key for nothing else. */
  private takesQuitKey(): boolean {
    const { actions, platform } = this;
    const press = { key: "q", cmd: true, ctrl: platform === "other", shift: false, alt: false, repeat: false };
    const binds = (id: string) => this.keymap.strokes(id, platform).some((s) => matches(s, press, platform));
    if (!actions || [...this.keymap.commands.keys()].some((id) => id !== Quit.id && binds(id))) {
      return false;
    }
    // A table that names Quit says which keys it has; only an app on our desktop is held to Command-Q.
    return this.keymap.commands.has(Quit.id) ? actions.isQuitByKey && binds(Quit.id) : actions.isQuitByKey || actions.isQuitByClose;
  }

  /** The mouse's back or forward button: runs the window's Back or Forward, from outside any scope,
   *  and returns whether it ran. A window whose shortcut table has no such command does nothing. */
  navigate(to: NavigateTo): boolean {
    const c = this.keymap.commands.get(to === "back" ? Back.id : Forward.id);
    return c !== undefined && this.invoke(c);
  }

  /** The command a key would run here, without running it (inspect; tests). */
  commandForKey(e: KeyPress): string | undefined {
    const ids = [...this.keymap.commands.keys()].filter((id) => this.keymap.strokes(id, this.platform).some((s) => matches(s, e, this.platform)));
    const live = ids.filter((id) => this.resolveOutside(id).handler);
    return live.length === 1 ? live[0] : undefined;
  }

  // ------------------------------------------------------------------ menus

  /** A menu's items as drawn now: from a control's scope (a context menu, a menu button), or
   *  from outside (the menu bar). */
  resolveMenu(items: readonly MenuItem[], from?: CommandScopeNode, nameOf = itemNamer()): ResolvedMenuItem[] {
    return items.map((it): ResolvedMenuItem => {
      if (it.kind === "separator") {
        return it;
      }
      const value = nameOf(it);
      if (it.kind === "submenu") {
        return { kind: "submenu", value, title: it.title, items: this.resolveMenu(it.items, from, nameOf) };
      }
      const c = it.kind === "role" ? ROLE_COMMANDS[it.role] : it.command;
      const st = this.stateOf(c, from, true);
      return {
        kind: "command",
        value,
        id: c.id,
        title: it.kind === "command" && it.title ? it.title : st.title ?? titleOf(c),
        shortcut: it.kind === "command" && it.input !== undefined ? undefined : this.shortcutOf(c),
        isEnabled: st.isEnabled,
        isChecked: st.isChecked,
        isRole: it.kind === "role" && !st.isClaimed,
        ...(it.kind === "command" && it.isDestructive ? { isDestructive: true } : {}),
        ...(st.isHidden ? { isHidden: true } : {}),
      };
    });
  }

  /** The menu bar's menus as drawn now, their items told apart over all of them. */
  resolveMenuBar(): { readonly title: Text; readonly items: readonly ResolvedMenuItem[] }[] {
    const nameOf = itemNamer();
    return this.menus.map((m) => ({ title: m.title, items: this.resolveMenu(m.items, undefined, nameOf) }));
  }

  /** Runs the item at `value` (from `resolveMenu`). An edit is done in the text field with the focus.
   *  Quit and Close Window that nothing in the app handles run the platform's own action. */
  invokeMenuItem(items: readonly MenuItem[], value: string, from?: CommandScopeNode): boolean {
    return this.runItem(itemAt(items, value), from);
  }

  /** Runs the item of the menu bar with this number (`snapshot`), as its key would: from outside any
   *  scope, and nothing where it cannot run now. */
  runMenuItem(number: number): boolean {
    return this.runItem(this.numbered[number - this.firstNumber], undefined);
  }

  private runItem(it: MenuItem | undefined, from: CommandScopeNode | undefined): boolean {
    if (!it || it.kind === "separator" || it.kind === "submenu") {
      return false;
    }
    return it.kind === "role" ? this.invoke(ROLE_COMMANDS[it.role], undefined, from, true) : this.invoke(it.command, it.input as never, from, true);
  }

  // ------------------------------------------------------------------ publication

  /** The current focus scopes, outermost first: the current one of the window's group, then the
   *  current one inside it, and so on. */
  private focusPath(): string[] {
    const path: string[] = [];
    let group: CommandScopeNode = this.root;
    for (;;) {
      const at = [...this.focusScopes].find((f) => f.focusGroup === group && this.isCurrent(f));
      if (!at) {
        return path;
      }
      path.push(at.name);
      group = at;
    }
  }

  /** The strokes that run one of these commands here and now: none for one that the app's table does
   *  not name or that cannot run. For Quit, Command-Q too where it is left to Quit all the same. */
  private strokesThatRun(ids: readonly string[]): PublishedStroke[] {
    return ids.flatMap((id) => {
      const named = this.keymap.commands.has(id) && this.resolveOutside(id).handler;
      const strokes = named ? this.keymap.strokes(id, this.platform)
        : id === Quit.id && !this.handlers.get(id)?.size && this.takesQuitKey() ? QUIT_KEYMAP.strokes(id, this.platform) : [];
      return strokes.filter((s) => s.on !== "up").map((s) => ({ keys: keysOf(s), modifiers: s.modifiers }));
    });
  }

  /** What the window publishes to the core, and the inspect interface reports, its titles
   *  written in the current language
   *  (`{"op":"commands"}`; docs/commands.md, "What the inspect interface reports"). */
  snapshot(): CommandsDocument {
    const commands = [...this.keymap.commands.values()].map((c) => {
      const r = this.resolveOutside(c.id);
      const st = this.stateOf(c);
      return {
        id: c.id,
        title: String(st.title ?? titleOf(c)),
        shortcuts: this.keymap.strokes(c.id, this.platform).map(strokeText),
        isEnabled: st.isEnabled,
        isClaimed: st.isClaimed,
        isChecked: st.isChecked,
        handlers: this.handlers.get(c.id)?.size ?? 0,
        hasConflict: !!r.conflict,
      };
    });
    let number = this.firstNumber;
    const next = () => number++;
    const kept = this.strokesThatRun([Quit.id, CloseWindow.id, ...this.keptFromPages]);
    const silent = this.strokesThatRun(SILENT_PAGE);
    return {
      platform: this.platform,
      ...(kept.length ? { kept } : undefined),
      ...(silent.length ? { silent } : undefined),
      focus: this.focusPath(),
      commands,
      menus: this.resolveMenuBar().map((m) => ({ number: next(), title: String(m.title), items: written(m.items, next) })),
      errors: [...this.errors],
    };
  }
}

/** A stroke as the publication writes it: what its key may type, its own first, and its modifiers. */
export interface PublishedStroke {
  readonly keys: readonly string[];
  readonly modifiers: readonly Modifier[];
}

/** The publication: the commands, their state and shortcuts, the menus and recent errors. */
export interface CommandsDocument {
  readonly platform: Platform;
  /** The strokes that an element that takes every key (a web page) leaves to the window: those of
   *  Close Window, Quit and the commands that the window keeps from pages. Absent while none would run. */
  readonly kept?: readonly PublishedStroke[];
  /** The strokes that it leaves to the window too while its page does not answer: Reload, Stop,
   *  Back and Forward. */
  readonly silent?: readonly PublishedStroke[];
  /** The current focus scopes from the window down, by name: the panel keys and the menu bar
   *  reach (empty before the focus has entered one). */
  readonly focus: readonly string[];
  readonly commands: readonly {
    readonly id: string;
    readonly title: string;
    /** In the components' notation ("Shift+Mod+N"), the one shown first. */
    readonly shortcuts: readonly string[];
    readonly isEnabled: boolean;
    readonly isClaimed: boolean;
    readonly isChecked: boolean | undefined;
    readonly handlers: number;
    readonly hasConflict: boolean;
  }[];
  /** Each menu, submenu, separator and item with its number, which it keeps while its window is there. */
  readonly menus: readonly { readonly number: number; readonly title: string; readonly items: readonly PublishedMenuItem[] }[];
  readonly errors: readonly CommandErrorRecord[];
}

/** Whether a menu has the role of the command `id`, in a submenu included. */
function hasRole(items: readonly MenuItem[], id: string): boolean {
  return items.some((it) => (it.kind === "role" ? ROLE_COMMANDS[it.role].id === id : it.kind === "submenu" && hasRole(it.items, id)));
}

function describeKey(e: KeyPress): string {
  return [e.cmd ? "Mod" : "", e.ctrl && !e.cmd ? "Ctrl" : "", e.alt ? "Alt" : "", e.shift ? "Shift" : "", e.key].filter(Boolean).join("+");
}

/** The menu bar's items with their titles written as text, for the document, each with its number: the
 *  `next` one, taken before those of what is in it (`inOrder`). An item that is left out takes its
 *  number all the same, so that every item keeps its own. */
function written(items: readonly ResolvedMenuItem[], next: () => number): PublishedMenuItem[] {
  return items.flatMap((it): PublishedMenuItem[] => {
    const number = next();
    if (it.kind === "separator") {
      return [{ number, ...it }];
    }
    if (it.kind === "submenu") {
      return [{ number, ...it, title: String(it.title), items: written(it.items, next) }];
    }
    return it.isHidden ? [] : [{ number, ...it, title: String(it.title) }];
  });
}
