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
  /** A function makes them for the rows of a list inside, by their keys, as ContextMenu's `entries`:
   *  give them to the commands as their `input`, `item(Remove, { input: rows })`. */
  readonly items: readonly MenuItem[] | ((rows: readonly string[]) => readonly MenuItem[]);
  /** The area grows to fill its column (ContextMenu's `shouldFill`). */
  readonly shouldFill?: boolean;
  readonly testID?: string;
  readonly children: ReactNode;
  /** ContextMenu's `onOpenChange`: as the menu opens and closes, and `false` once as it mounts. */
  readonly onOpenChange?: (isOpen: boolean) => void;
}

//
// Component.
//

export const CommandContextMenu: FC<CommandContextMenuProps> = props => {
  const { label, items, shouldFill, testID, children, onOpenChange } = props;
  const { registry, scope } = useCommandPlace();
  useRegistryVersion(registry);
  const itemsFor = (rows: readonly string[]) => (typeof items === "function" ? items(rows) : items);
  const entriesFor = (rows: readonly string[]) => commandEntries(registry.resolveMenu(itemsFor(rows), scope));

  return (
    <ContextMenu
      label={label}
      entries={typeof items === "function" ? entriesFor : entriesFor([])}
      shouldFill={shouldFill}
      testID={testID}
      onAction={(value, rows) => registry.invokeMenuItem(itemsFor(rows), value, scope)}
      onOpenChange={onOpenChange}
    >
      {children}
    </ContextMenu>
  );
};
