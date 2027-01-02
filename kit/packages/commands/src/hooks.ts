// The hooks a part of the interface uses (docs/commands.md, "In TSX"): a handler for a command in
// the current scope, a command as a control reads it, and the window's registry.
import { createContext, useContext, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from "react";
import type { Text } from "@rouge-kit/intl";
import { subscribeCommandLogo } from "@rouge-kit/react/platform";
import { titleOf, type Command, type InputOf } from "./command.ts";
import type { MenuBarMenu } from "./menu.ts";
import { CommandRegistry, type CommandScopeNode } from "./registry.ts";
import type { Keymap } from "./shortcuts.ts";
import type { Platform } from "./notation.ts";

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
  readonly title: Text;
  /** The stroke shown for it on this platform, in the components' notation ("Shift+Mod+N"). */
  readonly shortcut: string | undefined;
  readonly isEnabled: boolean;
  readonly isChecked: boolean | undefined;
  /** Runs it, from this control's scope up: with its input when it takes one. */
  readonly invoke: (...input: [I] extends [void] ? [] : [input: I]) => boolean;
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
  useEffect(() => {
    registry.followPlatform();
    return subscribeCommandLogo(() => registry.followPlatform());
  }, [registry]);
  return registry;
}

/** The registry's version, so that the caller draws again when anything in it changes. */
export function useRegistryVersion(registry: CommandRegistry): number {
  return useSyncExternalStore((l) => registry.subscribe(l), () => registry.version);
}

/**
 * Handles a command while the caller is mounted, in the scope around it. `run` gets the command's
 * input, always, for a command declared with one: a key cannot run such a command (its table entry
 * is "none") and a menu item or a control can only with its input given. `isEnabled` (default true) says whether it can run now; a
 * disabled handler still claims the command. `isChecked` puts a check on its menu items. `title`
 * names its items and controls as they are now (an item's own title goes first), and `isHidden`
 * leaves its items out of menus (HandlerState).
 */
export function useCommandHandler<C extends Command>(
  c: C,
  run: (input: InputOf<C>) => void,
  state?: { readonly isEnabled?: boolean; readonly isChecked?: boolean; readonly title?: Text; readonly isHidden?: boolean },
): void {
  const { registry, scope } = useCommandPlace();
  const isEnabled = state?.isEnabled ?? true;
  const isChecked = state?.isChecked;
  const title = state?.title;
  const isHidden = state?.isHidden ?? false;
  const reg = useRef<ReturnType<CommandRegistry["register"]> | undefined>(undefined);
  // Registered in the commit that mounts the caller, and updated in each commit after it, so the
  // registry never disagrees with what is drawn.
  useLayoutEffect(() => {
    reg.current = registry.register(scope, c, run, { isEnabled, isChecked, title, isHidden });
    return () => {
      reg.current?.remove();
      reg.current = undefined;
    };
  }, [registry, scope, c.id]);
  useLayoutEffect(() => {
    reg.current?.update(run, { isEnabled, isChecked, title, isHidden });
  });
}

/** A command as a control reads it: its title, its shortcut, its state, and `invoke`. */
export function useCommand<C extends Command>(c: C): CommandControl<InputOf<C>> {
  const { registry, scope } = useCommandPlace();
  useRegistryVersion(registry);
  const st = registry.stateOf(c, scope);
  return {
    id: c.id,
    title: st.title ?? titleOf(c),
    shortcut: registry.shortcutOf(c),
    isEnabled: st.isEnabled,
    isChecked: st.isChecked,
    invoke: (...input: unknown[]) => registry.invoke(c, input[0] as InputOf<C>, scope),
  };
}
