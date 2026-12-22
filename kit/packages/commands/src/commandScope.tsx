// A part of the interface that handles commands of its own (docs/commands.md, "Scopes and
// handlers", "Focus scopes"): a pane, a list, a dialog. Handlers registered inside it belong to it; a disabled
// scope's handlers do not count, nor those of scopes inside it; while a modal scope is active,
// only handlers inside it are reachable. A focus scope (a panel) counts for keys and the menu bar
// only while it is the current one of its siblings: the one the focus is in, or was last in
// (D220, the owner's "multi panel each with possible focus").
import { useLayoutEffect, useMemo, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { CommandPlaceContext, useCommandPlace } from "./hooks.ts";

//
// Props.
//

export interface CommandScopeProps {
  /** Names it in errors and in the inspect interface. */
  readonly name: string;
  /** Its handlers, and those of the scopes inside it, do not count. */
  readonly isDisabled?: boolean;
  /** While it is active, only handlers inside it are reachable (a dialog). */
  readonly isModal?: boolean;
  /** A panel of a window with several (a sidebar, a list beside another): its handlers count for
   *  keys and the menu bar only while the focus is inside it, or was last inside it among the
   *  focus scopes beside it. It draws one element around its children to hear the focus (a
   *  column); without it, the scope draws nothing. Fixed for the scope's life. */
  readonly isFocusScope?: boolean;
  /** A focus scope's one adjustment of the element it draws, in its parent's layout (`grow`). */
  readonly className?: string;
  readonly children: ReactNode;
}

//
// Style.
//

// A column that may shrink both ways, so that a list inside it scrolls rather than grows it.
const FocusArea = tiwi.view`
  flex
  flex-col
  min-w-0
  min-h-0
`;

//
// Component.
//

export const CommandScope: FC<CommandScopeProps> = props => {
  const { name, isDisabled = false, isModal = false, isFocusScope = false, className, children } = props;
  const { registry, scope: parent } = useCommandPlace();
  const [scope] = useState(() => registry.createScope(parent, name));
  // One value for the scope's life, so that what reads the place draws again only for itself.
  const place = useMemo(() => ({ registry, scope }), [registry, scope]);
  // Children register their handlers before this runs (their layout effects come first); the
  // scope counts from its creation, so they are reachable in the same commit.
  useLayoutEffect(() => {
    registry.attach(scope);
    return () => registry.detach(scope);
  }, [registry, scope]);
  useLayoutEffect(() => {
    registry.updateScope(scope, { isDisabled, isModal, isFocusScope });
  }, [registry, scope, isDisabled, isModal, isFocusScope]);

  if (!isFocusScope) {
    return <CommandPlaceContext.Provider value={place}>{children}</CommandPlaceContext.Provider>;
  }
  return (
    <FocusArea role="none" className={className} onFocusWithin={isWithin => registry.focusWithin(scope, isWithin)}>
      <CommandPlaceContext.Provider value={place}>{children}</CommandPlaceContext.Provider>
    </FocusArea>
  );
};
