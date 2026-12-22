// A context menu whose items are commands (docs/commands.md, "Menus"): ContextMenu, with its
// entries built from a menu tree and the registry, each item run from this area's scope up.
import { useCommandPlace, useRegistryVersion, type MenuItem } from "@rouge-kit/commands";
import type { FC, ReactNode } from "react";
import { commandEntries } from "./command-menu.ts";
import { ContextMenu } from "./contextMenu.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface CommandContextMenuProps {
  readonly label: Text;
  readonly items: readonly MenuItem[];
  /** The area grows to fill its column (ContextMenu's `shouldFill`). */
  readonly shouldFill?: boolean;
  readonly testID?: string;
  readonly children: ReactNode;
}

//
// Component.
//

export const CommandContextMenu: FC<CommandContextMenuProps> = props => {
  const { label, items, shouldFill, testID, children } = props;
  const { registry, scope } = useCommandPlace();
  useRegistryVersion(registry);

  return (
    <ContextMenu
      label={label}
      entries={commandEntries(registry.resolveMenu(items, scope))}
      shouldFill={shouldFill}
      testID={testID}
      onAction={(value) => registry.invokeMenuItem(items, value, scope)}
    >
      {children}
    </ContextMenu>
  );
};
