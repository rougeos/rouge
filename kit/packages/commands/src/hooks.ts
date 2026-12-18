// The hooks a part of the interface uses (docs/commands.md, "In TSX"): a handler for a command in
// the current scope, a command as a control reads it, the window's registry, and the keys a
// focused element claims passed on to the commands.
import { createContext, useContext, useLayoutEffect, useRef, useState, useSyncExternalStore } from "react";
import type { KeyPress } from "@rouge-kit/react";
import { titleOf, type Command, type InputOf } from "./command.ts";
import type { MenuBarMenu } from "./menu.ts";
import { CommandRegistry, type CommandScopeNode } from "./registry.ts";
import type { Keymap } from "./shortcuts.ts";
import type { Platform } from "./stroke.ts";

//
// Types.
//

/** Where a part of the interface is: its window's registry and the scope it is in. */
export interface CommandPlace {
  readonly registry: CommandRegistry;
  readonly scope: CommandScopeNode;
}

/** A command as a control reads it. */
export interface CommandControl<I> {
  readonly id: string;
  readonly title: string;
  /** The stroke shown for it on this platform, in the components' notation ("Mod+Shift+N"). */
  readonly shortcut: string | undefined;
  readonly isEnabled: boolean;
  readonly isChecked: boolean | undefined;
  /** Runs it, from this control's scope up. */
  readonly invoke: (input?: I) => boolean;
}

//
// Constants.
//

export const CommandPlaceContext = createContext<CommandPlace | undefined>(undefined);

/** The registry and scope around the caller; throws outside a CommandWindow. */
export function useCommandPlace(): CommandPlace {
  const place = useContext(CommandPlaceContext);
  if (!place) {
    throw new Error("kit: commands: used outside a CommandWindow");
  }
  return place;
}

/** A window's registry, made once: its shortcut table, its menu bar, and whose conventions. */
export function useCommandRegistry(keymap: Keymap, menus?: readonly MenuBarMenu[], platform?: Platform): CommandRegistry {
  const [registry] = useState(() => new CommandRegistry({ keymap, menus, platform }));
  return registry;
}

/** The registry's version, so that the caller draws again when anything in it changes. */
export function useRegistryVersion(registry: CommandRegistry): number {
  return useSyncExternalStore((l) => registry.subscribe(l), () => registry.version);
}

/**
 * Handles a command while the caller is mounted, in the scope around it. `run` gets the input a
 * caller gave (an agent, a control with an input), or undefined from a key or a menu, where the
 * handler supplies its own target. `isEnabled` (default true) says whether it can run now; a
 * disabled handler still claims the command. `isChecked` puts a check on its menu items.
 */
export function useCommandHandler<C extends Command>(
  c: C,
  run: (input: InputOf<C> | undefined) => void,
  state?: { readonly isEnabled?: boolean; readonly isChecked?: boolean },
): void {
  const { registry, scope } = useCommandPlace();
  const isEnabled = state?.isEnabled ?? true;
  const isChecked = state?.isChecked;
  const reg = useRef<ReturnType<CommandRegistry["register"]> | undefined>(undefined);
  // Registered in the commit that mounts the caller, and updated in each commit after it, so the
  // registry never disagrees with what is drawn.
  useLayoutEffect(() => {
    reg.current = registry.register(scope, c, run, { isEnabled, isChecked });
    return () => {
      reg.current?.remove();
      reg.current = undefined;
    };
  }, [registry, scope, c.id]);
  useLayoutEffect(() => {
    reg.current?.update(run, { isEnabled, isChecked });
  });
}

/** A command as a control reads it: its title, its shortcut, its state, and `invoke`. */
export function useCommand<C extends Command>(c: C): CommandControl<InputOf<C>> {
  const { registry, scope } = useCommandPlace();
  useRegistryVersion(registry);
  const st = registry.stateOf(c, scope);
  return {
    id: c.id,
    title: titleOf(c),
    shortcut: registry.shortcutOf(c),
    isEnabled: st.isEnabled,
    isChecked: st.isChecked,
    invoke: (input) => registry.invoke(c, input, scope),
  };
}

/**
 * For an element that claims keys while it has the focus (a list claims the arrows with every
 * modifier): offers a key it does not use to the window's commands, and says whether one ran.
 * Give it as the element's key handler, before its own (`onKeyDown` of Table returns it).
 */
export function useCommandKeys(): (e: KeyPress) => boolean {
  const { registry } = useCommandPlace();
  return (e) => registry.key(e);
}
