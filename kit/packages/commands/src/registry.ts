// The registry: one a window. It holds the scopes (a tree, by React context), the handlers each
// part of the interface registered in them, and the window's shortcut table, and it answers what
// a command does here, from where, and whether it can (docs/commands.md, "Scopes and dispatch").
//
// The rules, each with its test in test/registry.test.mjs:
// - A scope is active when neither it nor a scope above it is disabled. While a modal scope is
//   active, only handlers inside the latest modal scope are reachable.
// - From a control (a button, a menu item inside the interface): start at the control's scope
//   and walk up to the first scope with an enabled handler.
// - From outside any scope (a key, the menu bar): the enabled handler in the deepest reachable
//   scope wins.
// - Two enabled handlers for one command where one is chosen (one scope from a control, one
//   depth from outside) is an error, reported loudly and never settled by order.
// - A key: every stroke that matches the event and whose command has an enabled handler is
//   collected first; more than one command is an error; otherwise the command runs, and the
//   key is consumed only if it did.
// - A handler that is there but disabled still claims its command: a role does not stand in.
import type { KeyPress } from "@rouge-kit/react";
import { titleOf, type Command, type InputOf } from "./command.ts";
import { itemAt, ROLE_COMMANDS, valueOf, type MenuBarMenu, type MenuItem, type ResolvedMenuItem } from "./menu.ts";
import type { Keymap } from "./shortcuts.ts";
import { currentPlatform, strokeText, type Platform } from "./notation.ts";
import { matches } from "./stroke.ts";

//
// Types.
//

/** A handler's state: whether it can run now, and whether its item shows a check. */
export interface HandlerState {
  readonly isEnabled: boolean;
  readonly isChecked?: boolean;
}

/** What a command is from somewhere: whether it can run, whether something claims it, its check. */
export interface CommandState {
  readonly isEnabled: boolean;
  readonly isClaimed: boolean;
  readonly isChecked: boolean | undefined;
}

export type CommandErrorKind = "conflict" | "key-conflict" | "unknown-command" | "missing-input";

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

/** How many recent errors the registry keeps for the inspect interface. */
const KEPT_ERRORS = 20;

/** A scope: a part of the interface (a window, a pane, a dialog) that handlers are registered in. */
export class CommandScopeNode {
  readonly parent: CommandScopeNode | undefined;
  readonly depth: number;
  readonly name: string;
  isDisabled = false;
  isModal = false;
  isAttached = true;
  /** When it last became modal (the latest active modal scope is the one reachable). */
  modalSince = 0;

  constructor(parent: CommandScopeNode | undefined, name: string) {
    this.parent = parent;
    this.depth = parent ? parent.depth + 1 : 0;
    this.name = name;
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
  readonly platform: Platform;
  readonly root: CommandScopeNode;
  private readonly onError: (e: CommandErrorRecord) => void;
  private readonly handlers = new Map<string, Set<Handler>>();
  private readonly modals = new Set<CommandScopeNode>();
  private readonly listeners = new Set<() => void>();
  private readonly errors: CommandErrorRecord[] = [];
  private modalCount = 0;
  /** Bumped on every change, for subscribers that compare snapshots (useSyncExternalStore). */
  version = 0;

  constructor(options: RegistryOptions) {
    this.keymap = options.keymap;
    this.menus = options.menus ?? [];
    this.platform = options.platform ?? currentPlatform();
    this.root = new CommandScopeNode(undefined, "window");
    this.onError = options.onError ?? ((e) => console.error(`kit: commands: ${e.message}`));
  }

  // ------------------------------------------------------------------ changes

  /** Listen to every change of handlers, their state or the scopes; returns the unsubscriber. */
  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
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

  /** A scope inside `parent`. It counts at once; `detach` takes it away. */
  createScope(parent: CommandScopeNode, name = "scope"): CommandScopeNode {
    return new CommandScopeNode(parent, name);
  }

  updateScope(s: CommandScopeNode, state: { readonly isDisabled: boolean; readonly isModal: boolean }) {
    if (s.isDisabled === state.isDisabled && s.isModal === state.isModal) {
      return;
    }
    if (state.isModal && !s.isModal) {
      s.modalSince = ++this.modalCount;
    }
    s.isDisabled = state.isDisabled;
    s.isModal = state.isModal;
    this.syncModal(s);
    this.changed();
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
    this.changed();
  }

  detach(s: CommandScopeNode) {
    if (!s.isAttached) {
      return;
    }
    s.isAttached = false;
    this.syncModal(s);
    this.changed();
  }

  private syncModal(s: CommandScopeNode) {
    if (s.isModal && s.isAttached) {
      this.modals.add(s);
    } else {
      this.modals.delete(s);
    }
  }

  /** Registers a handler for a command in a scope. Its `remove` takes it away. */
  register(scope: CommandScopeNode, c: Command, run: (input: any) => void, state: HandlerState): Registration {
    this.known(c);
    const h: Handler = { scope, command: c.id, run, state };
    const set = this.handlers.get(c.id) ?? new Set();
    this.handlers.set(c.id, set);
    set.add(h);
    this.changed();
    return {
      update: (next, s) => {
        h.run = next;
        if (s.isEnabled !== h.state.isEnabled || s.isChecked !== h.state.isChecked) {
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

  private isReachable(s: CommandScopeNode, top = this.topModal()): boolean {
    return this.isActive(s) && (!top || s.isWithin(top));
  }

  // ------------------------------------------------------------------ resolution

  /** From outside any scope (a key, the menu bar): the enabled handler in the deepest reachable
   *  scope; two at that depth are a conflict. */
  private resolveOutside(id: string): Resolution {
    const top = this.topModal();
    const reachable = [...(this.handlers.get(id) ?? [])].filter((h) => this.isReachable(h.scope, top));
    const enabled = reachable.filter((h) => h.state.isEnabled);
    if (!enabled.length) {
      return { handler: undefined, conflict: undefined, isClaimed: reachable.length > 0 };
    }
    const deepest = Math.max(...enabled.map((h) => h.scope.depth));
    const at = enabled.filter((h) => h.scope.depth === deepest);
    return at.length > 1 ? { handler: undefined, conflict: at, isClaimed: true } : { handler: at[0], conflict: undefined, isClaimed: true };
  }

  /** From a control in `from`: up from its scope to the first scope with an enabled handler;
   *  two in that scope are a conflict. */
  private resolveFrom(from: CommandScopeNode, id: string): Resolution {
    const all = [...(this.handlers.get(id) ?? [])];
    if (!this.isReachable(from)) {
      return { handler: undefined, conflict: undefined, isClaimed: all.some((h) => from.isWithin(h.scope)) };
    }
    let isClaimed = false;
    for (let s: CommandScopeNode | undefined = from; s; s = s.parent) {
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
    return { handler: undefined, conflict: undefined, isClaimed };
  }

  private resolve(id: string, from: CommandScopeNode | undefined): Resolution {
    return from ? this.resolveFrom(from, id) : this.resolveOutside(id);
  }

  private conflictMessage(id: string, hs: readonly Handler[], from: CommandScopeNode | undefined): string {
    const where = hs.map((h) => `${h.scope.name} (depth ${h.scope.depth})`).join(", ");
    return `${id} has ${hs.length} enabled handlers ${from ? "in one scope" : "at the same depth"}: ${where}. Disable all but one (a scope's isDisabled, or the handler's isEnabled); declaration order does not choose.`;
  }

  // ------------------------------------------------------------------ queries

  /** A command's state from a control in `from`, or from outside any scope. */
  stateOf(c: Command, from?: CommandScopeNode): CommandState {
    const r = this.resolve(c.id, from);
    const checkedBy = r.handler ?? r.conflict?.[0] ?? this.claimingHandler(c.id, from);
    return { isEnabled: !!r.handler, isClaimed: r.isClaimed, isChecked: checkedBy?.state.isChecked };
  }

  private claimingHandler(id: string, from: CommandScopeNode | undefined): Handler | undefined {
    const top = this.topModal();
    return [...(this.handlers.get(id) ?? [])].find((h) => this.isReachable(h.scope, top) && (!from || from.isWithin(h.scope)));
  }

  /** The shortcut shown for a command on this window's platform, in the components' notation. */
  shortcutOf(c: Command): string | undefined {
    return this.keymap.shortcut(c.id, this.platform);
  }

  // ------------------------------------------------------------------ dispatch

  /** Runs a command: from a control in `from`, or from outside any scope. Returns whether a
   *  handler ran. A conflict is reported and runs nothing. */
  invoke<C extends Command>(c: C, input?: InputOf<C>, from?: CommandScopeNode): boolean {
    this.known(c);
    if (c.hasInput && input === undefined) {
      // The types make this impossible from TSX; a caller that gets around them is told.
      this.report("missing-input", c.id, `${c.id} takes an input and was run without one: nothing ran`);
      return false;
    }
    const r = this.resolve(c.id, from);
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
      return false;
    }
    const [id, r] = live[0]!;
    if (r.conflict) {
      this.report("conflict", id, this.conflictMessage(id, r.conflict, undefined));
      return false;
    }
    r.handler!.run(undefined);
    return true;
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
  resolveMenu(items: readonly MenuItem[], from?: CommandScopeNode): ResolvedMenuItem[] {
    return items.map((it): ResolvedMenuItem => {
      const value = valueOf(it);
      if (it.kind === "separator") {
        return it;
      }
      if (it.kind === "submenu") {
        return { kind: "submenu", value, title: it.title, items: this.resolveMenu(it.items, from) };
      }
      const c = it.kind === "role" ? ROLE_COMMANDS[it.role] : it.command;
      const st = this.stateOf(c, from);
      return {
        kind: "command",
        value,
        id: c.id,
        title: it.kind === "command" && it.title ? it.title : titleOf(c),
        shortcut: it.kind === "command" && it.input !== undefined ? undefined : this.shortcutOf(c),
        isEnabled: st.isEnabled,
        isChecked: st.isChecked,
        isRole: it.kind === "role" && !st.isClaimed,
      };
    });
  }

  /** Runs the item at `value` (from `resolveMenu`). A role's item that nothing claims runs
   *  nothing: the platform's own action is not reachable from here yet (docs/commands.md). */
  invokeMenuItem(items: readonly MenuItem[], value: string, from?: CommandScopeNode): boolean {
    const it = itemAt(items, value);
    if (!it || it.kind === "separator" || it.kind === "submenu") {
      return false;
    }
    return it.kind === "role" ? this.invoke(ROLE_COMMANDS[it.role], undefined, from) : this.invoke(it.command, it.input as never, from);
  }

  // ------------------------------------------------------------------ publication

  /** What the window publishes to the core, and the inspect interface reports, its titles
   *  written in the current language
   *  (`{"op":"commands"}`; docs/commands.md, "What the inspect interface reports"). */
  snapshot(): CommandsDocument {
    const commands = [...this.keymap.commands.values()].map((c) => {
      const r = this.resolveOutside(c.id);
      const st = this.stateOf(c);
      return {
        id: c.id,
        title: String(titleOf(c)),
        shortcuts: this.keymap.strokes(c.id, this.platform).map(strokeText),
        isEnabled: st.isEnabled,
        isClaimed: st.isClaimed,
        isChecked: st.isChecked,
        handlers: this.handlers.get(c.id)?.size ?? 0,
        hasConflict: !!r.conflict,
      };
    });
    return {
      platform: this.platform,
      commands,
      menus: this.menus.map((m) => ({ title: String(m.title), items: written(this.resolveMenu(m.items)) })),
      errors: [...this.errors],
    };
  }
}

/** The publication: the commands, their state and shortcuts, the menus and recent errors. */
export interface CommandsDocument {
  readonly platform: Platform;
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
  readonly menus: readonly { readonly title: string; readonly items: readonly ResolvedMenuItem[] }[];
  readonly errors: readonly CommandErrorRecord[];
}

function describeKey(e: KeyPress): string {
  return [e.cmd ? "Mod" : "", e.ctrl && !e.cmd ? "Ctrl" : "", e.alt ? "Alt" : "", e.shift ? "Shift" : "", e.key].filter(Boolean).join("+");
}

/** A drawn menu's items with their titles written as text, for the document. */
function written(items: readonly ResolvedMenuItem[]): ResolvedMenuItem[] {
  return items.map((it) => (it.kind === "separator" ? it : it.kind === "submenu"
    ? { ...it, title: String(it.title), items: written(it.items) }
    : { ...it, title: String(it.title) }));
}
