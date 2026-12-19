// A part of the interface that handles commands of its own (docs/commands.md, "Scopes and
// dispatch"): a pane, a list, a dialog. Handlers registered inside it belong to it; a disabled
// scope's handlers do not count, nor those of scopes inside it; while a modal scope is active,
// only handlers inside it are reachable.
import { useLayoutEffect, useState, type FC, type ReactNode } from "react";
import { CommandPlaceContext, useCommandPlace } from "./hooks.ts";

//
// Props.
//

export interface CommandScopeProps {
  /** Names it in errors and in the inspect interface. */
  readonly name: string;
  /** Its handlers, and those of the scopes inside it, do not count (a pane without the focus). */
  readonly isDisabled?: boolean;
  /** While it is active, only handlers inside it are reachable (a dialog). */
  readonly isModal?: boolean;
  readonly children: ReactNode;
}

//
// Component.
//

export const CommandScope: FC<CommandScopeProps> = props => {
  const { name, isDisabled = false, isModal = false, children } = props;
  const { registry, scope: parent } = useCommandPlace();
  const [scope] = useState(() => registry.createScope(parent, name));
  // Children register their handlers before this runs (their layout effects come first); the
  // scope counts from its creation, so they are reachable in the same commit.
  useLayoutEffect(() => {
    registry.attach(scope);
    return () => registry.detach(scope);
  }, [registry, scope]);
  useLayoutEffect(() => {
    registry.updateScope(scope, { isDisabled, isModal });
  }, [registry, scope, isDisabled, isModal]);

  return <CommandPlaceContext.Provider value={{ registry, scope }}>{children}</CommandPlaceContext.Provider>;
};
