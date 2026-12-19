// A window's commands (docs/commands.md, "Scopes and dispatch"): the scope at the root of a
// window, with its registry. While the window is active it hears the window's keys and
// publishes its commands to the core, where the inspect interface (and later the shell's menu
// bar) reads them.
import { addKeyListener, native } from "@rouge-kit/react";
import { useEffect, useLayoutEffect, type FC, type ReactNode } from "react";
import { CommandPlaceContext } from "./hooks.ts";
import type { CommandRegistry } from "./registry.ts";

//
// Props.
//

export interface CommandWindowProps {
  /** The window's registry (useCommandRegistry): its shortcut table and its menu bar. */
  readonly registry: CommandRegistry;
  /** Whether this window has the keys and publishes its commands. Default true; false for a
   *  window that is not the front one where several are drawn in one (the desktop prototype). */
  readonly isActive?: boolean;
  readonly children: ReactNode;
}

//
// Component.
//

export const CommandWindow: FC<CommandWindowProps> = props => {
  const { registry, isActive = true, children } = props;
  useEffect(() => (isActive ? addKeyListener((e) => { registry.key(e); }) : undefined), [registry, isActive]);
  // Published in the batch of the commit that changed it: computed when the batch is sent.
  useLayoutEffect(() => {
    if (!isActive) {
      return undefined;
    }
    const publish = () => native.publishCommands(() => registry.snapshot());
    publish();
    return registry.subscribe(publish);
  }, [registry, isActive]);

  return <CommandPlaceContext.Provider value={{ registry, scope: registry.root }}>{children}</CommandPlaceContext.Provider>;
};
